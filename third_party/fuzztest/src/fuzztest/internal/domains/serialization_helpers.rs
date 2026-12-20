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

use crate::experimental::fuzztests::modules_fuzztest::DefaultExportKind;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_85709, __Cr___optional_move_base_2a4f5,
    __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_0988,
    __optional_move_base_0b0c, __optional_move_base_0bb5, __optional_move_base_0cf0, __optional_move_base_0f76,
    __optional_move_base_1756, __optional_move_base_193f, __optional_move_base_19ee, __optional_move_base_20a9,
    __optional_move_base_2b07, __optional_move_base_4f15, __optional_move_base_5320, __optional_move_base_5783,
    __optional_move_base_5ba3, __optional_move_base_68d2, __optional_move_base_6a5a, __optional_move_base_6f27,
    __optional_move_base_6f69, __optional_move_base_7014, __optional_move_base_712c, __optional_move_base_8618,
    __optional_move_base_8706, __optional_move_base_97d7, __optional_move_base_ASTNode_0,
    __optional_move_base_CopyableAny_0, __optional_move_base_a115, __optional_move_base_a606,
    __optional_move_base_a676, __optional_move_base_a7a2, __optional_move_base_b5c6, __optional_move_base_ba1d,
    __optional_move_base_c03d, __optional_move_base_c725, __optional_move_base_d603, __optional_move_base_df00,
    __optional_move_base_df65, __optional_move_base_e052, __optional_move_base_e6bd, __optional_move_base_e903,
    __optional_move_base_ea11, __optional_move_base_ef52, __optional_move_base_list_CopyableAny_0,
    __optional_move_base_list_ElementOfImplCorpusType_0, __optional_move_base_list_i32_0,
    __optional_move_base_list_tuple_i8_0, __optional_move_base_list_tuple_string_CopyableAny_0,
    __optional_move_base_tuple_CopyableAny_CopyableAny_0, __optional_move_base_tuple_array_i32_4_1,
    __optional_move_base_tuple_i32_i32_tuple_i32_1, __optional_move_base_tuple_list_i32_list_i32_0,
    __optional_move_base_tuple_string_CopyableAny_0, __optional_move_base_vector_u16_0,
    __optional_move_base_vector_u8_0, optional_2a9b, optional_581d, optional_59f0, optional_720b, optional_a48c,
    optional_array_u8_16, optional_c6bf, optional_de5d, optional_f4fa, optional_string, optional_tuple_CopyableAny,
    optional_tuple_ElementOfImplCorpusType, optional_tuple_bool, optional_tuple_f64, optional_tuple_i32,
    optional_tuple_i8, optional_tuple_list_CopyableAny, optional_tuple_string, optional_tuple_tuple_CopyableAny,
    optional_tuple_u32, optional_tuple_variant_Flag_Flag,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_BigO, vector_FuzzBinopOp, vector_IRObject, vector_JsType, vector_u16,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::json::value::Value;
use crate::lib::list::{
    __Cr_list_f801f, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801,
    list_db77, list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8,
    list_tuple_string_CopyableAny, list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::map_string_Value;
use crate::lib::string::{basic_string, string___short};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::tuple::{
    __Cr_get_T_1094_2d401, __Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_5e5fd, __Cr_tuple_78ba7, tuple_0142,
    tuple_03e4, tuple_043d, tuple_0e87, tuple_1705, tuple_1b51, tuple_2094, tuple_225c, tuple_243e, tuple_28e7,
    tuple_292b, tuple_3512, tuple_38d3, tuple_3ebf, tuple_4141, tuple_4461, tuple_47a8, tuple_4b37, tuple_4e98,
    tuple_5087, tuple_59c5, tuple_59cb, tuple_5abf, tuple_5bd2, tuple_6925, tuple_6aaf, tuple_7018, tuple_71c3,
    tuple_7caf, tuple_8356, tuple_8723, tuple_8976, tuple_8e48, tuple_8f7e, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_ArbitraryImpl_u8_f46a, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_Domain_Simd128_4860, tuple_Domain_Simd128_7bfc, tuple_Domain_Simd128_Domain_Simd128, tuple_Domain_Value_6703,
    tuple_Domain_Value_85b8, tuple_ElementOfImplCorpusType_u8, tuple_InRangeImpl_i32_64c0,
    tuple_InRangeImpl_i8_ElementOfImpl_i8, tuple_a93c, tuple_array_i32_4, tuple_b07b, tuple_b38f, tuple_c20e,
    tuple_cefd, tuple_d730, tuple_d73d, tuple_e0ae, tuple_e332, tuple_e635, tuple_ea4e, tuple_ead1, tuple_f4d3,
    tuple_f5b0, tuple_f893, tuple_fb12, tuple_fff1, tuple_i32_i32_tuple_i32, tuple_list_i32_list_i32,
    tuple_string_CopyableAny, tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::variant::{
    __Cr_get_T_1378_1c6b7, __Cr_get_T_1378_45a01, __Cr_get_T_1378_52a39, __Cr_get_T_1378_7ec69, __Cr_get_T_1378_99c31,
    __Cr_get_T_1378_a4a37, __Cr_get_T_1378_a6db1, __Cr_get_T_1378_c24db, __Cr_variant_38731, __Cr_variant_8a68b,
    __Cr_variant_f03ad, __variant_detail___base_0c6d9, __variant_detail___base_30e35,
    __variant_detail___copy_assignment_c92f9, __variant_detail___copy_constructor_f4995,
    __variant_detail___traits_205bf, __variant_detail___traits_3951b, __variant_detail___union_5e2bd,
    __variant_detail___union_79a2d, __variant_detail___union_8360d, __variant_detail___union_c1de9,
    __variant_detail___union_d70fb, __variant_detail___union_ee079, variant_00fe, variant_37e9,
    variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_ElementOfImplCorpusType_i32,
    variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, ValueType};
use crate::test_::unittests::copies::lib::__optional::optional::__optional_move_base_b664;
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr___tuple_impl_c7c5_0c7c5, __tuple_impl_0162, __tuple_impl_0400, __tuple_impl_0955, __tuple_impl_10e1,
    __tuple_impl_2246, __tuple_impl_2678, __tuple_impl_2773, __tuple_impl_2842, __tuple_impl_3030, __tuple_impl_30aa,
    __tuple_impl_37aa, __tuple_impl_4588, __tuple_impl_477c, __tuple_impl_4a9f, __tuple_impl_5c39, __tuple_impl_69ad,
    __tuple_impl_6d97, __tuple_impl_6ec3, __tuple_impl_6f6c, __tuple_impl_72e5, __tuple_impl_7588, __tuple_impl_7823,
    __tuple_impl_7b67, __tuple_impl_8161, __tuple_impl_8225, __tuple_impl_82a2, __tuple_impl_8387, __tuple_impl_9901,
    __tuple_impl_9fdf, __tuple_impl_a29b, __tuple_impl_ac59, __tuple_impl_ae3b, __tuple_impl_b181, __tuple_impl_bdd7,
    __tuple_impl_c66a, __tuple_impl_c86d, __tuple_impl_c8fe, __tuple_impl_c92a, __tuple_impl_c957, __tuple_impl_ca9e,
    __tuple_impl_cb8e, __tuple_impl_ce55, __tuple_impl_ce5d, __tuple_impl_ce81, __tuple_impl_d4aa, __tuple_impl_d752,
    __tuple_impl_da61, __tuple_impl_db2c, __tuple_impl_df00, __tuple_impl_e2ca, __tuple_impl_e44b, __tuple_impl_e457,
    __tuple_impl_eabc, __tuple_impl_f1ee, __tuple_impl_f250, __tuple_impl_f2de, __tuple_impl_fec7, get_0_0147,
    get_0_02d5, get_0_05b2, get_0_0957, get_0_0af7, get_0_1319, get_0_25bd, get_0_3260, get_0_3660, get_0_3c26,
    get_0_3ec2, get_0_3f3c, get_0_4746, get_0_4cb4, get_0_4e5b, get_0_50cd, get_0_5239, get_0_5284, get_0_53f6,
    get_0_59d6, get_0_5d6d, get_0_61f6, get_0_64e6, get_0_6907, get_0_6ab7, get_0_6cd7, get_0_6dc3, get_0_6e4e,
    get_0_7066, get_0_7140, get_0_767f, get_0_77bb, get_0_7aeb, get_0_8a2e, get_0_92a4, get_0_9799, get_0_9a9c,
    get_0_ASTNode_bb29, get_0_CopyableAny_63fe, get_0_CopyableAny_9bd6, get_0_CopyableAny_CopyableAny_1094,
    get_0_Domain_Simd128_1487, get_0_Domain_Simd128_Domain_Simd128_1094, get_0_Domain_Simd128_d622,
    get_0_Domain_Value_5c01, get_0_Domain_Value_9943, get_0_ElementOfImplCorpusType_u8_1094, get_0_InRangeImpl_i8_7e27,
    get_0_a029, get_0_b095, get_0_b09e, get_0_b11b, get_0_b206, get_0_bea3, get_0_c41f, get_0_df2e, get_0_e12d,
    get_0_e134, get_0_ee87, get_0_ee93, get_0_f649, get_0_f8ac, get_0_f986, get_0_i32_i32_tuple_i32_1094,
    get_0_list_i32_list_i32_1094, get_0_string_CopyableAny_1094, get_0_u8_ElementOfImplCorpusType_1094, get_10_8879,
    get_10_8c26, get_10_d1a0, get_10_d6cb, get_11_334e, get_11_4729, get_11_54af, get_11_9edb, get_12_0558,
    get_12_f33a, get_1_0723, get_1_0c85, get_1_1258, get_1_19e0, get_1_20a1, get_1_2199, get_1_3751, get_1_3ebc,
    get_1_3fad, get_1_449c, get_1_479c, get_1_4cda, get_1_56f3, get_1_5ac0, get_1_5fd1, get_1_61b6, get_1_61c8,
    get_1_6275, get_1_6458, get_1_6af0, get_1_6bed, get_1_7298, get_1_73ea, get_1_790e, get_1_827e, get_1_898d,
    get_1_899d, get_1_9afa, get_1_ASTNode_e8f0, get_1_CopyableAny_3d05, get_1_CopyableAny_CopyableAny_1094,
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
    get_9_2301, get_9_2ea2, get_9_81a5, get_9_b322,
};
use crate::test_::unittests::copies::lib::variant::{
    __union_1_0_CopyableAny_8e33, get_0_56a9, get_0_5dc2, get_0_86fa, get_0_96e7, get_0_CopyableAny_7171,
    get_0_CopyableAny_fa7a, get_0_e767, get_0_i8_ElementOfImplCorpusType_1378, get_1_1c26, get_1_29e2, get_1_3809,
    get_1_5b72, get_1_CopyableAny_e6b4, get_1_cbca, get_1_i8_ElementOfImplCorpusType_1378, get_2_5680, get_2_9d0d,
    get_2_CopyableAny_04f2, get_3_CopyableAny_505c, variant_09ab, variant_1f78,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_GenericKind, ElementOfImpl_OpKind,
    ElementOfImpl_ThenSettleKind, ElementOfImpl_WasmOpcode, ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_22b7, AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FieldType_1_661c,
    AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_ModuleGraphSpec_b23a, AggregateOfImpl_NumType_1_7ad2,
    AggregateOfImpl_RecursionGroup_1_5817, AggregateOfImpl_StructType_1_323a, AggregateOfImpl_ThenExportSpec_1_e32b,
    AggregateOfImpl_array_Simd128_2_fa4c, AggregateOfImpl_array_Simd128_3_fe02, AggregateOfImpl_array_Simd128_4_f915,
    AggregateOfImpl_array_i32_4_0_8b08, AggregateOfImpl_array_u8_16_0_89f1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImpl_bool, ArbitraryImpl_f64, ArbitraryImpl_string,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32, ContainerOfImplBase_0466,
    ContainerOfImplBase_128c, ContainerOfImplBase_2a4c, ContainerOfImplBase_3040, ContainerOfImplBase_3ae1,
    ContainerOfImplBase_4c38, ContainerOfImplBase_4c63, ContainerOfImplBase_69ee, ContainerOfImplBase_72c1,
    ContainerOfImplBase_7eda, ContainerOfImplBase_7ef9, ContainerOfImplBase_806d, ContainerOfImplBase_80f1,
    ContainerOfImplBase_89a0, ContainerOfImplBase_911b, ContainerOfImplBase_9389, ContainerOfImplBase_c3e7,
    ContainerOfImplBase_d4a7, ContainerOfImplBase_db18, ContainerOfImplBase_eb73, SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_6df2, SequenceContainerOfImpl_cccd,
    SequenceContainerOfImpl_vector_FieldType_ad7d, SequenceContainerOfImpl_vector_Module_Domain_Module,
    SequenceContainerOfImpl_vector_SubType_db79, SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_Value_Domain_Value, SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    SequenceContainerOfImpl_vector_u16_fa3a, SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u8_7bbb, SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_1128, DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64,
    DomainBase_ArbitraryImpl_i32_i32, DomainBase_ArbitraryImpl_u32_u32, DomainBase_ArbitraryImpl_u8_u8,
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32,
    DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImpl_SharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl_PatternNode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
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

// Helper serialization functions for common patterns: optional/variant/tuple.

pub unsafe fn SerializeWithDomainVariant_Domain_Value_3917(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Value_85b8,
    v: *const variant_CopyableAny_dc04,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_CopyableAny_dc04::__Cr_index_const_f7d35(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_f75a2(
        variant_CopyableAny_dc04::__Cr_index_const_f7d35(v),
        SerializeWithDomainVariant_Domain_Value_3917_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_Domain_Value_8e85(
    ret: *mut IRObject,
    domains: *const tuple_Domain_Value_6703,
    v: *const variant_CopyableAny_f486,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_CopyableAny_f486::__Cr_index_const_c68d5(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_92790(
        variant_CopyableAny_f486::__Cr_index_const_c68d5(v),
        SerializeWithDomainVariant_Domain_Value_8e85_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_857d(ret: *mut IRObject, domains: *const tuple_5087, v: *const variant_00fe) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_00fe::index(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_3a353(
        variant_00fe::index(v),
        SerializeWithDomainVariant_857d_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_b2eb(ret: *mut IRObject, domains: *const tuple_4461, v: *const variant_09ab) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_09ab::index(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d6f45(
        variant_09ab::index(v),
        SerializeWithDomainVariant_b2eb_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_903d(ret: *mut IRObject, domains: *const tuple_3512, v: *const variant_37e9) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_37e9::__Cr_index_const_791c8(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_1d85d(
        variant_37e9::__Cr_index_const_791c8(v),
        SerializeWithDomainVariant_903d_Lambda { subs, domains, v },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_99d0(
    ret: *mut IRObject,
    domains: *const tuple_0142,
    v: *const variant_ExitCodeT_SignalT,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), (*v).__Cr_index_const_55223());
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_354ff(
        (*v).__Cr_index_const_55223(),
        SerializeWithDomainVariant_99d0_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_3f0b(
    ret: *mut IRObject,
    domains: *const tuple_043d,
    v: *const variant_ElementOfImplCorpusType_i32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), (*v).__Cr_index_const_55223());
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d5f05(
        (*v).__Cr_index_const_55223(),
        SerializeWithDomainVariant_3f0b_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_e74e(ret: *mut IRObject, domains: *const tuple_28e7, v: *const variant_d3fa) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_d3fa::__Cr_index_const_f7d35(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_f9894(
        variant_d3fa::__Cr_index_const_f7d35(v),
        SerializeWithDomainVariant_e74e_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_9de9(ret: *mut IRObject, domains: *const tuple_e332, v: *const variant_e1d0) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_e1d0::__Cr_index_const_f7d35(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_4_Lambda_usize_Lambda_63_c841b(
        variant_e1d0::__Cr_index_const_f7d35(v),
        SerializeWithDomainVariant_9de9_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_e9c3(
    ret: *mut IRObject,
    domains: *const tuple_03e4,
    v: *const variant_ElementOfImplCorpusType_u32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), (*v).__Cr_index_const_55223());
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_b9247(
        (*v).__Cr_index_const_55223(),
        SerializeWithDomainVariant_e9c3_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_9db2(ret: *mut IRObject, domains: *const tuple_8f7e, v: *const variant_ede0) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_ede0::__Cr_index_const_8e5e9(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_3_Lambda_usize_Lambda_63_7cb3b(
        variant_ede0::__Cr_index_const_8e5e9(v),
        SerializeWithDomainVariant_9db2_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_f266(
    ret: *mut IRObject,
    domains: *const tuple_fb12,
    v: *const variant_ElementOfImplCorpusType_u32,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), (*v).__Cr_index_const_55223());
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_5da49(
        (*v).__Cr_index_const_55223(),
        SerializeWithDomainVariant_f266_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8(
    ret: *mut IRObject,
    domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    v: *const variant_i8_ElementOfImplCorpusType,
) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), (*v).__Cr_index_const_55223());
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_82509(
        (*v).__Cr_index_const_55223(),
        SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda {
            subs,
            domains,
            v,
            _of: std::marker::PhantomData,
        },
    );
    core::mem::forget(_obj);
}

pub unsafe fn SerializeWithDomainVariant_e524(ret: *mut IRObject, domains: *const tuple_ea4e, v: *const variant_1f78) {
    *ret = IRObject::new();
    let _obj = rt::guard(ret);
    let subs = IRObject::MutableSubs(ret);
    {
        rt::temp!(t_1, IRObject);
        IRObject::no_adl_FromCorpus_T_186_4cc5f(t_1.p(), variant_1f78::index(v));
        vector_IRObject::push_back_IRObject_ref(subs, t_1.live());
    }
    internal_Switch_2_Lambda_usize_Lambda_63_f030f(
        variant_1f78::index(v),
        SerializeWithDomainVariant_e524_Lambda { subs, domains, v, _of: std::marker::PhantomData },
    );
    core::mem::forget(_obj);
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
pub struct internal_SerializeWithDomainVariant_Lambda_41_10f5b<
    Domain0,
    Domain1,
    Domain2,
    Domain3,
    T = ElementOfImplCorpusType,
    U = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, T, __variant_detail___union_ee079<0, i8, T, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, T, __variant_detail___union_ee079<0, i8, T, 1, 2>>>>,
    >,
    V = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    W = __Cr_vector_a38e9<u16, allocator<u16>>,
    X = __tuple_impl_c66a,
    Y = __variant_detail___union_d70fb<
        0,
        U,
        V,
        W,
        __variant_detail___union_c1de9<
            1,
            U,
            V,
            W,
            __variant_detail___union_8360d<2, V, W, __variant_detail___union_79a2d<3, W, 4>>,
        >,
    >,
> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_78ba7<Domain0, Domain1, Domain2, Domain3, X>,
    pub v: *const __Cr_variant_f03ad<
        T,
        U,
        V,
        W,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<T, U, V, W>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<T, U, V, W>,
                __variant_detail___base_0c6d9<1, T, U, V, W, Y>,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3, T, U, V, W)>,
}

pub type SerializeWithDomainVariant_9de9_Lambda = internal_SerializeWithDomainVariant_Lambda_41_10f5b<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_u16,
    __tuple_impl_4588,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainVariant_Lambda_41_fc66b<Domain0, Domain1, T, U> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_273e7<Domain0, Domain1, U>,
    pub v: *const T,
    pub _of: std::marker::PhantomData<(Domain0, Domain1)>,
}

pub type SerializeWithDomainVariant_e524_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    variant_1f78,
    __tuple_impl_d4aa,
>;

pub type SerializeWithDomainVariant_e9c3_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainVariant_Lambda_41_1f9f7<
    Domain0,
    Domain1,
    Domain2,
    T = __Cr_variant_8a68b<
        CopyableAny,
        __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
        __Cr_tuple_39ed7<
            __Cr_list_f801f<
                __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, CopyableAny, __tuple_impl_2773>,
                allocator<
                    __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, CopyableAny, __tuple_impl_2773>,
                >,
            >,
        >,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<
                CopyableAny,
                __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                __Cr_tuple_39ed7<
                    __Cr_list_f801f<
                        __Cr_tuple_273e7<
                            basic_string<i8, char_traits_i8, string___short>,
                            CopyableAny,
                            __tuple_impl_2773,
                        >,
                        allocator<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                        >,
                    >,
                >,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<
                    CopyableAny,
                    __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                    __Cr_tuple_39ed7<
                        __Cr_list_f801f<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                            allocator<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                            >,
                        >,
                    >,
                >,
                __variant_detail___base_30e35<
                    1,
                    CopyableAny,
                    __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                    __Cr_tuple_39ed7<
                        __Cr_list_f801f<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                            allocator<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                            >,
                        >,
                    >,
                    __variant_detail___union_5e2bd<
                        0,
                        CopyableAny,
                        __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                        __Cr_tuple_39ed7<
                            __Cr_list_f801f<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                                allocator<
                                    __Cr_tuple_273e7<
                                        basic_string<i8, char_traits_i8, string___short>,
                                        CopyableAny,
                                        __tuple_impl_2773,
                                    >,
                                >,
                            >,
                        >,
                        1,
                        2,
                        3,
                    >,
                >,
            >,
        >,
    >,
    U = __tuple_impl_a29b,
> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_5e5fd<Domain0, Domain1, Domain2, U>,
    pub v: *const T,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2)>,
}

pub type SerializeWithDomainVariant_9db2_Lambda = internal_SerializeWithDomainVariant_Lambda_41_1f9f7<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    variant_ede0,
    __tuple_impl_2678,
>;

pub type SerializeWithDomainVariant_f266_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

pub type SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda =
    internal_SerializeWithDomainVariant_Lambda_41_fc66b<
        InRangeImpl<i8>,
        ElementOfImpl<i8>,
        variant_i8_ElementOfImplCorpusType,
        __tuple_impl_7b67,
    >;

pub type SerializeWithDomainVariant_Domain_Value_8e85_Lambda = internal_SerializeWithDomainVariant_Lambda_41_1f9f7<
    Domain<Value>,
    MapImpl_fn_fb3d,
    MapImpl_fn_9d1d,
    variant_CopyableAny_f486,
    __tuple_impl_8387,
>;

pub type SerializeWithDomainVariant_b2eb_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type SerializeWithDomainVariant_Domain_Value_3917_Lambda = internal_SerializeWithDomainVariant_Lambda_41_10f5b<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __tuple_impl_9901,
    __union_1_0_CopyableAny_8e33,
>;

pub type SerializeWithDomainVariant_99d0_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type SerializeWithDomainVariant_e74e_Lambda = internal_SerializeWithDomainVariant_Lambda_41_10f5b<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
>;

pub type SerializeWithDomainVariant_857d_Lambda = internal_SerializeWithDomainVariant_Lambda_41_1f9f7<
    AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ArrayType_1_e6c3,
    variant_00fe,
>;

pub type SerializeWithDomainVariant_3f0b_Lambda = internal_SerializeWithDomainVariant_Lambda_41_fc66b<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

impl SerializeWithDomainVariant_Domain_Value_3917_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_83fe8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    get_0_Domain_Value_5c01((*this).domains),
                    get_0_CopyableAny_fa7a((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_40fe2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    get_1_Domain_Value_d1a0((*this).domains),
                    get_1_CopyableAny_e6b4((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_d054f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    get_2_Domain_Value_eee4((*this).domains),
                    get_2_CopyableAny_04f2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_41_458bb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_bc558(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    get_0_Domain_Value_9943((*this).domains),
                    get_0_CopyableAny_7171((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_29d57(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_fn_fb3d::SerializeCorpus_tuple_list_CopyableAny_ref(
                    t_1.p(),
                    get_1_Domain_Value_66cb((*this).domains),
                    __Cr_get_T_1378_a4a37::<
                        CopyableAny,
                        __Cr_tuple_39ed7<list_CopyableAny>,
                        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
                    >((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_94f80(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_fn_9d1d::SerializeCorpus_tuple_list_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    get_2_Domain_Value_4779((*this).domains),
                    __Cr_get_T_1378_52a39::<
                        CopyableAny,
                        __Cr_tuple_39ed7<list_CopyableAny>,
                        __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
                    >((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_857d_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_8914a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_FunctionType_1_8b68::SerializeCorpus_tuple_4b37_ref(
                    t_1.p(),
                    get_0_77bb((*this).domains),
                    get_0_5dc2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_d8499(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_StructType_1_323a::SerializeCorpus_tuple_a178_ref(
                    t_1.p(),
                    get_1_fbf6((*this).domains),
                    get_1_1c26((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_a1c18(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_ArrayType_1_e6c3::SerializeCorpus_tuple_07ea_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_b6da0(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_NumType_1_7ad2::SerializeCorpus_tuple_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    get_0_9a9c((*this).domains),
                    get_0_96e7((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_89295(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_Lambda_3383::SerializeCorpus(t_1.p(), get_1_f4eb((*this).domains), get_1_5b72((*this).v));
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_903d_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_RecursionGroup_1_5817::SerializeCorpus_tuple_7018_ref(
                    t_1.p(),
                    get_0_6ab7((*this).domains),
                    get_0_56a9((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_RecursionGroup_1_5817::SerializeCorpus_tuple_7018_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_3c6ea(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_1128::SerializeCorpus(
                    t_1.p(),
                    get_0_3f3c((*this).domains) as *const DomainBase_1128,
                    *__Cr_get_T_1378_1c6b7::<Flag, Flag>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_83552(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_1128::SerializeCorpus(
                    t_1.p(),
                    get_1_b1f6((*this).domains) as *const DomainBase_1128,
                    *__Cr_get_T_1378_7ec69::<Flag, Flag>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_3f0b_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_81657(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<i32>>::SerializeCorpus(
                    t_1.p(),
                    get_0_0147((*this).domains),
                    *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, i32>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_17fc8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    get_1_479c((*this).domains) as *const DomainBase_ArbitraryImpl_i32_i32,
                    *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, i32>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_e74e_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_fe7e4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<vector_JsType>>::SerializeCorpus(
                    t_1.p(),
                    get_0_02d5((*this).domains),
                    *__Cr_get_T_1378_c24db::<u8>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_ea023(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_128c::SerializeCorpus_list_ff33_ref(
                    t_1.p(),
                    get_1_3ebc((*this).domains) as *const ContainerOfImplBase_128c,
                    __Cr_get_T_1378_45a01::<u8>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_f2d32(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_d4a7::SerializeCorpus_list_tuple_i8_ref(
                    t_1.p(),
                    get_2_b233((*this).domains) as *const ContainerOfImplBase_d4a7,
                    __Cr_get_T_1378_99c31::<u8>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_41_11eb4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_911b::SerializeCorpus_vector_u8_ref(
                    t_1.p(),
                    get_3_6ebc((*this).domains) as *const ContainerOfImplBase_911b,
                    __Cr_get_T_1378_a6db1::<u8>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_9de9_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_8eb55(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<vector_u16>>::SerializeCorpus(
                    t_1.p(),
                    get_0_4746((*this).domains),
                    *__Cr_get_T_1378_c24db::<u16>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_d7509(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_0466::SerializeCorpus_list_ff33_ref(
                    t_1.p(),
                    get_1_c3d3((*this).domains) as *const ContainerOfImplBase_0466,
                    __Cr_get_T_1378_45a01::<u16>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_1f1c8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_4c38::SerializeCorpus_list_tuple_i8_ref(
                    t_1.p(),
                    get_2_9dac((*this).domains) as *const ContainerOfImplBase_4c38,
                    __Cr_get_T_1378_99c31::<u16>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_41_10b61(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_c3e7::SerializeCorpus_vector_u16_ref(
                    t_1.p(),
                    get_3_461a((*this).domains) as *const ContainerOfImplBase_c3e7,
                    __Cr_get_T_1378_a6db1::<u16>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_e9c3_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_3886f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl::<u32, vector_BigO>::SerializeCorpus(
                    t_1.p(),
                    get_0_6dc3((*this).domains),
                    *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_420a4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u32_u32::SerializeCorpus_u32_ref(
                    t_1.p(),
                    get_1_a27b((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
                    *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_9db2_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_3b797(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<FuzzExtMulPairwiseTree>>::SerializeCorpus(
                    t_1.p(),
                    get_0_6cd7((*this).domains),
                    *get_0_86fa((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_c2bc1(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<FuzzExtMulPairwiseTree>>::SerializeCorpus(
                    t_1.p(),
                    get_1_73ea((*this).domains),
                    *get_1_29e2((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_41_ff435(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_Lambda_e246::SerializeCorpus(t_1.p(), get_2_21da((*this).domains), get_2_9d0d((*this).v));
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_f266_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_da37e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_GenericKind::SerializeCorpus(
                    t_1.p(),
                    get_0_3c26((*this).domains),
                    *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_fb09a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u32_u32::SerializeCorpus_u32_ref(
                    t_1.p(),
                    get_1_790e((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
                    *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_72c79(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i8_i8::SerializeCorpus_i8_ref(
                    t_1.p(),
                    get_0_InRangeImpl_i8_7e27((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                    *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_baaa6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<i8>>::SerializeCorpus(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_41_a20f5(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_Lambda_5faa::SerializeCorpus_tuple_8365_ref(
                    t_1.p(),
                    get_0_0957((*this).domains),
                    get_0_e767((*this).v),
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_41_267cc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_Lambda_e38c::SerializeCorpus_tuple_tuple_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    get_1_e790((*this).domains),
                    get_1_cbca((*this).v),
                );
                t_1.live()
            });
        }
    }
}

pub unsafe fn ParseWithDomainVariant_Domain_Value_6730(
    ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
    domains: *const tuple_Domain_Value_85b8,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 4
    {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_da3b7(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_Domain_Value_6730_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    );
}

pub unsafe fn ParseWithDomainVariant_Domain_Value_eef8(
    ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
    domains: *const tuple_Domain_Value_6703,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 3
    {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_nullopt_t_77985(
            nullopt,
        );
        return;
    }
    internal_Switch_3_Lambda_usize_Lambda_63_768df(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_Domain_Value_eef8_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    );
}

pub unsafe fn ParseWithDomainVariant_91c5(
    ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
    domains: *const tuple_5087,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 3
    {
        *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_Switch_3_Lambda_usize_Lambda_63_2aaaa(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_91c5_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    );
}

pub unsafe fn ParseWithDomainVariant_c892(
    domains: *const tuple_4461,
    obj: *const IRObject,
) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_ef739(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_c892_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_f6e0(
    ret: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
    domains: *const tuple_3512,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_new_nullopt_t_f2631(nullopt);
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        *ret = __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_new_nullopt_t_f2631(nullopt);
        return;
    }
    internal_Switch_2_Lambda_usize_Lambda_63_317fa(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_f6e0_Lambda { domains, subs: &raw mut subs },
    );
}

pub unsafe fn ParseWithDomainVariant_b970(
    domains: *const tuple_0142,
    obj: *const IRObject,
) -> __Cr_optional_15d95<variant_ExitCodeT_SignalT> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d13ce(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_b970_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_dffd(
    domains: *const tuple_043d,
    obj: *const IRObject,
) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_d0126(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_dffd_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_b285(
    ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
    domains: *const tuple_28e7,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 4
    {
        *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_c4515(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_b285_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    );
}

pub unsafe fn ParseWithDomainVariant_4665(
    ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
    domains: *const tuple_e332,
    obj: *const IRObject,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 4
    {
        *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_Switch_4_Lambda_usize_Lambda_63_1ce22(
        ret,
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_4665_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    );
}

pub unsafe fn ParseWithDomainVariant_c614(
    domains: *const tuple_03e4,
    obj: *const IRObject,
) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_e028d(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_c614_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_a200(
    domains: *const tuple_8f7e,
    obj: *const IRObject,
) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 3
    {
        return __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_Switch_3_Lambda_usize_Lambda_63_c80e2(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_a200_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_4330(
    domains: *const tuple_fb12,
    obj: *const IRObject,
) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_c37d4(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_4330_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

pub unsafe fn ParseWithDomainVariant_InRangeImpl_i8_b8e5(
    domains: *const tuple_InRangeImpl_i8_ElementOfImpl_i8,
    obj: *const IRObject,
) -> __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_nullopt_t_7c9c5(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_5891e(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda {
            domains,
            subs: &raw mut subs,
            _of: std::marker::PhantomData,
        },
    )
}

pub unsafe fn ParseWithDomainVariant_c32d(
    domains: *const tuple_ea4e,
    obj: *const IRObject,
) -> __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size() != 2
    {
        return __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    let mut alternative = IRObject::GetScalar_usize(
        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901(&raw mut subs)).absl_op_index_usize_const_f35fb(0),
    );
    if !alternative.__Cr_to_bool_const_b2e93()
        || *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative) >= 2
    {
        return __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_Switch_2_Lambda_usize_Lambda_63_b91d1(
        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut alternative),
        ParseWithDomainVariant_c32d_Lambda { domains, subs: &raw mut subs, _of: std::marker::PhantomData },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainVariant_f6e0_Lambda {
    pub domains: *const tuple_3512,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainVariant_Lambda_58_501df<
    Domain0,
    Domain1,
    Domain2,
    Domain3,
    ReturnT = __Cr_variant_f03ad<
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                __variant_detail___base_0c6d9<
                    1,
                    CopyableAny,
                    CopyableAny,
                    CopyableAny,
                    CopyableAny,
                    __union_1_0_CopyableAny_8e33,
                >,
            >,
        >,
    >,
    T = __tuple_impl_c66a,
> {
    pub domains: *const __Cr_tuple_78ba7<Domain0, Domain1, Domain2, Domain3, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3, ReturnT)>,
}

pub type ParseWithDomainVariant_4665_Lambda = internal_ParseWithDomainVariant_Lambda_58_501df<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    variant_e1d0,
    __tuple_impl_4588,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainVariant_Lambda_58_f8c8b<Domain0, Domain1, ReturnT, T> {
    pub domains: *const __Cr_tuple_273e7<Domain0, Domain1, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, ReturnT)>,
}

pub type ParseWithDomainVariant_c32d_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    variant_1f78,
    __tuple_impl_d4aa,
>;

pub type ParseWithDomainVariant_c614_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainVariant_Lambda_58_ec8d9<
    Domain0,
    Domain1,
    Domain2,
    ReturnT = __Cr_variant_8a68b<
        CopyableAny,
        __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
        __Cr_tuple_39ed7<
            __Cr_list_f801f<
                __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, CopyableAny, __tuple_impl_2773>,
                allocator<
                    __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, CopyableAny, __tuple_impl_2773>,
                >,
            >,
        >,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_205bf<
                CopyableAny,
                __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                __Cr_tuple_39ed7<
                    __Cr_list_f801f<
                        __Cr_tuple_273e7<
                            basic_string<i8, char_traits_i8, string___short>,
                            CopyableAny,
                            __tuple_impl_2773,
                        >,
                        allocator<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                        >,
                    >,
                >,
            >,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_205bf<
                    CopyableAny,
                    __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                    __Cr_tuple_39ed7<
                        __Cr_list_f801f<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                            allocator<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                            >,
                        >,
                    >,
                >,
                __variant_detail___base_30e35<
                    1,
                    CopyableAny,
                    __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                    __Cr_tuple_39ed7<
                        __Cr_list_f801f<
                            __Cr_tuple_273e7<
                                basic_string<i8, char_traits_i8, string___short>,
                                CopyableAny,
                                __tuple_impl_2773,
                            >,
                            allocator<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                            >,
                        >,
                    >,
                    __variant_detail___union_5e2bd<
                        0,
                        CopyableAny,
                        __Cr_tuple_39ed7<__Cr_list_f801f<CopyableAny, allocator<CopyableAny>>>,
                        __Cr_tuple_39ed7<
                            __Cr_list_f801f<
                                __Cr_tuple_273e7<
                                    basic_string<i8, char_traits_i8, string___short>,
                                    CopyableAny,
                                    __tuple_impl_2773,
                                >,
                                allocator<
                                    __Cr_tuple_273e7<
                                        basic_string<i8, char_traits_i8, string___short>,
                                        CopyableAny,
                                        __tuple_impl_2773,
                                    >,
                                >,
                            >,
                        >,
                        1,
                        2,
                        3,
                    >,
                >,
            >,
        >,
    >,
    T = __tuple_impl_a29b,
> {
    pub domains: *const __Cr_tuple_5e5fd<Domain0, Domain1, Domain2, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, ReturnT)>,
}

pub type ParseWithDomainVariant_a200_Lambda = internal_ParseWithDomainVariant_Lambda_58_ec8d9<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    variant_ede0,
    __tuple_impl_2678,
>;

pub type ParseWithDomainVariant_4330_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

pub type ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

pub type ParseWithDomainVariant_Domain_Value_eef8_Lambda = internal_ParseWithDomainVariant_Lambda_58_ec8d9<
    Domain<Value>,
    MapImpl_fn_fb3d,
    MapImpl_fn_9d1d,
    variant_CopyableAny_f486,
    __tuple_impl_8387,
>;

pub type ParseWithDomainVariant_c892_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type ParseWithDomainVariant_Domain_Value_6730_Lambda = internal_ParseWithDomainVariant_Lambda_58_501df<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    variant_CopyableAny_dc04,
    __tuple_impl_9901,
>;

pub type ParseWithDomainVariant_b970_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type ParseWithDomainVariant_b285_Lambda = internal_ParseWithDomainVariant_Lambda_58_501df<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    variant_d3fa,
>;

pub type ParseWithDomainVariant_91c5_Lambda = internal_ParseWithDomainVariant_Lambda_58_ec8d9<
    AggregateOfImpl_FunctionType_1_8b68,
    AggregateOfImpl_StructType_1_323a,
    AggregateOfImpl_ArrayType_1_e6c3,
    variant_00fe,
>;

pub type ParseWithDomainVariant_dffd_Lambda = internal_ParseWithDomainVariant_Lambda_58_f8c8b<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

impl ParseWithDomainVariant_Domain_Value_6730_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_ffc8f(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
            &raw mut inner_corpus,
            get_0_Domain_Value_5c01((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(
                in_place_index_0,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_d0b5f(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
            &raw mut inner_corpus,
            get_1_Domain_Value_d1a0((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(
                in_place_index_1,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_9d689(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
            &raw mut inner_corpus,
            get_2_Domain_Value_eee4((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(
                in_place_index_2,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_58_1b739(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
            &raw mut inner_corpus,
            get_3_Domain_Value_3fed((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::ctor_fd41(
            ret,
            &mut rt::scoped(variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(
                in_place_index_3,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_Domain_Value_eef8_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_2c512(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
            &raw mut inner_corpus,
            get_0_Domain_Value_9943((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::ctor_a678(
            ret,
            &mut rt::scoped(variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(
                in_place_index_0,
                __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_ee729(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_tuple_list_CopyableAny);
        MapImpl_fn_fb3d::internal_ParseCorpus_IRObject_ref_const_bca28(
            &raw mut inner_corpus,
            get_1_Domain_Value_66cb((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_tuple_list_CopyableAny::__Cr_to_bool_const_a5a8d(&raw const inner_corpus) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        {
            rt::temp!(t_1, variant_CopyableAny_f486);
            variant_CopyableAny_f486::ctor_1_a546(
                t_1.p(),
                in_place_index_1,
                optional_tuple_list_CopyableAny::__Cr_op_deref_a3bed(&raw mut inner_corpus),
            );
            __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::ctor_a678(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_995d4(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_720b);
        MapImpl_fn_9d1d::internal_ParseCorpus_IRObject_ref_const_faa8e(
            &raw mut inner_corpus,
            get_2_Domain_Value_4779((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_720b::__Cr_to_bool_const_a5a8d(&raw const inner_corpus) {
            *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_nullopt_t_77985(
                nullopt,
            );
            return;
        }
        {
            rt::temp!(t_1, variant_CopyableAny_f486);
            variant_CopyableAny_f486::ctor_2_88f0(
                t_1.p(),
                in_place_index_2,
                optional_720b::__Cr_op_deref_a3bed(&raw mut inner_corpus),
            );
            __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::ctor_a678(ret, t_1.live());
        }
    }
}

impl ParseWithDomainVariant_91c5_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_c6b96(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>);
        AggregateOfImpl_FunctionType_1_8b68::internal_ParseCorpus_IRObject_ref_const_6ba8f(
            &raw mut inner_corpus,
            get_0_77bb((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_00fe);
            variant_00fe::ctor_0_942a(
                t_1.p(),
                in_place_index_0,
                __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            );
            __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_c721f(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(optional_2a9b);
        AggregateOfImpl_StructType_1_323a::internal_ParseCorpus_IRObject_ref_const_7b396(
            &raw mut inner_corpus,
            get_1_fbf6((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !optional_2a9b::__Cr_to_bool_const_a5a8d(&raw const inner_corpus) {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_00fe);
            variant_00fe::ctor_1_28e5(
                t_1.p(),
                in_place_index_1,
                optional_2a9b::__Cr_op_deref_a3bed(&raw mut inner_corpus),
            );
            __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_3d02f(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = AggregateOfImpl_ArrayType_1_e6c3::internal_ParseCorpus_IRObject_ref_const_29504(
            get_2_0a6d((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !optional_de5d::__Cr_to_bool_const_47481(&raw const inner_corpus) {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(
            ret,
            &mut rt::scoped(variant_00fe::new_2_c8ba(
                in_place_index_2,
                optional_de5d::__Cr_op_deref_0ee0b(&raw mut inner_corpus),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_c892_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_73215(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        let mut inner_corpus = AggregateOfImpl_NumType_1_7ad2::internal_ParseCorpus_IRObject_ref_const_f921a(
            get_0_9a9c((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_T_389_cfb17(
            &mut variant_09ab::new_0_5270(
                in_place_index_0,
                *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_5f06d(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_45bb3(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        let mut inner_corpus = MapImpl_Lambda_3383::internal_ParseCorpus_IRObject_ref_const_4b749(
            get_1_f4eb((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !__Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_to_bool_const_f2ef7(
            &raw const inner_corpus,
        ) {
            return __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_T_389_cfb17(
            &mut variant_09ab::new_1_9f6c(
                in_place_index_1,
                __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_op_deref_b3fa7(
                    &raw mut inner_corpus,
                ),
            ),
        )
    }
}

impl ParseWithDomainVariant_f6e0_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>);
        AggregateOfImpl_RecursionGroup_1_5817::internal_ParseCorpus_IRObject_ref_const_5c0c6(
            &raw mut inner_corpus,
            get_0_6ab7((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_new_nullopt_t_f2631(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_37e9);
            variant_37e9::ctor_0_a8bc(
                t_1.p(),
                in_place_index_0,
                __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            );
            __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::ctor_c0a4(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>);
        AggregateOfImpl_RecursionGroup_1_5817::internal_ParseCorpus_IRObject_ref_const_5c0c6(
            &raw mut inner_corpus,
            get_1_e4cc((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_new_nullopt_t_f2631(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_37e9);
            variant_37e9::ctor_1_74df(
                t_1.p(),
                in_place_index_1,
                __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            );
            __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::ctor_c0a4(ret, t_1.live());
        }
    }
}

impl ParseWithDomainVariant_b970_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_1bf62(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ExitCodeT_SignalT> {
        let mut inner_corpus = DomainBase_1128::domain_implementor_ParseCorpus_IRObject_ref_const_1cdb4(
            get_0_3f3c((*this).domains) as *const DomainBase_1128,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_T_389_124fd(
            variant_ExitCodeT_SignalT::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_12a02(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ExitCodeT_SignalT> {
        let mut inner_corpus = DomainBase_1128::domain_implementor_ParseCorpus_IRObject_ref_const_1cdb4(
            get_1_b1f6((*this).domains) as *const DomainBase_1128,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_T_389_124fd(
            variant_ExitCodeT_SignalT::new_in_place_index_t_1(
                in_place_index_1,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariant_dffd_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_3bdb6(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32> {
        let mut inner_corpus = <ElementOfImpl<i32>>::ParseCorpus(
            get_0_0147((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_i32::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_c13c4(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32> {
        let mut inner_corpus =
            DomainBase_ArbitraryImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                get_1_479c((*this).domains) as *const DomainBase_ArbitraryImpl_i32_i32,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(1),
            );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_i32::new_in_place_index_t_1(
                in_place_index_1,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariant_b285_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_3e466(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = <ElementOfImpl<vector_JsType>>::ParseCorpus(
            get_0_02d5((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::ctor_db0b(
            ret,
            &mut rt::scoped(variant_d3fa::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_a2f7b(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
        ContainerOfImplBase_128c::internal_ParseCorpus_IRObject_ref_const_bf66f(
            &raw mut inner_corpus,
            get_1_3ebc((*this).domains) as *const ContainerOfImplBase_128c,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_d3fa);
            variant_d3fa::ctor_in_place_index_t_1(
                t_1.p(),
                in_place_index_1,
                __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut inner_corpus),
            );
            __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::ctor_db0b(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_9f540(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
        ContainerOfImplBase_d4a7::internal_ParseCorpus_IRObject_ref_const_a4b27(
            &raw mut inner_corpus,
            get_2_b233((*this).domains) as *const ContainerOfImplBase_d4a7,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_d3fa);
            variant_d3fa::ctor_in_place_index_t_2(
                t_1.p(),
                in_place_index_2,
                __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            );
            __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::ctor_db0b(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_58_79cfd(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>);
        ContainerOfImplBase_911b::internal_ParseCorpus_IRObject_ref_const_31ec5(
            &raw mut inner_corpus,
            get_3_6ebc((*this).domains) as *const ContainerOfImplBase_911b,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::ctor_db0b(
            ret,
            &mut rt::scoped(variant_d3fa::new_in_place_index_t_3(
                in_place_index_3,
                __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_4665_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_bca72(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = <ElementOfImpl<vector_u16>>::ParseCorpus(
            get_0_4746((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::ctor_7eac(
            ret,
            &mut rt::scoped(variant_e1d0::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_bb1e2(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
        ContainerOfImplBase_0466::internal_ParseCorpus_IRObject_ref_const_bf66f(
            &raw mut inner_corpus,
            get_1_c3d3((*this).domains) as *const ContainerOfImplBase_0466,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_e1d0);
            variant_e1d0::ctor_in_place_index_t_1(
                t_1.p(),
                in_place_index_1,
                __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut inner_corpus),
            );
            __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::ctor_7eac(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_57b4a(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
        ContainerOfImplBase_4c38::internal_ParseCorpus_IRObject_ref_const_a4b27(
            &raw mut inner_corpus,
            get_2_9dac((*this).domains) as *const ContainerOfImplBase_4c38,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        {
            rt::temp!(t_1, variant_e1d0);
            variant_e1d0::ctor_in_place_index_t_2(
                t_1.p(),
                in_place_index_2,
                __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            );
            __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::ctor_7eac(ret, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_58_d1390(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_corpus = rt::room!(__Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>);
        ContainerOfImplBase_c3e7::internal_ParseCorpus_IRObject_ref_const_08728(
            &raw mut inner_corpus,
            get_3_461a((*this).domains) as *const ContainerOfImplBase_c3e7,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        let _inner_corpus = rt::guard(&raw mut inner_corpus);
        if !__Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_to_bool_const_a5a8d(
            &raw const inner_corpus,
        ) {
            *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::ctor_7eac(
            ret,
            &mut rt::scoped(variant_e1d0::new_in_place_index_t_3(
                in_place_index_3,
                __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_op_deref_a3bed(
                    &raw mut inner_corpus,
                ),
            ))
            .0,
        );
    }
}

impl ParseWithDomainVariant_c614_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_b37df(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_corpus = ElementOfImpl::<u32, vector_BigO>::ParseCorpus(
            get_0_6dc3((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_u32::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_02acf(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_corpus = DomainBase_InRangeImpl_u32_u32::domain_implementor_ParseCorpus_IRObject_ref_const_6687f(
            get_1_a27b((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_u32::new_in_place_index_t_1(
                in_place_index_1,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariant_a200_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_46a21(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::ParseCorpus(
            get_0_6cd7((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_T_389_cfb17(
            &mut variant_ede0::new_0_6369(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_8191e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
        let mut inner_corpus = <ElementOfImpl<FuzzExtMulPairwiseTree>>::ParseCorpus(
            get_1_73ea((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_T_389_cfb17(
            &mut variant_ede0::new_1_7d6d(
                in_place_index_1,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_58_0d5f8(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
        let mut inner_corpus = MapImpl_Lambda_e246::ParseCorpus(
            get_2_21da((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !__Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_to_bool_const_47481(
            &raw const inner_corpus,
        ) {
            return __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_T_389_cfb17(
            &mut variant_ede0::new_2_c53b(
                in_place_index_2,
                __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_op_deref_0ee0b(
                    &raw mut inner_corpus,
                ),
            ),
        )
    }
}

impl ParseWithDomainVariant_4330_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_4cfa3(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_corpus = ElementOfImpl_GenericKind::ParseCorpus(
            get_0_3c26((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_u32::new_in_place_index_t_0(
                in_place_index_0,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_549b2(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_corpus = DomainBase_InRangeImpl_u32_u32::domain_implementor_ParseCorpus_IRObject_ref_const_6687f(
            get_1_790e((*this).domains) as *const DomainBase_InRangeImpl_u32_u32,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
            variant_ElementOfImplCorpusType_u32::new_in_place_index_t_1(
                in_place_index_1,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariant_InRangeImpl_i8_b8e5_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_2483d(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
        let mut inner_corpus = DomainBase_InRangeImpl_i8_i8::domain_implementor_ParseCorpus_IRObject_ref_const_6f761(
            get_0_InRangeImpl_i8_7e27((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_T_389_124fd(
            variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(
                in_place_index_0,
                *__Cr_optional_15d95::<i8>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_4d8ad(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
        let mut inner_corpus = <ElementOfImpl<i8>>::ParseCorpus(
            get_1_InRangeImpl_i8_e73b((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_T_389_124fd(
            variant_i8_ElementOfImplCorpusType::new_1_3622(
                in_place_index_1,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_corpus),
            ),
        )
    }
}

impl ParseWithDomainVariant_c32d_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_58_ffd51(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
        let mut inner_corpus = MapImpl_Lambda_5faa::internal_ParseCorpus_IRObject_ref_const_4a038(
            get_0_0957((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !optional_a48c::__Cr_to_bool_const_f2ef7(&raw const inner_corpus) {
            return __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_T_389_cfb17(
            &mut variant_1f78::new_0_fdf6(in_place_index_0, optional_a48c::__Cr_op_deref_b3fa7(&raw mut inner_corpus)),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_58_e5d39(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
        let mut inner_corpus = MapImpl_Lambda_e38c::internal_ParseCorpus_IRObject_ref_const_b1fd6(
            get_1_e790((*this).domains),
            (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                .absl_op_index_usize_const_f35fb(1),
        );
        if !inner_corpus.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_T_389_cfb17(
            &mut variant_1f78::new_1_cd70(in_place_index_1, *optional_581d::__Cr_op_deref_5f06d(&raw mut inner_corpus)),
        )
    }
}

pub unsafe fn SerializeWithDomainTuple_Domain_Value(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<Domain<Value>>,
    corpus: *const __Cr_tuple_39ed7<CopyableAny>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_1cb67(SerializeWithDomainTuple_Domain_Simd128_2911_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_27c52(SerializeWithDomainTuple_Domain_Simd128_92cc_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_93d9b(SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_bce0(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_array_i32_4_0_8b08>,
    corpus: *const tuple_array_i32_4,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_12a82(SerializeWithDomainTuple_bce0_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5381(ret: *mut IRObject, domains: *const tuple_b07b, corpus: *const tuple_8356) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_4ff0c(SerializeWithDomainTuple_5381_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_0dba(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_ModuleGraphSpec_b23a>,
    corpus: *const __Cr_tuple_39ed7<tuple_fff1>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_2ecb1(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        AggregateOfImpl_ModuleGraphSpec_b23a,
        tuple_fff1,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_defb(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_FieldType_1_661c>,
    corpus: *const __Cr_tuple_39ed7<tuple_f893>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_3749c(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        AggregateOfImpl_FieldType_1_661c,
        tuple_f893,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7e3b(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_NumType_1_7ad2>,
    corpus: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<usize>>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_0058b(SerializeWithDomainTuple_7e3b_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_bool(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_bool>,
    corpus: *const __Cr_tuple_39ed7<bool>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_24414(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        ArbitraryImpl_bool,
        bool,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_f64(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_f64>,
    corpus: *const __Cr_tuple_39ed7<f64>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_463c2(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        ArbitraryImpl_f64,
        f64,
    > {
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_42fe4(SerializeWithDomainTuple_7907_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_string(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_string>,
    corpus: *const __Cr_tuple_39ed7<basic_string<i8>>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_dc855(SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ArbitraryImpl_u32(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl<u32>>,
    corpus: *const __Cr_tuple_39ed7<u32>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    corpus: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_2c6b1(SerializeWithDomainTuple_a8a9_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ebed(
    ret: *mut IRObject,
    domains: *const tuple_3ebf,
    corpus: *const tuple_ElementOfImplCorpusType_u8,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_f1986(SerializeWithDomainTuple_ebed_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_de09(ret: *mut IRObject, domains: *const tuple_59cb, corpus: *const tuple_225c) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_e40d1(SerializeWithDomainTuple_de09_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_e203(ret: *mut IRObject, domains: *const tuple_e635, corpus: *const tuple_59c5) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_a1373(SerializeWithDomainTuple_e203_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_ElementOfImpl_ValueType(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<ElementOfImpl<ValueType>>,
    corpus: *const __Cr_tuple_39ed7<usize>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_e0891(SerializeWithDomainTuple_7789_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_509d(ret: *mut IRObject, domains: *const tuple_38d3, corpus: *const tuple_1705) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_fd799(SerializeWithDomainTuple_509d_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_869f(ret: *mut IRObject, domains: *const tuple_47a8, corpus: *const tuple_292b) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_b3a08(SerializeWithDomainTuple_869f_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b27d(ret: *mut IRObject, domains: *const tuple_e0ae, corpus: *const tuple_c20e) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_4_Lambda_Lambda_54_e6192(SerializeWithDomainTuple_b27d_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_3890(ret: *mut IRObject, domains: *const tuple_243e, corpus: *const tuple_8723) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_12_Lambda_Lambda_54_e393a(SerializeWithDomainTuple_3890_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_01ed(ret: *mut IRObject, domains: *const tuple_f4d3, corpus: *const tuple_5abf) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_9_Lambda_Lambda_54_e190d(SerializeWithDomainTuple_01ed_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2e2e(ret: *mut IRObject, domains: *const tuple_1b51, corpus: *const tuple_cefd) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_13_Lambda_Lambda_54_42d1f(SerializeWithDomainTuple_2e2e_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_InRangeImpl_i8(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<InRangeImpl<i8>>,
    corpus: *const __Cr_tuple_39ed7<i8>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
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
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_40b80(SerializeWithDomainTuple_InRangeImpl_i32_70ab_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_InRangeImpl_i32(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<InRangeImpl<i32>>,
    corpus: *const __Cr_tuple_39ed7<i32>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_d278d(SerializeWithDomainTuple_InRangeImpl_i32_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_MapImpl_fn_Domain_Value(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<MapImpl_fn_Domain_Value>,
    corpus: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_74a64(SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b2cb(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<OneOfImpl_9ab7>,
    corpus: *const __Cr_tuple_39ed7<variant_ExitCodeT_SignalT>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_60bb4(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        OneOfImpl_9ab7,
        variant_ExitCodeT_SignalT,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_684a(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>,
    corpus: *const __Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_0a901(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        variant_i8_ElementOfImplCorpusType,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_82b3(ret: *mut IRObject, domains: *const tuple_71c3, corpus: *const tuple_f893) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_1860a(SerializeWithDomainTuple_82b3_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_8427(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_Value_Domain_Value>,
    corpus: *const __Cr_tuple_39ed7<list_CopyableAny>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_f0ff2(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        list_CopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_89cd(ret: *mut IRObject, domains: *const tuple_ead1, corpus: *const tuple_5bd2) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_5_Lambda_Lambda_54_d9c00(SerializeWithDomainTuple_89cd_Lambda { subs, domains, corpus });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2073(ret: *mut IRObject, domains: *const tuple_2094, corpus: *const tuple_fff1) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_d15f6(SerializeWithDomainTuple_2073_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5673(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_FieldType_ad7d>,
    corpus: *const __Cr_tuple_39ed7<list_c801>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_9548b(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        SequenceContainerOfImpl_vector_FieldType_ad7d,
        list_c801,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_b70a(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_Module_Domain_Module>,
    corpus: *const __Cr_tuple_39ed7<list_CopyableAny>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_b7fe7(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        SequenceContainerOfImpl_vector_Module_Domain_Module,
        list_CopyableAny,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_cea9(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_6df2>,
    corpus: *const __Cr_tuple_39ed7<list_24c3>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_fafcd(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        SequenceContainerOfImpl_6df2,
        list_24c3,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_1a67(ret: *mut IRObject, domains: *const tuple_4e98, corpus: *const tuple_7018) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_1c9cf(SerializeWithDomainTuple_1a67_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_d0e9(ret: *mut IRObject, domains: *const tuple_6aaf, corpus: *const tuple_4b37) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_2_Lambda_Lambda_54_623e3(SerializeWithDomainTuple_d0e9_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_7e8f(ret: *mut IRObject, domains: *const tuple_f5b0, corpus: *const tuple_7caf) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_bb55f(SerializeWithDomainTuple_7e8f_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_5d71(ret: *mut IRObject, domains: *const tuple_0e87, corpus: *const tuple_d73d) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_248e4(SerializeWithDomainTuple_5d71_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_e702(
    ret: *mut IRObject,
    domains: *const __Cr_tuple_39ed7<VariantOfImpl_8c94>,
    corpus: *const __Cr_tuple_39ed7<variant_09ab>,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_1_Lambda_Lambda_54_50b76(internal_SerializeWithDomainTuple_Lambda_104_907bb::<
        VariantOfImpl_8c94,
        variant_09ab,
    > {
        subs,
        domains,
        corpus,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_59b7(
    ret: *mut IRObject,
    domains: *const tuple_a93c,
    corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_b6215(SerializeWithDomainTuple_59b7_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

pub unsafe fn SerializeWithDomainTuple_2f7d(
    ret: *mut IRObject,
    domains: *const tuple_8976,
    corpus: *const tuple_ASTNode_CopyableAny_CopyableAny,
) {
    let mut obj = IRObject::new();
    let _obj = rt::guard(&raw mut obj);
    let subs = IRObject::MutableSubs(&raw mut obj);
    internal_ApplyIndex_3_Lambda_Lambda_54_4b678(SerializeWithDomainTuple_2f7d_Lambda {
        subs,
        domains,
        corpus,
        _of: std::marker::PhantomData,
    });
    IRObject::no_adl_ctor_IRObject_ref_cf82d(ret, &raw mut obj);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainTuple_Lambda_104_907bb<Domain0, T> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_39ed7<Domain0>,
    pub corpus: *const __Cr_tuple_39ed7<T>,
}

pub type SerializeWithDomainTuple_Domain_Value_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<Domain<Value>, CopyableAny>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainTuple_Lambda_104_9e2db<Domain0, Domain1, Domain2, T, U, V, W, X> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_5e5fd<Domain0, Domain1, Domain2, W>,
    pub corpus: *const __Cr_tuple_5e5fd<T, U, V, X>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, T, U, V)>,
}

pub type SerializeWithDomainTuple_de09_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    ElementOfImpl_ThenSettleKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
    __tuple_impl_6d97,
    __tuple_impl_e2ca,
>;

pub type SerializeWithDomainTuple_5d71_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    variant_00fe,
    bool,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_5c39,
    __tuple_impl_ce81,
>;

pub type SerializeWithDomainTuple_59b7_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_JsType>,
    ASTNode,
    CopyableAny,
    CopyableAny,
    __tuple_impl_7588,
    __tuple_impl_e457,
>;

pub type SerializeWithDomainTuple_7e3b_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<AggregateOfImpl_NumType_1_7ad2, __Cr_tuple_39ed7<usize>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainTuple_Lambda_104_f73eb<Domain0, Domain1, Domain2, Domain3, T, U, V, W, X, Y> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_78ba7<Domain0, Domain1, Domain2, Domain3, X>,
    pub corpus: *const __Cr_tuple_78ba7<T, U, V, W, Y>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3, T, U, V, W)>,
}

pub type SerializeWithDomainTuple_Domain_Simd128_2911_Lambda = internal_SerializeWithDomainTuple_Lambda_104_f73eb<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __tuple_impl_72e5,
    __tuple_impl_8161,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_SerializeWithDomainTuple_Lambda_104_b1d73<Domain0, Domain1, T, U, V, W> {
    pub subs: *mut vector_IRObject,
    pub domains: *const __Cr_tuple_273e7<Domain0, Domain1, V>,
    pub corpus: *const __Cr_tuple_273e7<T, U, W>,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, T, U)>,
}

pub type SerializeWithDomainTuple_a8a9_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    list_i32,
    list_i32,
    __tuple_impl_c86d,
    __tuple_impl_e44b,
>;

pub type SerializeWithDomainTuple_InRangeImpl_i8_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<InRangeImpl<i8>, i8>;

pub type SerializeWithDomainTuple_ebed_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    ElementOfImpl_DriverActionKind,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    u8,
    __tuple_impl_da61,
    __tuple_impl_6ec3,
>;

pub type SerializeWithDomainTuple_5381_Lambda = internal_SerializeWithDomainTuple_Lambda_104_f73eb<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    tuple_CopyableAny_7dda,
    CopyableAny,
    i32,
    bool,
    __tuple_impl_f250,
    __tuple_impl_0400,
>;

pub type SerializeWithDomainTuple_7907_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    ArbitraryImpl_string,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
    __tuple_impl_0955,
    __tuple_impl_2773,
>;

pub type SerializeWithDomainTuple_82b3_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    OneOfImpl_a0e3,
    ArbitraryImpl_bool,
    variant_1f78,
    bool,
    __tuple_impl_db2c,
    __tuple_impl_c957,
>;

pub type SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    ArbitraryImpl<u8>,
    ElementOfImpl_EdgeKind,
    u8,
    ElementOfImplCorpusType,
    __tuple_impl_c92a,
    __tuple_impl_2842,
>;

pub type SerializeWithDomainTuple_1a67_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    SequenceContainerOfImpl_vector_SubType_db79,
    ElementOfImpl<bool, vector_bool>,
    list_c7b7,
    ElementOfImplCorpusType,
    __tuple_impl_df00,
    __tuple_impl_37aa,
>;

pub type SerializeWithDomainTuple_b27d_Lambda = internal_SerializeWithDomainTuple_Lambda_104_f73eb<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    CopyableAny,
    CopyableAny,
    __Cr___tuple_impl_c7c5_0c7c5,
    __tuple_impl_f2de,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_3890_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_243e,
    pub corpus: *const tuple_8723,
}

pub type SerializeWithDomainTuple_7e8f_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    variant_ElementOfImplCorpusType_u32,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    __tuple_impl_69ad,
    __tuple_impl_f1ee,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_01ed_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_f4d3,
    pub corpus: *const tuple_5abf,
}

pub type SerializeWithDomainTuple_e203_Lambda = internal_SerializeWithDomainTuple_Lambda_104_f73eb<
    ElementOfImpl_WrapperKind,
    ElementOfImpl_OpKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
    __tuple_impl_82a2,
    __tuple_impl_c8fe,
>;

pub type SerializeWithDomainTuple_InRangeImpl_i32_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<InRangeImpl<i32>, i32>;

pub type SerializeWithDomainTuple_2f7d_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_u16>,
    ASTNode,
    CopyableAny,
    CopyableAny,
    __tuple_impl_cb8e,
    __tuple_impl_e457,
>;

pub type SerializeWithDomainTuple_ElementOfImpl_ValueType_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<ElementOfImpl<ValueType>, ElementOfImplCorpusType>;

pub type SerializeWithDomainTuple_869f_Lambda = internal_SerializeWithDomainTuple_Lambda_104_f73eb<
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    ElementOfImplCorpusType,
    tuple_CopyableAny_aefe,
    i32,
    bool,
    __tuple_impl_0162,
    __tuple_impl_ce55,
>;

pub type SerializeWithDomainTuple_d0e9_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    list_98dd,
    list_98dd,
    __tuple_impl_30aa,
    __tuple_impl_6f6c,
>;

pub type SerializeWithDomainTuple_InRangeImpl_i32_70ab_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    i32,
    i32,
    __Cr_tuple_39ed7<i32>,
    __tuple_impl_ce5d,
    __tuple_impl_8225,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_2e2e_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_1b51,
    pub corpus: *const tuple_cefd,
}

pub type SerializeWithDomainTuple_02fc_Lambda = internal_SerializeWithDomainTuple_Lambda_104_907bb<
    AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    list_tuple_string_CopyableAny,
>;

pub type SerializeWithDomainTuple_ArbitraryImpl_string_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<ArbitraryImpl_string, basic_string<i8>>;

pub type SerializeWithDomainTuple_509d_Lambda = internal_SerializeWithDomainTuple_Lambda_104_b1d73<
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    ElementOfImplCorpusType,
    CopyableAny,
    __tuple_impl_4a9f,
    __tuple_impl_3030,
>;

pub type SerializeWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_b1d73<
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        __tuple_impl_eabc,
        __tuple_impl_d752,
    >;

pub type SerializeWithDomainTuple_Domain_Simd128_92cc_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __tuple_impl_bdd7,
    __tuple_impl_7823,
>;

pub type SerializeWithDomainTuple_ArbitraryImpl_u32_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<ArbitraryImpl<u32>, u32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeWithDomainTuple_89cd_Lambda {
    pub subs: *mut vector_IRObject,
    pub domains: *const tuple_ead1,
    pub corpus: *const tuple_5bd2,
}

pub type SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<MapImpl_fn_Domain_Value, __Cr_tuple_39ed7<CopyableAny>>;

pub type SerializeWithDomainTuple_7789_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
    ElementOfImplCorpusType,
    CopyableAny,
    CopyableAny,
    __tuple_impl_ca9e,
    __tuple_impl_10e1,
>;

pub type SerializeWithDomainTuple_2073_Lambda = internal_SerializeWithDomainTuple_Lambda_104_9e2db<
    SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_cccd,
    list_6dd3,
    list_ElementOfImplCorpusType,
    list_tuple_ElementOfImplCorpusType_u8,
    __tuple_impl_b181,
    __tuple_impl_fec7,
>;

pub type SerializeWithDomainTuple_bce0_Lambda =
    internal_SerializeWithDomainTuple_Lambda_104_907bb<AggregateOfImpl_array_i32_4_0_8b08, __Cr_array_b7f31<i32, 4>>;

impl SerializeWithDomainTuple_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_36e9b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<Domain<Value>>((*this).domains),
                    __Cr_get_T_1094_2d401::<CopyableAny>((*this).corpus),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_1.p(),
                    get_0_Domain_Simd128_d622((*this).domains),
                    get_0_CopyableAny_9bd6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_2.p(),
                    get_1_Domain_Simd128_03b1((*this).domains),
                    get_1_CopyableAny_a65b((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_3.p(),
                    get_2_Domain_Simd128_1e1c((*this).domains),
                    get_2_CopyableAny_9e14((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_1.p(),
                    get_0_Domain_Simd128_1487((*this).domains),
                    get_0_CopyableAny_63fe((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_2.p(),
                    get_1_Domain_Simd128_a72e((*this).domains),
                    get_1_CopyableAny_3d05((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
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
    pub unsafe fn call_3877(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_1.p(),
                    get_0_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                    get_0_CopyableAny_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_3007c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_i32_4_0_8b08::SerializeCorpus_array_i32_4_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>((*this).domains),
                    __Cr_get_T_1094_2d401::<__Cr_array_b7f31<i32, 4>>((*this).corpus),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_Simd128_4_f915::SerializeCorpus_tuple_CopyableAny_7dda_ref(
                    t_1.p(),
                    get_0_5d6d((*this).domains),
                    get_0_5239((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<FuzzExtMulPairwiseTree>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_2.p(),
                    get_1_6af0((*this).domains),
                    get_1_1258((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_3.p(),
                    get_2_a94e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_2_e4ae((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
                    t_5.p(),
                    get_3_2d1d((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_3_9fae((*this).corpus),
                );
                t_5.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<AggregateOfImpl_ModuleGraphSpec_b23a, tuple_fff1> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_a6154(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_ModuleGraphSpec_b23a::SerializeCorpus_tuple_fff1_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AggregateOfImpl_ModuleGraphSpec_b23a>((*this).domains),
                    __Cr_get_T_1094_2d401::<tuple_fff1>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<AggregateOfImpl_FieldType_1_661c, tuple_f893> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_10dbf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_FieldType_1_661c::SerializeCorpus_tuple_f893_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AggregateOfImpl_FieldType_1_661c>((*this).domains),
                    __Cr_get_T_1094_2d401::<tuple_f893>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7e3b_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_0e2c2(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_NumType_1_7ad2::SerializeCorpus_tuple_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>((*this).domains),
                    __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<usize>>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<ArbitraryImpl_bool, bool> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_4790c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ArbitraryImpl_bool>((*this).domains)
                        as *const DomainBase_ArbitraryImpl_bool_bool,
                    *__Cr_get_T_1094_2d401::<bool>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<ArbitraryImpl_f64, f64> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_8c8b4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_f64_f64::SerializeCorpus_f64_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>((*this).domains)
                        as *const DomainBase_ArbitraryImpl_f64_f64,
                    *__Cr_get_T_1094_2d401::<f64>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_7907_Lambda {
    #[inline]
    pub unsafe fn call_0d33(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_80f1::SerializeCorpus(
                    t_1.p(),
                    get_0_8a2e((*this).domains) as *const ContainerOfImplBase_80f1,
                    get_0_string_CopyableAny_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Value>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_9340b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_80f1::SerializeCorpus(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ArbitraryImpl_string>((*this).domains) as *const ContainerOfImplBase_80f1,
                    __Cr_get_T_1094_2d401::<basic_string<i8>>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_ArbitraryImpl_u8_3d09_Lambda {
    #[inline]
    pub unsafe fn call_798a(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_1.p(),
                    get_0_50cd((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                    *get_0_u8_ElementOfImplCorpusType_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_fc542(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_u32_u32::SerializeCorpus_u32_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>((*this).domains)
                        as *const DomainBase_ArbitraryImpl_u32_u32,
                    *__Cr_get_T_1094_2d401::<u32>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_02fc_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_1ba2f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_7ef9::SerializeCorpus_list_tuple_string_CopyableAny_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>(
                        (*this).domains,
                    ) as *const ContainerOfImplBase_7ef9,
                    __Cr_get_T_1094_2d401::<list_tuple_string_CopyableAny>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_a8a9_Lambda {
    #[inline]
    pub unsafe fn call_b3ae(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_9389::SerializeCorpus_list_i32_ref(
                    t_1.p(),
                    get_0_5284((*this).domains) as *const ContainerOfImplBase_9389,
                    get_0_list_i32_list_i32_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_9389::SerializeCorpus_list_i32_ref(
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
    pub unsafe fn call_9065(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_DriverActionKind::SerializeCorpus(
                    t_1.p(),
                    get_0_b095((*this).domains),
                    *get_0_ElementOfImplCorpusType_u8_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus_u8_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_ThenSettleKind::SerializeCorpus(
                    t_1.p(),
                    get_0_53f6((*this).domains),
                    *get_0_3660((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_3.p(),
                    get_1_6bed((*this).domains),
                    *get_1_a758((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus_u8_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_7, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WrapperKind::SerializeCorpus(
                    t_1.p(),
                    get_0_f8ac((*this).domains),
                    *get_0_05b2((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_3.p(),
                    get_1_3fad((*this).domains),
                    *get_1_6458((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_OpKind::SerializeCorpus(
                    t_5.p(),
                    get_2_c3a2((*this).domains),
                    *get_2_59c0((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_u8_u8::SerializeCorpus_u8_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_d911f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<ValueType>>::SerializeCorpus(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<ElementOfImpl<ValueType>>((*this).domains),
                    *__Cr_get_T_1094_2d401::<ElementOfImplCorpusType>((*this).corpus),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_b09e((*this).domains),
                    *get_0_7140((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Float32>::fuzztest_SerializeCorpus_CopyableAny_ref_const_428e3(
                    t_3.p(),
                    get_1_61c8((*this).domains),
                    get_1_5ac0((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Float32>::fuzztest_SerializeCorpus_CopyableAny_ref_const_428e3(
                    t_4.p(),
                    get_2_d332((*this).domains),
                    get_2_a062((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_509d_Lambda {
    #[inline]
    pub unsafe fn call_b371(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_61f6((*this).domains),
                    *get_0_767f((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Float32>::fuzztest_SerializeCorpus_CopyableAny_ref_const_428e3(
                    t_3.p(),
                    get_1_2199((*this).domains),
                    get_1_3751((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_869f_Lambda {
    #[inline]
    pub unsafe fn call_2814(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_6, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_4cb4((*this).domains),
                    *get_0_ee93((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_Simd128_3_fe02::SerializeCorpus_tuple_CopyableAny_aefe_ref(
                    t_3.p(),
                    get_1_20a1((*this).domains),
                    get_1_cdbe((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_4.p(),
                    get_2_4561((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_2_5215((*this).corpus),
                );
                t_4.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_df2e((*this).domains),
                    *get_0_f649((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_e1f2((*this).domains),
                    *get_1_ac2d((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Simd128>::fuzztest_SerializeCorpus_CopyableAny_ref_const_75c38(
                    t_5.p(),
                    get_2_0b3f((*this).domains),
                    get_2_13a2((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                FilterImpl::<vector_FuzzBinopOp>::SerializeCorpus(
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
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_0af7((*this).domains),
                    *get_0_4e5b((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_9afa((*this).domains),
                    *get_1_b959((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_5.p(),
                    get_2_1312((*this).domains),
                    *get_2_23cf((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_Simd128_4_f915::SerializeCorpus_tuple_CopyableAny_7dda_ref(
                    t_7.p(),
                    get_3_aaa3((*this).domains),
                    get_3_7d1f((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_8.p(),
                    get_4_831a((*this).domains),
                    get_4_b96d((*this).corpus),
                );
                t_8.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_9.p(),
                    get_5_82a9((*this).domains),
                    get_5_2d55((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_10.p(),
                    get_6_9ded((*this).domains),
                    get_6_ebc7((*this).corpus),
                );
                t_10.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_11.p(),
                    get_7_7e39((*this).domains),
                    get_7_2b99((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_12.p(),
                    get_8_9065((*this).domains),
                    get_8_be3d((*this).corpus),
                );
                t_12.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_u8_16_0_89f1::SerializeCorpus(
                    t_13.p(),
                    get_9_81a5((*this).domains),
                    get_9_b322((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_14.p(),
                    get_10_d6cb((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_10_8c26((*this).corpus),
                );
                t_14.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
        I_6: integral_constant<usize>,
        I_7: integral_constant<usize>,
        I_8: integral_constant<usize>,
        I_9: integral_constant<usize>,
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
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_9799((*this).domains),
                    *get_0_b206((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_b573((*this).domains),
                    *get_1_d0df((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_5.p(),
                    get_2_e3c6((*this).domains),
                    *get_2_5441((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_7.p(),
                    get_3_3721((*this).domains),
                    *get_3_91ac((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_array_Simd128_2_fa4c::SerializeCorpus_tuple_CopyableAny_CopyableAny_ref(
                    t_9.p(),
                    get_4_4b1b((*this).domains),
                    get_4_10ca((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                OneOfImpl_2538::SerializeCorpus_variant_ElementOfImplCorpusType_i32_ref(
                    t_10.p(),
                    get_5_81ba((*this).domains),
                    get_5_546b((*this).corpus),
                );
                t_10.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_11.p(),
                    get_6_fc7d((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_6_e58f((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_13.p(),
                    get_7_fa9e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_7_24c7((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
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
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_1.p(),
                    get_0_3260((*this).domains),
                    *get_0_59d6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_3.p(),
                    get_1_ab47((*this).domains),
                    *get_1_7298((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_5.p(),
                    get_2_ae75((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_2_025d((*this).corpus),
                );
                t_5.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_7.p(),
                    get_3_b773((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_3_1b65((*this).corpus),
                );
                t_7.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_9.p(),
                    get_4_3452((*this).domains),
                    *get_4_c576((*this).corpus),
                );
                t_9.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_11.p(),
                    get_5_cf17((*this).domains),
                    *get_5_c81b((*this).corpus),
                );
                t_11.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_13.p(),
                    get_6_da95((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_6_fbc9((*this).corpus),
                );
                t_13.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_15.p(),
                    get_7_b030((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_7_e085((*this).corpus),
                );
                t_15.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_17.p(),
                    get_8_2551((*this).domains),
                    *get_8_62d7((*this).corpus),
                );
                t_17.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_19.p(),
                    get_9_2ea2((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_9_2301((*this).corpus),
                );
                t_19.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
                    t_21.p(),
                    get_10_8879((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_10_d1a0((*this).corpus),
                );
                t_21.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_WasmOpcode::SerializeCorpus(
                    t_23.p(),
                    get_11_4729((*this).domains),
                    *get_11_9edb((*this).corpus),
                );
                t_23.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_b2996(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i8_i8::SerializeCorpus_i8_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<InRangeImpl<i8>>((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                    *__Cr_get_T_1094_2d401::<i8>((*this).corpus),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_5, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    get_0_e134((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_0_i32_i32_tuple_i32_1094((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_3.p(),
                    get_1_fd32((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *get_1_i32_i32_tuple_i32_1094((*this).corpus),
                );
                t_3.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_Lambda_InRangeImpl_i32::SerializeCorpus_tuple_i32_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_2db60(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_i32_i32::SerializeCorpus(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<InRangeImpl<i32>>((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    *__Cr_get_T_1094_2d401::<i32>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_MapImpl_fn_Domain_Value_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_d3902(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                MapImpl_fn_Domain_Value::SerializeCorpus_tuple_CopyableAny_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<MapImpl_fn_Domain_Value>((*this).domains),
                    __Cr_get_T_1094_2d401::<__Cr_tuple_39ed7<CopyableAny>>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<OneOfImpl_9ab7, variant_ExitCodeT_SignalT> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_df4cd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                OneOfImpl_9ab7::SerializeCorpus_variant_Flag_Flag_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>((*this).domains),
                    __Cr_get_T_1094_2d401::<variant_ExitCodeT_SignalT>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl
    internal_SerializeWithDomainTuple_Lambda_104_907bb<
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
        variant_i8_ElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_95aa7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::SerializeCorpus_variant_i8_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>((*this).domains),
                    __Cr_get_T_1094_2d401::<variant_i8_ElementOfImplCorpusType>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_82b3_Lambda {
    #[inline]
    pub unsafe fn call_711b(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                OneOfImpl_a0e3::SerializeCorpus(t_1.p(), get_0_b11b((*this).domains), get_0_3ec2((*this).corpus));
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
                    t_2.p(),
                    get_1_ee9c((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_e5be((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl
    internal_SerializeWithDomainTuple_Lambda_104_907bb<
        SequenceContainerOfImpl_vector_Value_Domain_Value,
        list_CopyableAny,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_de43c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_69ee::internal_SerializeCorpus_list_CopyableAny_ref_const_19d53(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>((*this).domains)
                        as *const ContainerOfImplBase_69ee,
                    __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).corpus),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_89a0::SerializeCorpus_list_tuple_u8_ElementOfImplCorpusType_ref(
                    t_1.p(),
                    get_0_25bd((*this).domains) as *const ContainerOfImplBase_89a0,
                    get_0_92a4((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl::<DefaultExportKind, vector_JsType>::SerializeCorpus(
                    t_2.p(),
                    get_1_19e0((*this).domains),
                    *get_1_d4ce((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_InRangeImpl_u8_u8::SerializeCorpus_u8_ref(
                    t_4.p(),
                    get_2_39d7((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    *get_2_e70c((*this).corpus),
                );
                t_4.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                AggregateOfImpl_ThenExportSpec_1_e32b::SerializeCorpus(
                    t_6.p(),
                    get_3_a970((*this).domains),
                    get_3_2e56((*this).corpus),
                );
                t_6.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_72c1::SerializeCorpus_list_db77_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_db18::SerializeCorpus_list_6dd3_ref(
                    t_1.p(),
                    get_0_ee87((*this).domains) as *const ContainerOfImplBase_db18,
                    get_0_64e6((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_eb73::SerializeCorpus_list_ElementOfImplCorpusType_ref(
                    t_2.p(),
                    get_1_b668((*this).domains) as *const ContainerOfImplBase_eb73,
                    get_1_0c85((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_2a4c::SerializeCorpus_list_tuple_ElementOfImplCorpusType_u8_ref(
                    t_3.p(),
                    get_2_a6d9((*this).domains) as *const ContainerOfImplBase_2a4c,
                    get_2_9b30((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<SequenceContainerOfImpl_vector_FieldType_ad7d, list_c801> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_b5828(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_806d::SerializeCorpus_list_c801_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_FieldType_ad7d>((*this).domains)
                        as *const ContainerOfImplBase_806d,
                    __Cr_get_T_1094_2d401::<list_c801>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl
    internal_SerializeWithDomainTuple_Lambda_104_907bb<
        SequenceContainerOfImpl_vector_Module_Domain_Module,
        list_CopyableAny,
    >
{
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_5dc27(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_4c63::internal_SerializeCorpus_list_CopyableAny_ref_const_3ca43(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Module_Domain_Module>((*this).domains)
                        as *const ContainerOfImplBase_4c63,
                    __Cr_get_T_1094_2d401::<list_CopyableAny>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<SequenceContainerOfImpl_6df2, list_24c3> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_a6f7e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_7eda::SerializeCorpus_list_24c3_ref(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_6df2>((*this).domains)
                        as *const ContainerOfImplBase_7eda,
                    __Cr_get_T_1094_2d401::<list_24c3>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_1a67_Lambda {
    #[inline]
    pub unsafe fn call_ec3b(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_3ae1::SerializeCorpus_list_c7b7_ref(
                    t_1.p(),
                    get_0_f986((*this).domains) as *const ContainerOfImplBase_3ae1,
                    get_0_6907((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl::<bool, vector_bool>::SerializeCorpus(
                    t_2.p(),
                    get_1_899d((*this).domains),
                    *get_1_4cda((*this).corpus),
                );
                t_2.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_d0e9_Lambda {
    #[inline]
    pub unsafe fn call_0c2e(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_3040::SerializeCorpus_list_98dd_ref(
                    t_1.p(),
                    get_0_6e4e((*this).domains) as *const ContainerOfImplBase_3040,
                    get_0_c41f((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ContainerOfImplBase_3040::SerializeCorpus_list_98dd_ref(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                VariantOfImpl_53a7::SerializeCorpus_variant_ElementOfImplCorpusType_u32_ref(
                    t_1.p(),
                    get_0_1319((*this).domains),
                    get_0_e12d((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                ElementOfImpl_SharedFlag::SerializeCorpus(
                    t_2.p(),
                    get_1_6275((*this).domains),
                    *get_1_f527((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                <ElementOfImpl<Nullability>>::SerializeCorpus(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_4, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                VariantOfImpl_fd79::SerializeCorpus(t_1.p(), get_0_7aeb((*this).domains), get_0_a029((*this).corpus));
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                DomainBase_ArbitraryImpl_bool_bool::SerializeCorpus_bool_ref(
                    t_2.p(),
                    get_1_5fd1((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    *get_1_827e((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                OneOfImpl_bebd::SerializeCorpus_variant_ElementOfImplCorpusType_u32_ref(
                    t_4.p(),
                    get_2_fa6f((*this).domains),
                    get_2_9c2a((*this).corpus),
                );
                t_4.live()
            });
        }
    }
}

impl internal_SerializeWithDomainTuple_Lambda_104_907bb<VariantOfImpl_8c94, variant_09ab> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_104_3ac95(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                VariantOfImpl_8c94::SerializeCorpus(
                    t_1.p(),
                    __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>((*this).domains),
                    __Cr_get_T_1094_2d401::<variant_09ab>((*this).corpus),
                );
                t_1.live()
            });
        }
    }
}

impl SerializeWithDomainTuple_59b7_Lambda {
    #[inline]
    pub unsafe fn call_c6a6(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                InGrammarImpl_PatternNode::SerializeCorpus(
                    t_1.p(),
                    get_0_7066((*this).domains),
                    get_0_ASTNode_bb29((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Flags<i32>>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_2.p(),
                    get_1_bdd0((*this).domains),
                    get_1_ASTNode_e8f0((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<vector_JsType>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                InGrammarImpl_PatternNode::SerializeCorpus(
                    t_1.p(),
                    get_0_bea3((*this).domains),
                    get_0_ASTNode_bb29((*this).corpus),
                );
                t_1.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<Flags<i32>>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_2.p(),
                    get_1_61b6((*this).domains),
                    get_1_ASTNode_e8f0((*this).corpus),
                );
                t_2.live()
            });
            vector_IRObject::push_back_IRObject_ref((*this).subs, {
                Domain::<vector_u16>::fuzztest_SerializeCorpus_CopyableAny_ref_const_ae011(
                    t_3.p(),
                    get_2_9ead((*this).domains),
                    get_2_ASTNode_0935((*this).corpus),
                );
                t_3.live()
            });
        }
    }
}

/// Parse a corpus given a tuple of domains, skipping the first `skip` subs.
pub unsafe fn ParseWithDomainTuple_Domain_Value(
    ret: *mut optional_tuple_CopyableAny,
    domains: *const __Cr_tuple_39ed7<Domain<Value>>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_CopyableAny::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_a7080(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<Domain<Value>> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_27d4(
    ret: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
    domains: *const tuple_Domain_Simd128_4860,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 4usize.wrapping_add(skip as usize)
    {
        *ret =
            __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_d6606(
        ret,
        ParseWithDomainTuple_Domain_Simd128_27d4_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_4fab(
    ret: *mut __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
    domains: *const tuple_Domain_Simd128_7bfc,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret =
            __Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_3aa8f(
        ret,
        ParseWithDomainTuple_Domain_Simd128_4fab_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_Domain_Simd128_Domain_Simd128(
    ret: *mut __Cr_optional_695cf<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>,
    domains: *const tuple_Domain_Simd128_Domain_Simd128,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_d232e(
        ret,
        ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_4208(
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_array_i32_4_0_8b08>,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_26acd(internal_ParseWithDomainTuple_Lambda_117_bcab7::<
        AggregateOfImpl_array_i32_4_0_8b08,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_8c7d(
    ret: *mut __Cr_optional_695cf<tuple_8356, __optional_move_base_5320>,
    domains: *const tuple_b07b,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 4usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_8356, __optional_move_base_5320>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_6adf7(
        ret,
        ParseWithDomainTuple_8c7d_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_e5d7(
    ret: *mut optional_59f0,
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_ModuleGraphSpec_b23a>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_59f0::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_0cd12(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<AggregateOfImpl_ModuleGraphSpec_b23a> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_78e3(
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_FieldType_1_661c>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_de5d {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_de5d::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_3b12a(internal_ParseWithDomainTuple_Lambda_117_bcab7::<
        AggregateOfImpl_FieldType_1_661c,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_2b79(
    domains: *const __Cr_tuple_39ed7<AggregateOfImpl_NumType_1_7ad2>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_581d {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_581d::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_8b0ea(internal_ParseWithDomainTuple_Lambda_117_bcab7::<
        AggregateOfImpl_NumType_1_7ad2,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_bool(
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_bool>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_bool {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_bool::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_28a0b(internal_ParseWithDomainTuple_Lambda_117_bcab7::<ArbitraryImpl_bool> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_f64(
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_f64>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_f64 {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_f64::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_895bb(internal_ParseWithDomainTuple_Lambda_117_bcab7::<ArbitraryImpl_f64> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_beac(
    ret: *mut __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>,
    domains: *const tuple_8e48,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_57e34(
        ret,
        ParseWithDomainTuple_beac_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_string(
    ret: *mut optional_tuple_string,
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl_string>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_2570f(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<ArbitraryImpl_string> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_u8_2e74(
    domains: *const tuple_ArbitraryImpl_u8_f46a,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_584ea(ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_ArbitraryImpl_u32(
    domains: *const __Cr_tuple_39ed7<ArbitraryImpl<u32>>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_u32 {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_u32::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_b9d70(internal_ParseWithDomainTuple_Lambda_117_bcab7::<ArbitraryImpl<u32>> {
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
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_720b::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_d9985(
        ret,
        ParseWithDomainTuple_41d1_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_a4b2(
    ret: *mut __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>,
    domains: *const tuple_4141,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_90329(
        ret,
        ParseWithDomainTuple_a4b2_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_ff14(
    domains: *const tuple_3ebf,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_371ef(ParseWithDomainTuple_ff14_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_db09(
    domains: *const tuple_59cb,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_225c, __optional_move_base_6f27>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_e141e(ParseWithDomainTuple_db09_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_89a2(
    domains: *const tuple_e635,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_59c5, __optional_move_base_0bb5> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 4usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_5b275(ParseWithDomainTuple_89a2_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_ElementOfImpl_ValueType(
    domains: *const __Cr_tuple_39ed7<ElementOfImpl<ValueType>>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_ElementOfImplCorpusType {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_ElementOfImplCorpusType::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_b5ab7(internal_ParseWithDomainTuple_Lambda_117_bcab7::<
        ElementOfImpl<ValueType>,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_4a73(
    ret: *mut __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00>,
    domains: *const tuple_d730,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_b38f, __optional_move_base_df00>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_6c986(
        ret,
        ParseWithDomainTuple_4a73_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_fac8(
    ret: *mut __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6>,
    domains: *const tuple_38d3,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_779b0(
        ret,
        ParseWithDomainTuple_fac8_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_dc82(
    ret: *mut __Cr_optional_695cf<tuple_292b, __optional_move_base_df65>,
    domains: *const tuple_47a8,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 4usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_292b, __optional_move_base_df65>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_b04c8(
        ret,
        ParseWithDomainTuple_dc82_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_812e(
    ret: *mut __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c>,
    domains: *const tuple_e0ae,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 4usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_4_Lambda_Lambda_54_55eda(
        ret,
        ParseWithDomainTuple_812e_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_c5f8(
    ret: *mut __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d>,
    domains: *const tuple_243e,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 12usize.wrapping_add(skip as usize)
    {
        __Cr_optional_695cf::<tuple_8723, __optional_move_base_c03d>::ctor_nullopt_t(ret, nullopt);
        return;
    }
    internal_ApplyIndex_12_Lambda_Lambda_54_3eb8a(
        ret,
        ParseWithDomainTuple_c5f8_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_f58d(
    ret: *mut __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7>,
    domains: *const tuple_f4d3,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 9usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_nullopt_t_77985(nullopt);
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
) -> __Cr_optional_695cf<tuple_cefd, __optional_move_base_2b07> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 13usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_13_Lambda_Lambda_54_9f555(ParseWithDomainTuple_9a57_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i8(
    domains: *const __Cr_tuple_39ed7<InRangeImpl<i8>>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_i8 {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_i8::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_8d840(internal_ParseWithDomainTuple_Lambda_117_bcab7::<InRangeImpl<i8>> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i32_8f61(
    domains: *const tuple_InRangeImpl_i32_64c0,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_35667(ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_InRangeImpl_i32(
    domains: *const __Cr_tuple_39ed7<InRangeImpl<i32>>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_i32 {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_i32::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_eaff2(internal_ParseWithDomainTuple_Lambda_117_bcab7::<InRangeImpl<i32>> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_MapImpl_fn_Domain_Value(
    ret: *mut optional_tuple_tuple_CopyableAny,
    domains: *const __Cr_tuple_39ed7<MapImpl_fn_Domain_Value>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_tuple_CopyableAny::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_7d2f4(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<MapImpl_fn_Domain_Value> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_d299(
    domains: *const __Cr_tuple_39ed7<OneOfImpl_9ab7>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_tuple_variant_Flag_Flag {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_tuple_variant_Flag_Flag::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_ab7aa(internal_ParseWithDomainTuple_Lambda_117_bcab7::<OneOfImpl_9ab7> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_55a2(
    domains: *const __Cr_tuple_39ed7<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_f4fa {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_f4fa::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_87c00(internal_ParseWithDomainTuple_Lambda_117_bcab7::<
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    > {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_309b(
    domains: *const tuple_71c3,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_f893, __optional_move_base_8706> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_2c676(ParseWithDomainTuple_309b_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_fdf6(
    ret: *mut optional_tuple_list_CopyableAny,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_Value_Domain_Value>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_list_CopyableAny::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_ab234(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<SequenceContainerOfImpl_vector_Value_Domain_Value> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_40b7(
    ret: *mut __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>,
    domains: *const tuple_ead1,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 5usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_5_Lambda_Lambda_54_d2ee5(
        ret,
        ParseWithDomainTuple_40b7_Lambda { domains, subs: &raw mut subs, skip: &raw mut skip },
    );
}

pub unsafe fn ParseWithDomainTuple_9d5f(
    ret: *mut __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>,
    domains: *const tuple_2094,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_1546e(
        ret,
        ParseWithDomainTuple_9d5f_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_c862(
    ret: *mut optional_2a9b,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_FieldType_ad7d>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_2a9b::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_4d85c(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<SequenceContainerOfImpl_vector_FieldType_ad7d> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_9b85(
    ret: *mut optional_tuple_list_CopyableAny,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_vector_Module_Domain_Module>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_tuple_list_CopyableAny::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_91c46(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<SequenceContainerOfImpl_vector_Module_Domain_Module> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_1c77(
    ret: *mut optional_c6bf,
    domains: *const __Cr_tuple_39ed7<SequenceContainerOfImpl_6df2>,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        *ret = optional_c6bf::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_5e016(
        ret,
        internal_ParseWithDomainTuple_Lambda_117_bcab7::<SequenceContainerOfImpl_6df2> {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_080f(
    ret: *mut __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>,
    domains: *const tuple_4e98,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_ea7c5(
        ret,
        ParseWithDomainTuple_080f_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_4219(
    ret: *mut __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>,
    domains: *const tuple_6aaf,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 2usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_2_Lambda_Lambda_54_d8c95(
        ret,
        ParseWithDomainTuple_4219_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_78c5(
    domains: *const tuple_f5b0,
    obj: *const IRObject,
    mut skip: i32,
) -> __Cr_optional_695cf<tuple_7caf, __optional_move_base_1756> {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        return __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_48383(ParseWithDomainTuple_78c5_Lambda {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
        _of: std::marker::PhantomData,
    })
}

pub unsafe fn ParseWithDomainTuple_73e0(
    ret: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>,
    domains: *const tuple_0e87,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_e8532(
        ret,
        ParseWithDomainTuple_73e0_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_ed81(
    domains: *const __Cr_tuple_39ed7<VariantOfImpl_8c94>,
    obj: *const IRObject,
    mut skip: i32,
) -> optional_a48c {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 1usize.wrapping_add(skip as usize)
    {
        return optional_a48c::__Cr_new_nullopt_t_5c5bd(nullopt);
    }
    internal_ApplyIndex_1_Lambda_Lambda_54_c7fb7(internal_ParseWithDomainTuple_Lambda_117_bcab7::<VariantOfImpl_8c94> {
        domains,
        subs: &raw mut subs,
        skip: &raw mut skip,
    })
}

pub unsafe fn ParseWithDomainTuple_36ae(
    ret: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
    domains: *const tuple_a93c,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_bb702(
        ret,
        ParseWithDomainTuple_36ae_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn ParseWithDomainTuple_6d3d(
    ret: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
    domains: *const tuple_8976,
    obj: *const IRObject,
    mut skip: i32,
) {
    let mut subs = IRObject::Subs(obj);
    if !__Cr_optional_15d95::<Span<IRObject>>::__Cr_to_bool_const_7821f(&raw const subs)
        || (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_arrow_35013(&raw mut subs)).size()
            != 3usize.wrapping_add(skip as usize)
    {
        *ret = __Cr_optional_695cf::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    internal_ApplyIndex_3_Lambda_Lambda_54_0768c(
        ret,
        ParseWithDomainTuple_6d3d_Lambda {
            domains,
            subs: &raw mut subs,
            skip: &raw mut skip,
            _of: std::marker::PhantomData,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_117_bcab7<Domain0> {
    pub domains: *const __Cr_tuple_39ed7<Domain0>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_117_afaab<Domain0, Domain1, Domain2, T> {
    pub domains: *const __Cr_tuple_5e5fd<Domain0, Domain1, Domain2, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2)>,
}

pub type ParseWithDomainTuple_db09_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    ElementOfImpl_ThenSettleKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    __tuple_impl_6d97,
>;

pub type ParseWithDomainTuple_73e0_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    VariantOfImpl_fd79,
    ArbitraryImpl_bool,
    OneOfImpl_bebd,
    __tuple_impl_5c39,
>;

pub type ParseWithDomainTuple_36ae_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_JsType>,
    __tuple_impl_7588,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_117_2e7cf<Domain0, Domain1, Domain2, Domain3, T> {
    pub domains: *const __Cr_tuple_78ba7<Domain0, Domain1, Domain2, Domain3, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3)>,
}

pub type ParseWithDomainTuple_Domain_Simd128_27d4_Lambda = internal_ParseWithDomainTuple_Lambda_117_2e7cf<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    __tuple_impl_72e5,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_117_78d5b<Domain0, Domain1, T> {
    pub domains: *const __Cr_tuple_273e7<Domain0, Domain1, T>,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
    pub _of: std::marker::PhantomData<(Domain0, Domain1)>,
}

pub type ParseWithDomainTuple_a4b2_Lambda = internal_ParseWithDomainTuple_Lambda_117_78d5b<
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    __tuple_impl_c86d,
>;

pub type ParseWithDomainTuple_ff14_Lambda = internal_ParseWithDomainTuple_Lambda_117_78d5b<
    ElementOfImpl_DriverActionKind,
    ArbitraryImpl<u8>,
    __tuple_impl_da61,
>;

pub type ParseWithDomainTuple_8c7d_Lambda = internal_ParseWithDomainTuple_Lambda_117_2e7cf<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_f250,
>;

pub type ParseWithDomainTuple_beac_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_78d5b<ArbitraryImpl_string, Domain<Value>, __tuple_impl_0955>;

pub type ParseWithDomainTuple_309b_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_78d5b<OneOfImpl_a0e3, ArbitraryImpl_bool, __tuple_impl_db2c>;

pub type ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_78d5b<ArbitraryImpl<u8>, ElementOfImpl_EdgeKind, __tuple_impl_c92a>;

pub type ParseWithDomainTuple_080f_Lambda = internal_ParseWithDomainTuple_Lambda_117_78d5b<
    SequenceContainerOfImpl_vector_SubType_db79,
    ElementOfImpl<bool, vector_bool>,
    __tuple_impl_df00,
>;

pub type ParseWithDomainTuple_812e_Lambda = internal_ParseWithDomainTuple_Lambda_117_2e7cf<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
    __Cr___tuple_impl_c7c5_0c7c5,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c5f8_Lambda {
    pub domains: *const tuple_243e,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
}

pub type ParseWithDomainTuple_78c5_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
    __tuple_impl_69ad,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_f58d_Lambda {
    pub domains: *const tuple_f4d3,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
}

pub type ParseWithDomainTuple_89a2_Lambda = internal_ParseWithDomainTuple_Lambda_117_2e7cf<
    ElementOfImpl_WrapperKind,
    ElementOfImpl_OpKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
    __tuple_impl_82a2,
>;

pub type ParseWithDomainTuple_6d3d_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_u16>,
    __tuple_impl_cb8e,
>;

pub type ParseWithDomainTuple_dc82_Lambda = internal_ParseWithDomainTuple_Lambda_117_2e7cf<
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
    __tuple_impl_0162,
>;

pub type ParseWithDomainTuple_4219_Lambda = internal_ParseWithDomainTuple_Lambda_117_78d5b<
    SequenceContainerOfImpl_vector_ValType_dc8a,
    SequenceContainerOfImpl_vector_ValType_dc8a,
    __tuple_impl_30aa,
>;

pub type ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImpl_Lambda_InRangeImpl_i32,
    __tuple_impl_ce5d,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9a57_Lambda {
    pub domains: *const tuple_1b51,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
}

pub type ParseWithDomainTuple_41d1_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_bcab7<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>;

pub type ParseWithDomainTuple_fac8_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_78d5b<ElementOfImpl_WasmOpcode, Domain<Float32>, __tuple_impl_4a9f>;

pub type ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda =
    internal_ParseWithDomainTuple_Lambda_117_78d5b<Domain<Simd128>, Domain<Simd128>, __tuple_impl_eabc>;

pub type ParseWithDomainTuple_Domain_Simd128_4fab_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    __tuple_impl_bdd7,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_40b7_Lambda {
    pub domains: *const tuple_ead1,
    pub subs: *mut __Cr_optional_15d95<Span<IRObject>>,
    pub skip: *mut i32,
}

pub type ParseWithDomainTuple_4a73_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
    __tuple_impl_ca9e,
>;

pub type ParseWithDomainTuple_9d5f_Lambda = internal_ParseWithDomainTuple_Lambda_117_afaab<
    SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_cccd,
    __tuple_impl_b181,
>;

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<Domain<Value>> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_74760(
        ret: *mut optional_tuple_CopyableAny,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<Domain<Value>>::call_optional_CopyableAny(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<Domain<Value>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<Domain<Value>>((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_3, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_4, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda::call_fc25(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_1.p(),
                        get_0_Domain_Simd128_d622((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_2.p(),
                        get_1_Domain_Simd128_03b1((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_3.p(),
                        get_2_Domain_Simd128_1e1c((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_4.p(),
                        get_3_Domain_Simd128_d13d((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_3, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda::call_ea77(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_1.p(),
                        get_0_Domain_Simd128_1487((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_2.p(),
                        get_1_Domain_Simd128_a72e((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_3.p(),
                        get_2_Domain_Simd128_d6ff((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda::call_e024(
                ret,
                &ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_1.p(),
                        get_0_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_2.p(),
                        get_1_Domain_Simd128_Domain_Simd128_1094((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<AggregateOfImpl_array_i32_4_0_8b08> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_f2646(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_array_i32_4, __optional_move_base_tuple_array_i32_4_1> {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_array_i32_4_0_8b08>::internal_call_T_const_118_da9e9::<__Cr_array_b7f31<i32, 4>>(&internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_array_i32_4_0_8b08> { _empty: 0, _of: std::marker::PhantomData }, AggregateOfImpl_array_i32_4_0_8b08::internal_ParseCorpus_IRObject_ref_const_0d9b0(__Cr_get_T_1094_2d401::<AggregateOfImpl_array_i32_4_0_8b08>((*this).domains), (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize))))
    }
}

impl ParseWithDomainTuple_8c7d_Lambda {
    #[inline]
    pub unsafe fn call_e103(
        ret: *mut __Cr_optional_695cf<tuple_8356, __optional_move_base_5320>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda::call_0f60(
                ret,
                &ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    AggregateOfImpl_array_Simd128_4_f915::internal_ParseCorpus_IRObject_ref_const_7878a(
                        t_1.p(),
                        get_0_5d6d((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<FuzzExtMulPairwiseTree>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_2.p(),
                        get_1_6af0((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                    get_2_a94e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                    get_3_2d1d((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_8931a(
        ret: *mut optional_59f0,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_ModuleGraphSpec_b23a>::call_12cd(ret, &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_ModuleGraphSpec_b23a> { _empty: 0, _of: std::marker::PhantomData }, {
                AggregateOfImpl_ModuleGraphSpec_b23a::internal_ParseCorpus_IRObject_ref_const_8c855(t_1.p(), __Cr_get_T_1094_2d401::<AggregateOfImpl_ModuleGraphSpec_b23a>((*this).domains), (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                t_1.live()
            });
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_27f0a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_de5d {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_FieldType_1_661c>::call_04e6(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_FieldType_1_661c> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            AggregateOfImpl_FieldType_1_661c::internal_ParseCorpus_IRObject_ref_const_e0dbb(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_FieldType_1_661c>((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<AggregateOfImpl_NumType_1_7ad2> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_a588e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_581d {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_NumType_1_7ad2>::call_d39b(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<AggregateOfImpl_NumType_1_7ad2> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            AggregateOfImpl_NumType_1_7ad2::internal_ParseCorpus_IRObject_ref_const_f921a(
                __Cr_get_T_1094_2d401::<AggregateOfImpl_NumType_1_7ad2>((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_9d6c6(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_bool {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_bool>::internal_call_T_const_118_0dc43::<bool>(&internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_bool> { _empty: 0, _of: std::marker::PhantomData }, DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(__Cr_get_T_1094_2d401::<ArbitraryImpl_bool>((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool, (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize))))
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<ArbitraryImpl_f64> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_3a57d(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_f64 {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_f64>::internal_call_T_const_118_0dc43::<
            f64,
        >(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_f64> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBase_ArbitraryImpl_f64_f64::domain_implementor_ParseCorpus_IRObject_ref_const_b2e8e(
                __Cr_get_T_1094_2d401::<ArbitraryImpl_f64>((*this).domains) as *const DomainBase_ArbitraryImpl_f64_f64,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_beac_Lambda {
    #[inline]
    pub unsafe fn call_f9e5(
        ret: *mut __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda::call_optional_string_ed7a(
                ret,
                &ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBase_80f1::internal_ParseCorpus_IRObject_ref_const_ba2f3(
                        t_1.p(),
                        get_0_8a2e((*this).domains) as *const ContainerOfImplBase_80f1,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Value>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_2.p(),
                        get_1_898d((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<ArbitraryImpl_string> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_ca64f(
        ret: *mut optional_tuple_string,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, optional_string);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_string>::call_optional_string(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl_string> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_80f1::internal_ParseCorpus_IRObject_ref_const_ba2f3(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<ArbitraryImpl_string>((*this).domains)
                            as *const ContainerOfImplBase_80f1,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda {
    #[inline]
    pub unsafe fn call_4321(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2> {
        ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda::call_optional_u8_ca81(
            &ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBase_ArbitraryImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_0_50cd((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_EdgeKind::ParseCorpus(
                get_1_c00a((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_020ef(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_u32 {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl<u32>>::internal_call_T_const_118_0dc43::<u32>(&internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ArbitraryImpl<u32>> { _empty: 0, _of: std::marker::PhantomData }, DomainBase_ArbitraryImpl_u32_u32::domain_implementor_ParseCorpus_IRObject_ref_const_6687f(__Cr_get_T_1094_2d401::<ArbitraryImpl<u32>>((*this).domains) as *const DomainBase_ArbitraryImpl_u32_u32, (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize))))
    }
}

impl ParseWithDomainTuple_41d1_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_e3103(
        ret: *mut optional_720b,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_tuple_string_CopyableAny, __optional_move_base_list_tuple_string_CopyableAny_0>);
            ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda::internal_call_T_const_118_a90c3::<
                tuple_string_CopyableAny,
            >(
                ret,
                &ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_7ef9::internal_ParseCorpus_IRObject_ref_const_47558(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>>(
                            (*this).domains,
                        ) as *const ContainerOfImplBase_7ef9,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>);
            rt::temp!(t_2, __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
                AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
            >::call_aa21(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<
                    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
                    AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_9389::internal_ParseCorpus_IRObject_ref_const_b5fb0(
                        t_1.p(),
                        get_0_5284((*this).domains) as *const ContainerOfImplBase_9389,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_9389::internal_ParseCorpus_IRObject_ref_const_b5fb0(
                        t_2.p(),
                        get_1_c1e8((*this).domains) as *const ContainerOfImplBase_9389,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee> {
        ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda::call_229d(
            &ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda { _empty: 0, _of: std::marker::PhantomData },
            ElementOfImpl_DriverActionKind::ParseCorpus(
                get_0_b095((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_1_0723((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_db09_Lambda {
    #[inline]
    pub unsafe fn call_a04d(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27> {
        ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda::call_c676(
            &ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda { _empty: 0, _of: std::marker::PhantomData },
            ElementOfImpl_ThenSettleKind::ParseCorpus(
                get_0_53f6((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_1_6bed((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_2_7695((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_89a2_Lambda {
    #[inline]
    pub unsafe fn call_8071(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_59c5, __optional_move_base_0bb5> {
        ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda::call_13d2(
            &ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda { _empty: 0, _of: std::marker::PhantomData },
            ElementOfImpl_WrapperKind::ParseCorpus(
                get_0_f8ac((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_1_3fad((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_OpKind::ParseCorpus(
                get_2_c3a2((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_3_c155((*this).domains) as *const DomainBase_ArbitraryImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_bad8a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_ElementOfImplCorpusType {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ElementOfImpl<ValueType>>::internal_call_T_const_118_0dc43::<ElementOfImplCorpusType>(&internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<ElementOfImpl<ValueType>> { _empty: 0, _of: std::marker::PhantomData }, <ElementOfImpl<ValueType>>::ParseCorpus(__Cr_get_T_1094_2d401::<ElementOfImpl<ValueType>>((*this).domains), (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize))))
    }
}

impl ParseWithDomainTuple_4a73_Lambda {
    #[inline]
    pub unsafe fn call_b0a3(
        ret: *mut __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda::call_67a0(
                ret,
                &ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_b09e((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::fuzztest_ParseCorpus_IRObject_ref_const_00a25(
                        t_1.p(),
                        get_1_61c8((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Float32>::fuzztest_ParseCorpus_IRObject_ref_const_00a25(
                        t_2.p(),
                        get_2_d332((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda::call_9943(
                ret,
                &ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_61f6((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Float32>::fuzztest_ParseCorpus_IRObject_ref_const_00a25(
                        t_1.p(),
                        get_1_2199((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_292b, __optional_move_base_df65>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>);
            ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda::call_2819(
                ret,
                &ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_4cb4((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_3_fe02::internal_ParseCorpus_IRObject_ref_const_4bb40(
                        t_1.p(),
                        get_1_20a1((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                    get_2_4561((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                    get_3_ae0a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_812e_Lambda {
    #[inline]
    pub unsafe fn call_0b94(
        ret: *mut __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda::call_6825(
                ret,
                &ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_df2e((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_e1f2((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    Domain::<Simd128>::fuzztest_ParseCorpus_IRObject_ref_const_1f4b2(
                        t_1.p(),
                        get_2_0b3f((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    FilterImpl::<vector_FuzzBinopOp>::ParseCorpus(
                        t_2.p(),
                        get_3_c99d((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d>,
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
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>);
            ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda::call_f75b(
                ret,
                &ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_0af7((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_9afa((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_2_1312((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_4_f915::internal_ParseCorpus_IRObject_ref_const_7878a(
                        t_1.p(),
                        get_3_aaa3((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_4_831a((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_5_82a9((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_6_9ded((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_7_7e39((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_8_9065((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_array_u8_16_0_89f1::ParseCorpus(
                    get_9_81a5((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                    get_10_d6cb((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                    get_11_334e((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_f58d_Lambda {
    #[inline]
    pub unsafe fn call_64af(
        ret: *mut __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7>,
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
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>);
            ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda::call_dc34(
                ret,
                &ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda { _empty: 0 },
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_0_9799((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_1_b573((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_2_e3c6((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                ElementOfImpl_WasmOpcode::ParseCorpus(
                    get_3_3721((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    AggregateOfImpl_array_Simd128_2_fa4c::internal_ParseCorpus_IRObject_ref_const_0b920(
                        t_1.p(),
                        get_4_4b1b((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                OneOfImpl_2538::internal_ParseCorpus_IRObject_ref_const_77229(
                    get_5_81ba((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                    get_6_fc7d((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                    get_7_fa9e((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                    get_8_a351((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_9a57_Lambda {
    #[inline]
    pub unsafe fn call_67cc(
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
    ) -> __Cr_optional_695cf<tuple_cefd, __optional_move_base_2b07> {
        ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda::call_ddfc(
            &ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda { _empty: 0 },
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_0_3260((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_1_ab47((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_2_ae75((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_3_b773((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_4_3452((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_5_cf17((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_6.to_usize::<5>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_6_da95((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_7.to_usize::<6>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_7_b030((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_8.to_usize::<7>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_8_2551((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_9.to_usize::<8>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                get_9_2ea2((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_10.to_usize::<9>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                get_10_8879((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_11.to_usize::<10>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_WasmOpcode::ParseCorpus(
                get_11_4729((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_12.to_usize::<11>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                get_12_f33a((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_13.to_usize::<12>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_a6ce1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_i8 {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<InRangeImpl<i8>>::internal_call_T_const_118_0dc43::<
            i8,
        >(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<InRangeImpl<i8>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBase_InRangeImpl_i8_i8::domain_implementor_ParseCorpus_IRObject_ref_const_6f761(
                __Cr_get_T_1094_2d401::<InRangeImpl<i8>>((*this).domains) as *const DomainBase_InRangeImpl_i8_i8,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda {
    #[inline]
    pub unsafe fn call_6114(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1> {
        ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda::call_optional_i32_1865(
            &ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                get_0_e134((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                get_1_fd32((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            MapImpl_Lambda_InRangeImpl_i32::internal_ParseCorpus_IRObject_ref_const_dbd96(
                get_2_a49b((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_5df5e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_i32 {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<InRangeImpl<i32>>::internal_call_T_const_118_0dc43::<
            i32,
        >(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<InRangeImpl<i32>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            DomainBase_InRangeImpl_i32_i32::domain_implementor_ParseCorpus_IRObject_ref_const_7e5bb(
                __Cr_get_T_1094_2d401::<InRangeImpl<i32>>((*this).domains) as *const DomainBase_InRangeImpl_i32_i32,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<MapImpl_fn_Domain_Value> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_1d138(
        ret: *mut optional_tuple_tuple_CopyableAny,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, optional_tuple_CopyableAny);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<MapImpl_fn_Domain_Value>::call_optional_tuple_CopyableAny(ret, &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<MapImpl_fn_Domain_Value> { _empty: 0, _of: std::marker::PhantomData }, {
                MapImpl_fn_Domain_Value::internal_ParseCorpus_IRObject_ref_const_18360(t_1.p(), __Cr_get_T_1094_2d401::<MapImpl_fn_Domain_Value>((*this).domains), (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                t_1.live()
            });
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<OneOfImpl_9ab7> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_d95f0(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_tuple_variant_Flag_Flag {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<OneOfImpl_9ab7>::internal_call_T_const_118_0dc43::<
            variant_ExitCodeT_SignalT,
        >(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<OneOfImpl_9ab7> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            OneOfImpl_9ab7::internal_ParseCorpus_IRObject_ref_const_5ce3e(
                __Cr_get_T_1094_2d401::<OneOfImpl_9ab7>((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_3bd8a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_f4fa {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>::internal_call_T_const_118_da9e9::<variant_i8_ElementOfImplCorpusType>(&internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8> { _empty: 0, _of: std::marker::PhantomData }, OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::internal_ParseCorpus_IRObject_ref_const_90869(__Cr_get_T_1094_2d401::<OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8>((*this).domains), (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize))))
    }
}

impl ParseWithDomainTuple_309b_Lambda {
    #[inline]
    pub unsafe fn call_7b8e(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_f893, __optional_move_base_8706> {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<OneOfImpl_a0e3, ArbitraryImpl_bool>::call_16c7(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<OneOfImpl_a0e3, ArbitraryImpl_bool> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            OneOfImpl_a0e3::internal_ParseCorpus_IRObject_ref_const_c2085(
                get_0_b11b((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                get_1_ee9c((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<SequenceContainerOfImpl_vector_Value_Domain_Value> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_6d15c(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<
                SequenceContainerOfImpl_vector_Value_Domain_Value,
            >::internal_call_T_const_118_a90c3::<CopyableAny>(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<
                    SequenceContainerOfImpl_vector_Value_Domain_Value,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_69ee::internal_ParseCorpus_IRObject_ref_const_fab4b(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Value_Domain_Value>((*this).domains)
                            as *const ContainerOfImplBase_69ee,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
        I_5: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>);
            rt::temp!(t_2, __Cr_optional_695cf<list_db77, __optional_move_base_a606>);
            ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda::call_237e(
                ret,
                &ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda { _empty: 0 },
                {
                    ContainerOfImplBase_89a0::internal_ParseCorpus_IRObject_ref_const_ccaa3(
                        t_1.p(),
                        get_0_25bd((*this).domains) as *const ContainerOfImplBase_89a0,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                ElementOfImpl::<DefaultExportKind, vector_JsType>::ParseCorpus(
                    get_1_19e0((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                DomainBase_InRangeImpl_u8_u8::domain_implementor_ParseCorpus_IRObject_ref_const_805f9(
                    get_2_39d7((*this).domains) as *const DomainBase_InRangeImpl_u8_u8,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
                AggregateOfImpl_ThenExportSpec_1_e32b::internal_ParseCorpus_IRObject_ref_const_3ddd1(
                    get_3_a970((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_4.to_usize::<3>().wrapping_add(*(*this).skip as usize)),
                ),
                {
                    ContainerOfImplBase_72c1::internal_ParseCorpus_IRObject_ref_const_0d3cd(
                        t_2.p(),
                        get_4_285a((*this).domains) as *const ContainerOfImplBase_72c1,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_5.to_usize::<4>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>);
            rt::temp!(t_2, __Cr_optional_695cf<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>);
            rt::temp!(t_3, __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>);
            ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda::call_464d(
                ret,
                &ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBase_db18::internal_ParseCorpus_IRObject_ref_const_89ea7(
                        t_1.p(),
                        get_0_ee87((*this).domains) as *const ContainerOfImplBase_db18,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_eb73::internal_ParseCorpus_IRObject_ref_const_35ec5(
                        t_2.p(),
                        get_1_b668((*this).domains) as *const ContainerOfImplBase_eb73,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    ContainerOfImplBase_2a4c::internal_ParseCorpus_IRObject_ref_const_de5fb(
                        t_3.p(),
                        get_2_a6d9((*this).domains) as *const ContainerOfImplBase_2a4c,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<SequenceContainerOfImpl_vector_FieldType_ad7d> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_4e8a3(
        ret: *mut optional_2a9b,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_c801, __optional_move_base_6a5a>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<SequenceContainerOfImpl_vector_FieldType_ad7d>::internal_call_T_const_118_a90c3::<tuple_f893>(ret, &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<SequenceContainerOfImpl_vector_FieldType_ad7d> { _empty: 0, _of: std::marker::PhantomData }, {
                ContainerOfImplBase_806d::internal_ParseCorpus_IRObject_ref_const_3329f(t_1.p(), __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_FieldType_ad7d>((*this).domains) as *const ContainerOfImplBase_806d, (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs)).absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)));
                t_1.live()
            });
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<SequenceContainerOfImpl_vector_Module_Domain_Module> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_4ed2a(
        ret: *mut optional_tuple_list_CopyableAny,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_CopyableAny, __optional_move_base_list_CopyableAny_0>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<
                SequenceContainerOfImpl_vector_Module_Domain_Module,
            >::internal_call_T_const_118_a90c3::<CopyableAny>(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<
                    SequenceContainerOfImpl_vector_Module_Domain_Module,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_4c63::internal_ParseCorpus_IRObject_ref_const_3e7c2(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_vector_Module_Domain_Module>((*this).domains)
                            as *const ContainerOfImplBase_4c63,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<SequenceContainerOfImpl_6df2> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_f970c(
        ret: *mut optional_c6bf,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_24c3, __optional_move_base_7014>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<SequenceContainerOfImpl_6df2>::call_ac50(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<SequenceContainerOfImpl_6df2> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_7eda::internal_ParseCorpus_IRObject_ref_const_c629e(
                        t_1.p(),
                        __Cr_get_T_1094_2d401::<SequenceContainerOfImpl_6df2>((*this).domains)
                            as *const ContainerOfImplBase_7eda,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>);
            ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda::call_62f9(
                ret,
                &ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBase_3ae1::internal_ParseCorpus_IRObject_ref_const_d15da(
                        t_1.p(),
                        get_0_f986((*this).domains) as *const ContainerOfImplBase_3ae1,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                ElementOfImpl::<bool, vector_bool>::ParseCorpus(
                    get_1_899d((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl ParseWithDomainTuple_4219_Lambda {
    #[inline]
    pub unsafe fn call_ebd6(
        ret: *mut __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>);
            rt::temp!(t_2, __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>);
            internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<
                SequenceContainerOfImpl_vector_ValType_dc8a,
                SequenceContainerOfImpl_vector_ValType_dc8a,
            >::call_0d06(
                ret,
                &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849::<
                    SequenceContainerOfImpl_vector_ValType_dc8a,
                    SequenceContainerOfImpl_vector_ValType_dc8a,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    ContainerOfImplBase_3040::internal_ParseCorpus_IRObject_ref_const_1ab41(
                        t_1.p(),
                        get_0_6e4e((*this).domains) as *const ContainerOfImplBase_3040,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    ContainerOfImplBase_3040::internal_ParseCorpus_IRObject_ref_const_1ab41(
                        t_2.p(),
                        get_1_449c((*this).domains) as *const ContainerOfImplBase_3040,
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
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
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) -> __Cr_optional_695cf<tuple_7caf, __optional_move_base_1756> {
        ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda::call_725a(
            &ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda { _empty: 0, _of: std::marker::PhantomData },
            VariantOfImpl_53a7::internal_ParseCorpus_IRObject_ref_const_ffe23(
                get_0_1319((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
            ElementOfImpl_SharedFlag::ParseCorpus(
                get_1_6275((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
            ),
            <ElementOfImpl<Nullability>>::ParseCorpus(
                get_2_8a2d((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_73e0_Lambda {
    #[inline]
    pub unsafe fn call_6c84(
        ret: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>);
            ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda::call_d335(
                ret,
                &ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    VariantOfImpl_fd79::ParseCorpus(
                        t_1.p(),
                        get_0_7aeb((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                DomainBase_ArbitraryImpl_bool_bool::domain_implementor_ParseCorpus_IRObject_ref_const_e4cbd(
                    get_1_5fd1((*this).domains) as *const DomainBase_ArbitraryImpl_bool_bool,
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                ),
                OneOfImpl_bebd::internal_ParseCorpus_IRObject_ref_const_5cbc7(
                    get_2_fa6f((*this).domains),
                    (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                        .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                ),
            );
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_117_bcab7<VariantOfImpl_8c94> {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_117_1c532(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> optional_a48c {
        internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<VariantOfImpl_8c94>::call_ad59(
            &internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb::<VariantOfImpl_8c94> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            VariantOfImpl_8c94::internal_ParseCorpus_IRObject_ref_const_68bf3(
                __Cr_get_T_1094_2d401::<VariantOfImpl_8c94>((*this).domains),
                (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                    .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
            ),
        )
    }
}

impl ParseWithDomainTuple_36ae_Lambda {
    #[inline]
    pub unsafe fn call_c74f(
        ret: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_3, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda::call(
                ret,
                &ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    InGrammarImpl_PatternNode::ParseCorpus(
                        t_1.p(),
                        get_0_7066((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Flags<i32>>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_2.p(),
                        get_1_bdd0((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<vector_JsType>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_3.p(),
                        get_2_0859((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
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
        ret: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>);
            rt::temp!(t_2, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            rt::temp!(t_3, __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
            ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda::call(
                ret,
                &ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda { _empty: 0, _of: std::marker::PhantomData },
                {
                    InGrammarImpl_PatternNode::ParseCorpus(
                        t_1.p(),
                        get_0_bea3((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I.to_usize::<0>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_1.live()
                },
                {
                    Domain::<Flags<i32>>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_2.p(),
                        get_1_61b6((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_2.to_usize::<1>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_2.live()
                },
                {
                    Domain::<vector_u16>::fuzztest_ParseCorpus_IRObject_ref_const_dac29(
                        t_3.p(),
                        get_2_9ead((*this).domains),
                        (*__Cr_optional_15d95::<Span<IRObject>>::__Cr_op_deref_c7901((*this).subs))
                            .absl_op_index_usize_const_f35fb(I_3.to_usize::<2>().wrapping_add(*(*this).skip as usize)),
                    );
                    t_3.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<Domain0, Domain1, Domain2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2)>,
}

pub type ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    VariantOfImpl_53a7,
    ElementOfImpl_SharedFlag,
    ElementOfImpl<Nullability>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<Domain0, Domain1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1)>,
}

pub type ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<ElementOfImpl_WasmOpcode, Domain<Float32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<Domain0, Domain1, Domain2, Domain3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Domain0, Domain1, Domain2, Domain3)>,
}

pub type ParseWithDomainTuple_812e_Lambda_call_0b94_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<
    ElementOfImpl_WasmOpcode,
    ElementOfImpl_WasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector_FuzzBinopOp>,
>;

pub type ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<VariantOfImpl_fd79, ArbitraryImpl_bool, OneOfImpl_bebd>;

pub type ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<ArbitraryImpl<u8>, ElementOfImpl_EdgeKind>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<Domain0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Domain0>,
}

pub type ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTuple_Domain_Simd128_27d4_Lambda_call_c2df_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
    >;

pub type ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImpl_Lambda_InRangeImpl_i32,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda {
    pub _empty: u8,
}

pub type ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    ElementOfImpl_WasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

pub type ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<ArbitraryImpl_string, Domain<Value>>;

pub type ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<
    AggregateOfImpl_array_Simd128_4_f915,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
>;

pub type ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<
    ElementOfImpl_WrapperKind,
    ElementOfImpl_OpKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
>;

pub type ParseWithDomainTuple_41d1_Lambda_call_integral_constant_usize_0_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<
        AssociativeContainerOfImpl<map_string_Value, AggregateOfImpl_22b7>,
    >;

pub type ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    ElementOfImpl_ThenSettleKind,
    ElementOfImpl_OpKind,
    ArbitraryImpl<u8>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda {
    pub _empty: u8,
}

pub type ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    SequenceContainerOfImpl_4edc,
    SequenceContainerOfImpl_0fef,
    SequenceContainerOfImpl_cccd,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda {
    pub _empty: u8,
}

pub type ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<
    SequenceContainerOfImpl_vector_SubType_db79,
    ElementOfImpl<bool, vector_bool>,
>;

pub type ParseWithDomainTuple_36ae_Lambda_call_c74f_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_JsType>,
>;

pub type ParseWithDomainTuple_6d3d_Lambda_call_012f_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
    InGrammarImpl_PatternNode,
    Domain<Flags<i32>>,
    Domain<vector_u16>,
>;

pub type ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<ElementOfImpl_DriverActionKind, ArbitraryImpl<u8>>;

pub type ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda =
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type ParseWithDomainTuple_dc82_Lambda_call_fb32_Lambda = internal_ParseWithDomainTuple_Lambda_call_Lambda_118_beb3d<
    ElementOfImpl_WasmOpcode,
    AggregateOfImpl_array_Simd128_3_fe02,
    InRangeImpl<i32>,
    ArbitraryImpl_bool,
>;

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<Domain<Value>> {
    #[inline]
    pub unsafe fn call_optional_CopyableAny(
        ret: *mut optional_tuple_CopyableAny,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts) {
                optional_tuple_CopyableAny::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                optional_tuple_CopyableAny::new_tuple_CopyableAny_0(
                    &mut rt::scoped(__Cr_tuple_39ed7::<CopyableAny>::new_CopyableAny_0(__Cr_optional_695cf::<
                        CopyableAny,
                        __optional_move_base_CopyableAny_0,
                    >::__Cr_op_deref_a3bed(
                        opts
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
        ret: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_3: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_4: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts) || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_2) || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_3) || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_4))) { __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_new_nullopt_t_77985(nullopt) } else { __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::new_6a27(&mut rt::scoped(tuple_CopyableAny_7dda::new_CopyableAny_51a5(__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_3), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_4))).0) }
        };
    }
}

impl ParseWithDomainTuple_Domain_Simd128_4fab_Lambda_call_8a6b_Lambda {
    #[inline]
    pub unsafe fn call_ea77(
        ret: *mut __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_3: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts) || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_2) || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_3)) { __Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_new_nullopt_t_77985(nullopt) } else { __Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::new_01e6(&mut rt::scoped(tuple_CopyableAny_aefe::new_CopyableAny_f775(__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_3))).0) }
        };
    }
}

impl ParseWithDomainTuple_Domain_Simd128_Domain_Simd128_Lambda_call_09c4_Lambda {
    #[inline]
    pub unsafe fn call_e024(
        ret: *mut __Cr_optional_695cf<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts)
                || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                    opts_2,
                )
            {
                __Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                __Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::new_tuple_CopyableAny_CopyableAny_0(&mut rt::scoped(tuple_CopyableAny_CopyableAny::new_CopyableAny_CopyableAny_0(__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2))).0)
            }
        };
    }
}

impl<Domain0: Copy> internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<Domain0> {
    #[inline]
    pub unsafe fn internal_call_T_const_118_da9e9<T: Copy>(
        this: *const Self,
        mut opts: __Cr_optional_15d95<T>,
    ) -> __Cr_optional_695cf<
        __Cr_tuple_39ed7<T>,
        __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<T>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>>,
    > {
        if !__Cr_optional_15d95::<T>::__Cr_to_bool_const_7821f(&raw const opts) {
            __Cr_optional_695cf::<
                __Cr_tuple_39ed7<T>,
                __Cr___optional_move_base_2a4f5<
                    __Cr_tuple_39ed7<T>,
                    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>,
                >,
            >::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<
                __Cr_tuple_39ed7<T>,
                __Cr___optional_move_base_2a4f5<
                    __Cr_tuple_39ed7<T>,
                    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>,
                >,
            >::__Cr_new_T_389_979e9(__Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(
                *__Cr_optional_15d95::<T>::__Cr_op_deref_de791(&raw mut opts),
            ))
        }
    }

    #[inline]
    pub unsafe fn internal_call_T_const_118_0dc43<T: Copy>(
        this: *const Self,
        mut opts: __Cr_optional_15d95<T>,
    ) -> __Cr_optional_695cf<
        __Cr_tuple_39ed7<T>,
        __Cr___optional_move_base_2a4f5<__Cr_tuple_39ed7<T>, __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>>,
    > {
        if !opts.__Cr_to_bool_const_b2e93() {
            __Cr_optional_695cf::<
                __Cr_tuple_39ed7<T>,
                __Cr___optional_move_base_2a4f5<
                    __Cr_tuple_39ed7<T>,
                    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>,
                >,
            >::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<
                __Cr_tuple_39ed7<T>,
                __Cr___optional_move_base_2a4f5<
                    __Cr_tuple_39ed7<T>,
                    __Cr___optional_copy_base_def05<__Cr_tuple_39ed7<T>>,
                >,
            >::__Cr_new_T_389_979e9(__Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(
                *__Cr_optional_15d95::<T>::__Cr_op_deref_cb595(&raw mut opts),
            ))
        }
    }

    #[inline]
    pub unsafe fn internal_call_T_const_118_a90c3<T: Copy>(
        ret: *mut __Cr_optional_695cf<
            __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
            __Cr___optional_move_base_b371d<
                __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
            >,
        >,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<
            __Cr_list_f801f<T, allocator<T>>,
            __Cr___optional_move_base_b371d<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
            >,
        >,
    ) where
        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>: rt::Destroy,
    {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>);
            if !__Cr_optional_695cf::<
                __Cr_list_f801f<T, allocator<T>>,
                __Cr___optional_move_base_b371d<
                    __Cr_list_f801f<T, allocator<T>>,
                    __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                >,
            >::__Cr_to_bool_const_a5a8d(opts)
            {
                *ret = __Cr_optional_695cf::<
                    __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr___optional_move_base_b371d<
                        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                        __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
                    >,
                >::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                __Cr_tuple_39ed7::<__Cr_list_f801f<T, allocator<T>>>::ctor_617(
                    t_1.p(),
                    __Cr_optional_695cf::<
                        __Cr_list_f801f<T, allocator<T>>,
                        __Cr___optional_move_base_b371d<
                            __Cr_list_f801f<T, allocator<T>>,
                            __Cr___optional_destruct_base_85709<__Cr_list_f801f<T, allocator<T>>>,
                        >,
                    >::__Cr_op_deref_a3bed(opts),
                );
                __Cr_optional_695cf::<
                    __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                    __Cr___optional_move_base_b371d<
                        __Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>,
                        __Cr___optional_destruct_base_85709<__Cr_tuple_39ed7<__Cr_list_f801f<T, allocator<T>>>>,
                    >,
                >::__Cr_ctor_T_389_632e9(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_8c7d_Lambda_call_e103_Lambda {
    #[inline]
    pub unsafe fn call_0f60(
        ret: *mut __Cr_optional_695cf<tuple_8356, __optional_move_base_5320>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        mut opts_3: __Cr_optional_15d95<i32>,
        mut opts_4: __Cr_optional_15d95<bool>,
    ) {
        *ret = {
            if !__Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_to_bool_const_a816d(opts)
                || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                    opts_2,
                ) || (!opts_3.__Cr_to_bool_const_b2e93() || !opts_4.__Cr_to_bool_const_b2e93()))
            {
                __Cr_optional_695cf::<tuple_8356, __optional_move_base_5320>::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                __Cr_optional_695cf::<tuple_8356, __optional_move_base_5320>::new_8e2b(
                    &mut rt::scoped(tuple_8356::new_59e5(
                        __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_op_deref_1fa05(
                            opts,
                        ),
                        __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                            opts_2,
                        ),
                        __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts_3),
                        __Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_4),
                    ))
                    .0,
                )
            }
        };
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<AggregateOfImpl_ModuleGraphSpec_b23a> {
    #[inline]
    pub unsafe fn call_12cd(
        ret: *mut optional_59f0,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>,
    ) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<tuple_fff1>);
            if !__Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::__Cr_to_bool_const_a816d(opts) {
                *ret = optional_59f0::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                __Cr_tuple_39ed7::<tuple_fff1>::ctor_6946(
                    t_1.p(),
                    __Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::__Cr_op_deref_1fa05(opts),
                );
                optional_59f0::ctor_577a(ret, t_1.live());
            }
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<AggregateOfImpl_FieldType_1_661c> {
    #[inline]
    pub unsafe fn call_04e6(
        this: *const Self,
        mut opts: __Cr_optional_695cf<tuple_f893, __optional_move_base_8706>,
    ) -> optional_de5d {
        if !__Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_to_bool_const_47481(&raw const opts) {
            optional_de5d::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            optional_de5d::__Cr_new_T_389_cfb17(&mut __Cr_tuple_39ed7::<tuple_f893>::new_781c(__Cr_optional_695cf::<
                tuple_f893,
                __optional_move_base_8706,
            >::__Cr_op_deref_0ee0b(
                &raw mut opts
            )))
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<AggregateOfImpl_NumType_1_7ad2> {
    #[inline]
    pub unsafe fn call_d39b(this: *const Self, mut opts: optional_tuple_ElementOfImplCorpusType) -> optional_581d {
        if !opts.__Cr_to_bool_const_d0cc5() {
            optional_581d::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            optional_581d::__Cr_new_T_389_979e9(__Cr_tuple_39ed7::<__Cr_tuple_39ed7<usize>>::__Cr_new_T_617_7c417(
                *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_5f06d(&raw mut opts),
            ))
        }
    }
}

impl ParseWithDomainTuple_beac_Lambda_call_f9e5_Lambda {
    #[inline]
    pub unsafe fn call_optional_string_ed7a(
        ret: *mut __Cr_optional_695cf<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>,
        this: *const Self,
        opts: *mut optional_string,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        {
            rt::temp!(t_1, tuple_string_CopyableAny);
            if !optional_string::__Cr_to_bool_const_a5a8d(opts)
                || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                    opts_2,
                )
            {
                *ret = __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_string_CopyableAny::ctor_string_CopyableAny_0(
                    t_1.p(),
                    optional_string::__Cr_op_deref_a3bed(opts),
                    __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2),
                );
                __Cr_optional_695cf::<tuple_string_CopyableAny, __optional_move_base_tuple_string_CopyableAny_0>::ctor_tuple_string_CopyableAny_0(ret, t_1.live());
            }
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<ArbitraryImpl_string> {
    #[inline]
    pub unsafe fn call_optional_string(ret: *mut optional_tuple_string, this: *const Self, opts: *mut optional_string) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<basic_string<i8>>);
            if !optional_string::__Cr_to_bool_const_a5a8d(opts) {
                *ret = optional_tuple_string::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                __Cr_tuple_39ed7::<basic_string<i8>>::ctor_string_0(
                    t_1.p(),
                    optional_string::__Cr_op_deref_a3bed(opts),
                );
                optional_tuple_string::ctor_tuple_string_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ArbitraryImpl_u8_2e74_Lambda_call_4321_Lambda {
    #[inline]
    pub unsafe fn call_optional_u8_ca81(
        this: *const Self,
        mut opts: __Cr_optional_15d95<u8>,
        mut opts_2: __Cr_optional_15d95<usize>,
    ) -> __Cr_optional_695cf<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2> {
        if !opts.__Cr_to_bool_const_b2e93() || !opts_2.__Cr_to_bool_const_b2e93() {
            __Cr_optional_695cf::<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            )
        } else {
            __Cr_optional_695cf::<tuple_u8_ElementOfImplCorpusType, __optional_move_base_a7a2>::__Cr_new_T_389_979e9(
                tuple_u8_ElementOfImplCorpusType::new_u8_ElementOfImplCorpusType_0(
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                ),
            )
        }
    }
}

impl
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
        AssociativeContainerOfImpl_set_i32_InRangeImpl_i32,
    >
{
    #[inline]
    pub unsafe fn call_aa21(
        ret: *mut __Cr_optional_695cf<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
        opts_2: *mut __Cr_optional_695cf<list_i32, __optional_move_base_list_i32_0>,
    ) {
        {
            rt::temp!(t_1, tuple_list_i32_list_i32);
            if !__Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_to_bool_const_a5a8d(opts)
                || !__Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_to_bool_const_a5a8d(opts_2)
            {
                *ret = __Cr_optional_695cf::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_list_i32_list_i32::ctor_list_i32_list_i32_0(
                    t_1.p(),
                    __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_op_deref_a3bed(opts),
                    __Cr_optional_695cf::<list_i32, __optional_move_base_list_i32_0>::__Cr_op_deref_a3bed(opts_2),
                );
                __Cr_optional_695cf::<tuple_list_i32_list_i32, __optional_move_base_tuple_list_i32_list_i32_0>::ctor_tuple_list_i32_list_i32_0(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_ff14_Lambda_call_a905_Lambda {
    #[inline]
    pub unsafe fn call_229d(
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<u8>,
    ) -> __Cr_optional_695cf<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee> {
        if !opts.__Cr_to_bool_const_b2e93() || !opts_2.__Cr_to_bool_const_b2e93() {
            __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_new_nullopt_t_5c5bd(
                nullopt,
            )
        } else {
            __Cr_optional_695cf::<tuple_ElementOfImplCorpusType_u8, __optional_move_base_19ee>::__Cr_new_T_389_979e9(
                tuple_ElementOfImplCorpusType_u8::new_ElementOfImplCorpusType_u8_0(
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_2),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_db09_Lambda_call_a04d_Lambda {
    #[inline]
    pub unsafe fn call_c676(
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<u8>,
    ) -> __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27> {
        if !opts.__Cr_to_bool_const_b2e93()
            || (!opts_2.__Cr_to_bool_const_b2e93() || !opts_3.__Cr_to_bool_const_b2e93())
        {
            __Cr_optional_695cf::<tuple_225c, __optional_move_base_6f27>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_225c, __optional_move_base_6f27>::__Cr_new_T_389_cfb17(
                &mut tuple_225c::new_a631(
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_3),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_89a2_Lambda_call_8071_Lambda {
    #[inline]
    pub unsafe fn call_13d2(
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<usize>,
        mut opts_4: __Cr_optional_15d95<u8>,
    ) -> __Cr_optional_695cf<tuple_59c5, __optional_move_base_0bb5> {
        if !opts.__Cr_to_bool_const_b2e93()
            || (!opts_2.__Cr_to_bool_const_b2e93()
                || (!opts_3.__Cr_to_bool_const_b2e93() || !opts_4.__Cr_to_bool_const_b2e93()))
        {
            __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_59c5, __optional_move_base_0bb5>::__Cr_new_T_389_cfb17(
                &mut tuple_59c5::new_fd99(
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_3),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_4),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_4a73_Lambda_call_b0a3_Lambda {
    #[inline]
    pub unsafe fn call_67a0(
        ret: *mut __Cr_optional_695cf<tuple_b38f, __optional_move_base_df00>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_3: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !opts.__Cr_to_bool_const_b2e93() || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_2) || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_3)) { __Cr_optional_695cf::<tuple_b38f, __optional_move_base_df00>::__Cr_new_nullopt_t_77985(nullopt) } else { __Cr_optional_695cf::<tuple_b38f, __optional_move_base_df00>::new_4ed3(&mut rt::scoped(tuple_b38f::new_47a4(*__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_3))).0) }
        };
    }
}

impl ParseWithDomainTuple_fac8_Lambda_call_4ebb_Lambda {
    #[inline]
    pub unsafe fn call_9943(
        ret: *mut __Cr_optional_695cf<tuple_1705, __optional_move_base_b5c6>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !opts.__Cr_to_bool_const_b2e93()
                || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(
                    opts_2,
                )
            {
                __Cr_optional_695cf::<tuple_1705, __optional_move_base_b5c6>::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                __Cr_optional_695cf::<tuple_1705, __optional_move_base_b5c6>::new_f50e(
                    &mut rt::scoped(tuple_1705::new_b71f(
                        *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                        __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                            opts_2,
                        ),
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
        ret: *mut __Cr_optional_695cf<tuple_292b, __optional_move_base_df65>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        opts_2: *mut __Cr_optional_695cf<tuple_CopyableAny_aefe, __optional_move_base_5ba3>,
        mut opts_3: __Cr_optional_15d95<i32>,
        mut opts_4: __Cr_optional_15d95<bool>,
    ) {
        *ret = {
            if !opts.__Cr_to_bool_const_b2e93()
                || (!__Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_to_bool_const_a5a8d(
                    opts_2,
                ) || (!opts_3.__Cr_to_bool_const_b2e93() || !opts_4.__Cr_to_bool_const_b2e93()))
            {
                __Cr_optional_695cf::<tuple_292b, __optional_move_base_df65>::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                __Cr_optional_695cf::<tuple_292b, __optional_move_base_df65>::new_2783(
                    &mut rt::scoped(tuple_292b::new_0ed9(
                        *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                        __Cr_optional_695cf::<tuple_CopyableAny_aefe, __optional_move_base_5ba3>::__Cr_op_deref_a3bed(
                            opts_2,
                        ),
                        __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts_3),
                        __Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_4),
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
        ret: *mut __Cr_optional_695cf<tuple_c20e, __optional_move_base_0b0c>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        opts_3: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_4: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        *ret = {
            if !opts.__Cr_to_bool_const_b2e93() || (!opts_2.__Cr_to_bool_const_b2e93() || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_3) || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_4))) { __Cr_optional_695cf::<tuple_c20e, __optional_move_base_0b0c>::__Cr_new_nullopt_t_77985(nullopt) } else { __Cr_optional_695cf::<tuple_c20e, __optional_move_base_0b0c>::new_491a(&mut rt::scoped(tuple_c20e::new_9103(*__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_3), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_4))).0) }
        };
    }
}

impl ParseWithDomainTuple_c5f8_Lambda_call_b112_Lambda {
    #[inline]
    pub unsafe fn call_f75b(
        ret: *mut __Cr_optional_695cf<tuple_8723, __optional_move_base_c03d>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<usize>,
        opts_4: *mut __Cr_optional_695cf<tuple_CopyableAny_7dda, __optional_move_base_20a9>,
        mut opts_5: optional_array_u8_16,
        mut opts_6: optional_array_u8_16,
        mut opts_7: optional_array_u8_16,
        mut opts_8: optional_array_u8_16,
        mut opts_9: optional_array_u8_16,
        mut opts_10: optional_array_u8_16,
        mut opts_11: __Cr_optional_15d95<i32>,
        mut opts_12: __Cr_optional_15d95<bool>,
    ) {
        {
            rt::temp!(t_1, tuple_8723);
            if !opts.__Cr_to_bool_const_b2e93() || (!opts_2.__Cr_to_bool_const_b2e93() || (!opts_3.__Cr_to_bool_const_b2e93() || (!__Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_to_bool_const_a816d(opts_4) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_5) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_6) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_7) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_8) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_9) || (!optional_array_u8_16::__Cr_to_bool_const_7821f(&raw const opts_10) || (!opts_11.__Cr_to_bool_const_b2e93() || !opts_12.__Cr_to_bool_const_b2e93())))))))))) {
                __Cr_optional_695cf::<tuple_8723, __optional_move_base_c03d>::ctor_nullopt_t(ret, nullopt);
            } else {
                tuple_8723::ctor_da39(t_1.p(), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_3), __Cr_optional_695cf::<tuple_CopyableAny_7dda, __optional_move_base_20a9>::__Cr_op_deref_1fa05(opts_4), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_5), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_6), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_7), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_8), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_9), optional_array_u8_16::__Cr_op_deref_de791(&raw mut opts_10), __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts_11), __Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_12));
                __Cr_optional_695cf::<tuple_8723, __optional_move_base_c03d>::ctor_5cfd(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_f58d_Lambda_call_64af_Lambda {
    #[inline]
    pub unsafe fn call_dc34(
        ret: *mut __Cr_optional_695cf<tuple_5abf, __optional_move_base_97d7>,
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<usize>,
        mut opts_4: __Cr_optional_15d95<usize>,
        opts_5: *mut __Cr_optional_695cf<
            tuple_CopyableAny_CopyableAny,
            __optional_move_base_tuple_CopyableAny_CopyableAny_0,
        >,
        mut opts_6: __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32>,
        mut opts_7: __Cr_optional_15d95<u8>,
        mut opts_8: __Cr_optional_15d95<i32>,
        mut opts_9: __Cr_optional_15d95<bool>,
    ) {
        *ret = {
            if !opts.__Cr_to_bool_const_b2e93() || (!opts_2.__Cr_to_bool_const_b2e93() || (!opts_3.__Cr_to_bool_const_b2e93() || (!opts_4.__Cr_to_bool_const_b2e93() || (!__Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_5) || (!__Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_to_bool_const_7821f(&raw const opts_6) || (!opts_7.__Cr_to_bool_const_b2e93() || (!opts_8.__Cr_to_bool_const_b2e93() || !opts_9.__Cr_to_bool_const_b2e93()))))))) { __Cr_optional_695cf::<tuple_5abf, __optional_move_base_97d7>::__Cr_new_nullopt_t_77985(nullopt) } else {
                __Cr_optional_695cf::<tuple_5abf, __optional_move_base_97d7>::new_873d(&mut rt::scoped(tuple_5abf::new_2ade(*__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_3), *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_4), __Cr_optional_695cf::<tuple_CopyableAny_CopyableAny, __optional_move_base_tuple_CopyableAny_CopyableAny_0>::__Cr_op_deref_a3bed(opts_5), __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_op_deref_de791(&raw mut opts_6), __Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_7), __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts_8), __Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_9))).0)
            }
        };
    }
}

impl ParseWithDomainTuple_9a57_Lambda_call_67cc_Lambda {
    #[inline]
    pub unsafe fn call_ddfc(
        this: *const Self,
        mut opts: __Cr_optional_15d95<usize>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<u8>,
        mut opts_4: __Cr_optional_15d95<u8>,
        mut opts_5: __Cr_optional_15d95<usize>,
        mut opts_6: __Cr_optional_15d95<usize>,
        mut opts_7: __Cr_optional_15d95<u8>,
        mut opts_8: __Cr_optional_15d95<u8>,
        mut opts_9: __Cr_optional_15d95<usize>,
        mut opts_10: __Cr_optional_15d95<u8>,
        mut opts_11: __Cr_optional_15d95<bool>,
        mut opts_12: __Cr_optional_15d95<usize>,
        mut opts_13: __Cr_optional_15d95<bool>,
    ) -> __Cr_optional_695cf<tuple_cefd, __optional_move_base_2b07> {
        if !opts.__Cr_to_bool_const_b2e93()
            || (!opts_2.__Cr_to_bool_const_b2e93()
                || (!opts_3.__Cr_to_bool_const_b2e93()
                    || (!opts_4.__Cr_to_bool_const_b2e93()
                        || (!opts_5.__Cr_to_bool_const_b2e93()
                            || (!opts_6.__Cr_to_bool_const_b2e93()
                                || (!opts_7.__Cr_to_bool_const_b2e93()
                                    || (!opts_8.__Cr_to_bool_const_b2e93()
                                        || (!opts_9.__Cr_to_bool_const_b2e93()
                                            || (!opts_10.__Cr_to_bool_const_b2e93()
                                                || (!opts_11.__Cr_to_bool_const_b2e93()
                                                    || (!opts_12.__Cr_to_bool_const_b2e93()
                                                        || !opts_13.__Cr_to_bool_const_b2e93())))))))))))
        {
            __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_new_T_389_cfb17(
                &mut tuple_cefd::new_3a82(
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_3),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_4),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_5),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_6),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_7),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_8),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_9),
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_10),
                    *__Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_11),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_12),
                    *__Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_13),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_InRangeImpl_i32_8f61_Lambda_call_6114_Lambda {
    #[inline]
    pub unsafe fn call_optional_i32_1865(
        this: *const Self,
        mut opts: __Cr_optional_15d95<i32>,
        mut opts_2: __Cr_optional_15d95<i32>,
        mut opts_3: optional_tuple_i32,
    ) -> __Cr_optional_695cf<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1> {
        if !opts.__Cr_to_bool_const_b2e93()
            || (!opts_2.__Cr_to_bool_const_b2e93() || !opts_3.__Cr_to_bool_const_d0cc5())
        {
            __Cr_optional_695cf::<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_i32_i32_tuple_i32, __optional_move_base_tuple_i32_i32_tuple_i32_1>::__Cr_new_T_389_979e9(tuple_i32_i32_tuple_i32::new_i32_i32_tuple_i32_0(*__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts), *__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut opts_2), *optional_tuple_i32::__Cr_op_deref_5f06d(&raw mut opts_3)))
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<MapImpl_fn_Domain_Value> {
    #[inline]
    pub unsafe fn call_optional_tuple_CopyableAny(
        ret: *mut optional_tuple_tuple_CopyableAny,
        this: *const Self,
        opts: *mut optional_tuple_CopyableAny,
    ) {
        *ret = {
            if !optional_tuple_CopyableAny::__Cr_to_bool_const_a5a8d(opts) {
                optional_tuple_tuple_CopyableAny::__Cr_new_nullopt_t_77985(nullopt)
            } else {
                optional_tuple_tuple_CopyableAny::new_tuple_tuple_CopyableAny_0(
                    &mut rt::scoped(__Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::new_tuple_CopyableAny_0(
                        optional_tuple_CopyableAny::__Cr_op_deref_a3bed(opts),
                    ))
                    .0,
                )
            }
        };
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<OneOfImpl_a0e3, ArbitraryImpl_bool> {
    #[inline]
    pub unsafe fn call_16c7(
        this: *const Self,
        mut opts: __Cr_optional_695cf<variant_1f78, __optional_move_base_712c>,
        mut opts_2: __Cr_optional_15d95<bool>,
    ) -> __Cr_optional_695cf<tuple_f893, __optional_move_base_8706> {
        if !__Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_to_bool_const_47481(&raw const opts)
            || !opts_2.__Cr_to_bool_const_b2e93()
        {
            __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_f893, __optional_move_base_8706>::__Cr_new_T_389_cfb17(
                &mut tuple_f893::new_f7bf(
                    __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_op_deref_0ee0b(&raw mut opts),
                    *__Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_2),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_40b7_Lambda_call_bbfd_Lambda {
    #[inline]
    pub unsafe fn call_237e(
        ret: *mut __Cr_optional_695cf<tuple_5bd2, __optional_move_base_c725>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<u8>,
        mut opts_4: __Cr_optional_695cf<tuple_225c, __optional_move_base_6f27>,
        opts_5: *mut __Cr_optional_695cf<list_db77, __optional_move_base_a606>,
    ) {
        {
            rt::temp!(t_1, tuple_5bd2);
            if !__Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_to_bool_const_a5a8d(opts) || (!opts_2.__Cr_to_bool_const_b2e93() || (!opts_3.__Cr_to_bool_const_b2e93() || (!__Cr_optional_695cf::<tuple_225c, __optional_move_base_6f27>::__Cr_to_bool_const_f2ef7(&raw const opts_4) || !__Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_to_bool_const_a5a8d(opts_5)))) {
                *ret = __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_5bd2::ctor_b4c0(t_1.p(), __Cr_optional_695cf::<list_tuple_u8_ElementOfImplCorpusType, __optional_move_base_ea11>::__Cr_op_deref_a3bed(opts), __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2), __Cr_optional_15d95::<u8>::__Cr_op_deref_cb595(&raw mut opts_3), __Cr_optional_695cf::<tuple_225c, __optional_move_base_6f27>::__Cr_op_deref_b3fa7(&raw mut opts_4), __Cr_optional_695cf::<list_db77, __optional_move_base_a606>::__Cr_op_deref_a3bed(opts_5));
                __Cr_optional_695cf::<tuple_5bd2, __optional_move_base_c725>::ctor_ec51(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_9d5f_Lambda_call_203c_Lambda {
    #[inline]
    pub unsafe fn call_464d(
        ret: *mut __Cr_optional_695cf<tuple_fff1, __optional_move_base_4f15>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_6dd3, __optional_move_base_193f>,
        opts_2: *mut __Cr_optional_695cf<
            list_ElementOfImplCorpusType,
            __optional_move_base_list_ElementOfImplCorpusType_0,
        >,
        opts_3: *mut __Cr_optional_695cf<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>,
    ) {
        {
            rt::temp!(t_1, tuple_fff1);
            if !__Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_to_bool_const_a5a8d(opts) || (!__Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_to_bool_const_a5a8d(opts_2) || !__Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_to_bool_const_a5a8d(opts_3)) {
                *ret = __Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_fff1::ctor_1bc7(t_1.p(), __Cr_optional_695cf::<list_6dd3, __optional_move_base_193f>::__Cr_op_deref_a3bed(opts), __Cr_optional_695cf::<list_ElementOfImplCorpusType, __optional_move_base_list_ElementOfImplCorpusType_0>::__Cr_op_deref_a3bed(opts_2), __Cr_optional_695cf::<list_tuple_ElementOfImplCorpusType_u8, __optional_move_base_a115>::__Cr_op_deref_a3bed(opts_3));
                __Cr_optional_695cf::<tuple_fff1, __optional_move_base_4f15>::ctor_c9a7(ret, t_1.live());
            }
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<SequenceContainerOfImpl_6df2> {
    #[inline]
    pub unsafe fn call_ac50(
        ret: *mut optional_c6bf,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_24c3, __optional_move_base_7014>,
    ) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_24c3>);
            if !__Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_to_bool_const_a5a8d(opts) {
                *ret = optional_c6bf::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                __Cr_tuple_39ed7::<list_24c3>::ctor_2413(
                    t_1.p(),
                    __Cr_optional_695cf::<list_24c3, __optional_move_base_7014>::__Cr_op_deref_a3bed(opts),
                );
                optional_c6bf::ctor_8551(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_080f_Lambda_call_72eb_Lambda {
    #[inline]
    pub unsafe fn call_62f9(
        ret: *mut __Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_c7b7, __optional_move_base_a676>,
        mut opts_2: __Cr_optional_15d95<usize>,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            if !__Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_to_bool_const_a5a8d(opts)
                || !opts_2.__Cr_to_bool_const_b2e93()
            {
                *ret = __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_7018::ctor_a2c6(
                    t_1.p(),
                    __Cr_optional_695cf::<list_c7b7, __optional_move_base_a676>::__Cr_op_deref_a3bed(opts),
                    __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                );
                __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::ctor_7b7e(ret, t_1.live());
            }
        }
    }
}

impl
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_a0849<
        SequenceContainerOfImpl_vector_ValType_dc8a,
        SequenceContainerOfImpl_vector_ValType_dc8a,
    >
{
    #[inline]
    pub unsafe fn call_0d06(
        ret: *mut __Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
        opts_2: *mut __Cr_optional_695cf<list_98dd, __optional_move_base_e6bd>,
    ) {
        {
            rt::temp!(t_1, tuple_4b37);
            if !__Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_to_bool_const_a5a8d(opts)
                || !__Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_to_bool_const_a5a8d(opts_2)
            {
                *ret = __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_4b37::ctor_7dac(
                    t_1.p(),
                    __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_op_deref_a3bed(opts),
                    __Cr_optional_695cf::<list_98dd, __optional_move_base_e6bd>::__Cr_op_deref_a3bed(opts_2),
                );
                __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::ctor_9a36(ret, t_1.live());
            }
        }
    }
}

impl ParseWithDomainTuple_78c5_Lambda_call_3452_Lambda {
    #[inline]
    pub unsafe fn call_725a(
        this: *const Self,
        mut opts: __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32>,
        mut opts_2: __Cr_optional_15d95<usize>,
        mut opts_3: __Cr_optional_15d95<usize>,
    ) -> __Cr_optional_695cf<tuple_7caf, __optional_move_base_1756> {
        if !__Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_to_bool_const_7821f(&raw const opts)
            || (!opts_2.__Cr_to_bool_const_b2e93() || !opts_3.__Cr_to_bool_const_b2e93())
        {
            __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_new_T_389_cfb17(
                &mut tuple_7caf::new_1c3c(
                    *__Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_op_deref_de791(&raw mut opts),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_2),
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut opts_3),
                ),
            )
        }
    }
}

impl ParseWithDomainTuple_73e0_Lambda_call_6c84_Lambda {
    #[inline]
    pub unsafe fn call_d335(
        ret: *mut __Cr_optional_695cf<tuple_d73d, __optional_move_base_0cf0>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        mut opts_2: __Cr_optional_15d95<bool>,
        mut opts_3: __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32>,
    ) {
        {
            rt::temp!(t_1, tuple_d73d);
            if !__Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_to_bool_const_a816d(opts)
                || (!opts_2.__Cr_to_bool_const_b2e93()
                    || !__Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_to_bool_const_7821f(
                        &raw const opts_3,
                    ))
            {
                *ret = __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_d73d::ctor_1d01(
                    t_1.p(),
                    __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_op_deref_1fa05(opts),
                    __Cr_optional_15d95::<bool>::__Cr_op_deref_cb595(&raw mut opts_2),
                    __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_op_deref_de791(&raw mut opts_3),
                );
                __Cr_optional_695cf::<tuple_d73d, __optional_move_base_0cf0>::ctor_682f(ret, t_1.live());
            }
        }
    }
}

impl internal_ParseWithDomainTuple_Lambda_call_Lambda_118_4e2fb<VariantOfImpl_8c94> {
    #[inline]
    pub unsafe fn call_ad59(
        this: *const Self,
        mut opts: __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76>,
    ) -> optional_a48c {
        if !__Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_to_bool_const_f2ef7(&raw const opts) {
            optional_a48c::__Cr_new_nullopt_t_5c5bd(nullopt)
        } else {
            optional_a48c::__Cr_new_T_389_cfb17(&mut __Cr_tuple_39ed7::<variant_09ab>::__Cr_new_T_617_09985(
                __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_op_deref_b3fa7(&raw mut opts),
            ))
        }
    }
}

impl<T: Copy>
    internal_ParseWithDomainTuple_Lambda_call_Lambda_118_7a351<
        InGrammarImpl_PatternNode,
        Domain<Flags<i32>>,
        Domain<__Cr_vector_a38e9<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut __Cr_optional_695cf<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>,
        this: *const Self,
        opts: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
        opts_2: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
        opts_3: *mut __Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>,
    ) {
        {
            rt::temp!(t_1, tuple_ASTNode_CopyableAny_CopyableAny);
            if !__Cr_optional_695cf::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_to_bool_const_a5a8d(opts) || (!__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_2) || !__Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_to_bool_const_a5a8d(opts_3)) {
                *ret = __Cr_optional_695cf::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::__Cr_new_nullopt_t_77985(nullopt);
            } else {
                tuple_ASTNode_CopyableAny_CopyableAny::ctor_ASTNode_a0e3(t_1.p(), __Cr_optional_695cf::<ASTNode, __optional_move_base_ASTNode_0>::__Cr_op_deref_a3bed(opts), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_2), __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(opts_3));
                __Cr_optional_695cf::<tuple_ASTNode_CopyableAny_CopyableAny, __optional_move_base_5783>::ctor_d845(ret, t_1.live());
            }
        }
    }
}

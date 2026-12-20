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
// From third_party/fuzztest/src/fuzztest/internal/domains/one_of_impl.h

use crate::lib::__optional::optional::optional_i32;
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::src::copies::lib::__optional::optional::{optional_Flag, optional_u32};
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__optional::optional::{
    __optional_storage_base_65c1, __optional_storage_base_9345, __optional_storage_base_99a1,
    __optional_storage_base_CopyableAny, __optional_storage_base_e2d3, __optional_storage_base_f747,
    __optional_storage_base_list_tuple_i8, __optional_storage_base_tuple_list_CopyableAny,
    __optional_storage_base_vector_u16, __optional_storage_base_vector_u8, optional_13db, optional_1494, optional_2439,
    optional_2e7d, optional_33b6, optional_41ab, optional_4c16, optional_501c, optional_581d, optional_6cb5,
    optional_720b, optional_81f6, optional_CopyableAny, optional_ElementOfImplCorpusType, optional_a48c, optional_a58a,
    optional_b333, optional_dc40, optional_i8, optional_list_tuple_i8, optional_tuple_list_CopyableAny,
    optional_variant_Flag_Flag, optional_vector_u16, optional_vector_u8,
};
use crate::test_::unittests::copies::lib::__utility::in_place::{
    in_place_index_0_, in_place_index_1_, in_place_index_2_, in_place_index_3_,
};
use crate::test_::unittests::copies::lib::list::{list_ff33, list_tuple_i8};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_0147, get_0_02d5, get_0_0957, get_0_3f3c, get_0_4746, get_0_4789, get_0_6ab7, get_0_6b95, get_0_6cd7,
    get_0_6dc3, get_0_7089, get_0_7ce6, get_0_7ebf, get_0_Domain_Value_5c01, get_0_Domain_Value_63b8,
    get_0_Domain_Value_9943, get_0_Domain_Value_b2b0, get_0_InRangeImpl_i8_7e27, get_0_InRangeImpl_i8_b1a3, get_0_a9dc,
    get_0_b40b, get_0_e590, get_1_3ebc, get_1_42f5, get_1_479c, get_1_4801, get_1_567b, get_1_5f6e, get_1_6a0f,
    get_1_73ea, get_1_Domain_Value_022c, get_1_Domain_Value_66cb, get_1_Domain_Value_a829, get_1_Domain_Value_d1a0,
    get_1_InRangeImpl_i8_510f, get_1_InRangeImpl_i8_e73b, get_1_a27b, get_1_a873, get_1_abaa, get_1_b1f6, get_1_c3d3,
    get_1_e4cc, get_1_e790, get_1_fee1, get_2_21da, get_2_221d, get_2_3689, get_2_9b1a, get_2_9dac,
    get_2_Domain_Value_45b6, get_2_Domain_Value_4779, get_2_Domain_Value_ee18, get_2_Domain_Value_eee4, get_2_b233,
    get_3_3047, get_3_461a, get_3_6ebc, get_3_Domain_Value_3fed, get_3_Domain_Value_84ce, get_3_b284, tuple_0142,
    tuple_03e4, tuple_043d, tuple_28e7, tuple_3512, tuple_7018, tuple_8f7e, tuple_Domain_Value_6703,
    tuple_Domain_Value_85b8, tuple_InRangeImpl_i8_ElementOfImpl_i8, tuple_e332, tuple_ea4e, tuple_list_CopyableAny,
    tuple_list_tuple_string_CopyableAny,
};
use crate::test_::unittests::copies::lib::variant::{
    get_0_56a9, get_0_6e70, get_0_86fa, get_0_CopyableAny_7171, get_0_CopyableAny_9bd5, get_0_CopyableAny_d3b7,
    get_0_CopyableAny_fa7a, get_0_ElementOfImplCorpusType_i32, get_0_ElementOfImplCorpusType_i32_1378,
    get_0_ElementOfImplCorpusType_u32, get_0_ElementOfImplCorpusType_u32_1378, get_0_Flag_Flag, get_0_Flag_Flag_1378,
    get_0_a0e4, get_0_a7ee, get_0_c861, get_0_d487, get_0_dfc6, get_0_e767, get_0_ebba,
    get_0_i8_ElementOfImplCorpusType, get_0_i8_ElementOfImplCorpusType_1378, get_1_090c, get_1_1a8c, get_1_29e2,
    get_1_3809, get_1_5438, get_1_8d26, get_1_9aae, get_1_CopyableAny_26f6, get_1_CopyableAny_5b2f,
    get_1_CopyableAny_c1b4, get_1_CopyableAny_e6b4, get_1_ElementOfImplCorpusType_i32,
    get_1_ElementOfImplCorpusType_i32_1378, get_1_ElementOfImplCorpusType_u32, get_1_ElementOfImplCorpusType_u32_1378,
    get_1_Flag_Flag, get_1_Flag_Flag_1378, get_1_a522, get_1_cbca, get_1_e70a, get_1_i8_ElementOfImplCorpusType,
    get_1_i8_ElementOfImplCorpusType_1378, get_2_21bd, get_2_9abc, get_2_9d0d, get_2_CopyableAny_04f2,
    get_2_CopyableAny_60b2, get_2_CopyableAny_8738, get_2_CopyableAny_8d9b, get_2_a849, get_2_b3b2, get_2_e205,
    get_3_019c, get_3_3fce, get_3_4e45, get_3_CopyableAny_0ef2, get_3_CopyableAny_505c, get_3_fd47, variant_1f78,
    variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_ElementOfImplCorpusType_i32,
    variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImpl_RecursionGroup_1_5817;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl_Flag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_0466, ContainerOfImplBase_128c, ContainerOfImplBase_4c38, ContainerOfImplBase_911b,
    ContainerOfImplBase_c3e7, ContainerOfImplBase_d4a7, SequenceContainerOfImplBase_03ff,
    SequenceContainerOfImplBase_311b, SequenceContainerOfImplBase_4f32, SequenceContainerOfImplBase_5552,
    SequenceContainerOfImplBase_83d6, SequenceContainerOfImplBase_d233,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16, SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77, SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_8317, SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_1128, DomainBase_20f1, DomainBase_35d0, DomainBase_37e8, DomainBase_4bd9, DomainBase_5e44,
    DomainBase_9140, DomainBase_9b20, DomainBase_ArbitraryImpl_i32_i32, DomainBase_InRangeImpl_i8_i8,
    DomainBase_InRangeImpl_u32_u32, DomainBase_b357, DomainBase_bd3e, DomainBase_e16f, DomainBase_e4a2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_FuzzExtMulPairwiseTree, ElementOfImpl_i32, ElementOfImpl_i8, ElementOfImpl_u32,
    ElementOfImpl_vector_u16, ElementOfImpl_vector_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{InRangeImpl_i8, InRangeImpl_u32};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_5faa, MapImpl_Lambda_e246, MapImpl_Lambda_e38c, MapImpl_fn_9d1d, MapImpl_fn_fb3d,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariant_4665, ParseWithDomainVariant_Domain_Value_6730, ParseWithDomainVariant_Domain_Value_eef8,
    ParseWithDomainVariant_InRangeImpl_i8_b8e5, ParseWithDomainVariant_a200, ParseWithDomainVariant_b285,
    ParseWithDomainVariant_b970, ParseWithDomainVariant_c32d, ParseWithDomainVariant_c614, ParseWithDomainVariant_dffd,
    ParseWithDomainVariant_f6e0, SerializeWithDomainVariant_3f0b, SerializeWithDomainVariant_903d,
    SerializeWithDomainVariant_99d0, SerializeWithDomainVariant_9db2, SerializeWithDomainVariant_9de9,
    SerializeWithDomainVariant_Domain_Value_3917, SerializeWithDomainVariant_Domain_Value_8e85,
    SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8, SerializeWithDomainVariant_e524,
    SerializeWithDomainVariant_e74e, SerializeWithDomainVariant_e9c3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_ApplyIndex_2_Lambda_Lambda_54_02305, internal_ApplyIndex_2_Lambda_Lambda_54_2323e,
    internal_ApplyIndex_2_Lambda_Lambda_54_7a0b1, internal_ApplyIndex_2_Lambda_Lambda_54_c7fd8,
    internal_ApplyIndex_2_Lambda_Lambda_54_f1e6c, internal_ApplyIndex_2_Lambda_Lambda_54_f86ca,
    internal_ApplyIndex_3_Lambda_Lambda_54_72b05, internal_ApplyIndex_3_Lambda_Lambda_54_b9362,
    internal_ApplyIndex_4_Lambda_Lambda_54_01a54, internal_ApplyIndex_4_Lambda_Lambda_54_63631,
    internal_ApplyIndex_4_Lambda_Lambda_54_78dfc, internal_Switch_2_Lambda_usize_Lambda_63_069d0,
    internal_Switch_2_Lambda_usize_Lambda_63_08086, internal_Switch_2_Lambda_usize_Lambda_63_0a622,
    internal_Switch_2_Lambda_usize_Lambda_63_0a6de, internal_Switch_2_Lambda_usize_Lambda_63_19028,
    internal_Switch_2_Lambda_usize_Lambda_63_23042, internal_Switch_2_Lambda_usize_Lambda_63_2fefe,
    internal_Switch_2_Lambda_usize_Lambda_63_3a787, internal_Switch_2_Lambda_usize_Lambda_63_3f982,
    internal_Switch_2_Lambda_usize_Lambda_63_567f4, internal_Switch_2_Lambda_usize_Lambda_63_59789,
    internal_Switch_2_Lambda_usize_Lambda_63_5d821, internal_Switch_2_Lambda_usize_Lambda_63_62477,
    internal_Switch_2_Lambda_usize_Lambda_63_76bdf, internal_Switch_2_Lambda_usize_Lambda_63_85dea,
    internal_Switch_2_Lambda_usize_Lambda_63_8ca12, internal_Switch_2_Lambda_usize_Lambda_63_986ca,
    internal_Switch_2_Lambda_usize_Lambda_63_98d04, internal_Switch_2_Lambda_usize_Lambda_63_9a049,
    internal_Switch_2_Lambda_usize_Lambda_63_a00c3, internal_Switch_2_Lambda_usize_Lambda_63_a681f,
    internal_Switch_2_Lambda_usize_Lambda_63_a76e9, internal_Switch_2_Lambda_usize_Lambda_63_bd37b,
    internal_Switch_2_Lambda_usize_Lambda_63_c3331, internal_Switch_2_Lambda_usize_Lambda_63_cc8f8,
    internal_Switch_2_Lambda_usize_Lambda_63_d69c3, internal_Switch_2_Lambda_usize_Lambda_63_ea024,
    internal_Switch_2_Lambda_usize_Lambda_63_eaf54, internal_Switch_2_Lambda_usize_Lambda_63_f1024,
    internal_Switch_2_Lambda_usize_Lambda_63_ff805, internal_Switch_3_Lambda_usize_Lambda_63_1892b,
    internal_Switch_3_Lambda_usize_Lambda_63_29220, internal_Switch_3_Lambda_usize_Lambda_63_2f7fd,
    internal_Switch_3_Lambda_usize_Lambda_63_5ab69, internal_Switch_3_Lambda_usize_Lambda_63_801f7,
    internal_Switch_3_Lambda_usize_Lambda_63_8b687, internal_Switch_3_Lambda_usize_Lambda_63_c7254,
    internal_Switch_3_Lambda_usize_Lambda_63_d2a26, internal_Switch_3_Lambda_usize_Lambda_63_dd397,
    internal_Switch_3_Lambda_usize_Lambda_63_e075c, internal_Switch_4_Lambda_usize_Lambda_63_06951,
    internal_Switch_4_Lambda_usize_Lambda_63_1de6c, internal_Switch_4_Lambda_usize_Lambda_63_210ab,
    internal_Switch_4_Lambda_usize_Lambda_63_26d07, internal_Switch_4_Lambda_usize_Lambda_63_38011,
    internal_Switch_4_Lambda_usize_Lambda_63_66ab6, internal_Switch_4_Lambda_usize_Lambda_63_7393a,
    internal_Switch_4_Lambda_usize_Lambda_63_769cd, internal_Switch_4_Lambda_usize_Lambda_63_85ea7,
    internal_Switch_4_Lambda_usize_Lambda_63_d5e49, internal_Switch_4_Lambda_usize_Lambda_63_d76ae,
    internal_Switch_4_Lambda_usize_Lambda_63_e2417, internal_Switch_4_Lambda_usize_Lambda_63_e2903,
    internal_Switch_4_Lambda_usize_Lambda_63_f00e8, internal_Switch_4_Lambda_usize_Lambda_63_f07fa,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    VariantPrinter_13de, VariantPrinter_1b4b, VariantPrinter_250b, VariantPrinter_Domain_Value_ad88,
    VariantPrinter_Domain_Value_c3ea, VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8, VariantPrinter_a002,
    VariantPrinter_b0fb, VariantPrinter_c13d, VariantPrinter_e039, VariantPrinter_f640,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e {
    pub base: DomainBase_5e44,
    pub domains_: tuple_Domain_Value_85b8,
}

impl rt::Destroy for OneOfImpl_Domain_Value_566e {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_Domain_Value_566e) { OneOfImpl_Domain_Value_566e::dtor(this) }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_566e_ref_51729(this: *mut Self, p1: *const Self) {
        DomainBase_5e44::ctor(this as *mut DomainBase_5e44, p1 as *const DomainBase_5e44);
        tuple_Domain_Value_85b8::__Cr_ctor_tuple_Domain_Value_85b8_ref_4e3e1(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_566e_ref_1f4b6(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5e44) = DomainBase_5e44::new_DomainBase_5e44_ref(p1 as *mut DomainBase_5e44);
        tuple_Domain_Value_85b8::__Cr_ctor_tuple_Domain_Value_85b8_ref_4735c(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_Domain_Value_85b8::dtor(&raw mut (*this).domains_);
        DomainBase_5e44::dtor(this as *mut DomainBase_5e44);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3 {
    pub base: DomainBase_bd3e,
    pub domains_: tuple_Domain_Value_6703,
}

impl rt::Destroy for OneOfImpl_Domain_Value_48b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_Domain_Value_48b3) { OneOfImpl_Domain_Value_48b3::dtor(this) }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_48b3_ref_1f672(this: *mut Self, p1: *const Self) {
        DomainBase_bd3e::ctor(this as *mut DomainBase_bd3e, p1 as *const DomainBase_bd3e);
        tuple_Domain_Value_6703::__Cr_ctor_tuple_Domain_Value_6703_ref_9b9df(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_48b3_ref_f2bbe(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_bd3e) = DomainBase_bd3e::new_DomainBase_bd3e_ref(p1 as *mut DomainBase_bd3e);
        tuple_Domain_Value_6703::__Cr_ctor_tuple_Domain_Value_6703_ref_c1443(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_Domain_Value_6703::dtor(&raw mut (*this).domains_);
        DomainBase_bd3e::dtor(this as *mut DomainBase_bd3e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399 {
    pub base: DomainBase_9140,
    pub domains_: tuple_3512,
}

impl rt::Destroy for OneOfImpl_8399 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_8399) { OneOfImpl_8399::dtor(this) }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_8399_ref_e181f(this: *mut Self, p1: *const Self) {
        DomainBase_9140::ctor(this as *mut DomainBase_9140, p1 as *const DomainBase_9140);
        tuple_3512::__Cr_ctor_tuple_3512_ref_c33a2(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_8399_ref_11e0f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9140) = DomainBase_9140::new_DomainBase_9140_ref(p1 as *mut DomainBase_9140);
        tuple_3512::__Cr_ctor_tuple_3512_ref_668da(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_3512::dtor(&raw mut (*this).domains_);
        DomainBase_9140::dtor(this as *mut DomainBase_9140);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7 {
    pub base: DomainBase_9b20,
    pub domains_: tuple_0142,
}

impl rt::Destroy for OneOfImpl_9ab7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_9ab7) { OneOfImpl_9ab7::dtor(this) }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9ab7_ref_faf07(this: *mut Self, p1: *const Self) {
        DomainBase_9b20::ctor(this as *mut DomainBase_9b20, p1 as *const DomainBase_9b20);
        tuple_0142::__Cr_ctor_tuple_0142_ref_b03bc(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9ab7_ref_9813f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9b20) = DomainBase_9b20::new_DomainBase_9b20_ref(p1 as *mut DomainBase_9b20);
        tuple_0142::__Cr_ctor_tuple_0142_ref_a3ac3(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_0142::dtor(&raw mut (*this).domains_);
        DomainBase_9b20::dtor(this as *mut DomainBase_9b20);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538 {
    pub base: DomainBase_20f1,
    pub domains_: tuple_043d,
}

impl rt::Destroy for OneOfImpl_2538 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_2538) { OneOfImpl_2538::dtor(this) }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2538_ref_6d7c1(this: *mut Self, p1: *const Self) {
        DomainBase_20f1::ctor(this as *mut DomainBase_20f1, p1 as *const DomainBase_20f1);
        tuple_043d::__Cr_ctor_tuple_043d_ref_afc06(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2538_ref_a9894(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_20f1) = DomainBase_20f1::new_DomainBase_20f1_ref(p1 as *mut DomainBase_20f1);
        tuple_043d::__Cr_ctor_tuple_043d_ref_123ff(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_043d::dtor(&raw mut (*this).domains_);
        DomainBase_20f1::dtor(this as *mut DomainBase_20f1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48 {
    pub base: DomainBase_35d0,
    pub domains_: tuple_28e7,
}

impl rt::Destroy for OneOfImpl_9a48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_9a48) { OneOfImpl_9a48::dtor(this) }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9a48_ref_a3154(this: *mut Self, p1: *const Self) {
        DomainBase_35d0::ctor(this as *mut DomainBase_35d0, p1 as *const DomainBase_35d0);
        tuple_28e7::__Cr_ctor_tuple_28e7_ref_35d78(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9a48_ref_dc1c8(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_35d0) = DomainBase_35d0::new_DomainBase_35d0_ref(p1 as *mut DomainBase_35d0);
        tuple_28e7::__Cr_ctor_tuple_28e7_ref_2359b(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_28e7::dtor(&raw mut (*this).domains_);
        DomainBase_35d0::dtor(this as *mut DomainBase_35d0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674 {
    pub base: DomainBase_e16f,
    pub domains_: tuple_e332,
}

impl rt::Destroy for OneOfImpl_2674 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_2674) { OneOfImpl_2674::dtor(this) }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2674_ref_b8af8(this: *mut Self, p1: *const Self) {
        DomainBase_e16f::ctor(this as *mut DomainBase_e16f, p1 as *const DomainBase_e16f);
        tuple_e332::__Cr_ctor_tuple_e332_ref_97087(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2674_ref_0e81a(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e16f) = DomainBase_e16f::new_DomainBase_e16f_ref(p1 as *mut DomainBase_e16f);
        tuple_e332::__Cr_ctor_tuple_e332_ref_f0a88(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_e332::dtor(&raw mut (*this).domains_);
        DomainBase_e16f::dtor(this as *mut DomainBase_e16f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd {
    pub base: DomainBase_4bd9,
    pub domains_: tuple_03e4,
}

impl rt::Destroy for OneOfImpl_bebd {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_bebd) { OneOfImpl_bebd::dtor(this) }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_bebd_ref_dd6e4(this: *mut Self, p1: *const Self) {
        DomainBase_4bd9::ctor(this as *mut DomainBase_4bd9, p1 as *const DomainBase_4bd9);
        tuple_03e4::__Cr_ctor_tuple_03e4_ref_7d08a(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_bebd_ref_5875b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4bd9) = DomainBase_4bd9::new_DomainBase_4bd9_ref(p1 as *mut DomainBase_4bd9);
        tuple_03e4::__Cr_ctor_tuple_03e4_ref_172bd(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_03e4::dtor(&raw mut (*this).domains_);
        DomainBase_4bd9::dtor(this as *mut DomainBase_4bd9);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26 {
    pub base: DomainBase_37e8,
    pub domains_: tuple_8f7e,
}

impl rt::Destroy for OneOfImpl_9f26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_9f26) { OneOfImpl_9f26::dtor(this) }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9f26_ref_76ed3(this: *mut Self, p1: *const Self) {
        DomainBase_37e8::ctor(this as *mut DomainBase_37e8, p1 as *const DomainBase_37e8);
        tuple_8f7e::__Cr_ctor_tuple_8f7e_ref_0fa97(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9f26_ref_56dfa(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_37e8) = DomainBase_37e8::new_DomainBase_37e8_ref(p1 as *mut DomainBase_37e8);
        tuple_8f7e::__Cr_ctor_tuple_8f7e_ref_19106(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_8f7e::dtor(&raw mut (*this).domains_);
        DomainBase_37e8::dtor(this as *mut DomainBase_37e8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    pub base: DomainBase_b357,
    pub domains_: tuple_InRangeImpl_i8_ElementOfImpl_i8,
}

impl rt::Destroy for OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8) {
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::dtor(this)
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_5c407(this: *mut Self, p1: *const Self) {
        DomainBase_b357::ctor(this as *mut DomainBase_b357, p1 as *const DomainBase_b357);
        tuple_InRangeImpl_i8_ElementOfImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ElementOfImpl_i8_ref_48663(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_76211(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b357) = DomainBase_b357::new_DomainBase_b357_ref(p1 as *mut DomainBase_b357);
        tuple_InRangeImpl_i8_ElementOfImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ElementOfImpl_i8_ref_145f3(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_InRangeImpl_i8_ElementOfImpl_i8::dtor(&raw mut (*this).domains_);
        DomainBase_b357::dtor(this as *mut DomainBase_b357);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3 {
    pub base: DomainBase_e4a2,
    pub domains_: tuple_ea4e,
}

impl rt::Destroy for OneOfImpl_a0e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_a0e3) { OneOfImpl_a0e3::dtor(this) }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_a0e3_ref_a0537(this: *mut Self, p1: *const Self) {
        DomainBase_e4a2::ctor(this as *mut DomainBase_e4a2, p1 as *const DomainBase_e4a2);
        tuple_ea4e::__Cr_ctor_tuple_ea4e_ref_6725a(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_a0e3_ref_2726b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e4a2) = DomainBase_e4a2::new_DomainBase_e4a2_ref(p1 as *mut DomainBase_e4a2);
        tuple_ea4e::__Cr_ctor_tuple_ea4e_ref_85908(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_ea4e::dtor(&raw mut (*this).domains_);
        DomainBase_e4a2::dtor(this as *mut DomainBase_e4a2);
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn ctor_Domain_Value(
        this: *mut Self,
        domains: *mut Domain_Value,
        domains_2: *mut Domain_Value,
        domains_3: *mut Domain_Value,
        domains_4: *mut Domain_Value,
    ) {
        *(this as *mut DomainBase_5e44) = DomainBase_5e44::new();
        tuple_Domain_Value_85b8::ctor_Domain_Value_734a(
            &raw mut (*this).domains_,
            domains,
            domains_2,
            domains_3,
            domains_4,
        );
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn ctor_Domain_Value(
        this: *mut Self,
        domains: *mut Domain_Value,
        domains_2: *mut MapImpl_fn_fb3d,
        domains_3: *mut MapImpl_fn_9d1d,
    ) {
        *(this as *mut DomainBase_bd3e) = DomainBase_bd3e::new();
        tuple_Domain_Value_6703::ctor_Domain_Value_1670(&raw mut (*this).domains_, domains, domains_2, domains_3);
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_RecursionGroup_1_5817(
        this: *mut Self,
        domains: *mut AggregateOfImpl_RecursionGroup_1_5817,
        domains_2: *mut AggregateOfImpl_RecursionGroup_1_5817,
    ) {
        *(this as *mut DomainBase_9140) = DomainBase_9140::new();
        tuple_3512::ctor_10ed(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn ctor_BitFlagCombinationOfImpl_Flag(
        this: *mut Self,
        domains: *mut BitFlagCombinationOfImpl_Flag,
        domains_2: *mut BitFlagCombinationOfImpl_Flag,
    ) {
        *(this as *mut DomainBase_9b20) = DomainBase_9b20::new();
        tuple_0142::ctor_0263(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i32(
        this: *mut Self,
        domains: *mut ElementOfImpl_i32,
        domains_2: *mut ArbitraryImpl_i32,
    ) {
        *(this as *mut DomainBase_20f1) = DomainBase_20f1::new();
        tuple_043d::ctor_c2cb(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u8(
        this: *mut Self,
        domains: *mut ElementOfImpl_vector_u8,
        domains_2: *mut SequenceContainerOfImpl_vector_u8_8317,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_7bbb,
        domains_4: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ) {
        *(this as *mut DomainBase_35d0) = DomainBase_35d0::new();
        tuple_28e7::ctor_1564(&raw mut (*this).domains_, domains, domains_2, domains_3, domains_4);
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u16(
        this: *mut Self,
        domains: *mut ElementOfImpl_vector_u16,
        domains_2: *mut SequenceContainerOfImpl_vector_u16_fa3a,
        domains_3: *mut SequenceContainerOfImpl_vector_u16_fd77,
        domains_4: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    ) {
        *(this as *mut DomainBase_e16f) = DomainBase_e16f::new();
        tuple_e332::ctor_28ce(&raw mut (*this).domains_, domains, domains_2, domains_3, domains_4);
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_u32(
        this: *mut Self,
        domains: *mut ElementOfImpl_u32,
        domains_2: *mut InRangeImpl_u32,
    ) {
        *(this as *mut DomainBase_4bd9) = DomainBase_4bd9::new();
        tuple_03e4::ctor_ad2e(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn ctor_ElementOfImpl_FuzzExtMulPairwiseTree(
        this: *mut Self,
        domains: *mut ElementOfImpl_FuzzExtMulPairwiseTree,
        domains_2: *mut ElementOfImpl_FuzzExtMulPairwiseTree,
        domains_3: *mut MapImpl_Lambda_e246,
    ) {
        *(this as *mut DomainBase_37e8) = DomainBase_37e8::new();
        tuple_8f7e::ctor_3369(&raw mut (*this).domains_, domains, domains_2, domains_3);
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ctor_InRangeImpl_i8(this: *mut Self, domains: *mut InRangeImpl_i8, domains_2: *mut ElementOfImpl_i8) {
        *(this as *mut DomainBase_b357) = DomainBase_b357::new();
        tuple_InRangeImpl_i8_ElementOfImpl_i8::ctor_InRangeImpl_i8_5542(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_5faa(
        this: *mut Self,
        domains: *mut MapImpl_Lambda_5faa,
        domains_2: *mut MapImpl_Lambda_e38c,
    ) {
        *(this as *mut DomainBase_e4a2) = DomainBase_e4a2::new();
        tuple_ea4e::ctor_cdd6(&raw mut (*this).domains_, domains, domains_2);
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_CopyableAny_dc04, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_501c);
            DomainBase_5e44::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_5e44, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_501c::to_bool(&raw const seed) {
                variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(
                    ret,
                    optional_501c::__Cr_op_deref_1398e(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_e2903(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_Domain_Value_566e_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_CopyableAny_f486, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_6cb5);
            DomainBase_bd3e::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_bd3e, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_6cb5::to_bool(&raw const seed) {
                variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(
                    ret,
                    optional_6cb5::__Cr_op_deref_35f1b(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_3_Lambda_usize_Lambda_63_e075c(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_Domain_Value_48b3_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_37e9, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2e7d);
            DomainBase_9140::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_9140, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2e7d::to_bool(&raw const seed) {
                variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(ret, optional_2e7d::__Cr_op_deref_44aac(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_9a049(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_8399_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_Flag_Flag {
        let mut seed = DomainBase_9b20::MaybeGetRandomSeed(this as *mut DomainBase_9b20, prng);
        if seed.to_bool() {
            return *optional_variant_Flag_Flag::__Cr_op_deref_5a3fb(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_8ca12(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_9ab7_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_ElementOfImplCorpusType_i32 {
        let mut seed = DomainBase_20f1::MaybeGetRandomSeed(this as *mut DomainBase_20f1, prng);
        if optional_a58a::to_bool(&raw const seed) {
            return *optional_a58a::__Cr_op_deref_8880f(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_f1024(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_2538_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_d3fa, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_4c16);
            DomainBase_35d0::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_35d0, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_4c16::to_bool(&raw const seed) {
                variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(ret, optional_4c16::__Cr_op_deref_01273(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_66ab6(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_9a48_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_e1d0, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_81f6);
            DomainBase_e16f::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e16f, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_81f6::to_bool(&raw const seed) {
                variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(ret, optional_81f6::__Cr_op_deref_16a0e(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_e2417(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_2674_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_ElementOfImplCorpusType_u32 {
        let mut seed = DomainBase_4bd9::MaybeGetRandomSeed(this as *mut DomainBase_4bd9, prng);
        if optional_b333::to_bool(&raw const seed) {
            return *optional_b333::__Cr_op_deref_443a6(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_62477(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_bebd_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_ede0 {
        let mut seed = DomainBase_37e8::MaybeGetRandomSeed(this as *mut DomainBase_37e8, prng);
        if optional_41ab::to_bool(&raw const seed) {
            return *optional_41ab::__Cr_op_deref_5c314(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_3_Lambda_usize_Lambda_63_29220(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_9f26_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_i8_ElementOfImplCorpusType {
        let mut seed = DomainBase_b357::MaybeGetRandomSeed(this as *mut DomainBase_b357, prng);
        if optional_1494::to_bool(&raw const seed) {
            return *optional_1494::__Cr_op_deref_29bc8(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_eaf54(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_1f78 {
        let mut seed = DomainBase_e4a2::MaybeGetRandomSeed(this as *mut DomainBase_e4a2, prng);
        if optional_2439::to_bool(&raw const seed) {
            return *optional_2439::__Cr_op_deref_5dd54(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_986ca(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, Self::kNumDomains),
            OneOfImpl_a0e3_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_Init_Lambda {
    pub this_: *mut OneOfImpl_2538,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_Init_Lambda {
    pub this_: *mut OneOfImpl_2674,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_Init_Lambda {
    pub this_: *mut OneOfImpl_8399,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_Init_Lambda {
    pub this_: *mut OneOfImpl_9f26,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_Init_Lambda {
    pub this_: *mut OneOfImpl_9ab7,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_Init_Lambda {
    pub this_: *mut OneOfImpl_Domain_Value_48b3,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda {
    pub this_: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_Init_Lambda {
    pub this_: *mut OneOfImpl_bebd,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_Init_Lambda {
    pub this_: *mut OneOfImpl_Domain_Value_566e,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_Init_Lambda {
    pub this_: *mut OneOfImpl_9a48,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_Init_Lambda {
    pub this_: *mut OneOfImpl_a0e3,
    pub prng: *mut BitGenRef,
}

impl OneOfImpl_Domain_Value_566e_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(in_place_index_0, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(in_place_index_1, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(in_place_index_2, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_Domain_Value_48b3_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain_Value::Init(t_1.p(), get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(in_place_index_0, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, tuple_list_CopyableAny);
            MapImpl_fn_fb3d::Init(t_1.p(), get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_f486::ctor_1_a546(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, tuple_list_tuple_string_CopyableAny);
            MapImpl_fn_9d1d::Init(t_1.p(), get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_), *(*this).prng);
            variant_CopyableAny_f486::ctor_2_88f0(ret, in_place_index_2, t_1.live());
        }
    }
}

impl OneOfImpl_8399_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_37e9,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            AggregateOfImpl_RecursionGroup_1_5817::Init(
                t_1.p(),
                get_0_a9dc(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_37e9::ctor_0_a8bc(ret, in_place_index_0, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_37e9,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            AggregateOfImpl_RecursionGroup_1_5817::Init(
                t_1.p(),
                get_1_567b(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_37e9::ctor_1_74df(ret, in_place_index_1, t_1.live());
        }
    }
}

impl OneOfImpl_9ab7_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> variant_Flag_Flag {
        variant_Flag_Flag::new_0_Flag_i32_Flag_0(
            in_place_index_0,
            BitFlagCombinationOfImpl_Flag::Init(get_0_4789(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> variant_Flag_Flag {
        variant_Flag_Flag::new_1_Flag_i32_Flag_0(
            in_place_index_1,
            BitFlagCombinationOfImpl_Flag::Init(get_1_4801(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_2538_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_ElementOfImplCorpusType_i32 {
        variant_ElementOfImplCorpusType_i32::new_0_2c05(
            in_place_index_0,
            ElementOfImpl_i32::Init(get_0_6b95(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_ElementOfImplCorpusType_i32 {
        variant_ElementOfImplCorpusType_i32::new_1_i32_i32_i32_0(
            in_place_index_1,
            ArbitraryImpl_i32::Init(get_1_5f6e(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_9a48_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        *ret = variant_d3fa::new_0_e1ed(
            in_place_index_0,
            ElementOfImpl_vector_u8::Init(get_0_b40b(&raw mut (*(*this).this_).domains_), *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, list_ff33);
            SequenceContainerOfImplBase_83d6::Init(
                t_1.p(),
                get_1_a873(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_83d6,
                *(*this).prng,
            );
            variant_d3fa::ctor_1_5ce8(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, list_tuple_i8);
            SequenceContainerOfImplBase_03ff::Init(
                t_1.p(),
                get_2_9b1a(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_03ff,
                *(*this).prng,
            );
            variant_d3fa::ctor_2_list_tuple_i8_98f7(ret, in_place_index_2, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        *ret = {
            rt::temp!(t_1, vector_u8);
            SequenceContainerOfImplBase_d233::Init(
                t_1.p(),
                get_3_b284(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_d233,
                *(*this).prng,
            );
            variant_d3fa::new_3_vector_u8_i32_vector_u8_0(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_2674_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        *ret = variant_e1d0::new_0_c4e1(
            in_place_index_0,
            ElementOfImpl_vector_u16::Init(get_0_7ebf(&raw mut (*(*this).this_).domains_), *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, list_ff33);
            SequenceContainerOfImplBase_4f32::Init(
                t_1.p(),
                get_1_42f5(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_4f32,
                *(*this).prng,
            );
            variant_e1d0::ctor_1_798f(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        {
            rt::temp!(t_1, list_tuple_i8);
            SequenceContainerOfImplBase_5552::Init(
                t_1.p(),
                get_2_221d(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_5552,
                *(*this).prng,
            );
            variant_e1d0::ctor_2_list_tuple_i8_51ac(ret, in_place_index_2, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        *ret = {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            SequenceContainerOfImplBase_311b::Init(
                t_1.p(),
                get_3_3047(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_311b,
                *(*this).prng,
            );
            variant_e1d0::new_3_vector_u16_i32_vector_u16_0(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_bebd_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_0_22aa(
            in_place_index_0,
            ElementOfImpl_u32::Init(get_0_7ce6(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(
            in_place_index_1,
            InRangeImpl_u32::Init(get_1_abaa(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_9f26_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> variant_ede0 {
        variant_ede0::new_0_6369(
            in_place_index_0,
            ElementOfImpl_FuzzExtMulPairwiseTree::Init(get_0_e590(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> variant_ede0 {
        variant_ede0::new_1_7d6d(
            in_place_index_1,
            ElementOfImpl_FuzzExtMulPairwiseTree::Init(get_1_fee1(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> variant_ede0 {
        variant_ede0::new_2_c53b(
            in_place_index_2,
            &mut MapImpl_Lambda_e246::Init(get_2_3689(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_i8_ElementOfImplCorpusType {
        variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(
            in_place_index_0,
            InRangeImpl_i8::Init(get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_i8_ElementOfImplCorpusType {
        variant_i8_ElementOfImplCorpusType::new_1_3622(
            in_place_index_1,
            ElementOfImpl_i8::Init(get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_a0e3_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> variant_1f78 {
        variant_1f78::new_0_fdf6(
            in_place_index_0,
            &mut MapImpl_Lambda_5faa::Init(get_0_7089(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> variant_1f78 {
        variant_1f78::new_1_cd70(
            in_place_index_1,
            MapImpl_Lambda_e38c::Init(get_1_6a0f(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_CopyableAny_dc04,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_CopyableAny_dc04::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_d5e49(
                index,
                OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_f07fa(
                variant_CopyableAny_dc04::index(val),
                OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_CopyableAny_f486,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_CopyableAny_f486::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_3_Lambda_usize_Lambda_63_1892b(
                index,
                OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_3_Lambda_usize_Lambda_63_c7254(
                variant_CopyableAny_f486::index(val),
                OneOfImpl_Domain_Value_48b3_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_37e9,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_37e9::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_ea024(
                index,
                OneOfImpl_8399_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_3f982(
                variant_37e9::index(val),
                OneOfImpl_8399_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_Flag_Flag,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index: usize = (*val).index();
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_59789(
                index,
                OneOfImpl_9ab7_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_0a6de(
                (*val).index(),
                OneOfImpl_9ab7_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_ElementOfImplCorpusType_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index: usize = (*val).index();
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_a76e9(
                index,
                OneOfImpl_2538_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_069d0(
                (*val).index(),
                OneOfImpl_2538_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_d3fa,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_d3fa::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_d76ae(
                index,
                OneOfImpl_9a48_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_210ab(
                variant_d3fa::index(val),
                OneOfImpl_9a48_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_e1d0,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_e1d0::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_38011(
                index,
                OneOfImpl_2674_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_26d07(
                variant_e1d0::index(val),
                OneOfImpl_2674_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_ElementOfImplCorpusType_u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index: usize = (*val).index();
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_3a787(
                index,
                OneOfImpl_bebd_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_19028(
                (*val).index(),
                OneOfImpl_bebd_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_ede0,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_ede0::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_3_Lambda_usize_Lambda_63_d2a26(
                index,
                OneOfImpl_9f26_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_3_Lambda_usize_Lambda_63_8b687(
                variant_ede0::index(val),
                OneOfImpl_9f26_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_i8_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index: usize = (*val).index();
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_567f4(
                index,
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_85dea(
                (*val).index(),
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_1f78,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if Self::kNumDomains > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, Self::kNumDomains);
            let mut index = variant_1f78::index(val);
            index = index.wrapping_add(offset);
            if index >= Self::kNumDomains {
                index = index.wrapping_sub(Self::kNumDomains);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_23042(
                index,
                OneOfImpl_a0e3_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_5d821(
                variant_1f78::index(val),
                OneOfImpl_a0e3_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_2538,
    pub val: *mut variant_ElementOfImplCorpusType_i32,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_2674,
    pub val: *mut variant_e1d0,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_8399,
    pub val: *mut variant_37e9,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_9f26,
    pub val: *mut variant_ede0,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_9ab7,
    pub val: *mut variant_Flag_Flag,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_Domain_Value_48b3,
    pub val: *mut variant_CopyableAny_f486,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub val: *mut variant_i8_ElementOfImplCorpusType,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_bebd,
    pub val: *mut variant_ElementOfImplCorpusType_u32,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_Domain_Value_566e,
    pub val: *mut variant_CopyableAny_dc04,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_9a48,
    pub val: *mut variant_d3fa,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_a0e3,
    pub val: *mut variant_1f78,
    pub prng: *mut BitGenRef,
}

impl OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut Domain_Value = get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_0_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain_Value::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut Domain_Value = get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_1_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain_Value::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut Domain_Value = get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_2_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain_Value::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut Domain_Value = get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_3_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain_Value::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }
}

impl OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut Domain_Value = get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_f486::emplace_0_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain_Value::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut MapImpl_fn_fb3d = get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_list_CopyableAny);
            variant_CopyableAny_f486::emplace_1_d3b9((*this).val, {
                MapImpl_fn_fb3d::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut MapImpl_fn_9d1d = get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_list_tuple_string_CopyableAny);
            variant_CopyableAny_f486::emplace_2_8ccf((*this).val, {
                MapImpl_fn_9d1d::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }
}

impl OneOfImpl_8399_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut AggregateOfImpl_RecursionGroup_1_5817 = get_0_a9dc(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_7018);
            variant_37e9::emplace_0_92ea((*this).val, {
                AggregateOfImpl_RecursionGroup_1_5817::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut AggregateOfImpl_RecursionGroup_1_5817 = get_1_567b(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_7018);
            variant_37e9::emplace_1_72ee((*this).val, {
                AggregateOfImpl_RecursionGroup_1_5817::Init(t_1.p(), domain, *(*this).prng);
                t_1.live()
            })
        };
    }
}

impl OneOfImpl_9ab7_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut BitFlagCombinationOfImpl_Flag = get_0_4789(&raw mut (*(*this).this_).domains_);
        variant_Flag_Flag::emplace_0_Flag_0_Flag_0(
            (*this).val,
            &mut BitFlagCombinationOfImpl_Flag::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut BitFlagCombinationOfImpl_Flag = get_1_4801(&raw mut (*(*this).this_).domains_);
        variant_Flag_Flag::emplace_1_Flag_0_Flag_0(
            (*this).val,
            &mut BitFlagCombinationOfImpl_Flag::Init(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_2538_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_i32 = get_0_6b95(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_i32::emplace_0_a4a3(
            (*this).val,
            &mut ElementOfImpl_i32::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ArbitraryImpl_i32 = get_1_5f6e(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_i32::emplace_1_i32_0_i32_0(
            (*this).val,
            &mut ArbitraryImpl_i32::Init(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_9a48_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_vector_u8 = get_0_b40b(&raw mut (*(*this).this_).domains_);
        variant_d3fa::emplace_0_40f6((*this).val, &mut ElementOfImpl_vector_u8::Init(domain, *(*this).prng));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_8317 = get_1_a873(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_ff33);
            variant_d3fa::emplace_1_c9c3((*this).val, {
                SequenceContainerOfImplBase_83d6::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_83d6,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_7bbb = get_2_9b1a(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_tuple_i8);
            variant_d3fa::emplace_2_list_tuple_i8_c9ca((*this).val, {
                SequenceContainerOfImplBase_03ff::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_03ff,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 =
            get_3_b284(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, vector_u8);
            variant_d3fa::emplace_3_vector_u8_0_vector_u8_0((*this).val, {
                SequenceContainerOfImplBase_d233::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_d233,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }
}

impl OneOfImpl_2674_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_vector_u16 = get_0_7ebf(&raw mut (*(*this).this_).domains_);
        variant_e1d0::emplace_0_24b0((*this).val, &mut ElementOfImpl_vector_u16::Init(domain, *(*this).prng));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_fa3a = get_1_42f5(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_ff33);
            variant_e1d0::emplace_1_26b9((*this).val, {
                SequenceContainerOfImplBase_4f32::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_4f32,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_fd77 = get_2_221d(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_tuple_i8);
            variant_e1d0::emplace_2_list_tuple_i8_f673((*this).val, {
                SequenceContainerOfImplBase_5552::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_5552,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 =
            get_3_3047(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, __Cr_vector_u16_afb8d);
            variant_e1d0::emplace_3_vector_u16_0_vector_u16_0((*this).val, {
                SequenceContainerOfImplBase_311b::Init(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_311b,
                    *(*this).prng,
                );
                t_1.live()
            })
        };
    }
}

impl OneOfImpl_bebd_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_u32 = get_0_7ce6(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_u32::emplace_0_ce60(
            (*this).val,
            &mut ElementOfImpl_u32::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut InRangeImpl_u32 = get_1_abaa(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_u32::emplace_1_u32_0_u32_0(
            (*this).val,
            &mut InRangeImpl_u32::Init(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_9f26_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_FuzzExtMulPairwiseTree = get_0_e590(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_0_7f4c(
            (*this).val,
            &mut ElementOfImpl_FuzzExtMulPairwiseTree::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ElementOfImpl_FuzzExtMulPairwiseTree = get_1_fee1(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_1_8cc0(
            (*this).val,
            &mut ElementOfImpl_FuzzExtMulPairwiseTree::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut MapImpl_Lambda_e246 = get_2_3689(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_2_655a((*this).val, &mut MapImpl_Lambda_e246::Init(domain, *(*this).prng));
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut InRangeImpl_i8 = get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_);
        variant_i8_ElementOfImplCorpusType::emplace_0_i8_0_i8_0(
            (*this).val,
            &mut InRangeImpl_i8::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ElementOfImpl_i8 = get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_);
        variant_i8_ElementOfImplCorpusType::emplace_1_df8a(
            (*this).val,
            &mut ElementOfImpl_i8::Init(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_a0e3_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut MapImpl_Lambda_5faa = get_0_7089(&raw mut (*(*this).this_).domains_);
        variant_1f78::emplace_0_e8f7((*this).val, &mut MapImpl_Lambda_5faa::Init(domain, *(*this).prng));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut MapImpl_Lambda_e38c = get_1_6a0f(&raw mut (*(*this).this_).domains_);
        variant_1f78::emplace_1_c0ff((*this).val, &mut MapImpl_Lambda_e38c::Init(domain, *(*this).prng));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_2538,
    pub val: *mut variant_ElementOfImplCorpusType_i32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_2674,
    pub val: *mut variant_e1d0,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_8399,
    pub val: *mut variant_37e9,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_9f26,
    pub val: *mut variant_ede0,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_9ab7,
    pub val: *mut variant_Flag_Flag,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_Domain_Value_48b3,
    pub val: *mut variant_CopyableAny_f486,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub val: *mut variant_i8_ElementOfImplCorpusType,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_bebd,
    pub val: *mut variant_ElementOfImplCorpusType_u32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_Domain_Value_566e,
    pub val: *mut variant_CopyableAny_dc04,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_9a48,
    pub val: *mut variant_d3fa,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_Mutate_Lambda_80 {
    pub this_: *mut OneOfImpl_a0e3,
    pub val: *mut variant_1f78,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut Domain_Value = get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_);
        Domain_Value::Mutate(
            domain,
            get_0_CopyableAny_9bd5((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut Domain_Value = get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_);
        Domain_Value::Mutate(
            domain,
            get_1_CopyableAny_5b2f((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut Domain_Value = get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_);
        Domain_Value::Mutate(
            domain,
            get_2_CopyableAny_8738((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut Domain_Value = get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_);
        Domain_Value::Mutate(
            domain,
            get_3_CopyableAny_0ef2((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_Domain_Value_48b3_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut Domain_Value = get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_);
        Domain_Value::Mutate(
            domain,
            get_0_CopyableAny_d3b7((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut MapImpl_fn_fb3d = get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_);
        MapImpl_fn_fb3d::Mutate(
            domain,
            get_1_CopyableAny_c1b4((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut MapImpl_fn_9d1d = get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_);
        MapImpl_fn_9d1d::Mutate(
            domain,
            get_2_CopyableAny_8d9b((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_8399_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut AggregateOfImpl_RecursionGroup_1_5817 = get_0_a9dc(&raw mut (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::Mutate(
            domain,
            get_0_dfc6((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut AggregateOfImpl_RecursionGroup_1_5817 = get_1_567b(&raw mut (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::Mutate(
            domain,
            get_1_e70a((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_9ab7_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut BitFlagCombinationOfImpl_Flag = get_0_4789(&raw mut (*(*this).this_).domains_);
        BitFlagCombinationOfImpl_Flag::Mutate(
            domain,
            get_0_Flag_Flag((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut BitFlagCombinationOfImpl_Flag = get_1_4801(&raw mut (*(*this).this_).domains_);
        BitFlagCombinationOfImpl_Flag::Mutate(
            domain,
            get_1_Flag_Flag((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_2538_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_i32 = get_0_6b95(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_i32::Mutate(
            domain,
            get_0_ElementOfImplCorpusType_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ArbitraryImpl_i32 = get_1_5f6e(&raw mut (*(*this).this_).domains_);
        ArbitraryImpl_i32::Mutate(
            domain,
            get_1_ElementOfImplCorpusType_i32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_9a48_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_vector_u8 = get_0_b40b(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_vector_u8::Mutate(
            domain,
            get_0_c861((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_8317 = get_1_a873(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_128c::Mutate(
            domain as *mut ContainerOfImplBase_128c,
            get_1_a522((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_7bbb = get_2_9b1a(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_d4a7::Mutate(
            domain as *mut ContainerOfImplBase_d4a7,
            get_2_a849((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 =
            get_3_b284(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_911b::Mutate(
            domain as *mut ContainerOfImplBase_911b,
            get_3_3fce((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_2674_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_vector_u16 = get_0_7ebf(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_vector_u16::Mutate(
            domain,
            get_0_ebba((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_fa3a = get_1_42f5(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_0466::Mutate(
            domain as *mut ContainerOfImplBase_0466,
            get_1_9aae((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_fd77 = get_2_221d(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_4c38::Mutate(
            domain as *mut ContainerOfImplBase_4c38,
            get_2_9abc((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) {
        let domain: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 =
            get_3_3047(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_c3e7::Mutate(
            domain as *mut ContainerOfImplBase_c3e7,
            get_3_fd47((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_bebd_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_u32 = get_0_7ce6(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_u32::Mutate(
            domain,
            get_0_ElementOfImplCorpusType_u32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut InRangeImpl_u32 = get_1_abaa(&raw mut (*(*this).this_).domains_);
        InRangeImpl_u32::Mutate(
            domain,
            get_1_ElementOfImplCorpusType_u32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_9f26_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut ElementOfImpl_FuzzExtMulPairwiseTree = get_0_e590(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_FuzzExtMulPairwiseTree::Mutate(
            domain,
            get_0_a7ee((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ElementOfImpl_FuzzExtMulPairwiseTree = get_1_fee1(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_FuzzExtMulPairwiseTree::Mutate(
            domain,
            get_1_5438((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        let domain: *mut MapImpl_Lambda_e246 = get_2_3689(&raw mut (*(*this).this_).domains_);
        MapImpl_Lambda_e246::Mutate(
            domain,
            get_2_21bd((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut InRangeImpl_i8 = get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_);
        InRangeImpl_i8::Mutate(
            domain,
            get_0_i8_ElementOfImplCorpusType((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut ElementOfImpl_i8 = get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_);
        ElementOfImpl_i8::Mutate(
            domain,
            get_1_i8_ElementOfImplCorpusType((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_a0e3_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        let domain: *mut MapImpl_Lambda_5faa = get_0_7089(&raw mut (*(*this).this_).domains_);
        MapImpl_Lambda_5faa::Mutate(
            domain,
            get_0_d487((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        let domain: *mut MapImpl_Lambda_e38c = get_1_6a0f(&raw mut (*(*this).this_).domains_);
        MapImpl_Lambda_e38c::Mutate(
            domain,
            get_1_8d26((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const variant_CopyableAny_dc04) {
        internal_Switch_4_Lambda_usize_Lambda_63_7393a(
            ret,
            variant_CopyableAny_dc04::index(v),
            OneOfImpl_Domain_Value_566e_GetValue_Lambda { this_: this, v },
        );
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const variant_CopyableAny_f486) {
        internal_Switch_3_Lambda_usize_Lambda_63_5ab69(
            ret,
            variant_CopyableAny_f486::index(v),
            OneOfImpl_Domain_Value_48b3_GetValue_Lambda { this_: this, v },
        );
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut RecursionGroup, this: *const Self, v: *const variant_37e9) {
        internal_Switch_2_Lambda_usize_Lambda_63_76bdf(
            ret,
            variant_37e9::index(v),
            OneOfImpl_8399_GetValue_Lambda { this_: this, v },
        );
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_Flag_Flag) -> Flag {
        internal_Switch_2_Lambda_usize_Lambda_63_0a622((*v).index(), OneOfImpl_9ab7_GetValue_Lambda { this_: this, v })
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_ElementOfImplCorpusType_i32) -> i32 {
        internal_Switch_2_Lambda_usize_Lambda_63_a00c3((*v).index(), OneOfImpl_2538_GetValue_Lambda { this_: this, v })
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, v: *const variant_d3fa) {
        internal_Switch_4_Lambda_usize_Lambda_63_06951(
            ret,
            variant_d3fa::index(v),
            OneOfImpl_9a48_GetValue_Lambda { this_: this, v },
        );
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, v: *const variant_e1d0) {
        internal_Switch_4_Lambda_usize_Lambda_63_f00e8(
            ret,
            variant_e1d0::index(v),
            OneOfImpl_2674_GetValue_Lambda { this_: this, v },
        );
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_ElementOfImplCorpusType_u32) -> u32 {
        internal_Switch_2_Lambda_usize_Lambda_63_ff805((*v).index(), OneOfImpl_bebd_GetValue_Lambda { this_: this, v })
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_ede0) -> FuzzExtMulPairwiseTree {
        internal_Switch_3_Lambda_usize_Lambda_63_2f7fd(
            variant_ede0::index(v),
            OneOfImpl_9f26_GetValue_Lambda { this_: this, v },
        )
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_i8_ElementOfImplCorpusType) -> i8 {
        internal_Switch_2_Lambda_usize_Lambda_63_a681f(
            (*v).index(),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda { this_: this, v },
        )
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_1f78) -> ValType {
        internal_Switch_2_Lambda_usize_Lambda_63_98d04(
            variant_1f78::index(v),
            OneOfImpl_a0e3_GetValue_Lambda { this_: this, v },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_GetValue_Lambda {
    pub this_: *const OneOfImpl_2538,
    pub v: *const variant_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_GetValue_Lambda {
    pub this_: *const OneOfImpl_2674,
    pub v: *const variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_GetValue_Lambda {
    pub this_: *const OneOfImpl_8399,
    pub v: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_GetValue_Lambda {
    pub this_: *const OneOfImpl_9f26,
    pub v: *const variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_GetValue_Lambda {
    pub this_: *const OneOfImpl_9ab7,
    pub v: *const variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_GetValue_Lambda {
    pub this_: *const OneOfImpl_Domain_Value_48b3,
    pub v: *const variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda {
    pub this_: *const OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub v: *const variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_GetValue_Lambda {
    pub this_: *const OneOfImpl_bebd,
    pub v: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_GetValue_Lambda {
    pub this_: *const OneOfImpl_Domain_Value_566e,
    pub v: *const variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_GetValue_Lambda {
    pub this_: *const OneOfImpl_9a48,
    pub v: *const variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_GetValue_Lambda {
    pub this_: *const OneOfImpl_a0e3,
    pub v: *const variant_1f78,
}

impl OneOfImpl_Domain_Value_566e_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        let domain: *const Domain_Value = get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_);
        Domain_Value::GetValue(ret, domain, get_0_CopyableAny_fa7a((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Value, this: *const Self, I: integral_constant_usize_1) {
        let domain: *const Domain_Value = get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_);
        Domain_Value::GetValue(ret, domain, get_1_CopyableAny_e6b4((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Value, this: *const Self, I: integral_constant_usize_2) {
        let domain: *const Domain_Value = get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_);
        Domain_Value::GetValue(ret, domain, get_2_CopyableAny_04f2((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(ret: *mut Value, this: *const Self, I: integral_constant_usize_3) {
        let domain: *const Domain_Value = get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_);
        Domain_Value::GetValue(ret, domain, get_3_CopyableAny_505c((*this).v));
    }
}

impl OneOfImpl_Domain_Value_48b3_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Value, this: *const Self, I: integral_constant_usize_0) {
        let domain: *const Domain_Value = get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_);
        Domain_Value::GetValue(ret, domain, get_0_CopyableAny_7171((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Value, this: *const Self, I: integral_constant_usize_1) {
        let domain: *const MapImpl_fn_fb3d = get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_);
        MapImpl_fn_fb3d::GetValue(ret, domain, get_1_CopyableAny_26f6((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Value, this: *const Self, I: integral_constant_usize_2) {
        let domain: *const MapImpl_fn_9d1d = get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_);
        MapImpl_fn_9d1d::GetValue(ret, domain, get_2_CopyableAny_60b2((*this).v));
    }
}

impl OneOfImpl_8399_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut RecursionGroup,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let domain: *const AggregateOfImpl_RecursionGroup_1_5817 = get_0_6ab7(&raw const (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::GetValue(ret, domain, get_0_56a9((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut RecursionGroup,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let domain: *const AggregateOfImpl_RecursionGroup_1_5817 = get_1_e4cc(&raw const (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::GetValue(ret, domain, get_1_3809((*this).v));
    }
}

impl OneOfImpl_9ab7_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> Flag {
        let domain: *const BitFlagCombinationOfImpl_Flag = get_0_3f3c(&raw const (*(*this).this_).domains_);
        DomainBase_1128::GetValue(domain as *const DomainBase_1128, *get_0_Flag_Flag_1378((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> Flag {
        let domain: *const BitFlagCombinationOfImpl_Flag = get_1_b1f6(&raw const (*(*this).this_).domains_);
        DomainBase_1128::GetValue(domain as *const DomainBase_1128, *get_1_Flag_Flag_1378((*this).v))
    }
}

impl OneOfImpl_2538_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> i32 {
        let domain: *const ElementOfImpl_i32 = get_0_0147(&raw const (*(*this).this_).domains_);
        ElementOfImpl_i32::GetValue(domain, *get_0_ElementOfImplCorpusType_i32_1378((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> i32 {
        let domain: *const ArbitraryImpl_i32 = get_1_479c(&raw const (*(*this).this_).domains_);
        DomainBase_ArbitraryImpl_i32_i32::GetValue(
            domain as *const DomainBase_ArbitraryImpl_i32_i32,
            *get_1_ElementOfImplCorpusType_i32_1378((*this).v),
        )
    }
}

impl OneOfImpl_9a48_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut vector_u8, this: *const Self, I: integral_constant_usize_0) {
        let domain: *const ElementOfImpl_vector_u8 = get_0_02d5(&raw const (*(*this).this_).domains_);
        ElementOfImpl_vector_u8::GetValue(ret, domain, *get_0_6e70((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut vector_u8, this: *const Self, I: integral_constant_usize_1) {
        let domain: *const SequenceContainerOfImpl_vector_u8_8317 = get_1_3ebc(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_128c::GetValue(ret, domain as *const ContainerOfImplBase_128c, get_1_090c((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut vector_u8, this: *const Self, I: integral_constant_usize_2) {
        let domain: *const SequenceContainerOfImpl_vector_u8_7bbb = get_2_b233(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_d4a7::GetValue(ret, domain as *const ContainerOfImplBase_d4a7, get_2_e205((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(ret: *mut vector_u8, this: *const Self, I: integral_constant_usize_3) {
        let domain: *const SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8 =
            get_3_6ebc(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_911b::GetValue(ret, domain as *const ContainerOfImplBase_911b, get_3_4e45((*this).v));
    }
}

impl OneOfImpl_2674_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut __Cr_vector_u16_afb8d,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let domain: *const ElementOfImpl_vector_u16 = get_0_4746(&raw const (*(*this).this_).domains_);
        ElementOfImpl_vector_u16::GetValue(ret, domain, *get_0_a0e4((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut __Cr_vector_u16_afb8d,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let domain: *const SequenceContainerOfImpl_vector_u16_fa3a = get_1_c3d3(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_0466::GetValue(ret, domain as *const ContainerOfImplBase_0466, get_1_1a8c((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut __Cr_vector_u16_afb8d,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let domain: *const SequenceContainerOfImpl_vector_u16_fd77 = get_2_9dac(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_4c38::GetValue(ret, domain as *const ContainerOfImplBase_4c38, get_2_b3b2((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(
        ret: *mut __Cr_vector_u16_afb8d,
        this: *const Self,
        I: integral_constant_usize_3,
    ) {
        let domain: *const SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16 =
            get_3_461a(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_c3e7::GetValue(ret, domain as *const ContainerOfImplBase_c3e7, get_3_019c((*this).v));
    }
}

impl OneOfImpl_bebd_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> u32 {
        let domain: *const ElementOfImpl_u32 = get_0_6dc3(&raw const (*(*this).this_).domains_);
        ElementOfImpl_u32::GetValue(domain, *get_0_ElementOfImplCorpusType_u32_1378((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> u32 {
        let domain: *const InRangeImpl_u32 = get_1_a27b(&raw const (*(*this).this_).domains_);
        DomainBase_InRangeImpl_u32_u32::GetValue(
            domain as *const DomainBase_InRangeImpl_u32_u32,
            *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
        )
    }
}

impl OneOfImpl_9f26_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> FuzzExtMulPairwiseTree {
        let domain: *const ElementOfImpl_FuzzExtMulPairwiseTree = get_0_6cd7(&raw const (*(*this).this_).domains_);
        ElementOfImpl_FuzzExtMulPairwiseTree::GetValue(domain, *get_0_86fa((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> FuzzExtMulPairwiseTree {
        let domain: *const ElementOfImpl_FuzzExtMulPairwiseTree = get_1_73ea(&raw const (*(*this).this_).domains_);
        ElementOfImpl_FuzzExtMulPairwiseTree::GetValue(domain, *get_1_29e2((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        this: *const Self,
        I: integral_constant_usize_2,
    ) -> FuzzExtMulPairwiseTree {
        let domain: *const MapImpl_Lambda_e246 = get_2_21da(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_e246::GetValue(domain, get_2_9d0d((*this).v))
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> i8 {
        let domain: *const InRangeImpl_i8 = get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_);
        DomainBase_InRangeImpl_i8_i8::GetValue(
            domain as *const DomainBase_InRangeImpl_i8_i8,
            *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> i8 {
        let domain: *const ElementOfImpl_i8 = get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_);
        ElementOfImpl_i8::GetValue(domain, *get_1_i8_ElementOfImplCorpusType_1378((*this).v))
    }
}

impl OneOfImpl_a0e3_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> ValType {
        let domain: *const MapImpl_Lambda_5faa = get_0_0957(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_5faa::GetValue(domain, get_0_e767((*this).v))
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> ValType {
        let domain: *const MapImpl_Lambda_e38c = get_1_e790(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_e38c::GetValue(domain, get_1_cbca((*this).v))
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_501c, this: *const Self, v: *const Value) {
        *ret = optional_501c::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_4_Lambda_Lambda_54_78dfc(OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        _res.forget();
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_6cb5, this: *const Self, v: *const Value) {
        *ret = optional_6cb5::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_3_Lambda_Lambda_54_72b05(OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        _res.forget();
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_2e7d, this: *const Self, v: *const RecursionGroup) {
        *ret = optional_2e7d::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_8399_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_2_Lambda_Lambda_54_c7fd8(OneOfImpl_8399_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        _res.forget();
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const Flag) -> optional_variant_Flag_Flag {
        let mut res = optional_variant_Flag_Flag::new();
        let try_one_corpus = OneOfImpl_9ab7_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_2_Lambda_Lambda_54_f1e6c(OneOfImpl_9ab7_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const i32) -> optional_a58a {
        let mut res = optional_a58a::new();
        let try_one_corpus = OneOfImpl_2538_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_2_Lambda_Lambda_54_7a0b1(OneOfImpl_2538_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_4c16, this: *const Self, v: *const vector_u8) {
        *ret = optional_4c16::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_9a48_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_4_Lambda_Lambda_54_63631(OneOfImpl_9a48_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        _res.forget();
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_81f6, this: *const Self, v: *const __Cr_vector_u16_afb8d) {
        *ret = optional_81f6::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_2674_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_4_Lambda_Lambda_54_01a54(OneOfImpl_2674_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        _res.forget();
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const u32) -> optional_b333 {
        let mut res = optional_b333::new();
        let try_one_corpus = OneOfImpl_bebd_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_2_Lambda_Lambda_54_02305(OneOfImpl_bebd_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const FuzzExtMulPairwiseTree) -> optional_41ab {
        let mut res = optional_41ab::new();
        let try_one_corpus = OneOfImpl_9f26_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_3_Lambda_Lambda_54_b9362(OneOfImpl_9f26_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const i8) -> optional_1494 {
        let mut res = optional_1494::new();
        let try_one_corpus =
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_2_Lambda_Lambda_54_2323e(OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const ValType) -> optional_2439 {
        let mut res = optional_2439::new();
        let try_one_corpus = OneOfImpl_a0e3_FromValue_Lambda_96 { this_: this, v, res: &raw mut res };
        internal_ApplyIndex_2_Lambda_Lambda_54_f86ca(OneOfImpl_a0e3_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_2538,
    pub v: *const i32,
    pub res: *mut optional_a58a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_2674,
    pub v: *const __Cr_vector_u16_afb8d,
    pub res: *mut optional_81f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_8399,
    pub v: *const RecursionGroup,
    pub res: *mut optional_2e7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_9f26,
    pub v: *const FuzzExtMulPairwiseTree,
    pub res: *mut optional_41ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_9ab7,
    pub v: *const Flag,
    pub res: *mut optional_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_Domain_Value_48b3,
    pub v: *const Value,
    pub res: *mut optional_6cb5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub v: *const i8,
    pub res: *mut optional_1494,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_bebd,
    pub v: *const u32,
    pub res: *mut optional_b333,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_Domain_Value_566e,
    pub v: *const Value,
    pub res: *mut optional_501c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_9a48,
    pub v: *const vector_u8,
    pub res: *mut optional_4c16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_a0e3,
    pub v: *const ValType,
    pub res: *mut optional_2439,
}

impl OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = rt::room!(optional_CopyableAny);
        Domain_Value::FromValue(
            &raw mut corpus_value,
            get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut valid,
            get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_),
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_501c::emplace_b855(
            (*this).res,
            in_place_index_0_.p(),
            optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = rt::room!(optional_CopyableAny);
        Domain_Value::FromValue(
            &raw mut corpus_value,
            get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut valid,
            get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_),
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_501c::emplace_f5b0(
            (*this).res,
            in_place_index_1_.p(),
            optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> bool {
        let mut corpus_value = rt::room!(optional_CopyableAny);
        Domain_Value::FromValue(
            &raw mut corpus_value,
            get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut valid,
            get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_),
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_501c::emplace_8711(
            (*this).res,
            in_place_index_2_.p(),
            optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) -> bool {
        let mut corpus_value = rt::room!(optional_CopyableAny);
        Domain_Value::FromValue(
            &raw mut corpus_value,
            get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut valid,
            get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_),
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_501c::emplace_bca2(
            (*this).res,
            in_place_index_3_.p(),
            optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = rt::room!(optional_CopyableAny);
        Domain_Value::FromValue(
            &raw mut corpus_value,
            get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut valid,
            get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_),
            optional_CopyableAny::__Cr_op_deref_b3eec(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_6cb5::emplace_4d80(
            (*this).res,
            in_place_index_0_.p(),
            optional_CopyableAny::__Cr_op_deref_0538f(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = rt::room!(optional_tuple_list_CopyableAny);
        MapImpl_fn_fb3d::FromValue(
            &raw mut corpus_value,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_tuple_list_CopyableAny::has_value(&raw const corpus_value.base.base.base.base.base)
        {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_fn_fb3d::ValidateCorpusValue(
            &raw mut valid,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            optional_tuple_list_CopyableAny::__Cr_op_deref_ea865(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_6cb5::emplace_c27c(
            (*this).res,
            in_place_index_1_.p(),
            optional_tuple_list_CopyableAny::__Cr_op_deref_d1f96(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> bool {
        let mut corpus_value = rt::room!(optional_720b);
        MapImpl_fn_9d1d::FromValue(
            &raw mut corpus_value,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_99a1::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_fn_9d1d::ValidateCorpusValue(
            &raw mut valid,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            optional_720b::__Cr_op_deref_96800(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_6cb5::emplace_0a9d(
            (*this).res,
            in_place_index_2_.p(),
            optional_720b::__Cr_op_deref_6c93f(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_8399_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = rt::room!(optional_13db);
        AggregateOfImpl_RecursionGroup_1_5817::FromValue(
            &raw mut corpus_value,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_f747::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue(
            &raw mut valid,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            optional_13db::__Cr_op_deref_69af9(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2e7d::emplace_bc9f(
            (*this).res,
            in_place_index_0_.p(),
            optional_13db::__Cr_op_deref_06ce7(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = rt::room!(optional_13db);
        AggregateOfImpl_RecursionGroup_1_5817::FromValue(
            &raw mut corpus_value,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_f747::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue(
            &raw mut valid,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            optional_13db::__Cr_op_deref_69af9(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2e7d::emplace_2a16(
            (*this).res,
            in_place_index_1_.p(),
            optional_13db::__Cr_op_deref_06ce7(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9ab7_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = DomainBase_1128::FromValue(
            get_0_3f3c(&raw const (*(*this).this_).domains_) as *const DomainBase_1128,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut valid,
            get_0_3f3c(&raw const (*(*this).this_).domains_),
            *optional_Flag::__Cr_op_deref_71c9e(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_variant_Flag_Flag::emplace_in_place_index_t_0_ref_Flag_0(
            (*this).res,
            in_place_index_0_.p(),
            optional_Flag::__Cr_op_deref_d7587(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = DomainBase_1128::FromValue(
            get_1_b1f6(&raw const (*(*this).this_).domains_) as *const DomainBase_1128,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut valid,
            get_1_b1f6(&raw const (*(*this).this_).domains_),
            *optional_Flag::__Cr_op_deref_71c9e(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_variant_Flag_Flag::emplace_in_place_index_t_1_ref_Flag_0(
            (*this).res,
            in_place_index_1_.p(),
            optional_Flag::__Cr_op_deref_d7587(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_2538_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value =
            ElementOfImpl_i32::FromValue(get_0_0147(&raw const (*(*this).this_).domains_), *(*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_i32::ValidateCorpusValue(
            &raw mut valid,
            get_0_0147(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_a58a::emplace_5d58(
            (*this).res,
            in_place_index_0_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = DomainBase_ArbitraryImpl_i32_i32::FromValue(
            get_1_479c(&raw const (*(*this).this_).domains_) as *const DomainBase_ArbitraryImpl_i32_i32,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ArbitraryImpl_i32::ValidateCorpusValue(
            &raw mut valid,
            get_1_479c(&raw const (*(*this).this_).domains_),
            optional_i32::__Cr_op_deref_ddeea(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_a58a::emplace_in_place_index_t_1_ref_i32_0(
            (*this).res,
            in_place_index_1_.p(),
            optional_i32::__Cr_op_deref_dcf9f(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9a48_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value =
            ElementOfImpl_vector_u8::FromValue(get_0_02d5(&raw const (*(*this).this_).domains_), (*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_vector_u8::ValidateCorpusValue(
            &raw mut valid,
            get_0_02d5(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_4c16::emplace_1e6c(
            (*this).res,
            in_place_index_0_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = rt::room!(optional_33b6);
        ContainerOfImplBase_128c::FromValue(
            &raw mut corpus_value,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_9345::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_128c::ValidateCorpusValue(
            &raw mut valid,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            optional_33b6::__Cr_op_deref_2248a(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_4c16::emplace_9c30(
            (*this).res,
            in_place_index_1_.p(),
            optional_33b6::__Cr_op_deref_f2c4a(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> bool {
        let mut corpus_value = rt::room!(optional_list_tuple_i8);
        ContainerOfImplBase_d4a7::FromValue(
            &raw mut corpus_value,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_list_tuple_i8::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_d4a7::ValidateCorpusValue(
            &raw mut valid,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            optional_list_tuple_i8::__Cr_op_deref_68dd1(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_4c16::emplace_6bb5(
            (*this).res,
            in_place_index_2_.p(),
            optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) -> bool {
        let mut corpus_value = rt::room!(optional_vector_u8);
        ContainerOfImplBase_911b::FromValue(
            &raw mut corpus_value,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_vector_u8::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_911b::ValidateCorpusValue(
            &raw mut valid,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            optional_vector_u8::__Cr_op_deref_a1d8d(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_4c16::emplace_7e5d(
            (*this).res,
            in_place_index_3_.p(),
            optional_vector_u8::__Cr_op_deref_f9840(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_2674_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value =
            ElementOfImpl_vector_u16::FromValue(get_0_4746(&raw const (*(*this).this_).domains_), (*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_vector_u16::ValidateCorpusValue(
            &raw mut valid,
            get_0_4746(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_81f6::emplace_6e05(
            (*this).res,
            in_place_index_0_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = rt::room!(optional_33b6);
        ContainerOfImplBase_0466::FromValue(
            &raw mut corpus_value,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_9345::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_0466::ValidateCorpusValue(
            &raw mut valid,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            optional_33b6::__Cr_op_deref_2248a(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_81f6::emplace_3225(
            (*this).res,
            in_place_index_1_.p(),
            optional_33b6::__Cr_op_deref_f2c4a(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> bool {
        let mut corpus_value = rt::room!(optional_list_tuple_i8);
        ContainerOfImplBase_4c38::FromValue(
            &raw mut corpus_value,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_list_tuple_i8::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_4c38::ValidateCorpusValue(
            &raw mut valid,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            optional_list_tuple_i8::__Cr_op_deref_68dd1(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_81f6::emplace_2528(
            (*this).res,
            in_place_index_2_.p(),
            optional_list_tuple_i8::__Cr_op_deref_af5d2(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(this: *const Self, I: integral_constant_usize_3) -> bool {
        let mut corpus_value = rt::room!(optional_vector_u16);
        ContainerOfImplBase_c3e7::FromValue(
            &raw mut corpus_value,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_vector_u16::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_c3e7::ValidateCorpusValue(
            &raw mut valid,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            optional_vector_u16::__Cr_op_deref_21d82(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_81f6::emplace_1fbd(
            (*this).res,
            in_place_index_3_.p(),
            optional_vector_u16::__Cr_op_deref_eb11f(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_bebd_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value =
            ElementOfImpl_u32::FromValue(get_0_6dc3(&raw const (*(*this).this_).domains_), *(*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_u32::ValidateCorpusValue(
            &raw mut valid,
            get_0_6dc3(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_b333::emplace_79cc(
            (*this).res,
            in_place_index_0_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = DomainBase_InRangeImpl_u32_u32::FromValue(
            get_1_a27b(&raw const (*(*this).this_).domains_) as *const DomainBase_InRangeImpl_u32_u32,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl_u32::ValidateCorpusValue(
            &raw mut valid,
            get_1_a27b(&raw const (*(*this).this_).domains_),
            optional_u32::__Cr_op_deref_7b1ba(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_b333::emplace_in_place_index_t_1_ref_u32_0(
            (*this).res,
            in_place_index_1_.p(),
            optional_u32::__Cr_op_deref_d5339(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9f26_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = ElementOfImpl_FuzzExtMulPairwiseTree::FromValue(
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_FuzzExtMulPairwiseTree::ValidateCorpusValue(
            &raw mut valid,
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_41ab::emplace_468c(
            (*this).res,
            in_place_index_0_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value = ElementOfImpl_FuzzExtMulPairwiseTree::FromValue(
            get_1_73ea(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_FuzzExtMulPairwiseTree::ValidateCorpusValue(
            &raw mut valid,
            get_1_73ea(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_41ab::emplace_fefe(
            (*this).res,
            in_place_index_1_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) -> bool {
        let mut corpus_value =
            MapImpl_Lambda_e246::FromValue(get_2_21da(&raw const (*(*this).this_).domains_), (*this).v);
        if !__optional_storage_base_65c1::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_e246::ValidateCorpusValue(
            &raw mut valid,
            get_2_21da(&raw const (*(*this).this_).domains_),
            optional_dc40::__Cr_op_deref_14672(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_41ab::emplace_c528(
            (*this).res,
            in_place_index_2_.p(),
            optional_dc40::__Cr_op_deref_23162(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value = DomainBase_InRangeImpl_i8_i8::FromValue(
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_) as *const DomainBase_InRangeImpl_i8_i8,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl_i8::ValidateCorpusValue(
            &raw mut valid,
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_),
            optional_i8::__Cr_op_deref_8fbf7(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_1494::emplace_in_place_index_t_0_ref_i8_0(
            (*this).res,
            in_place_index_0_.p(),
            optional_i8::__Cr_op_deref_4a445(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value =
            ElementOfImpl_i8::FromValue(get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_), *(*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl_i8::ValidateCorpusValue(
            &raw mut valid,
            get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_),
            *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_1494::emplace_985f(
            (*this).res,
            in_place_index_1_.p(),
            optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_a0e3_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> bool {
        let mut corpus_value =
            MapImpl_Lambda_5faa::FromValue(get_0_0957(&raw const (*(*this).this_).domains_), (*this).v);
        if !__optional_storage_base_e2d3::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_5faa::ValidateCorpusValue(
            &raw mut valid,
            get_0_0957(&raw const (*(*this).this_).domains_),
            optional_a48c::__Cr_op_deref_08d2a(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2439::emplace_5e44(
            (*this).res,
            in_place_index_0_.p(),
            optional_a48c::__Cr_op_deref_e07d4(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> bool {
        let mut corpus_value =
            MapImpl_Lambda_e38c::FromValue(get_1_e790(&raw const (*(*this).this_).domains_), (*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_e38c::ValidateCorpusValue(
            &raw mut valid,
            get_1_e790(&raw const (*(*this).this_).domains_),
            optional_581d::__Cr_op_deref_cd0cd(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2439::emplace_419b(
            (*this).res,
            in_place_index_1_.p(),
            optional_581d::__Cr_op_deref_dfc20(&raw mut corpus_value),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_2538_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_9a48_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_2674_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_9f26_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_9ab7_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_a0e3_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_bebd_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_8399_FromValue_Lambda_96,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_Domain_Value_566e_FromValue_Lambda_96,
}

impl OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_3c5a(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::call_integral_constant_usize_1(
                (*this).try_one_corpus,
                I_2,
            ) {
                if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::call_integral_constant_usize_2(
                    (*this).try_one_corpus,
                    I_3,
                ) {
                    OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::call_integral_constant_usize_3(
                        (*this).try_one_corpus,
                        I_4,
                    );
                }
            }
        }
    }
}

impl OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_88a2(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        if !OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            if !OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::call_integral_constant_usize_1(
                (*this).try_one_corpus,
                I_2,
            ) {
                OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::call_integral_constant_usize_2(
                    (*this).try_one_corpus,
                    I_3,
                );
            }
        }
    }
}

impl OneOfImpl_8399_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_1f85(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_8399_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_8399_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9ab7_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_61c3(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_9ab7_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_9ab7_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_2538_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_16d3(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_2538_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_2538_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9a48_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_527d(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        if !OneOfImpl_9a48_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            if !OneOfImpl_9a48_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2) {
                if !OneOfImpl_9a48_FromValue_Lambda_96::call_integral_constant_usize_2((*this).try_one_corpus, I_3) {
                    OneOfImpl_9a48_FromValue_Lambda_96::call_integral_constant_usize_3((*this).try_one_corpus, I_4);
                }
            }
        }
    }
}

impl OneOfImpl_2674_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_47b3(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
        I_4: integral_constant_usize_3,
    ) {
        if !OneOfImpl_2674_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            if !OneOfImpl_2674_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2) {
                if !OneOfImpl_2674_FromValue_Lambda_96::call_integral_constant_usize_2((*this).try_one_corpus, I_3) {
                    OneOfImpl_2674_FromValue_Lambda_96::call_integral_constant_usize_3((*this).try_one_corpus, I_4);
                }
            }
        }
    }
}

impl OneOfImpl_bebd_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_9f60(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_bebd_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_bebd_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9f26_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_9069(
        this: *const Self,
        I: integral_constant_usize_0,
        I_2: integral_constant_usize_1,
        I_3: integral_constant_usize_2,
    ) {
        if !OneOfImpl_9f26_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            if !OneOfImpl_9f26_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2) {
                OneOfImpl_9f26_FromValue_Lambda_96::call_integral_constant_usize_2((*this).try_one_corpus, I_3);
            }
        }
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_8c8e(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96::call_integral_constant_usize_0(
            (*this).try_one_corpus,
            I,
        ) {
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96::call_integral_constant_usize_1(
                (*this).try_one_corpus,
                I_2,
            );
        }
    }
}

impl OneOfImpl_a0e3_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_648e(this: *const Self, I: integral_constant_usize_0, I_2: integral_constant_usize_1) {
        if !OneOfImpl_a0e3_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_a0e3_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_Domain_Value_c3ea {
        VariantPrinter_Domain_Value_c3ea { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_Domain_Value_ad88 {
        VariantPrinter_Domain_Value_ad88 { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_a002 {
        VariantPrinter_a002 { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_250b {
        VariantPrinter_250b { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_e039 {
        VariantPrinter_e039 { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_c13d {
        VariantPrinter_c13d { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_f640 {
        VariantPrinter_f640 { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_13de {
        VariantPrinter_13de { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_1b4b {
        VariantPrinter_1b4b { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8 {
        VariantPrinter_InRangeImpl_i8_ElementOfImpl_i8 { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_b0fb {
        VariantPrinter_b0fb { inner: &raw const (*this).domains_ }
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_501c, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_Domain_Value_6730(ret, &raw const (*this).domains_, obj);
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_6cb5, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_Domain_Value_eef8(ret, &raw const (*this).domains_, obj);
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_2e7d, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_f6e0(ret, &raw const (*this).domains_, obj);
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_variant_Flag_Flag {
        ParseWithDomainVariant_b970(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_a58a {
        ParseWithDomainVariant_dffd(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_4c16, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_b285(ret, &raw const (*this).domains_, obj);
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_81f6, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_4665(ret, &raw const (*this).domains_, obj);
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_b333 {
        ParseWithDomainVariant_c614(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_41ab {
        ParseWithDomainVariant_a200(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_1494 {
        ParseWithDomainVariant_InRangeImpl_i8_b8e5(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_2439 {
        ParseWithDomainVariant_c32d(&raw const (*this).domains_, obj)
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_CopyableAny_dc04) {
        SerializeWithDomainVariant_Domain_Value_3917(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_CopyableAny_f486) {
        SerializeWithDomainVariant_Domain_Value_8e85(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_37e9) {
        SerializeWithDomainVariant_903d(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_Flag_Flag) {
        SerializeWithDomainVariant_99d0(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_i32,
    ) {
        SerializeWithDomainVariant_3f0b(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_d3fa) {
        SerializeWithDomainVariant_e74e(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_e1d0) {
        SerializeWithDomainVariant_9de9(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) {
        SerializeWithDomainVariant_e9c3(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_ede0) {
        SerializeWithDomainVariant_9db2(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_i8_ElementOfImplCorpusType) {
        SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_1f78) {
        SerializeWithDomainVariant_e524(ret, &raw const (*this).domains_, v);
    }
}

impl OneOfImpl_Domain_Value_566e {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_CopyableAny_dc04,
    ) {
        internal_Switch_4_Lambda_usize_Lambda_63_1de6c(
            ret,
            variant_CopyableAny_dc04::index(corpus_value),
            OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_CopyableAny_f486,
    ) {
        internal_Switch_3_Lambda_usize_Lambda_63_dd397(
            ret,
            variant_CopyableAny_f486::index(corpus_value),
            OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_8399 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_37e9) {
        internal_Switch_2_Lambda_usize_Lambda_63_2fefe(
            ret,
            variant_37e9::index(corpus_value),
            OneOfImpl_8399_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_Flag_Flag) {
        internal_Switch_2_Lambda_usize_Lambda_63_cc8f8(
            ret,
            (*corpus_value).index(),
            OneOfImpl_9ab7_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_i32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_d69c3(
            ret,
            (*corpus_value).index(),
            OneOfImpl_2538_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_9a48 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_d3fa) {
        internal_Switch_4_Lambda_usize_Lambda_63_85ea7(
            ret,
            variant_d3fa::index(corpus_value),
            OneOfImpl_9a48_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_2674 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_e1d0) {
        internal_Switch_4_Lambda_usize_Lambda_63_769cd(
            ret,
            variant_e1d0::index(corpus_value),
            OneOfImpl_2674_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_u32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_bd37b(
            ret,
            (*corpus_value).index(),
            OneOfImpl_bebd_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_ede0) {
        internal_Switch_3_Lambda_usize_Lambda_63_801f7(
            ret,
            variant_ede0::index(corpus_value),
            OneOfImpl_9f26_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_i8_ElementOfImplCorpusType,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_c3331(
            ret,
            (*corpus_value).index(),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_1f78) {
        internal_Switch_2_Lambda_usize_Lambda_63_08086(
            ret,
            variant_1f78::index(corpus_value),
            OneOfImpl_a0e3_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2538_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_2538,
    pub corpus_value: *const variant_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_2674_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_2674,
    pub corpus_value: *const variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_8399,
    pub corpus_value: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9f26_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_9f26,
    pub corpus_value: *const variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9ab7_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_9ab7,
    pub corpus_value: *const variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_Domain_Value_48b3,
    pub corpus_value: *const variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8,
    pub corpus_value: *const variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_bebd_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_bebd,
    pub corpus_value: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_Domain_Value_566e,
    pub corpus_value: *const variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_9a48_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_9a48,
    pub corpus_value: *const variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_a0e3_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_a0e3,
    pub corpus_value: *const variant_1f78,
}

impl OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_),
            get_0_CopyableAny_fa7a((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_),
            get_1_CopyableAny_e6b4((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_),
            get_2_CopyableAny_04f2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(ret: *mut Status, this: *const Self, I: integral_constant_usize_3) {
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_),
            get_3_CopyableAny_505c((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        Domain_Value::ValidateCorpusValue(
            &raw mut s,
            get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_),
            get_0_CopyableAny_7171((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        MapImpl_fn_fb3d::ValidateCorpusValue(
            &raw mut s,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            get_1_CopyableAny_26f6((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        MapImpl_fn_9d1d::ValidateCorpusValue(
            &raw mut s,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            get_2_CopyableAny_60b2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_8399_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue(
            &raw mut s,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            get_0_56a9((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue(
            &raw mut s,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            get_1_3809((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_9ab7_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut s,
            get_0_3f3c(&raw const (*(*this).this_).domains_),
            *get_0_Flag_Flag_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut s,
            get_1_b1f6(&raw const (*(*this).this_).domains_),
            *get_1_Flag_Flag_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_2538_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_0_0147(&raw const (*(*this).this_).domains_),
            *get_0_ElementOfImplCorpusType_i32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        ArbitraryImpl_i32::ValidateCorpusValue(
            &raw mut s,
            get_1_479c(&raw const (*(*this).this_).domains_),
            get_1_ElementOfImplCorpusType_i32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_9a48_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_vector_u8::ValidateCorpusValue(
            &raw mut s,
            get_0_02d5(&raw const (*(*this).this_).domains_),
            *get_0_6e70((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_128c::ValidateCorpusValue(
            &raw mut s,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            get_1_090c((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_d4a7::ValidateCorpusValue(
            &raw mut s,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            get_2_e205((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(ret: *mut Status, this: *const Self, I: integral_constant_usize_3) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_911b::ValidateCorpusValue(
            &raw mut s,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            get_3_4e45((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_2674_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_vector_u16::ValidateCorpusValue(
            &raw mut s,
            get_0_4746(&raw const (*(*this).this_).domains_),
            *get_0_a0e4((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_0466::ValidateCorpusValue(
            &raw mut s,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            get_1_1a8c((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_4c38::ValidateCorpusValue(
            &raw mut s,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            get_2_b3b2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_3(ret: *mut Status, this: *const Self, I: integral_constant_usize_3) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_c3e7::ValidateCorpusValue(
            &raw mut s,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            get_3_019c((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_bebd_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_u32::ValidateCorpusValue(
            &raw mut s,
            get_0_6dc3(&raw const (*(*this).this_).domains_),
            *get_0_ElementOfImplCorpusType_u32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        InRangeImpl_u32::ValidateCorpusValue(
            &raw mut s,
            get_1_a27b(&raw const (*(*this).this_).domains_),
            get_1_ElementOfImplCorpusType_u32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_9f26_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_FuzzExtMulPairwiseTree::ValidateCorpusValue(
            &raw mut s,
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            *get_0_86fa((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        ElementOfImpl_FuzzExtMulPairwiseTree::ValidateCorpusValue(
            &raw mut s,
            get_1_73ea(&raw const (*(*this).this_).domains_),
            *get_1_29e2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_e246::ValidateCorpusValue(
            &raw mut s,
            get_2_21da(&raw const (*(*this).this_).domains_),
            get_2_9d0d((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        InRangeImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_),
            get_0_i8_ElementOfImplCorpusType_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        ElementOfImpl_i8::ValidateCorpusValue(
            &raw mut s,
            get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_),
            *get_1_i8_ElementOfImplCorpusType_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_a0e3_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_5faa::ValidateCorpusValue(
            &raw mut s,
            get_0_0957(&raw const (*(*this).this_).domains_),
            get_0_e767((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_e38c::ValidateCorpusValue(
            &raw mut s,
            get_1_e790(&raw const (*(*this).this_).domains_),
            get_1_cbca((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for OneOf() domain".as_ptr(), __size_: 32 });
    }
}

impl OneOfImpl_Domain_Value_566e {
    pub const kNumDomains: usize = 4;
}

impl OneOfImpl_Domain_Value_48b3 {
    pub const kNumDomains: usize = 3;
}

impl OneOfImpl_8399 {
    pub const kNumDomains: usize = 2;
}

impl OneOfImpl_9ab7 {
    pub const kNumDomains: usize = 2;
}

impl OneOfImpl_2538 {
    pub const kNumDomains: usize = 2;
}

impl OneOfImpl_9a48 {
    pub const kNumDomains: usize = 4;
}

impl OneOfImpl_2674 {
    pub const kNumDomains: usize = 4;
}

impl OneOfImpl_bebd {
    pub const kNumDomains: usize = 2;
}

impl OneOfImpl_9f26 {
    pub const kNumDomains: usize = 3;
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    pub const kNumDomains: usize = 2;
}

impl OneOfImpl_a0e3 {
    pub const kNumDomains: usize = 2;
}

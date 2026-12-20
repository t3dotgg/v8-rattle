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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_85709, __Cr___optional_move_base_2a4f5,
    __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_0988,
    __optional_move_base_2b07, __optional_move_base_6f69, __optional_move_base_712c, __optional_move_base_8618,
    __optional_move_base_CopyableAny_0, __optional_move_base_ba1d, __optional_move_base_e052,
    __optional_move_base_e903, __optional_move_base_ef52, __optional_move_base_list_tuple_i8_0,
    __optional_move_base_vector_u16_0, __optional_move_base_vector_u8_0, __optional_storage_base_65c1,
    __optional_storage_base_9345, __optional_storage_base_99a1, __optional_storage_base_CopyableAny,
    __optional_storage_base_e2d3, __optional_storage_base_f747, __optional_storage_base_list_tuple_i8,
    __optional_storage_base_tuple_list_CopyableAny, __optional_storage_base_vector_u16,
    __optional_storage_base_vector_u8, optional_581d, optional_720b, optional_a48c, optional_tuple_list_CopyableAny,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_BigO, vector_JsType, vector_u16};
use crate::lib::json::value::Value;
use crate::lib::list::{__Cr_list_f801f, list_CopyableAny, list_ff33, list_tuple_i8, list_tuple_string_CopyableAny};
use crate::lib::string::{basic_string, string___short};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_5e5fd, tuple_0142, tuple_03e4, tuple_043d, tuple_28e7, tuple_3512,
    tuple_7018, tuple_8f7e, tuple_Domain_Value_6703, tuple_Domain_Value_85b8, tuple_InRangeImpl_i8_ElementOfImpl_i8,
    tuple_cefd, tuple_e332, tuple_ea4e,
};
use crate::lib::variant::{
    __Cr_get_T_1362_010f7, __Cr_get_T_1362_0bc79, __Cr_get_T_1362_55f99, __Cr_get_T_1362_93131, __Cr_get_T_1362_9ed1f,
    __Cr_get_T_1362_c3c8f, __Cr_get_T_1362_c6f39, __Cr_get_T_1362_e5031, __Cr_get_T_1378_1c6b7, __Cr_get_T_1378_45a01,
    __Cr_get_T_1378_52a39, __Cr_get_T_1378_7ec69, __Cr_get_T_1378_99c31, __Cr_get_T_1378_a4a37, __Cr_get_T_1378_a6db1,
    __Cr_get_T_1378_c24db, __Cr_variant_38731, __Cr_variant_8a68b, __Cr_variant_f03ad, __base_0_af66,
    __base_1_CopyableAny_5146, __traits_296e, __traits_CopyableAny_afc7, __variant_detail___base_0c6d9,
    __variant_detail___base_30e35, __variant_detail___copy_assignment_c92f9, __variant_detail___copy_constructor_de01d,
    __variant_detail___copy_constructor_f4995, __variant_detail___traits_205bf, __variant_detail___traits_3951b,
    __variant_detail___union_5e2bd, __variant_detail___union_79a2d, __variant_detail___union_8360d,
    __variant_detail___union_c1de9, __variant_detail___union_d70fb, __variant_detail___union_ee079, variant_37e9,
    variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_ElementOfImplCorpusType_i32,
    variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_d3fa, variant_e1d0, variant_ede0,
    variant_i8_ElementOfImplCorpusType,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__optional::optional::__optional_move_base_b664;
use crate::test_::unittests::copies::lib::__utility::in_place::{
    in_place_index_0_, in_place_index_1_, in_place_index_2_, in_place_index_3_,
};
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_2246, __tuple_impl_2678, __tuple_impl_2773, __tuple_impl_477c, __tuple_impl_7b67, __tuple_impl_8387,
    __tuple_impl_9fdf, __tuple_impl_d4aa, get_0_0147, get_0_02d5, get_0_0957, get_0_3f3c, get_0_4746, get_0_4789,
    get_0_6ab7, get_0_6b95, get_0_6cd7, get_0_6dc3, get_0_7089, get_0_7ce6, get_0_7ebf, get_0_Domain_Value_5c01,
    get_0_Domain_Value_63b8, get_0_Domain_Value_9943, get_0_Domain_Value_b2b0, get_0_InRangeImpl_i8_7e27,
    get_0_InRangeImpl_i8_b1a3, get_0_a9dc, get_0_b40b, get_0_e590, get_1_3ebc, get_1_42f5, get_1_479c, get_1_4801,
    get_1_567b, get_1_5f6e, get_1_6a0f, get_1_73ea, get_1_Domain_Value_022c, get_1_Domain_Value_66cb,
    get_1_Domain_Value_a829, get_1_Domain_Value_d1a0, get_1_InRangeImpl_i8_510f, get_1_InRangeImpl_i8_e73b, get_1_a27b,
    get_1_a873, get_1_abaa, get_1_b1f6, get_1_c3d3, get_1_e4cc, get_1_e790, get_1_fee1, get_2_21da, get_2_221d,
    get_2_3689, get_2_9b1a, get_2_9dac, get_2_Domain_Value_45b6, get_2_Domain_Value_4779, get_2_Domain_Value_ee18,
    get_2_Domain_Value_eee4, get_2_b233, get_3_3047, get_3_461a, get_3_6ebc, get_3_Domain_Value_3fed,
    get_3_Domain_Value_84ce, get_3_b284,
};
use crate::test_::unittests::copies::lib::variant::{
    __union_1_0_CopyableAny_8e33, get_0_56a9, get_0_86fa, get_0_CopyableAny_7171, get_0_CopyableAny_9bd5,
    get_0_CopyableAny_d3b7, get_0_CopyableAny_fa7a, get_0_a7ee, get_0_d487, get_0_dfc6, get_0_e767,
    get_0_i8_ElementOfImplCorpusType, get_0_i8_ElementOfImplCorpusType_1378, get_1_29e2, get_1_3809, get_1_5438,
    get_1_8d26, get_1_CopyableAny_5b2f, get_1_CopyableAny_e6b4, get_1_cbca, get_1_e70a,
    get_1_i8_ElementOfImplCorpusType, get_1_i8_ElementOfImplCorpusType_1378, get_2_21bd, get_2_9d0d,
    get_2_CopyableAny_04f2, get_2_CopyableAny_8738, get_3_CopyableAny_0ef2, get_3_CopyableAny_505c, variant_1f78,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImpl_RecursionGroup_1_5817;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_1128, DomainBase_20f1, DomainBase_35d0, DomainBase_37e8, DomainBase_4bd9, DomainBase_5e44,
    DomainBase_9140, DomainBase_9b20, DomainBase_ArbitraryImpl_i32_i32, DomainBase_InRangeImpl_i8_i8,
    DomainBase_InRangeImpl_u32_u32, DomainBase_b357, DomainBase_bd3e, DomainBase_e16f, DomainBase_e4a2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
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
    VariantPrinter_Domain_Value_c3ea, VariantPrinter_a002, VariantPrinter_c13d, VariantPrinter_f640,
    internal_VariantPrinter_56465, internal_VariantPrinter_98591,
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
        DomainBase_5e44::ctor_DomainBase_5e44_ref(this as *mut DomainBase_5e44, p1 as *const DomainBase_5e44);
        tuple_Domain_Value_85b8::__Cr_ctor_tuple_Domain_Value_85b8_ref_4e3e1(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_566e_ref_1f4b6(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_5e44) = DomainBase_5e44::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_5e44);
        tuple_Domain_Value_85b8::__Cr_ctor_tuple_Domain_Value_85b8_ref_4735c(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_Domain_Value_85b8::__Cr_dtor_f1157(&raw mut (*this).domains_);
        DomainBase_5e44::domain_implementor_dtor_0bb06(this as *mut DomainBase_5e44);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value(
        this: *mut Self,
        domains: *mut Domain<Value>,
        domains_2: *mut Domain<Value>,
        domains_3: *mut Domain<Value>,
        domains_4: *mut Domain<Value>,
    ) {
        *(this as *mut DomainBase_5e44) = DomainBase_5e44::domain_implementor_new_cdcba();
        tuple_Domain_Value_85b8::ctor_Domain_Value_734a(
            &raw mut (*this).domains_,
            domains,
            domains_2,
            domains_3,
            domains_4,
        );
    }

    #[inline]
    pub unsafe fn Init(ret: *mut variant_CopyableAny_dc04, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>);
            DomainBase_5e44::domain_implementor_MaybeGetRandomSeed_BitGenRef_8c051(
                &raw mut seed,
                this as *mut DomainBase_5e44,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(
                    ret,
                    __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_e2903(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_1271e),
            OneOfImpl_Domain_Value_566e_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_CopyableAny_dc04,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_1271e > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_1271e);
            let mut index = variant_CopyableAny_dc04::__Cr_index_const_f7d35(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_1271e {
                index = index.wrapping_sub(internal_kNumDomains_1271e);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_d5e49(
                index,
                OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_f07fa(
                variant_CopyableAny_dc04::__Cr_index_const_f7d35(val),
                OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, v: *const variant_CopyableAny_dc04) {
        internal_Switch_4_Lambda_usize_Lambda_63_7393a(
            ret,
            variant_CopyableAny_dc04::__Cr_index_const_f7d35(v),
            OneOfImpl_Domain_Value_566e_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        v: *const Value,
    ) {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::__Cr_new_5e35f();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        internal_ApplyIndex_4_Lambda_Lambda_54_78dfc(OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_Domain_Value_c3ea {
        VariantPrinter_Domain_Value_c3ea { inner: &raw const (*this).domains_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_dc04, __optional_move_base_ba1d>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_Domain_Value_6730(ret, &raw const (*this).domains_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_CopyableAny_dc04) {
        SerializeWithDomainVariant_Domain_Value_3917(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_CopyableAny_dc04,
    ) {
        internal_Switch_4_Lambda_usize_Lambda_63_1de6c(
            ret,
            variant_CopyableAny_dc04::__Cr_index_const_f7d35(corpus_value),
            OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_f5b15<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub base: DomainBase<
        internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
        T,
        __Cr_variant_8a68b<
            U,
            V,
            W,
            __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
        >,
    >,
    pub domains_: __Cr_tuple_5e5fd<Inner0, Inner1, Inner2, Y>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W, X)>,
}

pub type OneOfImpl_Domain_Value_48b3 = internal_OneOfImpl_f5b15<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

impl rt::Destroy for OneOfImpl_Domain_Value_48b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_Domain_Value_48b3) { OneOfImpl_Domain_Value_48b3::internal_dtor_fe10a(this) }
}

impl OneOfImpl_Domain_Value_48b3 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_48b3_ref_1f672(this: *mut Self, p1: *const Self) {
        DomainBase_bd3e::ctor_DomainBase_bd3e_ref(this as *mut DomainBase_bd3e, p1 as *const DomainBase_bd3e);
        tuple_Domain_Value_6703::__Cr_ctor_tuple_Domain_Value_6703_ref_9b9df(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_Domain_Value_48b3_ref_f2bbe(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_bd3e) = DomainBase_bd3e::domain_implementor_new_T_b91c1(p1 as *mut DomainBase_bd3e);
        tuple_Domain_Value_6703::__Cr_ctor_tuple_Domain_Value_6703_ref_c1443(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_fe10a(this: *mut Self) {
        tuple_Domain_Value_6703::__Cr_dtor_4502b(&raw mut (*this).domains_);
        DomainBase_bd3e::domain_implementor_dtor_13463(this as *mut DomainBase_bd3e);
    }

    #[inline]
    pub unsafe fn ctor_Domain_Value(
        this: *mut Self,
        domains: *mut Domain<Value>,
        domains_2: *mut MapImpl_fn_fb3d,
        domains_3: *mut MapImpl_fn_9d1d,
    ) {
        *(this as *mut DomainBase_bd3e) = DomainBase_bd3e::domain_implementor_new_5fa2b();
        tuple_Domain_Value_6703::ctor_Domain_Value_1670(&raw mut (*this).domains_, domains, domains_2, domains_3);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_3a908(
        ret: *mut variant_CopyableAny_f486,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>);
            DomainBase_bd3e::domain_implementor_MaybeGetRandomSeed_BitGenRef_7a456(
                &raw mut seed,
                this as *mut DomainBase_bd3e,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_to_bool_const_a5a8d(
                &raw const seed,
            ) {
                variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(
                    ret,
                    __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_op_deref_6c06b(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_3_Lambda_usize_Lambda_63_e075c(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_e4a7d),
            OneOfImpl_Domain_Value_48b3_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Mutate_variant_CopyableAny_f486_ref(
        this: *mut Self,
        val: *mut variant_CopyableAny_f486,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_e4a7d > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_e4a7d);
            let mut index = variant_CopyableAny_f486::__Cr_index_const_c68d5(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_e4a7d {
                index = index.wrapping_sub(internal_kNumDomains_e4a7d);
            }
            internal_Switch_3_Lambda_usize_Lambda_63_1892b(
                index,
                OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_3_Lambda_usize_Lambda_63_c7254(
                variant_CopyableAny_f486::__Cr_index_const_c68d5(val),
                OneOfImpl_Domain_Value_48b3_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue_variant_CopyableAny_f486_ref(
        ret: *mut Value,
        this: *const Self,
        v: *const variant_CopyableAny_f486,
    ) {
        internal_Switch_3_Lambda_usize_Lambda_63_5ab69(
            ret,
            variant_CopyableAny_f486::__Cr_index_const_c68d5(v),
            OneOfImpl_Domain_Value_48b3_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
        this: *const Self,
        v: *const Value,
    ) {
        *ret = __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::__Cr_new_5e35f();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        internal_ApplyIndex_3_Lambda_Lambda_54_72b05(OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_caac4(
        ret: *mut __Cr_optional_695cf<variant_CopyableAny_f486, __optional_move_base_e903>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_Domain_Value_eef8(ret, &raw const (*this).domains_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_CopyableAny_f486_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_CopyableAny_f486,
    ) {
        SerializeWithDomainVariant_Domain_Value_8e85(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_CopyableAny_f486_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_CopyableAny_f486,
    ) {
        internal_Switch_3_Lambda_usize_Lambda_63_dd397(
            ret,
            variant_CopyableAny_f486::__Cr_index_const_c68d5(corpus_value),
            OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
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
        DomainBase_9140::ctor_DomainBase_9140_ref(this as *mut DomainBase_9140, p1 as *const DomainBase_9140);
        tuple_3512::__Cr_ctor_tuple_3512_ref_c33a2(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_8399_ref_11e0f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9140) = DomainBase_9140::new_DomainBase_9140_ref(p1 as *mut DomainBase_9140);
        tuple_3512::__Cr_ctor_tuple_3512_ref_668da(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_3512::__Cr_dtor_32de9(&raw mut (*this).domains_);
        DomainBase_9140::domain_implementor_dtor_5525b(this as *mut DomainBase_9140);
    }

    #[inline]
    pub unsafe fn ctor_AggregateOfImpl_RecursionGroup_1_5817(
        this: *mut Self,
        domains: *mut AggregateOfImpl_RecursionGroup_1_5817,
        domains_2: *mut AggregateOfImpl_RecursionGroup_1_5817,
    ) {
        *(this as *mut DomainBase_9140) = DomainBase_9140::domain_implementor_new_7114d();
        tuple_3512::ctor_10ed(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn Init(ret: *mut variant_37e9, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<variant_37e9, __optional_move_base_b664>);
            DomainBase_9140::domain_implementor_MaybeGetRandomSeed_BitGenRef_7db44(
                &raw mut seed,
                this as *mut DomainBase_9140,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_to_bool_const_b3ec5(&raw const seed)
            {
                variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(
                    ret,
                    __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_op_deref_44aac(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_9a049(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_8399_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_37e9,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = variant_37e9::__Cr_index_const_791c8(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_ea024(
                index,
                OneOfImpl_8399_Mutate_Lambda_75 { this_: this, val, prng: &raw mut prng },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_3f982(
                variant_37e9::__Cr_index_const_791c8(val),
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

    #[inline]
    pub unsafe fn GetValue(ret: *mut RecursionGroup, this: *const Self, v: *const variant_37e9) {
        internal_Switch_2_Lambda_usize_Lambda_63_76bdf(
            ret,
            variant_37e9::__Cr_index_const_791c8(v),
            OneOfImpl_8399_GetValue_Lambda { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
        this: *const Self,
        v: *const RecursionGroup,
    ) {
        *ret = __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::__Cr_new_4e2b1();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImpl_8399_FromValue_Lambda_96 { this_: this, v, res: ret };
        internal_ApplyIndex_2_Lambda_Lambda_54_c7fd8(OneOfImpl_8399_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_a002 {
        VariantPrinter_a002 { inner: &raw const (*this).domains_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_f6e0(ret, &raw const (*this).domains_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_37e9) {
        SerializeWithDomainVariant_903d(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_37e9) {
        internal_Switch_2_Lambda_usize_Lambda_63_2fefe(
            ret,
            variant_37e9::__Cr_index_const_791c8(corpus_value),
            OneOfImpl_8399_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V> {
    pub base: DomainBase<
        internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
        T,
        U,
        __Cr_vector_a38e9<U, allocator<U>>,
        __Cr_vector_a38e9<T, allocator<T>>,
    >,
    pub domains_: __Cr_tuple_273e7<Inner0, Inner1, V>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_9ab7 = internal_OneOfImpl_8f627<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

impl rt::Destroy for OneOfImpl_9ab7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_9ab7) { OneOfImpl_9ab7::internal_dtor_323b9(this) }
}

impl OneOfImpl_9ab7 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9ab7_ref_faf07(this: *mut Self, p1: *const Self) {
        DomainBase_9b20::domain_implementor_ctor_T_3799d(this as *mut DomainBase_9b20, p1 as *const DomainBase_9b20);
        tuple_0142::__Cr_ctor_tuple_0142_ref_b03bc(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9ab7_ref_9813f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9b20) = DomainBase_9b20::domain_implementor_new_T_a1dd5(p1 as *mut DomainBase_9b20);
        tuple_0142::__Cr_ctor_tuple_0142_ref_a3ac3(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_dtor_323b9(this: *mut Self) {
        tuple_0142::__Cr_dtor_be269(&raw mut (*this).domains_);
        DomainBase_9b20::domain_implementor_dtor_67ebf(this as *mut DomainBase_9b20);
    }

    #[inline]
    pub unsafe fn ctor_BitFlagCombinationOfImpl_Flag(
        this: *mut Self,
        domains: *mut BitFlagCombinationOfImpl_Flag,
        domains_2: *mut BitFlagCombinationOfImpl_Flag,
    ) {
        *(this as *mut DomainBase_9b20) = DomainBase_9b20::domain_implementor_new_3d4ba();
        tuple_0142::ctor_0263(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_93a1a(this: *mut Self, mut prng: BitGenRef) -> variant_ExitCodeT_SignalT {
        let mut seed =
            DomainBase_9b20::domain_implementor_MaybeGetRandomSeed_BitGenRef_0681f(this as *mut DomainBase_9b20, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_op_deref_67575(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_8ca12(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_9ab7_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_variant_Flag_Flag_ref(
        this: *mut Self,
        val: *mut variant_ExitCodeT_SignalT,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = (*val).__Cr_index_const_55223();
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_59789(
                index,
                OneOfImpl_9ab7_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_0a6de(
                (*val).__Cr_index_const_55223(),
                OneOfImpl_9ab7_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue_variant_Flag_Flag_ref(this: *const Self, v: *const variant_ExitCodeT_SignalT) -> Flag {
        internal_Switch_2_Lambda_usize_Lambda_63_0a622(
            (*v).__Cr_index_const_55223(),
            OneOfImpl_9ab7_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_Flag_ref(
        this: *const Self,
        v: *const Flag,
    ) -> __Cr_optional_15d95<variant_ExitCodeT_SignalT> {
        let mut res = __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::__Cr_new_0c043();
        let try_one_corpus =
            OneOfImpl_9ab7_FromValue_Lambda_96 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        internal_ApplyIndex_2_Lambda_Lambda_54_f1e6c(OneOfImpl_9ab7_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_5ce3e(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_15d95<variant_ExitCodeT_SignalT> {
        ParseWithDomainVariant_b970(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_Flag_Flag_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ExitCodeT_SignalT,
    ) {
        SerializeWithDomainVariant_99d0(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_Flag_Flag_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ExitCodeT_SignalT,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_cc8f8(
            ret,
            (*corpus_value).__Cr_index_const_55223(),
            OneOfImpl_9ab7_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

pub type OneOfImpl_2538 = internal_OneOfImpl_8f627<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

impl rt::Destroy for OneOfImpl_2538 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_2538) { OneOfImpl_2538::internal_dtor_dd952(this) }
}

impl OneOfImpl_2538 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2538_ref_6d7c1(this: *mut Self, p1: *const Self) {
        DomainBase_20f1::domain_implementor_ctor_T_90171(this as *mut DomainBase_20f1, p1 as *const DomainBase_20f1);
        tuple_043d::__Cr_ctor_tuple_043d_ref_afc06(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_2538_ref_a9894(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_20f1) = DomainBase_20f1::domain_implementor_new_T_4401b(p1 as *mut DomainBase_20f1);
        tuple_043d::__Cr_ctor_tuple_043d_ref_123ff(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_dtor_dd952(this: *mut Self) {
        tuple_043d::__Cr_dtor_88bb9(&raw mut (*this).domains_);
        DomainBase_20f1::domain_implementor_dtor_d1367(this as *mut DomainBase_20f1);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i32(
        this: *mut Self,
        domains: *mut ElementOfImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
    ) {
        *(this as *mut DomainBase_20f1) = DomainBase_20f1::domain_implementor_new_a7feb();
        tuple_043d::ctor_c2cb(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_f5a41(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_ElementOfImplCorpusType_i32 {
        let mut seed =
            DomainBase_20f1::domain_implementor_MaybeGetRandomSeed_BitGenRef_30ad5(this as *mut DomainBase_20f1, prng);
        if __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_to_bool_const_7821f(&raw const seed) {
            return *__Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_op_deref_c7901(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_f1024(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_2538_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_variant_ElementOfImplCorpusType_i32_ref(
        this: *mut Self,
        val: *mut variant_ElementOfImplCorpusType_i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = (*val).__Cr_index_const_55223();
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_a76e9(
                index,
                OneOfImpl_2538_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_069d0(
                (*val).__Cr_index_const_55223(),
                OneOfImpl_2538_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue_variant_ElementOfImplCorpusType_i32_ref(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_i32,
    ) -> i32 {
        internal_Switch_2_Lambda_usize_Lambda_63_a00c3(
            (*v).__Cr_index_const_55223(),
            OneOfImpl_2538_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_i32_ref(
        this: *const Self,
        v: *const i32,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32> {
        let mut res = __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::__Cr_new_0c043();
        let try_one_corpus =
            OneOfImpl_2538_FromValue_Lambda_96 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        internal_ApplyIndex_2_Lambda_Lambda_54_7a0b1(OneOfImpl_2538_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_77229(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32> {
        ParseWithDomainVariant_dffd(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_ElementOfImplCorpusType_i32_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_i32,
    ) {
        SerializeWithDomainVariant_3f0b(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_ElementOfImplCorpusType_i32_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_i32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_d69c3(
            ret,
            (*corpus_value).__Cr_index_const_55223(),
            OneOfImpl_2538_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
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
        tuple_28e7::__Cr_dtor_17919(&raw mut (*this).domains_);
        DomainBase_35d0::dtor(this as *mut DomainBase_35d0);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u8(
        this: *mut Self,
        domains: *mut ElementOfImpl<vector_JsType>,
        domains_2: *mut SequenceContainerOfImpl_vector_u8_8317,
        domains_3: *mut SequenceContainerOfImpl_vector_u8_7bbb,
        domains_4: *mut SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    ) {
        *(this as *mut DomainBase_35d0) = DomainBase_35d0::new();
        tuple_28e7::ctor_1564(&raw mut (*this).domains_, domains, domains_2, domains_3, domains_4);
    }

    #[inline]
    pub unsafe fn Init(ret: *mut variant_d3fa, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>);
            DomainBase_35d0::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_35d0, prng);
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_to_bool_const_a5a8d(&raw const seed)
            {
                variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(
                    ret,
                    __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_66ab6(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_1271e),
            OneOfImpl_9a48_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_d3fa,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_1271e > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_1271e);
            let mut index = variant_d3fa::__Cr_index_const_f7d35(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_1271e {
                index = index.wrapping_sub(internal_kNumDomains_1271e);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_d76ae(
                index,
                OneOfImpl_9a48_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_210ab(
                variant_d3fa::__Cr_index_const_f7d35(val),
                OneOfImpl_9a48_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_JsType, this: *const Self, v: *const variant_d3fa) {
        internal_Switch_4_Lambda_usize_Lambda_63_06951(
            ret,
            variant_d3fa::__Cr_index_const_f7d35(v),
            OneOfImpl_9a48_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        v: *const vector_JsType,
    ) {
        *ret = __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::__Cr_new_5e35f();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImpl_9a48_FromValue_Lambda_96 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        internal_ApplyIndex_4_Lambda_Lambda_54_63631(OneOfImpl_9a48_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_c13d {
        VariantPrinter_c13d { inner: &raw const (*this).domains_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<variant_d3fa, __optional_move_base_6f69>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_b285(ret, &raw const (*this).domains_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_d3fa) {
        SerializeWithDomainVariant_e74e(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_d3fa) {
        internal_Switch_4_Lambda_usize_Lambda_63_85ea7(
            ret,
            variant_d3fa::__Cr_index_const_f7d35(corpus_value),
            OneOfImpl_9a48_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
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
        tuple_e332::__Cr_dtor_035ea(&raw mut (*this).domains_);
        DomainBase_e16f::dtor(this as *mut DomainBase_e16f);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u16(
        this: *mut Self,
        domains: *mut ElementOfImpl<vector_u16>,
        domains_2: *mut SequenceContainerOfImpl_vector_u16_fa3a,
        domains_3: *mut SequenceContainerOfImpl_vector_u16_fd77,
        domains_4: *mut SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    ) {
        *(this as *mut DomainBase_e16f) = DomainBase_e16f::new();
        tuple_e332::ctor_28ce(&raw mut (*this).domains_, domains, domains_2, domains_3, domains_4);
    }

    #[inline]
    pub unsafe fn Init(ret: *mut variant_e1d0, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(__Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>);
            DomainBase_e16f::MaybeGetRandomSeed(&raw mut seed, this as *mut DomainBase_e16f, prng);
            let _seed = rt::guard(&raw mut seed);
            if __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_to_bool_const_a5a8d(&raw const seed)
            {
                variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(
                    ret,
                    __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_op_deref_6c06b(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_4_Lambda_usize_Lambda_63_e2417(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_1271e),
            OneOfImpl_2674_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_e1d0,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_1271e > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_1271e);
            let mut index = variant_e1d0::__Cr_index_const_f7d35(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_1271e {
                index = index.wrapping_sub(internal_kNumDomains_1271e);
            }
            internal_Switch_4_Lambda_usize_Lambda_63_38011(
                index,
                OneOfImpl_2674_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_4_Lambda_usize_Lambda_63_26d07(
                variant_e1d0::__Cr_index_const_f7d35(val),
                OneOfImpl_2674_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u16, this: *const Self, v: *const variant_e1d0) {
        internal_Switch_4_Lambda_usize_Lambda_63_f00e8(
            ret,
            variant_e1d0::__Cr_index_const_f7d35(v),
            OneOfImpl_2674_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        v: *const vector_u16,
    ) {
        *ret = __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::__Cr_new_5e35f();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImpl_2674_FromValue_Lambda_96 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        internal_ApplyIndex_4_Lambda_Lambda_54_01a54(OneOfImpl_2674_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_f640 {
        VariantPrinter_f640 { inner: &raw const (*this).domains_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<variant_e1d0, __optional_move_base_0988>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_4665(ret, &raw const (*this).domains_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_e1d0) {
        SerializeWithDomainVariant_9de9(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_e1d0) {
        internal_Switch_4_Lambda_usize_Lambda_63_769cd(
            ret,
            variant_e1d0::__Cr_index_const_f7d35(corpus_value),
            OneOfImpl_2674_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

pub type OneOfImpl_bebd = internal_OneOfImpl_8f627<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

impl rt::Destroy for OneOfImpl_bebd {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_bebd) { OneOfImpl_bebd::internal_dtor_36976(this) }
}

impl OneOfImpl_bebd {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_bebd_ref_dd6e4(this: *mut Self, p1: *const Self) {
        DomainBase_4bd9::domain_implementor_ctor_T_f5769(this as *mut DomainBase_4bd9, p1 as *const DomainBase_4bd9);
        tuple_03e4::__Cr_ctor_tuple_03e4_ref_7d08a(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_bebd_ref_5875b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_4bd9) = DomainBase_4bd9::domain_implementor_new_T_496c3(p1 as *mut DomainBase_4bd9);
        tuple_03e4::__Cr_ctor_tuple_03e4_ref_172bd(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_dtor_36976(this: *mut Self) {
        tuple_03e4::__Cr_dtor_f1cb4(&raw mut (*this).domains_);
        DomainBase_4bd9::domain_implementor_dtor_de75d(this as *mut DomainBase_4bd9);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_u32(
        this: *mut Self,
        domains: *mut ElementOfImpl<u32, vector_BigO>,
        domains_2: *mut InRangeImpl<u32>,
    ) {
        *(this as *mut DomainBase_4bd9) = DomainBase_4bd9::domain_implementor_new_c18aa();
        tuple_03e4::ctor_ad2e(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_43c0f(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_ElementOfImplCorpusType_u32 {
        let mut seed =
            DomainBase_4bd9::domain_implementor_MaybeGetRandomSeed_BitGenRef_480a2(this as *mut DomainBase_4bd9, prng);
        if __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_to_bool_const_7821f(&raw const seed) {
            return *__Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_op_deref_c7901(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_62477(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_bebd_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_variant_ElementOfImplCorpusType_u32_ref(
        this: *mut Self,
        val: *mut variant_ElementOfImplCorpusType_u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = (*val).__Cr_index_const_55223();
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_3a787(
                index,
                OneOfImpl_bebd_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_19028(
                (*val).__Cr_index_const_55223(),
                OneOfImpl_bebd_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue_variant_ElementOfImplCorpusType_u32_ref(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) -> u32 {
        internal_Switch_2_Lambda_usize_Lambda_63_ff805(
            (*v).__Cr_index_const_55223(),
            OneOfImpl_bebd_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_u32_ref(
        this: *const Self,
        v: *const u32,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut res = __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_0c043();
        let try_one_corpus =
            OneOfImpl_bebd_FromValue_Lambda_96 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        internal_ApplyIndex_2_Lambda_Lambda_54_02305(OneOfImpl_bebd_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_5cbc7(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        ParseWithDomainVariant_c614(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_ElementOfImplCorpusType_u32_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) {
        SerializeWithDomainVariant_e9c3(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_ElementOfImplCorpusType_u32_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_u32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_bd37b(
            ret,
            (*corpus_value).__Cr_index_const_55223(),
            OneOfImpl_bebd_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

pub type OneOfImpl_9f26 = internal_OneOfImpl_f5b15<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

impl rt::Destroy for OneOfImpl_9f26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_9f26) { OneOfImpl_9f26::internal_dtor_72f7c(this) }
}

impl OneOfImpl_9f26 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9f26_ref_76ed3(this: *mut Self, p1: *const Self) {
        DomainBase_37e8::domain_implementor_ctor_T_14bf7(this as *mut DomainBase_37e8, p1 as *const DomainBase_37e8);
        tuple_8f7e::__Cr_ctor_tuple_8f7e_ref_0fa97(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_9f26_ref_56dfa(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_37e8) = DomainBase_37e8::domain_implementor_new_T_b2be5(p1 as *mut DomainBase_37e8);
        tuple_8f7e::__Cr_ctor_tuple_8f7e_ref_19106(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_dtor_72f7c(this: *mut Self) {
        tuple_8f7e::__Cr_dtor_282c3(&raw mut (*this).domains_);
        DomainBase_37e8::domain_implementor_dtor_4d371(this as *mut DomainBase_37e8);
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_FuzzExtMulPairwiseTree(
        this: *mut Self,
        domains: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
        domains_2: *mut ElementOfImpl<FuzzExtMulPairwiseTree>,
        domains_3: *mut MapImpl_Lambda_e246,
    ) {
        *(this as *mut DomainBase_37e8) = DomainBase_37e8::domain_implementor_new_27332();
        tuple_8f7e::ctor_3369(&raw mut (*this).domains_, domains, domains_2, domains_3);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_4c6f9(this: *mut Self, mut prng: BitGenRef) -> variant_ede0 {
        let mut seed =
            DomainBase_37e8::domain_implementor_MaybeGetRandomSeed_BitGenRef_08c4d(this as *mut DomainBase_37e8, prng);
        if __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_to_bool_const_47481(&raw const seed) {
            return *__Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_op_deref_0e987(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_3_Lambda_usize_Lambda_63_29220(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_e4a7d),
            OneOfImpl_9f26_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_ede0,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_e4a7d > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_e4a7d);
            let mut index = variant_ede0::__Cr_index_const_8e5e9(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_e4a7d {
                index = index.wrapping_sub(internal_kNumDomains_e4a7d);
            }
            internal_Switch_3_Lambda_usize_Lambda_63_d2a26(
                index,
                OneOfImpl_9f26_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_3_Lambda_usize_Lambda_63_8b687(
                variant_ede0::__Cr_index_const_8e5e9(val),
                OneOfImpl_9f26_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_ede0) -> FuzzExtMulPairwiseTree {
        internal_Switch_3_Lambda_usize_Lambda_63_2f7fd(
            variant_ede0::__Cr_index_const_8e5e9(v),
            OneOfImpl_9f26_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_FuzzExtMulPairwiseTree_ref(
        this: *const Self,
        v: *const FuzzExtMulPairwiseTree,
    ) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
        let mut res = __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::__Cr_new_9b70d();
        let try_one_corpus =
            OneOfImpl_9f26_FromValue_Lambda_96 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        internal_ApplyIndex_3_Lambda_Lambda_54_b9362(OneOfImpl_9f26_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_e4ca4(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<variant_ede0, __optional_move_base_e052> {
        ParseWithDomainVariant_a200(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_ede0) {
        SerializeWithDomainVariant_9db2(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_ede0) {
        internal_Switch_3_Lambda_usize_Lambda_63_801f7(
            ret,
            variant_ede0::__Cr_index_const_8e5e9(corpus_value),
            OneOfImpl_9f26_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 = internal_OneOfImpl_8f627<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

impl rt::Destroy for OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8) {
        OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8::internal_dtor_d3e13(this)
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_5c407(this: *mut Self, p1: *const Self) {
        DomainBase_b357::domain_implementor_ctor_T_2fe49(this as *mut DomainBase_b357, p1 as *const DomainBase_b357);
        tuple_InRangeImpl_i8_ElementOfImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ElementOfImpl_i8_ref_48663(
            &raw mut (*this).domains_,
            &raw const (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ref_76211(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_b357) = DomainBase_b357::domain_implementor_new_T_0aead(p1 as *mut DomainBase_b357);
        tuple_InRangeImpl_i8_ElementOfImpl_i8::__Cr_ctor_tuple_InRangeImpl_i8_ElementOfImpl_i8_ref_145f3(
            &raw mut (*this).domains_,
            &raw mut (*p1).domains_,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_d3e13(this: *mut Self) {
        tuple_InRangeImpl_i8_ElementOfImpl_i8::__Cr_dtor_ff65a(&raw mut (*this).domains_);
        DomainBase_b357::domain_implementor_dtor_82bd1(this as *mut DomainBase_b357);
    }

    #[inline]
    pub unsafe fn ctor_InRangeImpl_i8(
        this: *mut Self,
        domains: *mut InRangeImpl<i8>,
        domains_2: *mut ElementOfImpl<i8>,
    ) {
        *(this as *mut DomainBase_b357) = DomainBase_b357::domain_implementor_new_378f6();
        tuple_InRangeImpl_i8_ElementOfImpl_i8::ctor_InRangeImpl_i8_5542(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_9952d(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_i8_ElementOfImplCorpusType {
        let mut seed =
            DomainBase_b357::domain_implementor_MaybeGetRandomSeed_BitGenRef_e3b3d(this as *mut DomainBase_b357, prng);
        if __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_to_bool_const_7821f(&raw const seed) {
            return *__Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_op_deref_c7901(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_eaf54(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda {
                this_: this,
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn Mutate_variant_i8_ElementOfImplCorpusType_ref(
        this: *mut Self,
        val: *mut variant_i8_ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = (*val).__Cr_index_const_55223();
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_567f4(
                index,
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_85dea(
                (*val).__Cr_index_const_55223(),
                OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_80 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue_variant_i8_ElementOfImplCorpusType_ref(
        this: *const Self,
        v: *const variant_i8_ElementOfImplCorpusType,
    ) -> i8 {
        internal_Switch_2_Lambda_usize_Lambda_63_a681f(
            (*v).__Cr_index_const_55223(),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue(
        this: *const Self,
        v: *const i8,
    ) -> __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
        let mut res = __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::__Cr_new_0c043();
        let try_one_corpus = OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 {
            this_: this,
            v,
            res: &raw mut res,
            _of: std::marker::PhantomData,
        };
        internal_ApplyIndex_2_Lambda_Lambda_54_2323e(OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_90869(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType> {
        ParseWithDomainVariant_InRangeImpl_i8_b8e5(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_i8_ElementOfImplCorpusType_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_i8_ElementOfImplCorpusType,
    ) {
        SerializeWithDomainVariant_InRangeImpl_i8_ElementOfImpl_i8(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_i8_ElementOfImplCorpusType_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_i8_ElementOfImplCorpusType,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_c3331(
            ret,
            (*corpus_value).__Cr_index_const_55223(),
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

pub type OneOfImpl_a0e3 =
    internal_OneOfImpl_8f627<MapImpl_Lambda_5faa, MapImpl_Lambda_e38c, ValType, variant_1f78, __tuple_impl_d4aa>;

impl rt::Destroy for OneOfImpl_a0e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl_a0e3) { OneOfImpl_a0e3::internal_dtor_a5d5e(this) }
}

impl OneOfImpl_a0e3 {
    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_a0e3_ref_a0537(this: *mut Self, p1: *const Self) {
        DomainBase_e4a2::domain_implementor_ctor_T_d5239(this as *mut DomainBase_e4a2, p1 as *const DomainBase_e4a2);
        tuple_ea4e::__Cr_ctor_tuple_ea4e_ref_6725a(&raw mut (*this).domains_, &raw const (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_ctor_OneOfImpl_a0e3_ref_2726b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_e4a2) = DomainBase_e4a2::domain_implementor_new_T_15daf(p1 as *mut DomainBase_e4a2);
        tuple_ea4e::__Cr_ctor_tuple_ea4e_ref_85908(&raw mut (*this).domains_, &raw mut (*p1).domains_);
    }

    #[inline]
    pub unsafe fn internal_dtor_a5d5e(this: *mut Self) {
        tuple_ea4e::__Cr_dtor_5a5b1(&raw mut (*this).domains_);
        DomainBase_e4a2::domain_implementor_dtor_cec89(this as *mut DomainBase_e4a2);
    }

    #[inline]
    pub unsafe fn ctor_MapImpl_Lambda_5faa(
        this: *mut Self,
        domains: *mut MapImpl_Lambda_5faa,
        domains_2: *mut MapImpl_Lambda_e38c,
    ) {
        *(this as *mut DomainBase_e4a2) = DomainBase_e4a2::domain_implementor_new_79f5f();
        tuple_ea4e::ctor_cdd6(&raw mut (*this).domains_, domains, domains_2);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_c23f8(this: *mut Self, mut prng: BitGenRef) -> variant_1f78 {
        let mut seed =
            DomainBase_e4a2::domain_implementor_MaybeGetRandomSeed_BitGenRef_91a80(this as *mut DomainBase_e4a2, prng);
        if __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_to_bool_const_47481(&raw const seed) {
            return *__Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_op_deref_0e987(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        internal_Switch_2_Lambda_usize_Lambda_63_986ca(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, internal_kNumDomains_6bf43),
            OneOfImpl_a0e3_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_1f78,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if internal_kNumDomains_6bf43 > 1 && !only_shrink && Bernoulli_BitGenRef_ref(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, internal_kNumDomains_6bf43);
            let mut index = variant_1f78::index(val);
            index = index.wrapping_add(offset);
            if index >= internal_kNumDomains_6bf43 {
                index = index.wrapping_sub(internal_kNumDomains_6bf43);
            }
            internal_Switch_2_Lambda_usize_Lambda_63_23042(
                index,
                OneOfImpl_a0e3_Mutate_Lambda_75 {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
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
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_1f78) -> ValType {
        internal_Switch_2_Lambda_usize_Lambda_63_98d04(
            variant_1f78::index(v),
            OneOfImpl_a0e3_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_ValType_ref(
        this: *const Self,
        v: *const ValType,
    ) -> __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
        let mut res = __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::__Cr_new_9b70d();
        let try_one_corpus =
            OneOfImpl_a0e3_FromValue_Lambda_96 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        internal_ApplyIndex_2_Lambda_Lambda_54_f86ca(OneOfImpl_a0e3_FromValue_Lambda_108 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_c2085(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<variant_1f78, __optional_move_base_712c> {
        ParseWithDomainVariant_c32d(&raw const (*this).domains_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_1f78) {
        SerializeWithDomainVariant_e524(ret, &raw const (*this).domains_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_1f78) {
        internal_Switch_2_Lambda_usize_Lambda_63_08086(
            ret,
            variant_1f78::index(corpus_value),
            OneOfImpl_a0e3_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Init_Lambda_59_76013<Inner0, Inner1, T, U, V> {
    pub this_: *mut internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_76013<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Init_Lambda_59_ffcb3<Inner0, Inner1, Inner2, Inner3, T = OneOfImpl_2674> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3)>,
}

pub type OneOfImpl_2674_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_ffcb3<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_Init_Lambda {
    pub this_: *mut OneOfImpl_8399,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Init_Lambda_59_4f8ed<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub this_: *mut internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W, X)>,
}

pub type OneOfImpl_9f26_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_4f8ed<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_76013<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_Init_Lambda =
    internal_OneOfImpl_Init_Lambda_59_4f8ed<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_76013<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

pub type OneOfImpl_bebd_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_76013<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_ffcb3<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
>;

pub type OneOfImpl_9a48_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_ffcb3<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
>;

pub type OneOfImpl_a0e3_Init_Lambda = internal_OneOfImpl_Init_Lambda_59_76013<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_efafc(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(
                t_1.p(),
                get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(in_place_index_0, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_61fbf(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(
                t_1.p(),
                get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(in_place_index_1, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_59_7042d(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(
                t_1.p(),
                get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(in_place_index_2, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_59_9e896(
        ret: *mut variant_CopyableAny_dc04,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(
                t_1.p(),
                get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_Domain_Value_48b3_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_7a081(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, CopyableAny);
            Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(
                t_1.p(),
                get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(in_place_index_0, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_b0806(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_CopyableAny>);
            MapImpl_fn_fb3d::internal_Init_BitGenRef_3931d(
                t_1.p(),
                get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_f486::ctor_1_a546(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_59_0e0f3(
        ret: *mut variant_CopyableAny_f486,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_tuple_string_CopyableAny>);
            MapImpl_fn_9d1d::internal_Init_BitGenRef_64fde(
                t_1.p(),
                get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            );
            variant_CopyableAny_f486::ctor_2_88f0(ret, in_place_index_2, t_1.live());
        }
    }
}

impl OneOfImpl_8399_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_37e9,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            AggregateOfImpl_RecursionGroup_1_5817::internal_Init_BitGenRef_b8afb(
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
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, tuple_7018);
            AggregateOfImpl_RecursionGroup_1_5817::internal_Init_BitGenRef_b8afb(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_d30c5(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ExitCodeT_SignalT {
        variant_ExitCodeT_SignalT::new_in_place_index_t_0(
            in_place_index_0,
            BitFlagCombinationOfImpl_Flag::Init(get_0_4789(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_85ddf(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ExitCodeT_SignalT {
        variant_ExitCodeT_SignalT::new_in_place_index_t_1(
            in_place_index_1,
            BitFlagCombinationOfImpl_Flag::Init(get_1_4801(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_2538_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_1bf9e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_i32 {
        variant_ElementOfImplCorpusType_i32::new_in_place_index_t_0(
            in_place_index_0,
            <ElementOfImpl<i32>>::internal_Init_BitGenRef_9e4e4(
                get_0_6b95(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_e415a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_i32 {
        variant_ElementOfImplCorpusType_i32::new_in_place_index_t_1(
            in_place_index_1,
            ArbitraryImpl::<i32>::internal_Init_BitGenRef_2cca6(
                get_1_5f6e(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImpl_9a48_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_24149(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = variant_d3fa::new_in_place_index_t_0(
            in_place_index_0,
            <ElementOfImpl<vector_JsType>>::internal_Init_BitGenRef_d2264(
                get_0_b40b(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_0b7b9(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, list_ff33);
            SequenceContainerOfImplBase_83d6::internal_Init_BitGenRef_a0342(
                t_1.p(),
                get_1_a873(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_83d6,
                *(*this).prng,
            );
            variant_d3fa::ctor_in_place_index_t_1(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_59_eec40(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, list_tuple_i8);
            SequenceContainerOfImplBase_03ff::internal_Init_BitGenRef_ee2a1(
                t_1.p(),
                get_2_9b1a(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_03ff,
                *(*this).prng,
            );
            variant_d3fa::ctor_in_place_index_t_2(ret, in_place_index_2, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_59_23adf(
        ret: *mut variant_d3fa,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, vector_JsType);
            SequenceContainerOfImplBase_d233::internal_Init_BitGenRef_3e620(
                t_1.p(),
                get_3_b284(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_d233,
                *(*this).prng,
            );
            variant_d3fa::new_in_place_index_t_3(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_2674_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_3c376(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = variant_e1d0::new_in_place_index_t_0(
            in_place_index_0,
            <ElementOfImpl<vector_u16>>::internal_Init_BitGenRef_59f67(
                get_0_7ebf(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_29ffb(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, list_ff33);
            SequenceContainerOfImplBase_4f32::internal_Init_BitGenRef_a8bfe(
                t_1.p(),
                get_1_42f5(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_4f32,
                *(*this).prng,
            );
            variant_e1d0::ctor_in_place_index_t_1(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_59_307b2(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, list_tuple_i8);
            SequenceContainerOfImplBase_5552::internal_Init_BitGenRef_9a05e(
                t_1.p(),
                get_2_221d(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_5552,
                *(*this).prng,
            );
            variant_e1d0::ctor_in_place_index_t_2(ret, in_place_index_2, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_59_be1ce(
        ret: *mut variant_e1d0,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, vector_u16);
            SequenceContainerOfImplBase_311b::internal_Init_BitGenRef_5810c(
                t_1.p(),
                get_3_3047(&raw mut (*(*this).this_).domains_) as *mut SequenceContainerOfImplBase_311b,
                *(*this).prng,
            );
            variant_e1d0::new_in_place_index_t_3(in_place_index_3, t_1.live())
        };
    }
}

impl OneOfImpl_bebd_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_e0c3a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_in_place_index_t_0(
            in_place_index_0,
            ElementOfImpl::<u32, vector_BigO>::internal_Init_BitGenRef_ac8be(
                get_0_7ce6(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_8898e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_in_place_index_t_1(
            in_place_index_1,
            InRangeImpl::<u32>::internal_Init_BitGenRef_f213c(
                get_1_abaa(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImpl_9f26_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_3890a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ede0 {
        variant_ede0::new_0_6369(
            in_place_index_0,
            <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Init_BitGenRef_8d201(
                get_0_e590(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_4b656(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ede0 {
        variant_ede0::new_1_7d6d(
            in_place_index_1,
            <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Init_BitGenRef_8d201(
                get_1_fee1(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_59_4676e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ede0 {
        variant_ede0::new_2_c53b(
            in_place_index_2,
            &mut MapImpl_Lambda_e246::Init(get_2_3689(&raw mut (*(*this).this_).domains_), *(*this).prng),
        )
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_63325(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_i8_ElementOfImplCorpusType {
        variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(
            in_place_index_0,
            InRangeImpl::<i8>::internal_Init_BitGenRef_7a4ff(
                get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_fb78a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_i8_ElementOfImplCorpusType {
        variant_i8_ElementOfImplCorpusType::new_1_3622(
            in_place_index_1,
            <ElementOfImpl<i8>>::internal_Init_BitGenRef_76fee(
                get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImpl_a0e3_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_59_2bc73(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_1f78 {
        variant_1f78::new_0_fdf6(
            in_place_index_0,
            &mut MapImpl_Lambda_5faa::internal_Init_BitGenRef_bcf7d(
                get_0_7089(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_59_a01f3(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_1f78 {
        variant_1f78::new_1_cd70(
            in_place_index_1,
            MapImpl_Lambda_e38c::internal_Init_BitGenRef_fb5a4(
                get_1_6a0f(&raw mut (*(*this).this_).domains_),
                *(*this).prng,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Mutate_Lambda_75_fbd1d<Inner0, Inner1, T, U, V> {
    pub this_: *mut internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_fbd1d<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Mutate_Lambda_75_544a9<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = ElementOfImplCorpusType,
    V = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>>,
    >,
    W = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    X = __Cr_vector_a38e9<u16, allocator<u16>>,
    Y = __variant_detail___union_d70fb<
        0,
        V,
        W,
        X,
        __variant_detail___union_c1de9<
            1,
            V,
            W,
            X,
            __variant_detail___union_8360d<2, W, X, __variant_detail___union_79a2d<3, X, 4>>,
        >,
    >,
> {
    pub this_: *mut T,
    pub val: *mut __Cr_variant_f03ad<
        U,
        V,
        W,
        X,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<U, V, W, X>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<U, V, W, X>,
                __variant_detail___base_0c6d9<1, U, V, W, X, Y>,
            >,
        >,
    >,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

pub type OneOfImpl_2674_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_544a9<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_Mutate_Lambda_75 {
    pub this_: *mut OneOfImpl_8399,
    pub val: *mut variant_37e9,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Mutate_Lambda_75_41315<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub this_: *mut internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub val: *mut __Cr_variant_8a68b<
        U,
        V,
        W,
        __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
    >,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type OneOfImpl_9f26_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_41315<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_fbd1d<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 =
    internal_OneOfImpl_Mutate_Lambda_75_41315<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_fbd1d<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

pub type OneOfImpl_bebd_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_fbd1d<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_544a9<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __union_1_0_CopyableAny_8e33,
>;

pub type OneOfImpl_9a48_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_544a9<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
>;

pub type OneOfImpl_a0e3_Mutate_Lambda_75 = internal_OneOfImpl_Mutate_Lambda_75_fbd1d<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_a352c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_0_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_bb871(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_1_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_75_996ed(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_2_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_75_99a26(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_dc04::emplace_3_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }
}

impl OneOfImpl_Domain_Value_48b3_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_f61c3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, CopyableAny);
            variant_CopyableAny_f486::emplace_0_CopyableAny_0_CopyableAny_0((*this).val, {
                Domain::<Value>::fuzztest_Init_BitGenRef_aaa2f(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_12a58(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_CopyableAny>);
            variant_CopyableAny_f486::emplace_1_d3b9((*this).val, {
                MapImpl_fn_fb3d::internal_Init_BitGenRef_3931d(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_75_4b098(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_tuple_string_CopyableAny>);
            variant_CopyableAny_f486::emplace_2_8ccf((*this).val, {
                MapImpl_fn_9d1d::internal_Init_BitGenRef_64fde(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }
}

impl OneOfImpl_8399_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        let domain = get_0_a9dc(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_7018);
            variant_37e9::emplace_0_92ea((*this).val, {
                AggregateOfImpl_RecursionGroup_1_5817::internal_Init_BitGenRef_b8afb(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        let domain = get_1_567b(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, tuple_7018);
            variant_37e9::emplace_1_72ee((*this).val, {
                AggregateOfImpl_RecursionGroup_1_5817::internal_Init_BitGenRef_b8afb(t_1.p(), domain, *(*this).prng);
                t_1.live()
            });
        }
    }
}

impl OneOfImpl_9ab7_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_3c0ae(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_4789(&raw mut (*(*this).this_).domains_);
        variant_ExitCodeT_SignalT::__Cr_emplace_T_1263_ae817(
            (*this).val,
            &mut BitFlagCombinationOfImpl_Flag::Init(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_c502f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_4801(&raw mut (*(*this).this_).domains_);
        variant_ExitCodeT_SignalT::__Cr_emplace_T_1263_29c2b(
            (*this).val,
            &mut BitFlagCombinationOfImpl_Flag::Init(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_2538_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_404cf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_6b95(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_i32::__Cr_emplace_T_1263_ae817(
            (*this).val,
            &mut <ElementOfImpl<i32>>::internal_Init_BitGenRef_9e4e4(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_2bd1b(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_5f6e(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_i32::__Cr_emplace_T_1263_29c2b(
            (*this).val,
            &mut ArbitraryImpl::<i32>::internal_Init_BitGenRef_2cca6(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_9a48_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_c661f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_b40b(&raw mut (*(*this).this_).domains_);
        variant_d3fa::emplace_0_40f6(
            (*this).val,
            &mut <ElementOfImpl<vector_JsType>>::internal_Init_BitGenRef_d2264(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_4f717(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_a873(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_ff33);
            variant_d3fa::emplace_1_c9c3((*this).val, {
                SequenceContainerOfImplBase_83d6::internal_Init_BitGenRef_a0342(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_83d6,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_75_eb98e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_9b1a(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_tuple_i8);
            variant_d3fa::emplace_2_list_tuple_i8_c9ca((*this).val, {
                SequenceContainerOfImplBase_03ff::internal_Init_BitGenRef_ee2a1(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_03ff,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_75_33193(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_b284(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, vector_JsType);
            variant_d3fa::emplace_3_vector_u8_0_vector_u8_0((*this).val, {
                SequenceContainerOfImplBase_d233::internal_Init_BitGenRef_3e620(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_d233,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }
}

impl OneOfImpl_2674_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_f4ea7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7ebf(&raw mut (*(*this).this_).domains_);
        variant_e1d0::emplace_0_24b0(
            (*this).val,
            &mut <ElementOfImpl<vector_u16>>::internal_Init_BitGenRef_59f67(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_b51df(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_42f5(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_ff33);
            variant_e1d0::emplace_1_26b9((*this).val, {
                SequenceContainerOfImplBase_4f32::internal_Init_BitGenRef_a8bfe(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_4f32,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_75_d9cb3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_221d(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, list_tuple_i8);
            variant_e1d0::emplace_2_list_tuple_i8_f673((*this).val, {
                SequenceContainerOfImplBase_5552::internal_Init_BitGenRef_9a05e(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_5552,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_75_b998a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_3047(&raw mut (*(*this).this_).domains_);
        {
            rt::temp!(t_1, vector_u16);
            variant_e1d0::emplace_3_vector_u16_0_vector_u16_0((*this).val, {
                SequenceContainerOfImplBase_311b::internal_Init_BitGenRef_5810c(
                    t_1.p(),
                    domain as *mut SequenceContainerOfImplBase_311b,
                    *(*this).prng,
                );
                t_1.live()
            });
        }
    }
}

impl OneOfImpl_bebd_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_34bd4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7ce6(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_u32::__Cr_emplace_T_1263_ae817(
            (*this).val,
            &mut ElementOfImpl::<u32, vector_BigO>::internal_Init_BitGenRef_ac8be(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_e96cb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_abaa(&raw mut (*(*this).this_).domains_);
        variant_ElementOfImplCorpusType_u32::__Cr_emplace_T_1263_29c2b(
            (*this).val,
            &mut InRangeImpl::<u32>::internal_Init_BitGenRef_f213c(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_9f26_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_b08dd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_e590(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_0_7f4c(
            (*this).val,
            &mut <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Init_BitGenRef_8d201(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_1da92(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_fee1(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_1_8cc0(
            (*this).val,
            &mut <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Init_BitGenRef_8d201(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_75_e72ae(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_3689(&raw mut (*(*this).this_).domains_);
        variant_ede0::emplace_2_655a((*this).val, &mut MapImpl_Lambda_e246::Init(domain, *(*this).prng));
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_ffec4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_);
        variant_i8_ElementOfImplCorpusType::emplace_0_i8_0_i8_0(
            (*this).val,
            &mut InRangeImpl::<i8>::internal_Init_BitGenRef_7a4ff(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_59103(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_);
        variant_i8_ElementOfImplCorpusType::emplace_1_df8a(
            (*this).val,
            &mut <ElementOfImpl<i8>>::internal_Init_BitGenRef_76fee(domain, *(*this).prng),
        );
    }
}

impl OneOfImpl_a0e3_Mutate_Lambda_75 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_75_f18e9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7089(&raw mut (*(*this).this_).domains_);
        variant_1f78::emplace_0_e8f7(
            (*this).val,
            &mut MapImpl_Lambda_5faa::internal_Init_BitGenRef_bcf7d(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_75_955dc(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_6a0f(&raw mut (*(*this).this_).domains_);
        variant_1f78::emplace_1_c0ff(
            (*this).val,
            &mut MapImpl_Lambda_e38c::internal_Init_BitGenRef_fb5a4(domain, *(*this).prng),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Mutate_Lambda_80_8fa35<Inner0, Inner1, T, U, V> {
    pub this_: *mut internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_8fa35<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_Mutate_Lambda_80_92973<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = ElementOfImplCorpusType,
    V = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>>,
    >,
    W = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    X = __Cr_vector_a38e9<u16, allocator<u16>>,
    Y = __variant_detail___union_d70fb<
        0,
        V,
        W,
        X,
        __variant_detail___union_c1de9<
            1,
            V,
            W,
            X,
            __variant_detail___union_8360d<2, W, X, __variant_detail___union_79a2d<3, X, 4>>,
        >,
    >,
> {
    pub this_: *mut T,
    pub val: *mut __Cr_variant_f03ad<
        U,
        V,
        W,
        X,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<U, V, W, X>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<U, V, W, X>,
                __variant_detail___base_0c6d9<1, U, V, W, X, Y>,
            >,
        >,
    >,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

pub type OneOfImpl_2674_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_92973<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
>;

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
pub struct internal_OneOfImpl_Mutate_Lambda_80_486f5<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub this_: *mut internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub val: *mut __Cr_variant_8a68b<
        U,
        V,
        W,
        __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
    >,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type OneOfImpl_9f26_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_486f5<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_8fa35<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_Mutate_Lambda_80 =
    internal_OneOfImpl_Mutate_Lambda_80_486f5<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_8fa35<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

pub type OneOfImpl_bebd_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_8fa35<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_92973<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __union_1_0_CopyableAny_8e33,
>;

pub type OneOfImpl_9a48_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_92973<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
>;

pub type OneOfImpl_a0e3_Mutate_Lambda_80 = internal_OneOfImpl_Mutate_Lambda_80_8fa35<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_b03f9(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_63b8(&raw mut (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            domain,
            get_0_CopyableAny_9bd5((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_cc8ab(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_022c(&raw mut (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            domain,
            get_1_CopyableAny_5b2f((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_80_4d3d3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_ee18(&raw mut (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            domain,
            get_2_CopyableAny_8738((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_80_4813c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_Domain_Value_84ce(&raw mut (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_65696(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_b2b0(&raw mut (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_Mutate_CopyableAny_ref_BitGenRef_MutationMetadata_ref__87397(
            domain,
            get_0_CopyableAny_d3b7((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_b48a4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_a829(&raw mut (*(*this).this_).domains_);
        MapImpl_fn_fb3d::Mutate_tuple_list_CopyableAny_ref(
            domain,
            __Cr_get_T_1362_0bc79::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_80_f694c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_45b6(&raw mut (*(*this).this_).domains_);
        MapImpl_fn_9d1d::Mutate_tuple_list_tuple_string_CopyableAny_ref(
            domain,
            __Cr_get_T_1362_c6f39::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_8399_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        let domain = get_0_a9dc(&raw mut (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::Mutate_tuple_7018_ref(
            domain,
            get_0_dfc6((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        let domain = get_1_567b(&raw mut (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::Mutate_tuple_7018_ref(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_b7c2a(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_4789(&raw mut (*(*this).this_).domains_);
        BitFlagCombinationOfImpl_Flag::Mutate(
            domain,
            __Cr_get_T_1362_c3c8f::<Flag, Flag>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_31acb(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_4801(&raw mut (*(*this).this_).domains_);
        BitFlagCombinationOfImpl_Flag::Mutate(
            domain,
            __Cr_get_T_1362_55f99::<Flag, Flag>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_2538_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_3cb6d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_6b95(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<i32>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            __Cr_get_T_1362_c3c8f::<ElementOfImplCorpusType, i32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_f8a6f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_5f6e(&raw mut (*(*this).this_).domains_);
        ArbitraryImpl::<i32>::Mutate_i32_ref(
            domain,
            __Cr_get_T_1362_55f99::<ElementOfImplCorpusType, i32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_9a48_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_0dc11(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_b40b(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<vector_JsType>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            __Cr_get_T_1362_010f7::<u8>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_a0ba7(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_a873(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_128c::internal_Mutate_list_ff33_ref_BitGenRef_MutationMetadata_ref_bo_56d00(
            domain as *mut ContainerOfImplBase_128c,
            __Cr_get_T_1362_9ed1f::<u8>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_80_f79d3(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_9b1a(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_d4a7::internal_Mutate_list_tuple_i8_ref_BitGenRef_MutationMetadata_re_d5f7e(
            domain as *mut ContainerOfImplBase_d4a7,
            __Cr_get_T_1362_93131::<u8>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_80_a7d07(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_b284(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_911b::Mutate_vector_u8_ref(
            domain as *mut ContainerOfImplBase_911b,
            __Cr_get_T_1362_e5031::<u8>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_2674_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_e6d43(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7ebf(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<vector_u16>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            __Cr_get_T_1362_010f7::<u16>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_6fb09(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_42f5(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_0466::internal_Mutate_list_ff33_ref_BitGenRef_MutationMetadata_ref_bo_a766e(
            domain as *mut ContainerOfImplBase_0466,
            __Cr_get_T_1362_9ed1f::<u16>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_80_02abf(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_221d(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_4c38::internal_Mutate_list_tuple_i8_ref_BitGenRef_MutationMetadata_re_a5c1b(
            domain as *mut ContainerOfImplBase_4c38,
            __Cr_get_T_1362_93131::<u16>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_80_c253c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_3047(&raw mut (*(*this).this_).domains_);
        ContainerOfImplBase_c3e7::Mutate_vector_u16_ref(
            domain as *mut ContainerOfImplBase_c3e7,
            __Cr_get_T_1362_e5031::<u16>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_bebd_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_7934f(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7ce6(&raw mut (*(*this).this_).domains_);
        ElementOfImpl::<u32, vector_BigO>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            __Cr_get_T_1362_c3c8f::<ElementOfImplCorpusType, u32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_be3fe(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_abaa(&raw mut (*(*this).this_).domains_);
        InRangeImpl::<u32>::Mutate_u32_ref(
            domain,
            __Cr_get_T_1362_55f99::<ElementOfImplCorpusType, u32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImpl_9f26_Mutate_Lambda_80 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_af2a6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_e590(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            get_0_a7ee((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_c34b6(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_fee1(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
            domain,
            get_1_5438((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_80_d10ef(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_3689(&raw mut (*(*this).this_).domains_);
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_a3b92(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_InRangeImpl_i8_b1a3(&raw mut (*(*this).this_).domains_);
        InRangeImpl::<i8>::Mutate(
            domain,
            get_0_i8_ElementOfImplCorpusType((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_f6d7d(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_InRangeImpl_i8_510f(&raw mut (*(*this).this_).domains_);
        <ElementOfImpl<i8>>::internal_Mutate_ElementOfImplCorpusType_ref_BitGenRef_MutationM_29a1b(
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
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_80_7a6b8(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_7089(&raw mut (*(*this).this_).domains_);
        MapImpl_Lambda_5faa::Mutate_tuple_8365_ref(
            domain,
            get_0_d487((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_80_4e19e(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_6a0f(&raw mut (*(*this).this_).domains_);
        MapImpl_Lambda_e38c::Mutate_tuple_tuple_ElementOfImplCorpusType_ref(
            domain,
            get_1_8d26((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_GetValue_Lambda_88_043cd<Inner0, Inner1, T, U, V> {
    pub this_: *const internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
    pub v: *const U,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_043cd<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_GetValue_Lambda_88_52d5b<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = ElementOfImplCorpusType,
    V = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>>,
    >,
    W = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    X = __Cr_vector_a38e9<u16, allocator<u16>>,
    Y = __variant_detail___union_d70fb<
        0,
        V,
        W,
        X,
        __variant_detail___union_c1de9<
            1,
            V,
            W,
            X,
            __variant_detail___union_8360d<2, W, X, __variant_detail___union_79a2d<3, X, 4>>,
        >,
    >,
> {
    pub this_: *const T,
    pub v: *const __Cr_variant_f03ad<
        U,
        V,
        W,
        X,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<U, V, W, X>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<U, V, W, X>,
                __variant_detail___base_0c6d9<1, U, V, W, X, Y>,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

pub type OneOfImpl_2674_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_52d5b<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_GetValue_Lambda {
    pub this_: *const OneOfImpl_8399,
    pub v: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_GetValue_Lambda_88_90505<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub this_: *const internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub v: *const __Cr_variant_8a68b<
        U,
        V,
        W,
        __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type OneOfImpl_9f26_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_90505<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_043cd<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_GetValue_Lambda =
    internal_OneOfImpl_GetValue_Lambda_88_90505<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_043cd<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __tuple_impl_7b67,
>;

pub type OneOfImpl_bebd_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_043cd<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_52d5b<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __union_1_0_CopyableAny_8e33,
>;

pub type OneOfImpl_9a48_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_52d5b<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
>;

pub type OneOfImpl_a0e3_GetValue_Lambda = internal_OneOfImpl_GetValue_Lambda_88_043cd<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_9f2eb(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, domain, get_0_CopyableAny_fa7a((*this).v));
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_89122(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, domain, get_1_CopyableAny_e6b4((*this).v));
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_88_bff68(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, domain, get_2_CopyableAny_04f2((*this).v));
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_88_44bcb(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, domain, get_3_CopyableAny_505c((*this).v));
    }
}

impl OneOfImpl_Domain_Value_48b3_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_3ec57(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_);
        Domain::<Value>::fuzztest_GetValue_CopyableAny_ref_const_9e2d5(ret, domain, get_0_CopyableAny_7171((*this).v));
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_f9d2c(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_);
        MapImpl_fn_fb3d::GetValue_tuple_list_CopyableAny_ref(
            ret,
            domain,
            __Cr_get_T_1378_a4a37::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_88_f362b(
        ret: *mut Value,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_);
        MapImpl_fn_9d1d::GetValue_tuple_list_tuple_string_CopyableAny_ref(
            ret,
            domain,
            __Cr_get_T_1378_52a39::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).v),
        );
    }
}

impl OneOfImpl_8399_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut RecursionGroup,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_6ab7(&raw const (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::GetValue_tuple_7018_ref(ret, domain, get_0_56a9((*this).v));
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut RecursionGroup,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_e4cc(&raw const (*(*this).this_).domains_);
        AggregateOfImpl_RecursionGroup_1_5817::GetValue_tuple_7018_ref(ret, domain, get_1_3809((*this).v));
    }
}

impl OneOfImpl_9ab7_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_e499f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Flag {
        let domain = get_0_3f3c(&raw const (*(*this).this_).domains_);
        DomainBase_1128::GetValue(domain as *const DomainBase_1128, *__Cr_get_T_1378_1c6b7::<Flag, Flag>((*this).v))
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_2b679(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> Flag {
        let domain = get_1_b1f6(&raw const (*(*this).this_).domains_);
        DomainBase_1128::GetValue(domain as *const DomainBase_1128, *__Cr_get_T_1378_7ec69::<Flag, Flag>((*this).v))
    }
}

impl OneOfImpl_2538_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_1257e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> i32 {
        let domain = get_0_0147(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<i32>>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, i32>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_d30fb(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> i32 {
        let domain = get_1_479c(&raw const (*(*this).this_).domains_);
        DomainBase_ArbitraryImpl_i32_i32::GetValue(
            domain as *const DomainBase_ArbitraryImpl_i32_i32,
            *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, i32>((*this).v),
        )
    }
}

impl OneOfImpl_9a48_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_2c131(
        ret: *mut vector_JsType,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_02d5(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<vector_JsType>>::internal_GetValue_ElementOfImplCorpusType_const_2afcb(
            ret,
            domain,
            *__Cr_get_T_1378_c24db::<u8>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_5af14(
        ret: *mut vector_JsType,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_3ebc(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_128c::internal_GetValue_list_ff33_ref_const_76247(
            ret,
            domain as *const ContainerOfImplBase_128c,
            __Cr_get_T_1378_45a01::<u8>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_88_34bfd(
        ret: *mut vector_JsType,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_b233(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_d4a7::internal_GetValue_list_tuple_i8_ref_const_c111f(
            ret,
            domain as *const ContainerOfImplBase_d4a7,
            __Cr_get_T_1378_99c31::<u8>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_88_ea634(
        ret: *mut vector_JsType,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_6ebc(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_911b::GetValue(
            ret,
            domain as *const ContainerOfImplBase_911b,
            __Cr_get_T_1378_a6db1::<u8>((*this).v),
        );
    }
}

impl OneOfImpl_2674_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_92a7e(
        ret: *mut vector_u16,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_0_4746(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<vector_u16>>::internal_GetValue_ElementOfImplCorpusType_const_2afcb(
            ret,
            domain,
            *__Cr_get_T_1378_c24db::<u16>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_f37aa(
        ret: *mut vector_u16,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_1_c3d3(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_0466::internal_GetValue_list_ff33_ref_const_11535(
            ret,
            domain as *const ContainerOfImplBase_0466,
            __Cr_get_T_1378_45a01::<u16>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_88_99a6d(
        ret: *mut vector_u16,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_2_9dac(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_4c38::internal_GetValue_list_tuple_i8_ref_const_ae5f2(
            ret,
            domain as *const ContainerOfImplBase_4c38,
            __Cr_get_T_1378_99c31::<u16>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_88_8aa2c(
        ret: *mut vector_u16,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let domain = get_3_461a(&raw const (*(*this).this_).domains_);
        ContainerOfImplBase_c3e7::GetValue(
            ret,
            domain as *const ContainerOfImplBase_c3e7,
            __Cr_get_T_1378_a6db1::<u16>((*this).v),
        );
    }
}

impl OneOfImpl_bebd_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_3672b(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u32 {
        let domain = get_0_6dc3(&raw const (*(*this).this_).domains_);
        ElementOfImpl::<u32, vector_BigO>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_4d47f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> u32 {
        let domain = get_1_a27b(&raw const (*(*this).this_).domains_);
        DomainBase_InRangeImpl_u32_u32::GetValue(
            domain as *const DomainBase_InRangeImpl_u32_u32,
            *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
        )
    }
}

impl OneOfImpl_9f26_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_73c6c(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_0_6cd7(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            *get_0_86fa((*this).v),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_02b9f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_1_73ea(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            *get_1_29e2((*this).v),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_88_5a91f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_2_21da(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_e246::GetValue(domain, get_2_9d0d((*this).v))
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_effc0(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> i8 {
        let domain = get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_);
        DomainBase_InRangeImpl_i8_i8::GetValue(
            domain as *const DomainBase_InRangeImpl_i8_i8,
            *get_0_i8_ElementOfImplCorpusType_1378((*this).v),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_94814(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> i8 {
        let domain = get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_);
        <ElementOfImpl<i8>>::internal_GetValue_ElementOfImplCorpusType_const_b261d(
            domain,
            *get_1_i8_ElementOfImplCorpusType_1378((*this).v),
        )
    }
}

impl OneOfImpl_a0e3_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_88_b7a00(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        let domain = get_0_0957(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_5faa::GetValue_tuple_8365_ref(domain, get_0_e767((*this).v))
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_88_44a81(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> ValType {
        let domain = get_1_e790(&raw const (*(*this).this_).domains_);
        MapImpl_Lambda_e38c::GetValue_tuple_tuple_ElementOfImplCorpusType_ref(domain, get_1_cbca((*this).v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_96_5aa39<Inner0, Inner1, T, U, V, W> {
    pub this_: *const internal_OneOfImpl_8f627<Inner0, Inner1, T, U, W>,
    pub v: *const T,
    pub res: *mut V,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_5aa39<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32>,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_96_8e20d<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = Value,
    V = ElementOfImplCorpusType,
    W = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, V, __variant_detail___union_ee079<0, i8, V, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, V, __variant_detail___union_ee079<0, i8, V, 1, 2>>>>,
    >,
    X = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    Y = U,
    Z = __variant_detail___union_d70fb<
        0,
        W,
        X,
        U,
        __variant_detail___union_c1de9<
            1,
            W,
            X,
            U,
            __variant_detail___union_8360d<2, X, U, __variant_detail___union_79a2d<3, U, 4>>,
        >,
    >,
> {
    pub this_: *const T,
    pub v: *const U,
    pub res: *mut __Cr_optional_695cf<
        __Cr_variant_f03ad<
            V,
            W,
            X,
            Y,
            __variant_detail___copy_assignment_c92f9<
                __variant_detail___traits_3951b<V, W, X, Y>,
                __variant_detail___copy_constructor_f4995<
                    __variant_detail___traits_3951b<V, W, X, Y>,
                    __variant_detail___base_0c6d9<1, V, W, X, Y, Z>,
                >,
            >,
        >,
        __Cr___optional_move_base_b371d<
            __Cr_variant_f03ad<
                V,
                W,
                X,
                Y,
                __variant_detail___copy_assignment_c92f9<
                    __variant_detail___traits_3951b<V, W, X, Y>,
                    __variant_detail___copy_constructor_f4995<
                        __variant_detail___traits_3951b<V, W, X, Y>,
                        __variant_detail___base_0c6d9<1, V, W, X, Y, Z>,
                    >,
                >,
            >,
            __Cr___optional_destruct_base_85709<
                __Cr_variant_f03ad<
                    V,
                    W,
                    X,
                    Y,
                    __variant_detail___copy_assignment_c92f9<
                        __variant_detail___traits_3951b<V, W, X, Y>,
                        __variant_detail___copy_constructor_f4995<
                            __variant_detail___traits_3951b<V, W, X, Y>,
                            __variant_detail___base_0c6d9<1, V, W, X, Y, Z>,
                        >,
                    >,
                >,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, V, W, X, Y)>,
}

pub type OneOfImpl_2674_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_8e20d<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    OneOfImpl_2674,
    vector_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_FromValue_Lambda_96 {
    pub this_: *const OneOfImpl_8399,
    pub v: *const RecursionGroup,
    pub res: *mut __Cr_optional_695cf<variant_37e9, __optional_move_base_b664>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_96_31d73<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
    Z = __Cr___optional_move_base_2a4f5<
        __Cr_variant_8a68b<
            U,
            U,
            W,
            __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, U, W>, X>,
        >,
        __Cr___optional_copy_base_def05<
            __Cr_variant_8a68b<
                U,
                U,
                W,
                __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, U, W>, X>,
            >,
        >,
    >,
> {
    pub this_: *const internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub v: *const T,
    pub res: *mut __Cr_optional_695cf<
        __Cr_variant_8a68b<
            U,
            V,
            W,
            __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
        >,
        Z,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, U, V, W, X)>,
}

pub type OneOfImpl_9f26_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_31d73<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_5aa39<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __Cr_optional_15d95<variant_ExitCodeT_SignalT>,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_31d73<
    Domain<Value>,
    MapImpl_fn_fb3d,
    MapImpl_fn_9d1d,
    Value,
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    __tuple_impl_8387,
    __optional_move_base_e903,
>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_5aa39<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType>,
    __tuple_impl_7b67,
>;

pub type OneOfImpl_bebd_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_5aa39<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32>,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_8e20d<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
    Value,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __union_1_0_CopyableAny_8e33,
>;

pub type OneOfImpl_9a48_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_8e20d<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    vector_JsType,
>;

pub type OneOfImpl_a0e3_FromValue_Lambda_96 = internal_OneOfImpl_FromValue_Lambda_96_5aa39<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __Cr_optional_695cf<variant_1f78, __optional_move_base_712c>,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_11f82(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::FromValue::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut valid,
            get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::emplace_b855(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_32881(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::FromValue::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut valid,
            get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::emplace_f5b0(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_66500(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::FromValue::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut valid,
            get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::emplace_8711(
            (*this).res,
            in_place_index_2_.p(),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_107ff(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::FromValue::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut valid,
            get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_dc04, __optional_move_base_ba1d>::emplace_bca2(
            (*this).res,
            in_place_index_3_.p(),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }
}

impl OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_fbbb1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<CopyableAny, __optional_move_base_CopyableAny_0>);
        Domain::<Value>::FromValue::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut valid,
            get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::emplace_4d80(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_695cf::<CopyableAny, __optional_move_base_CopyableAny_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_2a636(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(optional_tuple_list_CopyableAny);
        MapImpl_fn_fb3d::internal_FromValue_T_const_d48f3(
            &raw mut corpus_value,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_tuple_list_CopyableAny::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_fn_fb3d::ValidateCorpusValue_tuple_list_CopyableAny_ref(
            &raw mut valid,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            optional_tuple_list_CopyableAny::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::emplace_c27c(
            (*this).res,
            in_place_index_1_.p(),
            optional_tuple_list_CopyableAny::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_79875(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(optional_720b);
        MapImpl_fn_9d1d::internal_FromValue_T_const_d48f3(
            &raw mut corpus_value,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_99a1::__Cr_has_value_const_c7ad7(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_fn_9d1d::ValidateCorpusValue_tuple_list_tuple_string_CopyableAny_ref(
            &raw mut valid,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            optional_720b::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_CopyableAny_f486, __optional_move_base_e903>::emplace_0a9d(
            (*this).res,
            in_place_index_2_.p(),
            optional_720b::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_8399_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>);
        AggregateOfImpl_RecursionGroup_1_5817::FromValue_RecursionGroup_ref(
            &raw mut corpus_value,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_f747::__Cr_has_value_const_c7ad7(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue_tuple_7018_ref(
            &raw mut valid,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::emplace_bc9f(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<tuple_7018, __optional_move_base_ef52>);
        AggregateOfImpl_RecursionGroup_1_5817::FromValue_RecursionGroup_ref(
            &raw mut corpus_value,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_f747::__Cr_has_value_const_c7ad7(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue_tuple_7018_ref(
            &raw mut valid,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_37e9, __optional_move_base_b664>::emplace_2a16(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_695cf::<tuple_7018, __optional_move_base_ef52>::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9ab7_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_0052f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = DomainBase_1128::FromValue(
            get_0_3f3c(&raw const (*(*this).this_).domains_) as *const DomainBase_1128,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut valid,
            get_0_3f3c(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::emplace_in_place_index_t_0_ref(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_464e7(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = DomainBase_1128::FromValue(
            get_1_b1f6(&raw const (*(*this).this_).domains_) as *const DomainBase_1128,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut valid,
            get_1_b1f6(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ExitCodeT_SignalT>::emplace_in_place_index_t_1_ref(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_2538_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_d1a3a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value =
            <ElementOfImpl<i32>>::FromValue_i32_ref(get_0_0147(&raw const (*(*this).this_).domains_), *(*this).v);
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<i32>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_0_0147(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::emplace_in_place_index_t_0_ref(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_39fa1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = DomainBase_ArbitraryImpl_i32_i32::FromValue(
            get_1_479c(&raw const (*(*this).this_).domains_) as *const DomainBase_ArbitraryImpl_i32_i32,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ArbitraryImpl::<i32>::ValidateCorpusValue(
            &raw mut valid,
            get_1_479c(&raw const (*(*this).this_).domains_),
            __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_i32>::emplace_in_place_index_t_1_ref(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9a48_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_ec689(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = <ElementOfImpl<vector_JsType>>::internal_FromValue_T_const_a3af7(
            get_0_02d5(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<vector_JsType>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_0_02d5(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::emplace_1e6c(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_ff5eb(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
        ContainerOfImplBase_128c::internal_FromValue_T_const_9d9f1(
            &raw mut corpus_value,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_9345::__Cr_has_value_const_c7ad7(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_128c::ValidateCorpusValue_list_ff33_ref(
            &raw mut valid,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::emplace_9c30(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_93deb(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
        ContainerOfImplBase_d4a7::internal_FromValue_T_const_08ba9(
            &raw mut corpus_value,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_list_tuple_i8::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_d4a7::ValidateCorpusValue_list_tuple_i8_ref(
            &raw mut valid,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::emplace_6bb5(
            (*this).res,
            in_place_index_2_.p(),
            __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_897fa(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<vector_JsType, __optional_move_base_vector_u8_0>);
        ContainerOfImplBase_911b::internal_FromValue_T_const_1274d(
            &raw mut corpus_value,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_vector_u8::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_911b::ValidateCorpusValue(
            &raw mut valid,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_d3fa, __optional_move_base_6f69>::emplace_7e5d(
            (*this).res,
            in_place_index_3_.p(),
            __Cr_optional_695cf::<vector_JsType, __optional_move_base_vector_u8_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }
}

impl OneOfImpl_2674_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_66409(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = <ElementOfImpl<vector_u16>>::internal_FromValue_T_const_a3af7(
            get_0_4746(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<vector_u16>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_0_4746(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::emplace_6e05(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_7673e(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<list_ff33, __optional_move_base_8618>);
        ContainerOfImplBase_0466::internal_FromValue_T_const_9d9f1(
            &raw mut corpus_value,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_9345::__Cr_has_value_const_c7ad7(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_0466::ValidateCorpusValue_list_ff33_ref(
            &raw mut valid,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_6c06b(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::emplace_3225(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_695cf::<list_ff33, __optional_move_base_8618>::__Cr_op_deref_a3bed(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_62571(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<list_tuple_i8, __optional_move_base_list_tuple_i8_0>);
        ContainerOfImplBase_4c38::internal_FromValue_T_const_08ba9(
            &raw mut corpus_value,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_list_tuple_i8::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_4c38::ValidateCorpusValue_list_tuple_i8_ref(
            &raw mut valid,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::emplace_2528(
            (*this).res,
            in_place_index_2_.p(),
            __Cr_optional_695cf::<list_tuple_i8, __optional_move_base_list_tuple_i8_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_d0192(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = rt::room!(__Cr_optional_695cf<vector_u16, __optional_move_base_vector_u16_0>);
        ContainerOfImplBase_c3e7::internal_FromValue_T_const_1274d(
            &raw mut corpus_value,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base_vector_u16::__Cr_has_value_const_c7ad7(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase_c3e7::ValidateCorpusValue(
            &raw mut valid,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_op_deref_6c06b(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_e1d0, __optional_move_base_0988>::emplace_1fbd(
            (*this).res,
            in_place_index_3_.p(),
            __Cr_optional_695cf::<vector_u16, __optional_move_base_vector_u16_0>::__Cr_op_deref_a3bed(
                &raw mut corpus_value,
            ),
        );
        true
    }
}

impl OneOfImpl_bebd_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_4f93b(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = ElementOfImpl::<u32, vector_BigO>::FromValue_u32_ref(
            get_0_6dc3(&raw const (*(*this).this_).domains_),
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl::<u32, vector_BigO>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_0_6dc3(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::emplace_in_place_index_t_0_ref(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_e9f83(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = DomainBase_InRangeImpl_u32_u32::FromValue(
            get_1_a27b(&raw const (*(*this).this_).domains_) as *const DomainBase_InRangeImpl_u32_u32,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl::<u32>::ValidateCorpusValue_u32_ref(
            &raw mut valid,
            get_1_a27b(&raw const (*(*this).this_).domains_),
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::emplace_in_place_index_t_1_ref(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_9f26_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_8e916(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_FromValue_T_const_a3af7(
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::emplace_468c(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_7cc98(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_FromValue_T_const_a3af7(
            get_1_73ea(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_1_73ea(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::emplace_fefe(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_3cb47(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value =
            MapImpl_Lambda_e246::FromValue(get_2_21da(&raw const (*(*this).this_).domains_), (*this).v);
        if !__optional_storage_base_65c1::__Cr_has_value_const_8f61d(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_e246::ValidateCorpusValue(
            &raw mut valid,
            get_2_21da(&raw const (*(*this).this_).domains_),
            __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_op_deref_0e987(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_ede0, __optional_move_base_e052>::emplace_c528(
            (*this).res,
            in_place_index_2_.p(),
            __Cr_optional_695cf::<tuple_cefd, __optional_move_base_2b07>::__Cr_op_deref_0ee0b(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_d8dc5(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = DomainBase_InRangeImpl_i8_i8::FromValue(
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_) as *const DomainBase_InRangeImpl_i8_i8,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl::<i8>::ValidateCorpusValue(
            &raw mut valid,
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_),
            __Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::emplace_in_place_index_t_0_ref_i8_0(
            (*this).res,
            in_place_index_0_.p(),
            __Cr_optional_15d95::<i8>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_ae564(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = <ElementOfImpl<i8>>::FromValue_i8_ref(
            get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_),
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<i8>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut valid,
            get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_15d95::<variant_i8_ElementOfImplCorpusType>::emplace_985f(
            (*this).res,
            in_place_index_1_.p(),
            __Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImpl_a0e3_FromValue_Lambda_96 {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_8e476(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = MapImpl_Lambda_5faa::internal_FromValue_T_const_3b5e9(
            get_0_0957(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !__optional_storage_base_e2d3::__Cr_has_value_const_8f61d(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_5faa::ValidateCorpusValue_tuple_8365_ref(
            &raw mut valid,
            get_0_0957(&raw const (*(*this).this_).domains_),
            optional_a48c::__Cr_op_deref_6b635(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::emplace_5e44(
            (*this).res,
            in_place_index_0_.p(),
            optional_a48c::__Cr_op_deref_b3fa7(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_05bd8(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> bool {
        let mut corpus_value = MapImpl_Lambda_e38c::internal_FromValue_T_const_3b5e9(
            get_1_e790(&raw const (*(*this).this_).domains_),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImpl_Lambda_e38c::ValidateCorpusValue_tuple_tuple_ElementOfImplCorpusType_ref(
            &raw mut valid,
            get_1_e790(&raw const (*(*this).this_).domains_),
            optional_581d::__Cr_op_deref_6bdcb(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        __Cr_optional_695cf::<variant_1f78, __optional_move_base_712c>::emplace_419b(
            (*this).res,
            in_place_index_1_.p(),
            optional_581d::__Cr_op_deref_5f06d(&raw mut corpus_value),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_108_6ca67<Inner0, Inner1, T, U, V, W> {
    pub try_one_corpus: *const internal_OneOfImpl_FromValue_Lambda_96_5aa39<Inner0, Inner1, T, U, V, W>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_6ca67<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __Cr_optional_15d95<variant_ElementOfImplCorpusType_i32>,
    __tuple_impl_2246,
>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_6ca67<
    InRangeImpl<i8>,
    ElementOfImpl<i8>,
    i8,
    variant_i8_ElementOfImplCorpusType,
    __Cr_optional_15d95<variant_i8_ElementOfImplCorpusType>,
    __tuple_impl_7b67,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_108_2fb29<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = Value,
    V = ElementOfImplCorpusType,
    W = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, V, __variant_detail___union_ee079<0, i8, V, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, V, __variant_detail___union_ee079<0, i8, V, 1, 2>>>>,
    >,
    X = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    Y = U,
    Z = __variant_detail___union_d70fb<
        0,
        W,
        X,
        U,
        __variant_detail___union_c1de9<
            1,
            W,
            X,
            U,
            __variant_detail___union_8360d<2, X, U, __variant_detail___union_79a2d<3, U, 4>>,
        >,
    >,
> {
    pub try_one_corpus:
        *const internal_OneOfImpl_FromValue_Lambda_96_8e20d<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, V, W, X, Y)>,
}

pub type OneOfImpl_9a48_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_2fb29<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    vector_JsType,
>;

pub type OneOfImpl_2674_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_2fb29<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
    OneOfImpl_2674,
    vector_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_FromValue_Lambda_108_11ffd<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
    Z = __Cr___optional_move_base_2a4f5<
        __Cr_variant_8a68b<
            U,
            U,
            W,
            __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, U, W>, X>,
        >,
        __Cr___optional_copy_base_def05<
            __Cr_variant_8a68b<
                U,
                U,
                W,
                __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, U, W>, X>,
            >,
        >,
    >,
> {
    pub try_one_corpus:
        *const internal_OneOfImpl_FromValue_Lambda_96_31d73<Inner0, Inner1, Inner2, T, U, V, W, X, Y, Z>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, U, V, W, X)>,
}

pub type OneOfImpl_9f26_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_11ffd<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_6ca67<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __Cr_optional_15d95<variant_ExitCodeT_SignalT>,
    __tuple_impl_477c,
>;

pub type OneOfImpl_a0e3_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_6ca67<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __Cr_optional_695cf<variant_1f78, __optional_move_base_712c>,
    __tuple_impl_d4aa,
>;

pub type OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_11ffd<
    Domain<Value>,
    MapImpl_fn_fb3d,
    MapImpl_fn_9d1d,
    Value,
    CopyableAny,
    __Cr_tuple_39ed7<list_CopyableAny>,
    __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    __variant_detail___copy_constructor_f4995<__traits_CopyableAny_afc7, __base_1_CopyableAny_5146>,
    __tuple_impl_8387,
    __optional_move_base_e903,
>;

pub type OneOfImpl_bebd_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_6ca67<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32>,
    __tuple_impl_9fdf,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_FromValue_Lambda_108 {
    pub try_one_corpus: *const OneOfImpl_8399_FromValue_Lambda_96,
}

pub type OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 = internal_OneOfImpl_FromValue_Lambda_108_2fb29<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImpl_Domain_Value_566e,
    Value,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    __union_1_0_CopyableAny_8e33,
>;

impl OneOfImpl_Domain_Value_566e_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_3c5a(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_11f82((*this).try_one_corpus, I) {
            if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_32881((*this).try_one_corpus, I_2) {
                if !OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_66500((*this).try_one_corpus, I_3) {
                    OneOfImpl_Domain_Value_566e_FromValue_Lambda_96::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_107ff((*this).try_one_corpus, I_4);
                }
            }
        }
    }
}

impl OneOfImpl_Domain_Value_48b3_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_88a2(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        if !OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_fbbb1((*this).try_one_corpus, I) {
            if !OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_2a636((*this).try_one_corpus, I_2) {
                OneOfImpl_Domain_Value_48b3_FromValue_Lambda_96::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_79875((*this).try_one_corpus, I_3);
            }
        }
    }
}

impl OneOfImpl_8399_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_1f85(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_8399_FromValue_Lambda_96::call_integral_constant_usize_0((*this).try_one_corpus, I) {
            OneOfImpl_8399_FromValue_Lambda_96::call_integral_constant_usize_1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9ab7_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_61c3(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_9ab7_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_0052f((*this).try_one_corpus, I) {
            OneOfImpl_9ab7_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_464e7((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_2538_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_16d3(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_2538_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_d1a3a((*this).try_one_corpus, I) {
            OneOfImpl_2538_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_39fa1((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9a48_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_527d(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        if !OneOfImpl_9a48_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_ec689((*this).try_one_corpus, I) {
            if !OneOfImpl_9a48_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_ff5eb((*this).try_one_corpus, I_2) {
                if !OneOfImpl_9a48_FromValue_Lambda_96::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_93deb((*this).try_one_corpus, I_3) {
                    OneOfImpl_9a48_FromValue_Lambda_96::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_897fa((*this).try_one_corpus, I_4);
                }
            }
        }
    }
}

impl OneOfImpl_2674_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_47b3(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
        I_4: integral_constant<usize>,
    ) {
        if !OneOfImpl_2674_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_66409((*this).try_one_corpus, I) {
            if !OneOfImpl_2674_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_7673e((*this).try_one_corpus, I_2) {
                if !OneOfImpl_2674_FromValue_Lambda_96::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_62571((*this).try_one_corpus, I_3) {
                    OneOfImpl_2674_FromValue_Lambda_96::internal_call_integral_constant_usize_3_integral_constant_usize_3_const_96_d0192((*this).try_one_corpus, I_4);
                }
            }
        }
    }
}

impl OneOfImpl_bebd_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_9f60(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_bebd_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_4f93b((*this).try_one_corpus, I) {
            OneOfImpl_bebd_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_e9f83((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_9f26_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_9069(
        this: *const Self,
        I: integral_constant<usize>,
        I_2: integral_constant<usize>,
        I_3: integral_constant<usize>,
    ) {
        if !OneOfImpl_9f26_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_8e916((*this).try_one_corpus, I) {
            if !OneOfImpl_9f26_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_7cc98((*this).try_one_corpus, I_2) {
                OneOfImpl_9f26_FromValue_Lambda_96::internal_call_integral_constant_usize_2_integral_constant_usize_2_const_96_3cb47((*this).try_one_corpus, I_3);
            }
        }
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_8c8e(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_d8dc5((*this).try_one_corpus, I) {
            OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_ae564((*this).try_one_corpus, I_2);
        }
    }
}

impl OneOfImpl_a0e3_FromValue_Lambda_108 {
    #[inline]
    pub unsafe fn call_648e(this: *const Self, I: integral_constant<usize>, I_2: integral_constant<usize>) {
        if !OneOfImpl_a0e3_FromValue_Lambda_96::internal_call_integral_constant_usize_0_integral_constant_usize_0_const_96_8e476((*this).try_one_corpus, I) {
            OneOfImpl_a0e3_FromValue_Lambda_96::internal_call_integral_constant_usize_1_integral_constant_usize_1_const_96_05bd8((*this).try_one_corpus, I_2);
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>
{
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_VariantPrinter_98591<Inner0, Inner1, Inner2, Y> {
        internal_VariantPrinter_98591::<Inner0, Inner1, Inner2, Y> {
            inner: &raw const (*this).domains_,
            _of: std::marker::PhantomData,
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy> internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V> {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_VariantPrinter_56465<Inner0, Inner1, V> {
        internal_VariantPrinter_56465::<Inner0, Inner1, V> {
            inner: &raw const (*this).domains_,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<Inner0, Inner1, T, U, V> {
    pub this_: *const internal_OneOfImpl_8f627<Inner0, Inner1, T, U, V>,
    pub corpus_value: *const U,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type OneOfImpl_2538_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<
    ElementOfImpl<i32>,
    ArbitraryImpl<i32>,
    i32,
    variant_ElementOfImplCorpusType_i32,
    __tuple_impl_2246,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_ValidateCorpusValue_Lambda_127_3e8ed<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImpl_2674,
    U = ElementOfImplCorpusType,
    V = __Cr_list_f801f<
        __Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>,
        allocator<__Cr_tuple_39ed7<__Cr_variant_38731<i8, U, __variant_detail___union_ee079<0, i8, U, 1, 2>>>>,
    >,
    W = __Cr_list_f801f<__Cr_tuple_39ed7<i8>, allocator<__Cr_tuple_39ed7<i8>>>,
    X = __Cr_vector_a38e9<u16, allocator<u16>>,
    Y = __variant_detail___union_d70fb<
        0,
        V,
        W,
        X,
        __variant_detail___union_c1de9<
            1,
            V,
            W,
            X,
            __variant_detail___union_8360d<2, W, X, __variant_detail___union_79a2d<3, X, 4>>,
        >,
    >,
> {
    pub this_: *const T,
    pub corpus_value: *const __Cr_variant_f03ad<
        U,
        V,
        W,
        X,
        __variant_detail___copy_assignment_c92f9<
            __variant_detail___traits_3951b<U, V, W, X>,
            __variant_detail___copy_constructor_f4995<
                __variant_detail___traits_3951b<U, V, W, X>,
                __variant_detail___base_0c6d9<1, U, V, W, X, Y>,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

pub type OneOfImpl_2674_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_3e8ed<
    ElementOfImpl<vector_u16>,
    SequenceContainerOfImpl_vector_u16_fa3a,
    SequenceContainerOfImpl_vector_u16_fd77,
    SequenceContainerOfImpl_vector_u16_ArbitraryImpl_u16,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl_8399_ValidateCorpusValue_Lambda {
    pub this_: *const OneOfImpl_8399,
    pub corpus_value: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_OneOfImpl_ValidateCorpusValue_Lambda_127_35475<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = __Cr_tuple_39ed7<__Cr_list_f801f<U, allocator<U>>>,
    W = __Cr_tuple_39ed7<
        __Cr_list_f801f<
            __Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>,
            allocator<__Cr_tuple_273e7<basic_string<i8, char_traits_i8, string___short>, U, __tuple_impl_2773>>,
        >,
    >,
    X = __variant_detail___copy_constructor_f4995<
        __variant_detail___traits_205bf<U, V, W>,
        __variant_detail___base_30e35<1, U, V, W, __variant_detail___union_5e2bd<0, U, V, W, 1, 2, 3>>,
    >,
    Y = __tuple_impl_8387,
> {
    pub this_: *const internal_OneOfImpl_f5b15<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub corpus_value: *const __Cr_variant_8a68b<
        U,
        V,
        W,
        __variant_detail___copy_assignment_c92f9<__variant_detail___traits_205bf<U, V, W>, X>,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, T, U, V, W)>,
}

pub type OneOfImpl_9f26_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_35475<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImpl_Lambda_e246,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_cefd,
    __variant_detail___copy_constructor_de01d<__traits_296e, __base_0_af66>,
    __tuple_impl_2678,
>;

pub type OneOfImpl_9ab7_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<
    BitFlagCombinationOfImpl_Flag,
    BitFlagCombinationOfImpl_Flag,
    Flag,
    variant_ExitCodeT_SignalT,
    __tuple_impl_477c,
>;

pub type OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda =
    internal_OneOfImpl_ValidateCorpusValue_Lambda_127_35475<Domain<Value>, MapImpl_fn_fb3d, MapImpl_fn_9d1d>;

pub type OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda =
    internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<
        InRangeImpl<i8>,
        ElementOfImpl<i8>,
        i8,
        variant_i8_ElementOfImplCorpusType,
        __tuple_impl_7b67,
    >;

pub type OneOfImpl_bebd_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<
    ElementOfImpl<u32, vector_BigO>,
    InRangeImpl<u32>,
    u32,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_9fdf,
>;

pub type OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda =
    internal_OneOfImpl_ValidateCorpusValue_Lambda_127_3e8ed<
        Domain<Value>,
        Domain<Value>,
        Domain<Value>,
        Domain<Value>,
        OneOfImpl_Domain_Value_566e,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        __union_1_0_CopyableAny_8e33,
    >;

pub type OneOfImpl_9a48_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_3e8ed<
    ElementOfImpl<vector_JsType>,
    SequenceContainerOfImpl_vector_u8_8317,
    SequenceContainerOfImpl_vector_u8_7bbb,
    SequenceContainerOfImpl_vector_u8_ArbitraryImpl_u8,
    OneOfImpl_9a48,
    ElementOfImplCorpusType,
    list_ff33,
    list_tuple_i8,
    vector_JsType,
>;

pub type OneOfImpl_a0e3_ValidateCorpusValue_Lambda = internal_OneOfImpl_ValidateCorpusValue_Lambda_127_d5d33<
    MapImpl_Lambda_5faa,
    MapImpl_Lambda_e38c,
    ValType,
    variant_1f78,
    __tuple_impl_d4aa,
>;

impl OneOfImpl_Domain_Value_566e_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_1afcd(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            get_0_Domain_Value_5c01(&raw const (*(*this).this_).domains_),
            get_0_CopyableAny_fa7a((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_5297d(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            get_1_Domain_Value_d1a0(&raw const (*(*this).this_).domains_),
            get_1_CopyableAny_e6b4((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_127_88d0d(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            get_2_Domain_Value_eee4(&raw const (*(*this).this_).domains_),
            get_2_CopyableAny_04f2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_127_61df1(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            get_3_Domain_Value_3fed(&raw const (*(*this).this_).domains_),
            get_3_CopyableAny_505c((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_Domain_Value_48b3_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_9baeb(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        Domain::<Value>::fuzztest_ValidateCorpusValue_CopyableAny_ref_const_e42c3(
            &raw mut s,
            get_0_Domain_Value_9943(&raw const (*(*this).this_).domains_),
            get_0_CopyableAny_7171((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_bc98f(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_fn_fb3d::ValidateCorpusValue_tuple_list_CopyableAny_ref(
            &raw mut s,
            get_1_Domain_Value_66cb(&raw const (*(*this).this_).domains_),
            __Cr_get_T_1378_a4a37::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_127_c8cfe(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_fn_9d1d::ValidateCorpusValue_tuple_list_tuple_string_CopyableAny_ref(
            &raw mut s,
            get_2_Domain_Value_4779(&raw const (*(*this).this_).domains_),
            __Cr_get_T_1378_52a39::<
                CopyableAny,
                __Cr_tuple_39ed7<list_CopyableAny>,
                __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_8399_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue_tuple_7018_ref(
            &raw mut s,
            get_0_6ab7(&raw const (*(*this).this_).domains_),
            get_0_56a9((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_RecursionGroup_1_5817::ValidateCorpusValue_tuple_7018_ref(
            &raw mut s,
            get_1_e4cc(&raw const (*(*this).this_).domains_),
            get_1_3809((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_9ab7_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_893a4(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut s,
            get_0_3f3c(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_1c6b7::<Flag, Flag>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_5528a(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        BitFlagCombinationOfImpl_Flag::ValidateCorpusValue(
            &raw mut s,
            get_1_b1f6(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_7ec69::<Flag, Flag>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_2538_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_47fda(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<i32>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_0_0147(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, i32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_194bb(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ArbitraryImpl::<i32>::ValidateCorpusValue(
            &raw mut s,
            get_1_479c(&raw const (*(*this).this_).domains_),
            __Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, i32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_9a48_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_f7e6d(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<vector_JsType>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_0_02d5(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_c24db::<u8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_adfbe(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_128c::ValidateCorpusValue_list_ff33_ref(
            &raw mut s,
            get_1_3ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_128c,
            __Cr_get_T_1378_45a01::<u8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_127_6e101(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_d4a7::ValidateCorpusValue_list_tuple_i8_ref(
            &raw mut s,
            get_2_b233(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_d4a7,
            __Cr_get_T_1378_99c31::<u8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_127_82757(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_911b::ValidateCorpusValue(
            &raw mut s,
            get_3_6ebc(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_911b,
            __Cr_get_T_1378_a6db1::<u8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_2674_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_e0aa9(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<vector_u16>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_0_4746(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_c24db::<u16>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_da4d2(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_0466::ValidateCorpusValue_list_ff33_ref(
            &raw mut s,
            get_1_c3d3(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_0466,
            __Cr_get_T_1378_45a01::<u16>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_127_ac25f(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_4c38::ValidateCorpusValue_list_tuple_i8_ref(
            &raw mut s,
            get_2_9dac(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_4c38,
            __Cr_get_T_1378_99c31::<u16>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_3_integral_constant_usize_3_const_127_6f3c5(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ContainerOfImplBase_c3e7::ValidateCorpusValue(
            &raw mut s,
            get_3_461a(&raw const (*(*this).this_).domains_) as *const ContainerOfImplBase_c3e7,
            __Cr_get_T_1378_a6db1::<u16>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_bebd_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_8ba4f(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ElementOfImpl::<u32, vector_BigO>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_0_6dc3(&raw const (*(*this).this_).domains_),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_15099(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        InRangeImpl::<u32>::ValidateCorpusValue_u32_ref(
            &raw mut s,
            get_1_a27b(&raw const (*(*this).this_).domains_),
            __Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_9f26_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_6d732(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_0_6cd7(&raw const (*(*this).this_).domains_),
            *get_0_86fa((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_60f83(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_1_73ea(&raw const (*(*this).this_).domains_),
            *get_1_29e2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_2_integral_constant_usize_2_const_127_83db6(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_e246::ValidateCorpusValue(
            &raw mut s,
            get_2_21da(&raw const (*(*this).this_).domains_),
            get_2_9d0d((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_InRangeImpl_i8_ElementOfImpl_i8_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_d4aca(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        InRangeImpl::<i8>::ValidateCorpusValue(
            &raw mut s,
            get_0_InRangeImpl_i8_7e27(&raw const (*(*this).this_).domains_),
            get_0_i8_ElementOfImplCorpusType_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_ef5ed(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<i8>>::internal_ValidateCorpusValue_ElementOfImplCorpusType_ref_const_29653(
            &raw mut s,
            get_1_InRangeImpl_i8_e73b(&raw const (*(*this).this_).domains_),
            *get_1_i8_ElementOfImplCorpusType_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImpl_a0e3_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_127_0e877(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_5faa::ValidateCorpusValue_tuple_8365_ref(
            &raw mut s,
            get_0_0957(&raw const (*(*this).this_).domains_),
            get_0_e767((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_127_5e6c4(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_e38c::ValidateCorpusValue_tuple_tuple_ElementOfImplCorpusType_ref(
            &raw mut s,
            get_1_e790(&raw const (*(*this).this_).domains_),
            get_1_cbca((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for OneOf() domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

pub const internal_kNumDomains_1271e: usize = 4;

pub const internal_kNumDomains_e4a7d: usize = 3;

pub const internal_kNumDomains_6bf43: usize = 2;

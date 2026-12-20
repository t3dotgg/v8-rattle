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
// From third_party/fuzztest/src/fuzztest/internal/domains/variant_of_impl.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_0f76, __optional_move_base_1756,
    __optional_move_base_68d2, __optional_move_base_d603, optional_2a9b, optional_de5d,
    optional_tuple_ElementOfImplCorpusType,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::in_place::in_place_t;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::list::list_c801;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::lib::tuple::{__Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_4461, tuple_4b37, tuple_5087, tuple_7caf, tuple_fb12};
use crate::lib::variant::{
    __Cr_get_T_1362_55f99, __Cr_get_T_1362_c3c8f, __Cr_get_T_1378_1c6b7, __Cr_get_T_1378_7ec69, variant_00fe,
    variant_ElementOfImplCorpusType_u32, variant_FunctionType_a37b, variant_GenericKind_u32,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2};
use crate::src::wasm::value_type::GenericKind;
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_ac59, __tuple_impl_ae3b, get_0_3c26, get_0_77bb, get_0_87ff, get_0_9a9c, get_0_b190, get_0_d03a,
    get_1_5d72, get_1_790e, get_1_99c1, get_1_d1d9, get_1_f4eb, get_1_fbf6, get_2_0a6d, get_2_761c,
};
use crate::test_::unittests::copies::lib::variant::{
    get_0_09eb, get_0_5dc2, get_0_96e7, get_0_FunctionType_da84, get_0_NumType_RefType_1378, get_0_b461, get_1_1c26,
    get_1_5b72, get_1_61b6, get_1_FunctionType_2adc, get_1_NumType_RefType, get_1_c0e3, get_2_5680,
    get_2_FunctionType_dbe6, get_2_e3d3, variant_09ab, variant_NumType_RefType,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_GenericKind;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FunctionType, StructType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_NumType_1_7ad2,
    AggregateOfImpl_StructType_1_323a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_9fc2, DomainBase_InRangeImpl_u32_u32, DomainBase_af7a, DomainBase_d4a1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::MapImpl_Lambda_3383;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariant_4330, ParseWithDomainVariant_91c5, ParseWithDomainVariant_c892,
    SerializeWithDomainVariant_857d, SerializeWithDomainVariant_b2eb, SerializeWithDomainVariant_f266,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    internal_Switch_2_Lambda_usize_Lambda_63_0537a, internal_Switch_2_Lambda_usize_Lambda_63_0a644,
    internal_Switch_2_Lambda_usize_Lambda_63_0f310, internal_Switch_2_Lambda_usize_Lambda_63_1a1e5,
    internal_Switch_2_Lambda_usize_Lambda_63_2831a, internal_Switch_2_Lambda_usize_Lambda_63_49526,
    internal_Switch_2_Lambda_usize_Lambda_63_bacf3, internal_Switch_2_Lambda_usize_Lambda_63_f5474,
    internal_Switch_2_Lambda_usize_Lambda_63_f71f1, internal_Switch_2_Lambda_usize_Lambda_63_fa118,
    internal_Switch_3_Lambda_usize_Lambda_63_53294, internal_Switch_3_Lambda_usize_Lambda_63_585e1,
    internal_Switch_3_Lambda_usize_Lambda_63_88213, internal_Switch_3_Lambda_usize_Lambda_63_97910,
    internal_Switch_3_Lambda_usize_Lambda_63_bafd6,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::Prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    ReconstructInPlace, ReconstructInPlace_3e57, VariantPrinter_fecb, internal_VariantPrinter_56465,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl<T, Inner0, Inner1, U, V> {
    pub base: DomainBase<
        VariantOfImpl<T, Inner0, Inner1, U, V>,
        T,
        U,
        __Cr_vector_a38e9<U, allocator<U>>,
        __Cr_vector_a38e9<T, allocator<T>>,
    >,
    pub inner_: __Cr_tuple_273e7<Inner0, Inner1, V>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_53a7 = VariantOfImpl<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

impl rt::Destroy for VariantOfImpl_53a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImpl_53a7) { VariantOfImpl_53a7::internal_dtor_e0a66(this) }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_53a7_ref_21026(this: *mut Self, p1: *const Self) {
        DomainBase_d4a1::ctor_DomainBase_d4a1_ref(this as *mut DomainBase_d4a1, p1 as *const DomainBase_d4a1);
        tuple_fb12::__Cr_ctor_tuple_fb12_ref_87cac(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_53a7_ref_32012(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_d4a1) = DomainBase_d4a1::new_DomainBase_d4a1_ref(p1 as *mut DomainBase_d4a1);
        tuple_fb12::__Cr_ctor_tuple_fb12_ref_95ec6(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_dtor_e0a66(this: *mut Self) {
        tuple_fb12::__Cr_dtor_9138d(&raw mut (*this).inner_);
        DomainBase_d4a1::domain_implementor_dtor_b04bc(this as *mut DomainBase_d4a1);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_ElementOfImpl_GenericKind_InRangeImp(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImpl_GenericKind,
        inner_3: *mut InRangeImpl<u32>,
    ) {
        *(this as *mut DomainBase_d4a1) = DomainBase_d4a1::domain_implementor_new_2a1e1();
        tuple_fb12::ctor_ae0d(&raw mut (*this).inner_, inner, inner_3);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_1868c(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_ElementOfImplCorpusType_u32 {
        let mut seed =
            DomainBase_d4a1::domain_implementor_MaybeGetRandomSeed_BitGenRef_d519c(this as *mut DomainBase_d4a1, prng);
        if __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_to_bool_const_7821f(&raw const seed) {
            return *__Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_op_deref_c7901(&raw mut seed);
        }
        internal_Switch_2_Lambda_usize_Lambda_63_f71f1(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 2),
            VariantOfImpl_53a7_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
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
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if Bernoulli_BitGenRef_ref(&raw mut prng, 0.2) {
            ReconstructInPlace::<variant_ElementOfImplCorpusType_u32>(
                val,
                Self::internal_Init_BitGenRef_1868c(this, prng),
            );
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_f5474(
                (*val).__Cr_index_const_55223(),
                VariantOfImpl_53a7_Mutate_Lambda {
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
    ) -> variant_GenericKind_u32 {
        internal_Switch_2_Lambda_usize_Lambda_63_0f310(
            (*v).__Cr_index_const_55223(),
            VariantOfImpl_53a7_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue(
        this: *const Self,
        v: *const variant_GenericKind_u32,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        internal_Switch_2_Lambda_usize_Lambda_63_bacf3(
            (*v).__Cr_index_const_55223(),
            VariantOfImpl_53a7_FromValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_ffe23(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        ParseWithDomainVariant_4330(&raw const (*this).inner_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus_variant_ElementOfImplCorpusType_u32_ref(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) {
        SerializeWithDomainVariant_f266(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_variant_ElementOfImplCorpusType_u32_ref(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_u32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_0a644(
            ret,
            (*corpus_value).__Cr_index_const_55223(),
            VariantOfImpl_53a7_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79 {
    pub base: DomainBase_af7a,
    pub inner_: tuple_5087,
}

impl rt::Destroy for VariantOfImpl_fd79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImpl_fd79) { VariantOfImpl_fd79::dtor(this) }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_fd79_ref_83479(this: *mut Self, p1: *const Self) {
        DomainBase_af7a::ctor_DomainBase_af7a_ref(this as *mut DomainBase_af7a, p1 as *const DomainBase_af7a);
        tuple_5087::__Cr_ctor_tuple_5087_ref_0b4d9(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_fd79_ref_42042(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_af7a) = DomainBase_af7a::new_DomainBase_af7a_ref(p1 as *mut DomainBase_af7a);
        tuple_5087::__Cr_ctor_tuple_5087_ref_dee6a(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_5087::__Cr_dtor_55ae6(&raw mut (*this).inner_);
        DomainBase_af7a::domain_implementor_dtor_676d0(this as *mut DomainBase_af7a);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImpl_FunctionType_1_8b68,
        inner_3: *mut AggregateOfImpl_StructType_1_323a,
        inner_4: *mut AggregateOfImpl_ArrayType_1_e6c3,
    ) {
        *(this as *mut DomainBase_af7a) = DomainBase_af7a::domain_implementor_new_f6435();
        tuple_5087::ctor_fa95(&raw mut (*this).inner_, inner, inner_3, inner_4);
    }

    #[inline]
    pub unsafe fn Init(ret: *mut variant_00fe, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::local!(seed, __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>);
            DomainBase_af7a::domain_implementor_MaybeGetRandomSeed_BitGenRef_fd1d6(
                seed,
                this as *mut DomainBase_af7a,
                prng,
            );
            let _seed = rt::guard(seed);
            if __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_to_bool_const_a816d(seed) {
                variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(
                    ret,
                    __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_op_deref_3969b(seed),
                );
                return;
            }
        }
        internal_Switch_3_Lambda_usize_Lambda_63_585e1(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 3),
            VariantOfImpl_fd79_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_00fe,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if Bernoulli_BitGenRef_ref(&raw mut prng, 0.2) {
            {
                rt::temp!(t_1, variant_00fe);
                Self::Init(t_1.p(), this, prng);
                ReconstructInPlace_3e57(val, t_1.live());
            }
        } else {
            internal_Switch_3_Lambda_usize_Lambda_63_bafd6(
                variant_00fe::index(val),
                VariantOfImpl_fd79_Mutate_Lambda {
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
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_fecb {
        VariantPrinter_fecb { inner: &raw const (*this).inner_, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut variant_FunctionType_a37b, this: *const Self, v: *const variant_00fe) {
        internal_Switch_3_Lambda_usize_Lambda_63_97910(
            ret,
            variant_00fe::index(v),
            VariantOfImpl_fd79_GetValue_Lambda { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn FromValue(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        v: *const variant_FunctionType_a37b,
    ) {
        internal_Switch_3_Lambda_usize_Lambda_63_53294(
            ret,
            variant_FunctionType_a37b::index(v),
            VariantOfImpl_fd79_FromValue_Lambda { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn ParseCorpus(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ParseWithDomainVariant_91c5(ret, &raw const (*this).inner_, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_00fe) {
        SerializeWithDomainVariant_857d(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_00fe) {
        internal_Switch_3_Lambda_usize_Lambda_63_88213(
            ret,
            variant_00fe::index(corpus_value),
            VariantOfImpl_fd79_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

pub type VariantOfImpl_8c94 = VariantOfImpl<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

impl rt::Destroy for VariantOfImpl_8c94 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImpl_8c94) { VariantOfImpl_8c94::internal_dtor_3ed86(this) }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_8c94_ref_1b75a(this: *mut Self, p1: *const Self) {
        DomainBase_9fc2::ctor_DomainBase_9fc2_ref(this as *mut DomainBase_9fc2, p1 as *const DomainBase_9fc2);
        tuple_4461::__Cr_ctor_tuple_4461_ref_1613a(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_8c94_ref_2c6f5(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9fc2) = DomainBase_9fc2::new_DomainBase_9fc2_ref(p1 as *mut DomainBase_9fc2);
        tuple_4461::__Cr_ctor_tuple_4461_ref_70895(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_dtor_3ed86(this: *mut Self) {
        tuple_4461::__Cr_dtor_66404(&raw mut (*this).inner_);
        DomainBase_9fc2::domain_implementor_dtor_6cdae(this as *mut DomainBase_9fc2);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t_AggregateOfImpl_NumType_1_7ad2_MapIm(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImpl_NumType_1_7ad2,
        inner_3: *mut MapImpl_Lambda_3383,
    ) {
        *(this as *mut DomainBase_9fc2) = DomainBase_9fc2::domain_implementor_new_2f721();
        tuple_4461::ctor_92e7(&raw mut (*this).inner_, inner, inner_3);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_94a51(this: *mut Self, mut prng: BitGenRef) -> variant_09ab {
        let mut seed =
            DomainBase_9fc2::domain_implementor_MaybeGetRandomSeed_BitGenRef_1904f(this as *mut DomainBase_9fc2, prng);
        if __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_to_bool_const_f2ef7(&raw const seed) {
            return *__Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_op_deref_6b635(&raw mut seed);
        }
        internal_Switch_2_Lambda_usize_Lambda_63_49526(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 2),
            VariantOfImpl_8c94_Init_Lambda { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut variant_09ab,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if Bernoulli_BitGenRef_ref(&raw mut prng, 0.2) {
            ReconstructInPlace::<variant_09ab>(val, Self::internal_Init_BitGenRef_94a51(this, prng));
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_2831a(
                variant_09ab::index(val),
                VariantOfImpl_8c94_Mutate_Lambda {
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
    pub unsafe fn GetValue(this: *const Self, v: *const variant_09ab) -> variant_NumType_RefType {
        internal_Switch_2_Lambda_usize_Lambda_63_fa118(
            variant_09ab::index(v),
            VariantOfImpl_8c94_GetValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn FromValue_variant_NumType_RefType_ref(
        this: *const Self,
        v: *const variant_NumType_RefType,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        internal_Switch_2_Lambda_usize_Lambda_63_0537a(
            variant_NumType_RefType::index(v),
            VariantOfImpl_8c94_FromValue_Lambda { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn internal_ParseCorpus_IRObject_ref_const_68bf3(
        this: *const Self,
        obj: *const IRObject,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        ParseWithDomainVariant_c892(&raw const (*this).inner_, obj)
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_09ab) {
        SerializeWithDomainVariant_b2eb(ret, &raw const (*this).inner_, v);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_09ab) {
        internal_Switch_2_Lambda_usize_Lambda_63_1a1e5(
            ret,
            variant_09ab::index(corpus_value),
            VariantOfImpl_8c94_ValidateCorpusValue_Lambda { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_Init_Lambda<T, Inner0, Inner1, U, V> {
    pub this_: *mut VariantOfImpl<T, Inner0, Inner1, U, V>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_8c94_Init_Lambda = VariantOfImpl_Init_Lambda<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantOfImpl_53a7_Init_Lambda = VariantOfImpl_Init_Lambda<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_Init_Lambda {
    pub this_: *mut VariantOfImpl_fd79,
    pub prng: *mut BitGenRef,
}

impl VariantOfImpl_53a7_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_53_91b9b(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_in_place_index_t_0(
            in_place_index_0,
            ElementOfImpl_GenericKind::Init(get_0_b190(&raw mut (*(*this).this_).inner_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_53_0b5c1(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_in_place_index_t_1(
            in_place_index_1,
            InRangeImpl::<u32>::internal_Init_BitGenRef_f213c(
                get_1_5d72(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            ),
        )
    }
}

impl VariantOfImpl_fd79_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_00fe,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, tuple_4b37);
            AggregateOfImpl_FunctionType_1_8b68::internal_Init_BitGenRef_40b96(
                t_1.p(),
                get_0_d03a(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            );
            variant_00fe::ctor_0_942a(ret, in_place_index_0, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_00fe,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        {
            rt::temp!(t_1, __Cr_tuple_39ed7<list_c801>);
            AggregateOfImpl_StructType_1_323a::internal_Init_BitGenRef_55872(
                t_1.p(),
                get_1_99c1(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            );
            variant_00fe::ctor_1_28e5(ret, in_place_index_1, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_00fe,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = variant_00fe::new_2_c8ba(
            in_place_index_2,
            &mut AggregateOfImpl_ArrayType_1_e6c3::internal_Init_BitGenRef_e91f9(
                get_2_761c(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            ),
        );
    }
}

impl VariantOfImpl_8c94_Init_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_53_0401a(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_09ab {
        variant_09ab::new_0_5270(
            in_place_index_0,
            AggregateOfImpl_NumType_1_7ad2::internal_Init_BitGenRef_864e1(
                get_0_87ff(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_53_23a4f(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_09ab {
        variant_09ab::new_1_9f6c(
            in_place_index_1,
            &mut MapImpl_Lambda_3383::internal_Init_BitGenRef_efa09(
                get_1_d1d9(&raw mut (*(*this).this_).inner_),
                *(*this).prng,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_Mutate_Lambda<T, Inner0, Inner1, U, V> {
    pub this_: *mut VariantOfImpl<T, Inner0, Inner1, U, V>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_8c94_Mutate_Lambda = VariantOfImpl_Mutate_Lambda<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantOfImpl_53a7_Mutate_Lambda = VariantOfImpl_Mutate_Lambda<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_Mutate_Lambda {
    pub this_: *mut VariantOfImpl_fd79,
    pub val: *mut variant_00fe,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl VariantOfImpl_53a7_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_69_a11b4(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        ElementOfImpl_GenericKind::Mutate(
            get_0_b190(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1362_c3c8f::<ElementOfImplCorpusType, u32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_69_2063c(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        InRangeImpl::<u32>::Mutate_u32_ref(
            get_1_5d72(&raw mut (*(*this).this_).inner_),
            __Cr_get_T_1362_55f99::<ElementOfImplCorpusType, u32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImpl_fd79_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant<usize>) {
        AggregateOfImpl_FunctionType_1_8b68::Mutate_tuple_4b37_ref(
            get_0_d03a(&raw mut (*(*this).this_).inner_),
            get_0_b461((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant<usize>) {
        AggregateOfImpl_StructType_1_323a::Mutate_tuple_a178_ref(
            get_1_99c1(&raw mut (*(*this).this_).inner_),
            get_1_61b6((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant<usize>) {
        AggregateOfImpl_ArrayType_1_e6c3::Mutate_tuple_07ea_ref(
            get_2_761c(&raw mut (*(*this).this_).inner_),
            get_2_e3d3((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImpl_8c94_Mutate_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_69_457bd(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        AggregateOfImpl_NumType_1_7ad2::Mutate_tuple_ElementOfImplCorpusType_ref(
            get_0_87ff(&raw mut (*(*this).this_).inner_),
            get_0_09eb((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_69_e6998(
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        MapImpl_Lambda_3383::Mutate(
            get_1_d1d9(&raw mut (*(*this).this_).inner_),
            get_1_c0e3((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy> VariantOfImpl<T, Inner0, Inner1, U, V> {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> internal_VariantPrinter_56465<Inner0, Inner1, V> {
        internal_VariantPrinter_56465::<Inner0, Inner1, V> {
            inner: &raw const (*this).inner_,
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_GetValue_Lambda<T, Inner0, Inner1, U, V> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U, V>,
    pub v: *const U,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_8c94_GetValue_Lambda = VariantOfImpl_GetValue_Lambda<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantOfImpl_53a7_GetValue_Lambda = VariantOfImpl_GetValue_Lambda<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_GetValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub v: *const variant_00fe,
}

impl VariantOfImpl_53a7_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_79_ab798(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_GenericKind_u32 {
        variant_GenericKind_u32::new_in_place_index_t_0(
            in_place_index_0,
            ElementOfImpl_GenericKind::GetValue(
                get_0_3c26(&raw const (*(*this).this_).inner_),
                *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_79_16ca3(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_GenericKind_u32 {
        variant_GenericKind_u32::new_in_place_index_t_1(
            in_place_index_1,
            DomainBase_InRangeImpl_u32_u32::GetValue(
                get_1_790e(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u32_u32,
                *__Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).v),
            ),
        )
    }
}

impl VariantOfImpl_fd79_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_FunctionType_a37b,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, FunctionType);
            AggregateOfImpl_FunctionType_1_8b68::GetValue_tuple_4b37_ref(
                t_1.p(),
                get_0_77bb(&raw const (*(*this).this_).inner_),
                get_0_5dc2((*this).v),
            );
            variant_FunctionType_a37b::new_0_FunctionType_dd09(in_place_index_0, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut variant_FunctionType_a37b,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t_1, StructType);
            AggregateOfImpl_StructType_1_323a::GetValue_tuple_a178_ref(
                t_1.p(),
                get_1_fbf6(&raw const (*(*this).this_).inner_),
                get_1_1c26((*this).v),
            );
            variant_FunctionType_a37b::new_1_StructType_i32_StructType_0(in_place_index_1, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut variant_FunctionType_a37b,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        *ret = variant_FunctionType_a37b::new_2_ArrayType_i32_ArrayType_0(
            in_place_index_2,
            &mut AggregateOfImpl_ArrayType_1_e6c3::GetValue_tuple_07ea_ref(
                get_2_0a6d(&raw const (*(*this).this_).inner_),
                get_2_5680((*this).v),
            ),
        );
    }
}

impl VariantOfImpl_8c94_GetValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_79_ba949(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_NumType_RefType {
        variant_NumType_RefType::new_0_NumType_i32_NumType_0(
            in_place_index_0,
            AggregateOfImpl_NumType_1_7ad2::GetValue_tuple_ElementOfImplCorpusType_ref(
                get_0_9a9c(&raw const (*(*this).this_).inner_),
                get_0_96e7((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_79_432d0(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> variant_NumType_RefType {
        variant_NumType_RefType::new_1_RefType_i32_RefType_0(
            in_place_index_1,
            &mut MapImpl_Lambda_3383::GetValue(get_1_f4eb(&raw const (*(*this).this_).inner_), get_1_5b72((*this).v)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_FromValue_Lambda<T, Inner0, Inner1, U, V> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U, V>,
    pub v: *const T,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_8c94_FromValue_Lambda = VariantOfImpl_FromValue_Lambda<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantOfImpl_53a7_FromValue_Lambda = VariantOfImpl_FromValue_Lambda<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_FromValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub v: *const variant_FunctionType_a37b,
}

impl VariantOfImpl_53a7_FromValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_87_e1afb(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_value = ElementOfImpl_GenericKind::FromValue(
            get_0_3c26(&raw const (*(*this).this_).inner_),
            *__Cr_get_T_1378_1c6b7::<GenericKind, u32>((*this).v),
        );
        if inner_value.__Cr_to_bool_const_b2e93() {
            __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
                variant_ElementOfImplCorpusType_u32::new_in_place_index_t_0(
                    in_place_index_0,
                    *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&raw mut inner_value),
                ),
            )
        } else {
            __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_87_ecc03(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_15d95<variant_ElementOfImplCorpusType_u32> {
        let mut inner_value = DomainBase_InRangeImpl_u32_u32::FromValue(
            get_1_790e(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u32_u32,
            *__Cr_get_T_1378_7ec69::<GenericKind, u32>((*this).v),
        );
        if inner_value.__Cr_to_bool_const_b2e93() {
            __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_T_389_124fd(
                variant_ElementOfImplCorpusType_u32::new_in_place_index_t_1(
                    in_place_index_1,
                    *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(&raw mut inner_value),
                ),
            )
        } else {
            __Cr_optional_15d95::<variant_ElementOfImplCorpusType_u32>::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }
}

impl VariantOfImpl_fd79_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(__Cr_optional_695cf<tuple_4b37, __optional_move_base_68d2>);
        AggregateOfImpl_FunctionType_1_8b68::FromValue_FunctionType_ref(
            &raw mut inner_value,
            get_0_77bb(&raw const (*(*this).this_).inner_),
            get_0_FunctionType_da84((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_to_bool_const_a5a8d(
            &raw const inner_value,
        ) {
            {
                rt::temp!(t_1, variant_00fe);
                variant_00fe::ctor_0_942a(
                    t_1.p(),
                    in_place_index_0,
                    __Cr_optional_695cf::<tuple_4b37, __optional_move_base_68d2>::__Cr_op_deref_a3bed(
                        &raw mut inner_value,
                    ),
                );
                __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(ret, t_1.live());
            }
        } else {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(optional_2a9b);
        AggregateOfImpl_StructType_1_323a::FromValue_StructType_ref(
            &raw mut inner_value,
            get_1_fbf6(&raw const (*(*this).this_).inner_),
            get_1_FunctionType_2adc((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if optional_2a9b::__Cr_to_bool_const_a5a8d(&raw const inner_value) {
            {
                rt::temp!(t_1, variant_00fe);
                variant_00fe::ctor_1_28e5(
                    t_1.p(),
                    in_place_index_1,
                    optional_2a9b::__Cr_op_deref_a3bed(&raw mut inner_value),
                );
                __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(ret, t_1.live());
            }
        } else {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut __Cr_optional_695cf<variant_00fe, __optional_move_base_d603>,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut inner_value = AggregateOfImpl_ArrayType_1_e6c3::FromValue_ArrayType_ref(
            get_2_0a6d(&raw const (*(*this).this_).inner_),
            get_2_FunctionType_dbe6((*this).v),
        );
        if optional_de5d::__Cr_to_bool_const_47481(&raw const inner_value) {
            __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::ctor_a633(
                ret,
                &mut rt::scoped(variant_00fe::new_2_c8ba(
                    in_place_index_2,
                    optional_de5d::__Cr_op_deref_0ee0b(&raw mut inner_value),
                ))
                .0,
            );
        } else {
            *ret = __Cr_optional_695cf::<variant_00fe, __optional_move_base_d603>::__Cr_new_nullopt_t_77985(nullopt);
        }
    }
}

impl VariantOfImpl_8c94_FromValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_87_b17f3(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        let mut inner_value = AggregateOfImpl_NumType_1_7ad2::FromValue_NumType_ref(
            get_0_9a9c(&raw const (*(*this).this_).inner_),
            get_0_NumType_RefType_1378((*this).v),
        );
        if inner_value.__Cr_to_bool_const_d0cc5() {
            __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_T_389_cfb17(
                &mut variant_09ab::new_0_5270(
                    in_place_index_0,
                    *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_5f06d(&raw mut inner_value),
                ),
            )
        } else {
            __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt)
        }
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_87_04c00(
        this: *const Self,
        I: integral_constant<usize>,
    ) -> __Cr_optional_695cf<variant_09ab, __optional_move_base_0f76> {
        let mut inner_value = MapImpl_Lambda_3383::FromValue(
            get_1_f4eb(&raw const (*(*this).this_).inner_),
            get_1_NumType_RefType((*this).v),
        );
        if __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_to_bool_const_f2ef7(
            &raw const inner_value,
        ) {
            __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_T_389_cfb17(
                &mut variant_09ab::new_1_9f6c(
                    in_place_index_1,
                    __Cr_optional_695cf::<tuple_7caf, __optional_move_base_1756>::__Cr_op_deref_b3fa7(
                        &raw mut inner_value,
                    ),
                ),
            )
        } else {
            __Cr_optional_695cf::<variant_09ab, __optional_move_base_0f76>::__Cr_new_nullopt_t_5c5bd(nullopt)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_ValidateCorpusValue_Lambda<T, Inner0, Inner1, U, V> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U, V>,
    pub corpus_value: *const U,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

pub type VariantOfImpl_8c94_ValidateCorpusValue_Lambda = VariantOfImpl_ValidateCorpusValue_Lambda<
    variant_NumType_RefType,
    AggregateOfImpl_NumType_1_7ad2,
    MapImpl_Lambda_3383,
    variant_09ab,
    __tuple_impl_ac59,
>;

pub type VariantOfImpl_53a7_ValidateCorpusValue_Lambda = VariantOfImpl_ValidateCorpusValue_Lambda<
    variant_GenericKind_u32,
    ElementOfImpl_GenericKind,
    InRangeImpl<u32>,
    variant_ElementOfImplCorpusType_u32,
    __tuple_impl_ae3b,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_ValidateCorpusValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub corpus_value: *const variant_00fe,
}

impl VariantOfImpl_53a7_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_106_ee353(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        ElementOfImpl_GenericKind::ValidateCorpusValue(
            &raw mut s,
            get_0_3c26(&raw const (*(*this).this_).inner_),
            *__Cr_get_T_1378_1c6b7::<ElementOfImplCorpusType, u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_106_ad942(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        InRangeImpl::<u32>::ValidateCorpusValue_u32_ref(
            &raw mut s,
            get_1_790e(&raw const (*(*this).this_).inner_),
            __Cr_get_T_1378_7ec69::<ElementOfImplCorpusType, u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl VariantOfImpl_fd79_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_FunctionType_1_8b68::ValidateCorpusValue_tuple_4b37_ref(
            &raw mut s,
            get_0_77bb(&raw const (*(*this).this_).inner_),
            get_0_5dc2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_StructType_1_323a::ValidateCorpusValue_tuple_a178_ref(
            &raw mut s,
            get_1_fbf6(&raw const (*(*this).this_).inner_),
            get_1_1c26((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_ArrayType_1_e6c3::ValidateCorpusValue_tuple_07ea_ref(
            &raw mut s,
            get_2_0a6d(&raw const (*(*this).this_).inner_),
            get_2_5680((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl VariantOfImpl_8c94_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_0_integral_constant_usize_0_const_106_8bd6a(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_NumType_1_7ad2::ValidateCorpusValue_tuple_ElementOfImplCorpusType_ref(
            &raw mut s,
            get_0_9a9c(&raw const (*(*this).this_).inner_),
            get_0_96e7((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn internal_call_integral_constant_usize_1_integral_constant_usize_1_const_106_bc3bf(
        ret: *mut Status,
        this: *const Self,
        I: integral_constant<usize>,
    ) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_3383::ValidateCorpusValue(
            &raw mut s,
            get_1_f4eb(&raw const (*(*this).this_).inner_),
            get_1_5b72((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Invalid value for variant domain".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

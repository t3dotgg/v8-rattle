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

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__utility::in_place::in_place_t;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, Uniform_usize_BitGenRef_ref,
};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2,
};
use crate::src::copies::lib::__utility::in_place::{in_place_index_0, in_place_index_1, in_place_index_2};
use crate::test_::unittests::copies::lib::__optional::optional::{
    optional_2a9b, optional_364b, optional_5011, optional_7321, optional_837a, optional_ElementOfImplCorpusType,
    optional_b333, optional_de5d, optional_tuple_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_3c26, get_0_77bb, get_0_87ff, get_0_9a9c, get_0_b190, get_0_d03a, get_1_5d72, get_1_790e, get_1_99c1,
    get_1_d1d9, get_1_f4eb, get_1_fbf6, get_2_0a6d, get_2_761c, tuple_4461, tuple_4b37, tuple_5087, tuple_a178,
    tuple_fb12,
};
use crate::test_::unittests::copies::lib::variant::{
    get_0_09eb, get_0_5dc2, get_0_96e7, get_0_ElementOfImplCorpusType_u32, get_0_ElementOfImplCorpusType_u32_1378,
    get_0_FunctionType_da84, get_0_GenericKind_u32, get_0_NumType_RefType_1378, get_0_b461, get_1_1c26, get_1_5b72,
    get_1_61b6, get_1_ElementOfImplCorpusType_u32, get_1_ElementOfImplCorpusType_u32_1378, get_1_FunctionType_2adc,
    get_1_GenericKind_u32_1378, get_1_NumType_RefType, get_1_c0e3, get_2_5680, get_2_FunctionType_dbe6, get_2_e3d3,
    variant_00fe, variant_09ab, variant_ElementOfImplCorpusType_u32, variant_FunctionType_a37b,
    variant_GenericKind_u32, variant_NumType_RefType,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FunctionType, StructType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_ArrayType_1_e6c3, AggregateOfImpl_FunctionType_1_8b68, AggregateOfImpl_NumType_1_7ad2,
    AggregateOfImpl_StructType_1_323a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_9fc2, DomainBase_InRangeImpl_u32_u32, DomainBase_af7a, DomainBase_d4a1,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_GenericKind;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl_u32;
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
    ReconstructInPlace_0e92, ReconstructInPlace_3e57, ReconstructInPlace_ff54, VariantPrinter_456d,
    VariantPrinter_70a0, VariantPrinter_fecb,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7 {
    pub base: DomainBase_d4a1,
    pub inner_: tuple_fb12,
}

impl rt::Destroy for VariantOfImpl_53a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImpl_53a7) { VariantOfImpl_53a7::dtor(this) }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_53a7_ref_21026(this: *mut Self, p1: *const Self) {
        DomainBase_d4a1::ctor(this as *mut DomainBase_d4a1, p1 as *const DomainBase_d4a1);
        tuple_fb12::__Cr_ctor_tuple_fb12_ref_87cac(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_53a7_ref_32012(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_d4a1) = DomainBase_d4a1::new_DomainBase_d4a1_ref(p1 as *mut DomainBase_d4a1);
        tuple_fb12::__Cr_ctor_tuple_fb12_ref_95ec6(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_fb12::dtor(&raw mut (*this).inner_);
        DomainBase_d4a1::dtor(this as *mut DomainBase_d4a1);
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
        DomainBase_af7a::ctor(this as *mut DomainBase_af7a, p1 as *const DomainBase_af7a);
        tuple_5087::__Cr_ctor_tuple_5087_ref_0b4d9(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_fd79_ref_42042(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_af7a) = DomainBase_af7a::new_DomainBase_af7a_ref(p1 as *mut DomainBase_af7a);
        tuple_5087::__Cr_ctor_tuple_5087_ref_dee6a(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_5087::dtor(&raw mut (*this).inner_);
        DomainBase_af7a::dtor(this as *mut DomainBase_af7a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_8c94 {
    pub base: DomainBase_9fc2,
    pub inner_: tuple_4461,
}

impl rt::Destroy for VariantOfImpl_8c94 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImpl_8c94) { VariantOfImpl_8c94::dtor(this) }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_8c94_ref_1b75a(this: *mut Self, p1: *const Self) {
        DomainBase_9fc2::ctor(this as *mut DomainBase_9fc2, p1 as *const DomainBase_9fc2);
        tuple_4461::__Cr_ctor_tuple_4461_ref_1613a(&raw mut (*this).inner_, &raw const (*p1).inner_);
    }

    #[inline]
    pub unsafe fn internal_ctor_VariantOfImpl_8c94_ref_2c6f5(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_9fc2) = DomainBase_9fc2::new_DomainBase_9fc2_ref(p1 as *mut DomainBase_9fc2);
        tuple_4461::__Cr_ctor_tuple_4461_ref_70895(&raw mut (*this).inner_, &raw mut (*p1).inner_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        tuple_4461::dtor(&raw mut (*this).inner_);
        DomainBase_9fc2::dtor(this as *mut DomainBase_9fc2);
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn ctor_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImpl_GenericKind,
        inner_3: *mut InRangeImpl_u32,
    ) {
        *(this as *mut DomainBase_d4a1) = DomainBase_d4a1::new();
        tuple_fb12::ctor_ae0d(&raw mut (*this).inner_, inner, inner_3);
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn ctor_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImpl_FunctionType_1_8b68,
        inner_3: *mut AggregateOfImpl_StructType_1_323a,
        inner_4: *mut AggregateOfImpl_ArrayType_1_e6c3,
    ) {
        *(this as *mut DomainBase_af7a) = DomainBase_af7a::new();
        tuple_5087::ctor_fa95(&raw mut (*this).inner_, inner, inner_3, inner_4);
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn ctor_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImpl_NumType_1_7ad2,
        inner_3: *mut MapImpl_Lambda_3383,
    ) {
        *(this as *mut DomainBase_9fc2) = DomainBase_9fc2::new();
        tuple_4461::ctor_92e7(&raw mut (*this).inner_, inner, inner_3);
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_ElementOfImplCorpusType_u32 {
        let mut seed = DomainBase_d4a1::MaybeGetRandomSeed(this as *mut DomainBase_d4a1, prng);
        if optional_b333::to_bool(&raw const seed) {
            return *optional_b333::__Cr_op_deref_443a6(&raw mut seed);
        }
        internal_Switch_2_Lambda_usize_Lambda_63_f71f1(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 2),
            VariantOfImpl_53a7_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn Init(ret: *mut variant_00fe, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::large!(seed, optional_364b);
            DomainBase_af7a::MaybeGetRandomSeed(seed, this as *mut DomainBase_af7a, prng);
            let _seed = rt::guard(seed);
            if optional_364b::to_bool(seed) {
                variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(ret, optional_364b::__Cr_op_deref_862fc(seed));
                return;
            }
        }
        internal_Switch_3_Lambda_usize_Lambda_63_585e1(
            ret,
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 3),
            VariantOfImpl_fd79_Init_Lambda { this_: this, prng: &raw mut prng },
        );
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> variant_09ab {
        let mut seed = DomainBase_9fc2::MaybeGetRandomSeed(this as *mut DomainBase_9fc2, prng);
        if optional_7321::to_bool(&raw const seed) {
            return *optional_7321::__Cr_op_deref_2058e(&raw mut seed);
        }
        internal_Switch_2_Lambda_usize_Lambda_63_49526(
            Uniform_usize_BitGenRef_ref(&raw mut prng, 0, 2),
            VariantOfImpl_8c94_Init_Lambda { this_: this, prng: &raw mut prng },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_8c94_Init_Lambda {
    pub this_: *mut VariantOfImpl_8c94,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7_Init_Lambda {
    pub this_: *mut VariantOfImpl_53a7,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_Init_Lambda {
    pub this_: *mut VariantOfImpl_fd79,
    pub prng: *mut BitGenRef,
}

impl VariantOfImpl_53a7_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_0_22aa(
            in_place_index_0,
            ElementOfImpl_GenericKind::Init(get_0_b190(&raw mut (*(*this).this_).inner_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_ElementOfImplCorpusType_u32 {
        variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(
            in_place_index_1,
            InRangeImpl_u32::Init(get_1_5d72(&raw mut (*(*this).this_).inner_), *(*this).prng),
        )
    }
}

impl VariantOfImpl_fd79_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_00fe,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        {
            rt::temp!(t_1, tuple_4b37);
            AggregateOfImpl_FunctionType_1_8b68::Init(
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
        I: integral_constant_usize_1,
    ) {
        {
            rt::temp!(t_1, tuple_a178);
            AggregateOfImpl_StructType_1_323a::Init(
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
        I: integral_constant_usize_2,
    ) {
        *ret = variant_00fe::new_2_c8ba(
            in_place_index_2,
            &mut AggregateOfImpl_ArrayType_1_e6c3::Init(get_2_761c(&raw mut (*(*this).this_).inner_), *(*this).prng),
        );
    }
}

impl VariantOfImpl_8c94_Init_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> variant_09ab {
        variant_09ab::new_0_5270(
            in_place_index_0,
            AggregateOfImpl_NumType_1_7ad2::Init(get_0_87ff(&raw mut (*(*this).this_).inner_), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> variant_09ab {
        variant_09ab::new_1_9f6c(
            in_place_index_1,
            &mut MapImpl_Lambda_3383::Init(get_1_d1d9(&raw mut (*(*this).this_).inner_), *(*this).prng),
        )
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn Mutate(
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
            ReconstructInPlace_ff54(val, Self::Init(this, prng));
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_f5474(
                (*val).index(),
                VariantOfImpl_53a7_Mutate_Lambda {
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

impl VariantOfImpl_fd79 {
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
                rt::large_temp!(t_1, variant_00fe);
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
}

impl VariantOfImpl_8c94 {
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
            ReconstructInPlace_0e92(val, &mut Self::Init(this, prng));
        } else {
            internal_Switch_2_Lambda_usize_Lambda_63_2831a(
                variant_09ab::index(val),
                VariantOfImpl_8c94_Mutate_Lambda {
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
pub struct VariantOfImpl_8c94_Mutate_Lambda {
    pub this_: *mut VariantOfImpl_8c94,
    pub val: *mut variant_09ab,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7_Mutate_Lambda {
    pub this_: *mut VariantOfImpl_53a7,
    pub val: *mut variant_ElementOfImplCorpusType_u32,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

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
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        ElementOfImpl_GenericKind::Mutate(
            get_0_b190(&raw mut (*(*this).this_).inner_),
            get_0_ElementOfImplCorpusType_u32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        InRangeImpl_u32::Mutate(
            get_1_5d72(&raw mut (*(*this).this_).inner_),
            get_1_ElementOfImplCorpusType_u32((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImpl_fd79_Mutate_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        AggregateOfImpl_FunctionType_1_8b68::Mutate(
            get_0_d03a(&raw mut (*(*this).this_).inner_),
            get_0_b461((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        AggregateOfImpl_StructType_1_323a::Mutate(
            get_1_99c1(&raw mut (*(*this).this_).inner_),
            get_1_61b6((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(this: *const Self, I: integral_constant_usize_2) {
        AggregateOfImpl_ArrayType_1_e6c3::Mutate(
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
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) {
        AggregateOfImpl_NumType_1_7ad2::Mutate(
            get_0_87ff(&raw mut (*(*this).this_).inner_),
            get_0_09eb((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) {
        MapImpl_Lambda_3383::Mutate(
            get_1_d1d9(&raw mut (*(*this).this_).inner_),
            get_1_c0e3((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_456d {
        VariantPrinter_456d { inner: &raw const (*this).inner_ }
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_fecb {
        VariantPrinter_fecb { inner: &raw const (*this).inner_ }
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> VariantPrinter_70a0 {
        VariantPrinter_70a0 { inner: &raw const (*this).inner_ }
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn GetValue(
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) -> variant_GenericKind_u32 {
        internal_Switch_2_Lambda_usize_Lambda_63_0f310(
            (*v).index(),
            VariantOfImpl_53a7_GetValue_Lambda { this_: this, v },
        )
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut variant_FunctionType_a37b, this: *const Self, v: *const variant_00fe) {
        internal_Switch_3_Lambda_usize_Lambda_63_97910(
            ret,
            variant_00fe::index(v),
            VariantOfImpl_fd79_GetValue_Lambda { this_: this, v },
        );
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, v: *const variant_09ab) -> variant_NumType_RefType {
        internal_Switch_2_Lambda_usize_Lambda_63_fa118(
            variant_09ab::index(v),
            VariantOfImpl_8c94_GetValue_Lambda { this_: this, v },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_8c94_GetValue_Lambda {
    pub this_: *const VariantOfImpl_8c94,
    pub v: *const variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7_GetValue_Lambda {
    pub this_: *const VariantOfImpl_53a7,
    pub v: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_GetValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub v: *const variant_00fe,
}

impl VariantOfImpl_53a7_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_GenericKind_u32 {
        variant_GenericKind_u32::new_0_GenericKind_i32_GenericKind_0(
            in_place_index_0,
            ElementOfImpl_GenericKind::GetValue(
                get_0_3c26(&raw const (*(*this).this_).inner_),
                *get_0_ElementOfImplCorpusType_u32_1378((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_GenericKind_u32 {
        variant_GenericKind_u32::new_1_u32_i32_u32_0(
            in_place_index_1,
            DomainBase_InRangeImpl_u32_u32::GetValue(
                get_1_790e(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u32_u32,
                *get_1_ElementOfImplCorpusType_u32_1378((*this).v),
            ),
        )
    }
}

impl VariantOfImpl_fd79_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut variant_FunctionType_a37b,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        *ret = {
            rt::temp!(t_1, FunctionType);
            AggregateOfImpl_FunctionType_1_8b68::GetValue(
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
        I: integral_constant_usize_1,
    ) {
        *ret = {
            rt::temp!(t_1, StructType);
            AggregateOfImpl_StructType_1_323a::GetValue(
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
        I: integral_constant_usize_2,
    ) {
        *ret = variant_FunctionType_a37b::new_2_ArrayType_i32_ArrayType_0(
            in_place_index_2,
            &mut AggregateOfImpl_ArrayType_1_e6c3::GetValue(
                get_2_0a6d(&raw const (*(*this).this_).inner_),
                get_2_5680((*this).v),
            ),
        );
    }
}

impl VariantOfImpl_8c94_GetValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        this: *const Self,
        I: integral_constant_usize_0,
    ) -> variant_NumType_RefType {
        variant_NumType_RefType::new_0_NumType_i32_NumType_0(
            in_place_index_0,
            AggregateOfImpl_NumType_1_7ad2::GetValue(
                get_0_9a9c(&raw const (*(*this).this_).inner_),
                get_0_96e7((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        this: *const Self,
        I: integral_constant_usize_1,
    ) -> variant_NumType_RefType {
        variant_NumType_RefType::new_1_RefType_i32_RefType_0(
            in_place_index_1,
            &mut MapImpl_Lambda_3383::GetValue(get_1_f4eb(&raw const (*(*this).this_).inner_), get_1_5b72((*this).v)),
        )
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const variant_GenericKind_u32) -> optional_b333 {
        internal_Switch_2_Lambda_usize_Lambda_63_bacf3(
            (*v).index(),
            VariantOfImpl_53a7_FromValue_Lambda { this_: this, v },
        )
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_364b, this: *const Self, v: *const variant_FunctionType_a37b) {
        internal_Switch_3_Lambda_usize_Lambda_63_53294(
            ret,
            variant_FunctionType_a37b::index(v),
            VariantOfImpl_fd79_FromValue_Lambda { this_: this, v },
        );
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const variant_NumType_RefType) -> optional_7321 {
        internal_Switch_2_Lambda_usize_Lambda_63_0537a(
            variant_NumType_RefType::index(v),
            VariantOfImpl_8c94_FromValue_Lambda { this_: this, v },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_8c94_FromValue_Lambda {
    pub this_: *const VariantOfImpl_8c94,
    pub v: *const variant_NumType_RefType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7_FromValue_Lambda {
    pub this_: *const VariantOfImpl_53a7,
    pub v: *const variant_GenericKind_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_FromValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub v: *const variant_FunctionType_a37b,
}

impl VariantOfImpl_53a7_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_b333 {
        let mut inner_value = ElementOfImpl_GenericKind::FromValue(
            get_0_3c26(&raw const (*(*this).this_).inner_),
            *get_0_GenericKind_u32((*this).v),
        );
        if inner_value.to_bool() {
            optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_0_22aa(
                in_place_index_0,
                *optional_ElementOfImplCorpusType::__Cr_op_deref_ce6f9(&raw mut inner_value),
            ))
        } else {
            optional_b333::new_nullopt_t(nullopt)
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_b333 {
        let mut inner_value = DomainBase_InRangeImpl_u32_u32::FromValue(
            get_1_790e(&raw const (*(*this).this_).inner_) as *const DomainBase_InRangeImpl_u32_u32,
            *get_1_GenericKind_u32_1378((*this).v),
        );
        if inner_value.to_bool() {
            optional_b333::new_f38e(variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(
                in_place_index_1,
                *optional_u32::__Cr_op_deref_d5339(&raw mut inner_value),
            ))
        } else {
            optional_b333::new_nullopt_t(nullopt)
        }
    }
}

impl VariantOfImpl_fd79_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_0,
    ) {
        let mut inner_value = rt::room!(optional_837a);
        AggregateOfImpl_FunctionType_1_8b68::FromValue(
            &raw mut inner_value,
            get_0_77bb(&raw const (*(*this).this_).inner_),
            get_0_FunctionType_da84((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if optional_837a::to_bool(&raw const inner_value) {
            {
                rt::large_temp!(t_1, variant_00fe);
                variant_00fe::ctor_0_942a(
                    t_1.p(),
                    in_place_index_0,
                    optional_837a::__Cr_op_deref_6a514(&raw mut inner_value),
                );
                optional_364b::ctor_a633(ret, t_1.live());
            }
        } else {
            *ret = optional_364b::new(nullopt);
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_1,
    ) {
        let mut inner_value = rt::room!(optional_2a9b);
        AggregateOfImpl_StructType_1_323a::FromValue(
            &raw mut inner_value,
            get_1_fbf6(&raw const (*(*this).this_).inner_),
            get_1_FunctionType_2adc((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if optional_2a9b::to_bool(&raw const inner_value) {
            {
                rt::large_temp!(t_1, variant_00fe);
                variant_00fe::ctor_1_28e5(
                    t_1.p(),
                    in_place_index_1,
                    optional_2a9b::__Cr_op_deref_5f913(&raw mut inner_value),
                );
                optional_364b::ctor_a633(ret, t_1.live());
            }
        } else {
            *ret = optional_364b::new(nullopt);
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(
        ret: *mut optional_364b,
        this: *const Self,
        I: integral_constant_usize_2,
    ) {
        let mut inner_value = AggregateOfImpl_ArrayType_1_e6c3::FromValue(
            get_2_0a6d(&raw const (*(*this).this_).inner_),
            get_2_FunctionType_dbe6((*this).v),
        );
        if optional_de5d::to_bool(&raw const inner_value) {
            optional_364b::ctor_a633(
                ret,
                &mut rt::scoped(variant_00fe::new_2_c8ba(
                    in_place_index_2,
                    optional_de5d::__Cr_op_deref_27dfd(&raw mut inner_value),
                ))
                .0,
            );
        } else {
            *ret = optional_364b::new(nullopt);
        }
    }
}

impl VariantOfImpl_8c94_FromValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(this: *const Self, I: integral_constant_usize_0) -> optional_7321 {
        let mut inner_value = AggregateOfImpl_NumType_1_7ad2::FromValue(
            get_0_9a9c(&raw const (*(*this).this_).inner_),
            get_0_NumType_RefType_1378((*this).v),
        );
        if inner_value.to_bool() {
            optional_7321::new_58f7(&mut variant_09ab::new_0_5270(
                in_place_index_0,
                *optional_tuple_ElementOfImplCorpusType::__Cr_op_deref_4d003(&raw mut inner_value),
            ))
        } else {
            optional_7321::new(nullopt)
        }
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(this: *const Self, I: integral_constant_usize_1) -> optional_7321 {
        let mut inner_value = MapImpl_Lambda_3383::FromValue(
            get_1_f4eb(&raw const (*(*this).this_).inner_),
            get_1_NumType_RefType((*this).v),
        );
        if optional_5011::to_bool(&raw const inner_value) {
            optional_7321::new_58f7(&mut variant_09ab::new_1_9f6c(
                in_place_index_1,
                optional_5011::__Cr_op_deref_387a6(&raw mut inner_value),
            ))
        } else {
            optional_7321::new(nullopt)
        }
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_b333 {
        ParseWithDomainVariant_4330(&raw const (*this).inner_, obj)
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_364b, this: *const Self, obj: *const IRObject) {
        ParseWithDomainVariant_91c5(ret, &raw const (*this).inner_, obj);
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_7321 {
        ParseWithDomainVariant_c892(&raw const (*this).inner_, obj)
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn SerializeCorpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_ElementOfImplCorpusType_u32,
    ) {
        SerializeWithDomainVariant_f266(ret, &raw const (*this).inner_, v);
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_00fe) {
        SerializeWithDomainVariant_857d(ret, &raw const (*this).inner_, v);
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: *const variant_09ab) {
        SerializeWithDomainVariant_b2eb(ret, &raw const (*this).inner_, v);
    }
}

impl VariantOfImpl_53a7 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_ElementOfImplCorpusType_u32,
    ) {
        internal_Switch_2_Lambda_usize_Lambda_63_0a644(
            ret,
            (*corpus_value).index(),
            VariantOfImpl_53a7_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl VariantOfImpl_fd79 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_00fe) {
        internal_Switch_3_Lambda_usize_Lambda_63_88213(
            ret,
            variant_00fe::index(corpus_value),
            VariantOfImpl_fd79_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

impl VariantOfImpl_8c94 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const variant_09ab) {
        internal_Switch_2_Lambda_usize_Lambda_63_1a1e5(
            ret,
            variant_09ab::index(corpus_value),
            VariantOfImpl_8c94_ValidateCorpusValue_Lambda { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_8c94_ValidateCorpusValue_Lambda {
    pub this_: *const VariantOfImpl_8c94,
    pub corpus_value: *const variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_53a7_ValidateCorpusValue_Lambda {
    pub this_: *const VariantOfImpl_53a7,
    pub corpus_value: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl_fd79_ValidateCorpusValue_Lambda {
    pub this_: *const VariantOfImpl_fd79,
    pub corpus_value: *const variant_00fe,
}

impl VariantOfImpl_53a7_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        ElementOfImpl_GenericKind::ValidateCorpusValue(
            &raw mut s,
            get_0_3c26(&raw const (*(*this).this_).inner_),
            *get_0_ElementOfImplCorpusType_u32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        InRangeImpl_u32::ValidateCorpusValue(
            &raw mut s,
            get_1_790e(&raw const (*(*this).this_).inner_),
            get_1_ElementOfImplCorpusType_u32_1378((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }
}

impl VariantOfImpl_fd79_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_FunctionType_1_8b68::ValidateCorpusValue(
            &raw mut s,
            get_0_77bb(&raw const (*(*this).this_).inner_),
            get_0_5dc2((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_StructType_1_323a::ValidateCorpusValue(
            &raw mut s,
            get_1_fbf6(&raw const (*(*this).this_).inner_),
            get_1_1c26((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_2(ret: *mut Status, this: *const Self, I: integral_constant_usize_2) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_ArrayType_1_e6c3::ValidateCorpusValue(
            &raw mut s,
            get_2_0a6d(&raw const (*(*this).this_).inner_),
            get_2_5680((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }
}

impl VariantOfImpl_8c94_ValidateCorpusValue_Lambda {
    #[inline]
    pub unsafe fn call_integral_constant_usize_0(ret: *mut Status, this: *const Self, I: integral_constant_usize_0) {
        let mut s = rt::room!(Status);
        AggregateOfImpl_NumType_1_7ad2::ValidateCorpusValue(
            &raw mut s,
            get_0_9a9c(&raw const (*(*this).this_).inner_),
            get_0_96e7((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }

    #[inline]
    pub unsafe fn call_integral_constant_usize_1(ret: *mut Status, this: *const Self, I: integral_constant_usize_1) {
        let mut s = rt::room!(Status);
        MapImpl_Lambda_3383::ValidateCorpusValue(
            &raw mut s,
            get_1_f4eb(&raw const (*(*this).this_).inner_),
            get_1_5b72((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        Prefix(ret, &raw const s, string_view { __data_: c"Invalid value for variant domain".as_ptr(), __size_: 32 });
    }
}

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
// From third_party/fuzztest/src/fuzztest/internal/domains/arbitrary_impl.h

use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, IntervalClosedClosed, Uniform_f64_BitGenRef_ref, Uniform_i32_9d20,
    Uniform_i32_BitGenRef_ref, Uniform_i8_5775, Uniform_u16_2120, Uniform_u32_a270, Uniform_u8_506e,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_string_ArbitraryImpl_i8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_i32_i32,
    DomainBase_ArbitraryImpl_i8_i8, DomainBase_ArbitraryImpl_u16_u16, DomainBase_ArbitraryImpl_u32_u32,
    DomainBase_ArbitraryImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::special_values::{SpecialValues, SpecialValues_f64};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    ChooseOneOr_array_f64_8_Lambda, ChooseOneOr_array_i32_4_Lambda, ChooseOneOr_array_u16_4_Lambda,
    ChooseOneOr_array_u32_4_Lambda, RandomBitFlip_i32, RandomBitFlip_i8, RandomBitFlip_u16, RandomBitFlip_u32,
    RandomBitFlip_u8, RandomWalkOrUniformOrDict_5_i32_IntegerDictionary_i32,
    RandomWalkOrUniformOrDict_5_i8_IntegerDictionary_i8, RandomWalkOrUniformOrDict_5_u16_IntegerDictionary_u16,
    RandomWalkOrUniformOrDict_5_u32_IntegerDictionary_u32, RandomWalkOrUniformOrDict_5_u8_IntegerDictionary_u8,
    RunOne_Lambda_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_Lambda_59, ShrinkTowards_f64, ShrinkTowards_i32,
    ShrinkTowards_i8, ShrinkTowards_u16, ShrinkTowards_u32, ShrinkTowards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    IntegerDictionary, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{FloatingPrinter, IntegralPrinter};

/// Arbitrary for bool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_bool {
    pub base: DomainBase_ArbitraryImpl_bool_bool,
}

impl rt::Destroy for ArbitraryImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_bool) { ArbitraryImpl_bool::dtor(this) }
}

impl ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_bool_bool::new_DomainBase_ArbitraryImpl_bool_bool_ref(
                p1 as *mut DomainBase_ArbitraryImpl_bool_bool,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_bool_bool::ctor_DomainBase_ArbitraryImpl_bool_bool_ref(
            this as *mut DomainBase_ArbitraryImpl_bool_bool,
            p1 as *const DomainBase_ArbitraryImpl_bool_bool,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainBase_ArbitraryImpl_bool_bool::domain_implementor_dtor_5e9f7(
            this as *mut DomainBase_ArbitraryImpl_bool_bool,
        );
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> bool {
        let mut seed = DomainBase_ArbitraryImpl_bool_bool::domain_implementor_MaybeGetRandomSeed_BitGenRef_0b8f1(
            this as *mut DomainBase_ArbitraryImpl_bool_bool,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut seed);
        }
        Uniform_i32_BitGenRef_ref(&raw mut prng, 0, 2) != 0
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut bool,
        p2: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if only_shrink {
            *val = false;
        } else {
            *val = !*val;
        }
    }

    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> bool { Self::Init(this, prng) }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const bool) {
        // Nothing to validate.
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

/// Arbitrary for integers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl<T> {
    pub base:
        DomainBase<ArbitraryImpl<T>, T, T, __Cr_vector_a38e9<T, allocator<T>>, __Cr_vector_a38e9<T, allocator<T>>>,
    /// Matched snapshots from table of recent compares.
    /// It's the "unverified" dictionary entries: the mutated
    /// value matched something in this snapshot, but not sure
    /// if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary<T>,
    /// Set of dictionary entries from previous `temporary_dict_`
    /// that leads to new coverage. This is based on a heuristic
    /// that such entries may lead to interesting behaviors even
    /// after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary<T>,
    pub permanent_dict_candidate_: __Cr_optional_15d95<T>,
}

impl ArbitraryImpl<i8> {
    #[inline]
    pub unsafe fn internal_new_261c0() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i8_i8::domain_implementor_new_6750c(),
            temporary_dict_: IntegerDictionary::<i8>::new(),
            permanent_dict_: IntegerDictionary::<i8>::new(),
            permanent_dict_candidate_: __Cr_optional_15d95::<i8>::__Cr_new_4e537(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_i8_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i8_i8::domain_implementor_new_T_0aead(
                p1 as *mut DomainBase_ArbitraryImpl_i8_i8,
            ),
            temporary_dict_: IntegerDictionary::<i8>::new_T(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary::<i8>::new_T(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_i8_i8::domain_implementor_ctor_T_2fe49(
            this as *mut DomainBase_ArbitraryImpl_i8_i8,
            p1 as *const DomainBase_ArbitraryImpl_i8_i8,
        );
        IntegerDictionary::<i8>::internal_ctor_T_c418b(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        IntegerDictionary::<i8>::internal_ctor_T_c418b(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_2c1b3(this: *mut Self) {
        IntegerDictionary::<i8>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<i8>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_i8_i8::domain_implementor_dtor_82bd1(this as *mut DomainBase_ArbitraryImpl_i8_i8);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_7a202(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed = DomainBase_ArbitraryImpl_i8_i8::domain_implementor_MaybeGetRandomSeed_BitGenRef_2a062(
            this as *mut DomainBase_ArbitraryImpl_i8_i8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_ca870(prng)
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<i8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = ShrinkTowards_i8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary_ or temporary_dictionary_ with equal
            // probabilities.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_i8(prng, val, size_of::<i8>() * 8);
            } else {
                RandomWalkOrUniformOrDict_5_i8_IntegerDictionary_i8(
                    prng,
                    val,
                    i8::MIN,
                    i8::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_f58da(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed = DomainBase_ArbitraryImpl_i8_i8::domain_implementor_MaybeGetRandomSeed_BitGenRef_2a062(
            this as *mut DomainBase_ArbitraryImpl_i8_i8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_ca870(prng)
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<i8>::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                i8::MIN,
                i8::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && IntegerDictionary::<i8>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                IntegerDictionary::<i8>::internal_AddEntry_T_91923(
                    &raw mut (*this).permanent_dict_,
                    *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut (*this).permanent_dict_candidate_),
                );
                __Cr_optional_15d95::<i8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ChooseFromAll_BitGenRef_ca870(mut prng: BitGenRef) -> i8 {
        Uniform_i8_5775(IntervalClosedClosed, &raw mut prng, i8::MIN, i8::MAX)
    }
}

impl rt::Destroy for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<i32>) { ArbitraryImpl::<i32>::internal_dtor_3c47c(this) }
}

impl ArbitraryImpl<i32> {
    #[inline]
    pub unsafe fn internal_new_52340() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i32_i32::domain_implementor_new_1452d(),
            temporary_dict_: IntegerDictionary::<i32>::new(),
            permanent_dict_: IntegerDictionary::<i32>::new(),
            permanent_dict_candidate_: __Cr_optional_15d95::<i32>::__Cr_new_fc009(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_i32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i32_i32::domain_implementor_new_T_4401b(
                p1 as *mut DomainBase_ArbitraryImpl_i32_i32,
            ),
            temporary_dict_: IntegerDictionary::<i32>::new_T(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary::<i32>::new_T(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_i32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_i32_i32::domain_implementor_ctor_T_90171(
            this as *mut DomainBase_ArbitraryImpl_i32_i32,
            p1 as *const DomainBase_ArbitraryImpl_i32_i32,
        );
        IntegerDictionary::<i32>::internal_ctor_T_1fc7f(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        IntegerDictionary::<i32>::internal_ctor_T_1fc7f(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_3c47c(this: *mut Self) {
        IntegerDictionary::<i32>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<i32>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_i32_i32::domain_implementor_dtor_d1367(this as *mut DomainBase_ArbitraryImpl_i32_i32);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_2cca6(this: *mut Self, mut prng: BitGenRef) -> i32 {
        let mut seed = DomainBase_ArbitraryImpl_i32_i32::domain_implementor_MaybeGetRandomSeed_BitGenRef_31f40(
            this as *mut DomainBase_ArbitraryImpl_i32_i32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut seed);
        }
        ChooseOneOr_array_i32_4_Lambda(
            &SpecialValues::<i32>::internal_Get_a73c8(),
            prng,
            ArbitraryImpl_Init_Lambda::<i32> { prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_i32_ref(
        this: *mut Self,
        val: *mut i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<i32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = ShrinkTowards_i32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary_ or temporary_dictionary_ with equal
            // probabilities.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_i32(prng, val, size_of::<i32>() * 8);
            } else {
                RandomWalkOrUniformOrDict_5_i32_IntegerDictionary_i32(
                    prng,
                    val,
                    i32::MIN,
                    i32::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_6aac1(this: *mut Self, prng: BitGenRef) -> i32 {
        let mut seed = DomainBase_ArbitraryImpl_i32_i32::domain_implementor_MaybeGetRandomSeed_BitGenRef_31f40(
            this as *mut DomainBase_ArbitraryImpl_i32_i32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_d95b3(prng)
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_i32_ref(
        this: *mut Self,
        val: *const i32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<i32>::MatchEntriesFromTableOfRecentCompares_i32(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                i32::MIN,
                i32::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && IntegerDictionary::<i32>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                IntegerDictionary::<i32>::internal_AddEntry_T_f1b51(
                    &raw mut (*this).permanent_dict_,
                    *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).permanent_dict_candidate_),
                );
                __Cr_optional_15d95::<i32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ChooseFromAll_BitGenRef_d95b3(mut prng: BitGenRef) -> i32 {
        Uniform_i32_9d20(IntervalClosedClosed, &raw mut prng, i32::MIN, i32::MAX)
    }
}

impl rt::Destroy for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<u8>) { ArbitraryImpl::<u8>::internal_dtor_619f5(this) }
}

impl ArbitraryImpl<u8> {
    #[inline]
    pub unsafe fn internal_new_159c8() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u8_u8::domain_implementor_new_d5efe(),
            temporary_dict_: IntegerDictionary::<u8>::new(),
            permanent_dict_: IntegerDictionary::<u8>::new(),
            permanent_dict_candidate_: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u8_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u8_u8::domain_implementor_new_T_530b5(
                p1 as *mut DomainBase_ArbitraryImpl_u8_u8,
            ),
            temporary_dict_: IntegerDictionary::<u8>::new_T(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary::<u8>::new_T(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u8_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u8_u8::domain_implementor_ctor_T_0e187(
            this as *mut DomainBase_ArbitraryImpl_u8_u8,
            p1 as *const DomainBase_ArbitraryImpl_u8_u8,
        );
        IntegerDictionary::<u8>::internal_ctor_T_c418b(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        IntegerDictionary::<u8>::internal_ctor_T_c418b(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_619f5(this: *mut Self) {
        IntegerDictionary::<u8>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<u8>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u8_u8::domain_implementor_dtor_e3551(this as *mut DomainBase_ArbitraryImpl_u8_u8);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_4a400(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed = DomainBase_ArbitraryImpl_u8_u8::domain_implementor_MaybeGetRandomSeed_BitGenRef_686f9(
            this as *mut DomainBase_ArbitraryImpl_u8_u8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_62084(prng)
    }

    #[inline]
    pub unsafe fn Mutate_u8_ref(
        this: *mut Self,
        val: *mut u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<u8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = ShrinkTowards_u8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary_ or temporary_dictionary_ with equal
            // probabilities.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_u8(prng, val, size_of::<u8>() * 8);
            } else {
                RandomWalkOrUniformOrDict_5_u8_IntegerDictionary_u8(
                    prng,
                    val,
                    u8::MIN,
                    u8::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_6e21f(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed = DomainBase_ArbitraryImpl_u8_u8::domain_implementor_MaybeGetRandomSeed_BitGenRef_686f9(
            this as *mut DomainBase_ArbitraryImpl_u8_u8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_62084(prng)
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_u8_ref(
        this: *mut Self,
        val: *const u8,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u8>::MatchEntriesFromTableOfRecentCompares_u8(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u8::MIN,
                u8::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && IntegerDictionary::<u8>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                IntegerDictionary::<u8>::internal_AddEntry_T_91923(
                    &raw mut (*this).permanent_dict_,
                    *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut (*this).permanent_dict_candidate_),
                );
                __Cr_optional_15d95::<u8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ChooseFromAll_BitGenRef_62084(mut prng: BitGenRef) -> u8 {
        Uniform_u8_506e(IntervalClosedClosed, &raw mut prng, u8::MIN, u8::MAX)
    }
}

impl rt::Destroy for ArbitraryImpl<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<u32>) { ArbitraryImpl::<u32>::internal_dtor_31a9b(this) }
}

impl ArbitraryImpl<u32> {
    #[inline]
    pub unsafe fn internal_new_b6dff() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u32_u32::domain_implementor_new_c3a78(),
            temporary_dict_: IntegerDictionary::<u32>::new(),
            permanent_dict_: IntegerDictionary::<u32>::new(),
            permanent_dict_candidate_: __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u32_u32::domain_implementor_new_T_496c3(
                p1 as *mut DomainBase_ArbitraryImpl_u32_u32,
            ),
            temporary_dict_: IntegerDictionary::<u32>::new_T(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary::<u32>::new_T(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u32_u32::domain_implementor_ctor_T_f5769(
            this as *mut DomainBase_ArbitraryImpl_u32_u32,
            p1 as *const DomainBase_ArbitraryImpl_u32_u32,
        );
        IntegerDictionary::<u32>::internal_ctor_T_1fc7f(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        IntegerDictionary::<u32>::internal_ctor_T_1fc7f(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_31a9b(this: *mut Self) {
        IntegerDictionary::<u32>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<u32>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u32_u32::domain_implementor_dtor_de75d(this as *mut DomainBase_ArbitraryImpl_u32_u32);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_ebc9d(this: *mut Self, mut prng: BitGenRef) -> u32 {
        let mut seed = DomainBase_ArbitraryImpl_u32_u32::domain_implementor_MaybeGetRandomSeed_BitGenRef_29ae4(
            this as *mut DomainBase_ArbitraryImpl_u32_u32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut seed);
        }
        ChooseOneOr_array_u32_4_Lambda(
            &SpecialValues::<u32>::internal_Get_50cae(),
            prng,
            ArbitraryImpl_Init_Lambda::<u32> { prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_u32_ref(
        this: *mut Self,
        val: *mut u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<u32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = ShrinkTowards_u32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary_ or temporary_dictionary_ with equal
            // probabilities.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_u32(prng, val, size_of::<u32>() * 8);
            } else {
                RandomWalkOrUniformOrDict_5_u32_IntegerDictionary_u32(
                    prng,
                    val,
                    u32::MIN,
                    u32::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_8d308(this: *mut Self, prng: BitGenRef) -> u32 {
        let mut seed = DomainBase_ArbitraryImpl_u32_u32::domain_implementor_MaybeGetRandomSeed_BitGenRef_29ae4(
            this as *mut DomainBase_ArbitraryImpl_u32_u32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_99b4b(prng)
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_u32_ref(
        this: *mut Self,
        val: *const u32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u32>::MatchEntriesFromTableOfRecentCompares_u32(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u32::MIN,
                u32::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && IntegerDictionary::<u32>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                IntegerDictionary::<u32>::internal_AddEntry_T_f1b51(
                    &raw mut (*this).permanent_dict_,
                    *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).permanent_dict_candidate_),
                );
                __Cr_optional_15d95::<u32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ChooseFromAll_BitGenRef_99b4b(mut prng: BitGenRef) -> u32 {
        Uniform_u32_a270(IntervalClosedClosed, &raw mut prng, u32::MIN, u32::MAX)
    }
}

impl rt::Destroy for ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<u16>) { ArbitraryImpl::<u16>::internal_dtor_e1222(this) }
}

impl ArbitraryImpl<u16> {
    #[inline]
    pub unsafe fn internal_new_0f3b7() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u16_u16::domain_implementor_new_35f83(),
            temporary_dict_: IntegerDictionary::<u16>::new(),
            permanent_dict_: IntegerDictionary::<u16>::new(),
            permanent_dict_candidate_: __Cr_optional_15d95::<u16>::__Cr_new_35b25(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u16_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u16_u16::domain_implementor_new_T_736f9(
                p1 as *mut DomainBase_ArbitraryImpl_u16_u16,
            ),
            temporary_dict_: IntegerDictionary::<u16>::new_T(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary::<u16>::new_T(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor_ArbitraryImpl_u16_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u16_u16::ctor_DomainBase_ArbitraryImpl_u16_u16_ref(
            this as *mut DomainBase_ArbitraryImpl_u16_u16,
            p1 as *const DomainBase_ArbitraryImpl_u16_u16,
        );
        IntegerDictionary::<u16>::internal_ctor_T_1fc7f(
            &raw mut (*this).temporary_dict_,
            &raw const (*p1).temporary_dict_,
        );
        IntegerDictionary::<u16>::internal_ctor_T_1fc7f(
            &raw mut (*this).permanent_dict_,
            &raw const (*p1).permanent_dict_,
        );
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_e1222(this: *mut Self) {
        IntegerDictionary::<u16>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<u16>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u16_u16::domain_implementor_dtor_971dd(this as *mut DomainBase_ArbitraryImpl_u16_u16);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_145bd(this: *mut Self, mut prng: BitGenRef) -> u16 {
        let mut seed = DomainBase_ArbitraryImpl_u16_u16::domain_implementor_MaybeGetRandomSeed_BitGenRef_b1b4a(
            this as *mut DomainBase_ArbitraryImpl_u16_u16,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut seed);
        }
        ChooseOneOr_array_u16_4_Lambda(
            &SpecialValues::<u16>::internal_Get_b0500(),
            prng,
            ArbitraryImpl_Init_Lambda::<u16> { prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn Mutate_u16_ref(
        this: *mut Self,
        val: *mut u16,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        __Cr_optional_15d95::<u16>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = ShrinkTowards_u16(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary_ or temporary_dictionary_ with equal
            // probabilities.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_u16(prng, val, size_of::<u16>() * 8);
            } else {
                RandomWalkOrUniformOrDict_5_u16_IntegerDictionary_u16(
                    prng,
                    val,
                    u16::MIN,
                    u16::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_914aa(this: *mut Self, prng: BitGenRef) -> u16 {
        let mut seed = DomainBase_ArbitraryImpl_u16_u16::domain_implementor_MaybeGetRandomSeed_BitGenRef_b1b4a(
            this as *mut DomainBase_ArbitraryImpl_u16_u16,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut seed);
        }
        Self::internal_ChooseFromAll_BitGenRef_d65cf(prng)
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary_u16_ref(
        this: *mut Self,
        val: *const u16,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u16>::MatchEntriesFromTableOfRecentCompares_u16(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u16::MIN,
                u16::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_bef97()
                && IntegerDictionary::<u16>::Size(&raw const (*this).permanent_dict_) < kPermanentDictMaxSize
            {
                IntegerDictionary::<u16>::internal_AddEntry_T_f1b51(
                    &raw mut (*this).permanent_dict_,
                    *__Cr_optional_15d95::<u16>::__Cr_op_deref_67575(&raw mut (*this).permanent_dict_candidate_),
                );
                __Cr_optional_15d95::<u16>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ChooseFromAll_BitGenRef_d65cf(mut prng: BitGenRef) -> u16 {
        Uniform_u16_2120(IntervalClosedClosed, &raw mut prng, u16::MIN, u16::MAX)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_Init_Lambda<T> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryImpl_Init_Lambda<i32> {
    #[inline]
    pub unsafe fn internal_call_const_7f9c4(this: *const Self) -> i32 {
        ArbitraryImpl::<i32>::internal_ChooseFromAll_BitGenRef_d95b3(*(*this).prng)
    }
}

impl ArbitraryImpl_Init_Lambda<u32> {
    #[inline]
    pub unsafe fn internal_call_const_59244(this: *const Self) -> u32 {
        ArbitraryImpl::<u32>::internal_ChooseFromAll_BitGenRef_99b4b(*(*this).prng)
    }
}

impl ArbitraryImpl_Init_Lambda<u16> {
    #[inline]
    pub unsafe fn internal_call_const_845d1(this: *const Self) -> u16 {
        ArbitraryImpl::<u16>::internal_ChooseFromAll_BitGenRef_d65cf(*(*this).prng)
    }
}

impl<T: Copy> ArbitraryImpl<T> {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const T) {
        // Nothing to validate.
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

pub const kPermanentDictMaxSize: usize = 512;

/// Arbitrary for floats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64 {
    pub base: DomainBase_ArbitraryImpl_f64_f64,
}

impl rt::Destroy for ArbitraryImpl_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_f64) { ArbitraryImpl_f64::dtor(this) }
}

impl ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_f64_f64::new_DomainBase_ArbitraryImpl_f64_f64_ref(
                p1 as *mut DomainBase_ArbitraryImpl_f64_f64,
            ),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_f64_f64::ctor_DomainBase_ArbitraryImpl_f64_f64_ref(
            this as *mut DomainBase_ArbitraryImpl_f64_f64,
            p1 as *const DomainBase_ArbitraryImpl_f64_f64,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainBase_ArbitraryImpl_f64_f64::domain_implementor_dtor_9b67e(this as *mut DomainBase_ArbitraryImpl_f64_f64);
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> f64 {
        let mut seed = DomainBase_ArbitraryImpl_f64_f64::domain_implementor_MaybeGetRandomSeed_BitGenRef_86e18(
            this as *mut DomainBase_ArbitraryImpl_f64_f64,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut seed);
        }
        ChooseOneOr_array_f64_8_Lambda(
            &SpecialValues_f64::Get(),
            prng,
            ArbitraryImpl_f64_Init_Lambda { prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut f64,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if only_shrink {
            if !isfinite_f64(*val) || *val == 0.0 {
                return;
            }
            *val = ShrinkTowards_f64(prng, *val, 0.0);
            return;
        }
        let prev = *val;
        loop {
            // If it is not finite we can't change it a bit because it would stay the
            // same. eg inf/2 == inf.
            if !isfinite_f64(*val) {
                *val = Self::Init(this, prng);
            } else {
                //
                //
                //
                //
                RunOne_Lambda_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_Lambda_59(
                    prng,
                    ArbitraryImpl_f64_Mutate_Lambda_298 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_299 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_300 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_301 { val },
                );
            }
            // Make sure Mutate really mutates.
            if !(*val == prev || (isnan_f64(prev) && isnan_f64(*val))) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const f64) {
        // Nothing to validate.
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> FloatingPrinter { FloatingPrinter { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Init_Lambda {
    pub prng: *mut BitGenRef,
}

impl ArbitraryImpl_f64_Init_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { Uniform_f64_BitGenRef_ref((*this).prng, 0.0, 1.0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_298 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_298 {
    ///
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val / 2.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_299 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_299 {
    ///
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = -*(*this).val; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_300 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_300 {
    ///
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val + 1.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_301 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_301 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val * 3.0; }
}

/// Arbitrary for containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_string {
    pub base: SequenceContainerOfImpl_string_ArbitraryImpl_i8,
}

impl rt::Destroy for ArbitraryImpl_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_string) { ArbitraryImpl_string::dtor(this) }
}

impl ArbitraryImpl_string {
    #[inline]
    pub unsafe fn internal_ctor_ArbitraryImpl_string_ref_0312a(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImpl_string_ArbitraryImpl_i8::internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_a79db(this as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8, p1 as *const SequenceContainerOfImpl_string_ArbitraryImpl_i8);
    }

    #[inline]
    pub unsafe fn internal_ctor_ArbitraryImpl_string_ref_0463f(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImpl_string_ArbitraryImpl_i8::internal_ctor_SequenceContainerOfImpl_string_ArbitraryImpl_i8_3ed1b(this as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8, p1 as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SequenceContainerOfImpl_string_ArbitraryImpl_i8::internal_dtor_4dff9(
            this as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8,
        );
    }
}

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
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, IntervalClosedClosed, Uniform_f64_BitGenRef_ref, Uniform_i32_9d20,
    Uniform_i32_BitGenRef_ref, Uniform_i8_5775, Uniform_u16_2120, Uniform_u32_a270, Uniform_u8_506e,
};
use crate::src::copies::lib::__optional::optional::{optional_bool, optional_f64, optional_u16, optional_u32, optional_u8};
use crate::test_::unittests::copies::lib::__optional::optional::optional_i8;
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_string_ArbitraryImpl_i8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_ArbitraryImpl_bool_bool, DomainBase_ArbitraryImpl_f64_f64, DomainBase_ArbitraryImpl_i32_i32,
    DomainBase_ArbitraryImpl_i8_i8, DomainBase_ArbitraryImpl_u16_u16, DomainBase_ArbitraryImpl_u32_u32,
    DomainBase_ArbitraryImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::special_values::{
    SpecialValues_f64, SpecialValues_i32, SpecialValues_u16, SpecialValues_u32,
};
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
    IntegerDictionary_i32, IntegerDictionary_i8, IntegerDictionary_u16, IntegerDictionary_u32, IntegerDictionary_u8,
    TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{FloatingPrinter, IntegralPrinter};

// Arbitrary for bool.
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
        DomainBase_ArbitraryImpl_bool_bool::ctor(
            this as *mut DomainBase_ArbitraryImpl_bool_bool,
            p1 as *const DomainBase_ArbitraryImpl_bool_bool,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainBase_ArbitraryImpl_bool_bool::dtor(this as *mut DomainBase_ArbitraryImpl_bool_bool);
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> bool {
        let mut seed = DomainBase_ArbitraryImpl_bool_bool::MaybeGetRandomSeed(
            this as *mut DomainBase_ArbitraryImpl_bool_bool,
            prng,
        );
        if seed.to_bool() {
            return *optional_bool::__Cr_op_deref_978b4(&raw mut seed);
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
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const bool) { OkStatus(ret); }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

// Arbitrary for integers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_i8 {
    pub base: DomainBase_ArbitraryImpl_i8_i8,
    // Matched snapshots from table of recent compares.
    // It's the "unverified" dictionary entries: the mutated
    // value matched something in this snapshot, but not sure
    // if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary_i8,
    // Set of dictionary entries from previous `temporary_dict_`
    // that leads to new coverage. This is based on a heuristic
    // that such entries may lead to interesting behaviors even
    // after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary_i8,
    pub permanent_dict_candidate_: optional_i8,
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i8_i8::new(),
            temporary_dict_: IntegerDictionary_i8::new(),
            permanent_dict_: IntegerDictionary_i8::new(),
            permanent_dict_candidate_: optional_i8::new(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_i8_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i8_i8::new_DomainBase_ArbitraryImpl_i8_i8_ref(
                p1 as *mut DomainBase_ArbitraryImpl_i8_i8,
            ),
            temporary_dict_: IntegerDictionary_i8::new_IntegerDictionary_i8_ref(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary_i8::new_IntegerDictionary_i8_ref(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_i8_i8::ctor(
            this as *mut DomainBase_ArbitraryImpl_i8_i8,
            p1 as *const DomainBase_ArbitraryImpl_i8_i8,
        );
        IntegerDictionary_i8::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_i8::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_i8::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_i8::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_i8_i8::dtor(this as *mut DomainBase_ArbitraryImpl_i8_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_i32 {
    pub base: DomainBase_ArbitraryImpl_i32_i32,
    // Matched snapshots from table of recent compares.
    // It's the "unverified" dictionary entries: the mutated
    // value matched something in this snapshot, but not sure
    // if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary_i32,
    // Set of dictionary entries from previous `temporary_dict_`
    // that leads to new coverage. This is based on a heuristic
    // that such entries may lead to interesting behaviors even
    // after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary_i32,
    pub permanent_dict_candidate_: optional_i32,
}

impl rt::Destroy for ArbitraryImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_i32) { ArbitraryImpl_i32::dtor(this) }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i32_i32::new(),
            temporary_dict_: IntegerDictionary_i32::new(),
            permanent_dict_: IntegerDictionary_i32::new(),
            permanent_dict_candidate_: optional_i32::__Cr_new_c1160(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_i32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_i32_i32::new_DomainBase_ArbitraryImpl_i32_i32_ref(
                p1 as *mut DomainBase_ArbitraryImpl_i32_i32,
            ),
            temporary_dict_: IntegerDictionary_i32::new_IntegerDictionary_i32_ref(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary_i32::new_IntegerDictionary_i32_ref(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_i32_i32::ctor(
            this as *mut DomainBase_ArbitraryImpl_i32_i32,
            p1 as *const DomainBase_ArbitraryImpl_i32_i32,
        );
        IntegerDictionary_i32::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_i32::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_i32::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_i32::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_i32_i32::dtor(this as *mut DomainBase_ArbitraryImpl_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_u8 {
    pub base: DomainBase_ArbitraryImpl_u8_u8,
    // Matched snapshots from table of recent compares.
    // It's the "unverified" dictionary entries: the mutated
    // value matched something in this snapshot, but not sure
    // if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary_u8,
    // Set of dictionary entries from previous `temporary_dict_`
    // that leads to new coverage. This is based on a heuristic
    // that such entries may lead to interesting behaviors even
    // after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary_u8,
    pub permanent_dict_candidate_: optional_u8,
}

impl rt::Destroy for ArbitraryImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_u8) { ArbitraryImpl_u8::dtor(this) }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u8_u8::new(),
            temporary_dict_: IntegerDictionary_u8::new(),
            permanent_dict_: IntegerDictionary_u8::new(),
            permanent_dict_candidate_: optional_u8::new(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u8_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u8_u8::new_DomainBase_ArbitraryImpl_u8_u8_ref(
                p1 as *mut DomainBase_ArbitraryImpl_u8_u8,
            ),
            temporary_dict_: IntegerDictionary_u8::new_IntegerDictionary_u8_ref(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary_u8::new_IntegerDictionary_u8_ref(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u8_u8::ctor(
            this as *mut DomainBase_ArbitraryImpl_u8_u8,
            p1 as *const DomainBase_ArbitraryImpl_u8_u8,
        );
        IntegerDictionary_u8::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_u8::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_u8::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_u8::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u8_u8::dtor(this as *mut DomainBase_ArbitraryImpl_u8_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_u32 {
    pub base: DomainBase_ArbitraryImpl_u32_u32,
    // Matched snapshots from table of recent compares.
    // It's the "unverified" dictionary entries: the mutated
    // value matched something in this snapshot, but not sure
    // if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary_u32,
    // Set of dictionary entries from previous `temporary_dict_`
    // that leads to new coverage. This is based on a heuristic
    // that such entries may lead to interesting behaviors even
    // after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary_u32,
    pub permanent_dict_candidate_: optional_u32,
}

impl rt::Destroy for ArbitraryImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_u32) { ArbitraryImpl_u32::dtor(this) }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u32_u32::new(),
            temporary_dict_: IntegerDictionary_u32::new(),
            permanent_dict_: IntegerDictionary_u32::new(),
            permanent_dict_candidate_: optional_u32::new(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u32_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u32_u32::new_DomainBase_ArbitraryImpl_u32_u32_ref(
                p1 as *mut DomainBase_ArbitraryImpl_u32_u32,
            ),
            temporary_dict_: IntegerDictionary_u32::new_IntegerDictionary_u32_ref(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary_u32::new_IntegerDictionary_u32_ref(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u32_u32::ctor(
            this as *mut DomainBase_ArbitraryImpl_u32_u32,
            p1 as *const DomainBase_ArbitraryImpl_u32_u32,
        );
        IntegerDictionary_u32::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_u32::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_u32::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_u32::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u32_u32::dtor(this as *mut DomainBase_ArbitraryImpl_u32_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_u16 {
    pub base: DomainBase_ArbitraryImpl_u16_u16,
    // Matched snapshots from table of recent compares.
    // It's the "unverified" dictionary entries: the mutated
    // value matched something in this snapshot, but not sure
    // if it will lead to new coverage.
    pub temporary_dict_: IntegerDictionary_u16,
    // Set of dictionary entries from previous `temporary_dict_`
    // that leads to new coverage. This is based on a heuristic
    // that such entries may lead to interesting behaviors even
    // after the first new coverage it triggered.
    pub permanent_dict_: IntegerDictionary_u16,
    pub permanent_dict_candidate_: optional_u16,
}

impl rt::Destroy for ArbitraryImpl_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl_u16) { ArbitraryImpl_u16::dtor(this) }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u16_u16::new(),
            temporary_dict_: IntegerDictionary_u16::new(),
            permanent_dict_: IntegerDictionary_u16::new(),
            permanent_dict_candidate_: optional_u16::new(),
        }
    }

    #[inline]
    pub unsafe fn new_ArbitraryImpl_u16_ref(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ArbitraryImpl_u16_u16::new_DomainBase_ArbitraryImpl_u16_u16_ref(
                p1 as *mut DomainBase_ArbitraryImpl_u16_u16,
            ),
            temporary_dict_: IntegerDictionary_u16::new_IntegerDictionary_u16_ref(&raw mut (*p1).temporary_dict_),
            permanent_dict_: IntegerDictionary_u16::new_IntegerDictionary_u16_ref(&raw mut (*p1).permanent_dict_),
            permanent_dict_candidate_: (*p1).permanent_dict_candidate_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        DomainBase_ArbitraryImpl_u16_u16::ctor(
            this as *mut DomainBase_ArbitraryImpl_u16_u16,
            p1 as *const DomainBase_ArbitraryImpl_u16_u16,
        );
        IntegerDictionary_u16::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_u16::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_u16::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_u16::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_ArbitraryImpl_u16_u16::dtor(this as *mut DomainBase_ArbitraryImpl_u16_u16);
    }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed =
            DomainBase_ArbitraryImpl_i8_i8::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_i8_i8, prng);
        if seed.to_bool() {
            return *optional_i8::__Cr_op_deref_8fbf7(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> i32 {
        let mut seed =
            DomainBase_ArbitraryImpl_i32_i32::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_i32_i32, prng);
        if seed.__Cr_to_bool_const_7d003() {
            return *optional_i32::__Cr_op_deref_ddeea(&raw mut seed);
        }
        ChooseOneOr_array_i32_4_Lambda(
            &SpecialValues_i32::Get(),
            prng,
            ArbitraryImpl_i32_Init_Lambda { prng: &raw mut prng },
        )
    }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed =
            DomainBase_ArbitraryImpl_u8_u8::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u8_u8, prng);
        if seed.to_bool() {
            return *optional_u8::__Cr_op_deref_3a985(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> u32 {
        let mut seed =
            DomainBase_ArbitraryImpl_u32_u32::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u32_u32, prng);
        if seed.to_bool() {
            return *optional_u32::__Cr_op_deref_7b1ba(&raw mut seed);
        }
        ChooseOneOr_array_u32_4_Lambda(
            &SpecialValues_u32::Get(),
            prng,
            ArbitraryImpl_u32_Init_Lambda { prng: &raw mut prng },
        )
    }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> u16 {
        let mut seed =
            DomainBase_ArbitraryImpl_u16_u16::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u16_u16, prng);
        if seed.to_bool() {
            return *optional_u16::__Cr_op_deref_0606a(&raw mut seed);
        }
        ChooseOneOr_array_u16_4_Lambda(
            &SpecialValues_u16::Get(),
            prng,
            ArbitraryImpl_u16_Init_Lambda { prng: &raw mut prng },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_u16_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_u32_Init_Lambda {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_i32_Init_Lambda {
    pub prng: *mut BitGenRef,
}

impl ArbitraryImpl_i32_Init_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { ArbitraryImpl_i32::ChooseFromAll(*(*this).prng) }
}

impl ArbitraryImpl_u32_Init_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { ArbitraryImpl_u32::ChooseFromAll(*(*this).prng) }
}

impl ArbitraryImpl_u16_Init_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u16 { ArbitraryImpl_u16::ChooseFromAll(*(*this).prng) }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_i8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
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
            if *val != prev {
                break;
            }
        }
    }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_i32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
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
            if *val != prev {
                break;
            }
        }
    }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_u8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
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
            if *val != prev {
                break;
            }
        }
    }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_u32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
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
            if *val != prev {
                break;
            }
        }
    }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut u16,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional_u16::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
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
            if *val != prev {
                break;
            }
        }
    }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed =
            DomainBase_ArbitraryImpl_i8_i8::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_i8_i8, prng);
        if seed.to_bool() {
            return *optional_i8::__Cr_op_deref_8fbf7(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> i32 {
        let mut seed =
            DomainBase_ArbitraryImpl_i32_i32::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_i32_i32, prng);
        if seed.__Cr_to_bool_const_7d003() {
            return *optional_i32::__Cr_op_deref_ddeea(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed =
            DomainBase_ArbitraryImpl_u8_u8::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u8_u8, prng);
        if seed.to_bool() {
            return *optional_u8::__Cr_op_deref_3a985(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> u32 {
        let mut seed =
            DomainBase_ArbitraryImpl_u32_u32::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u32_u32, prng);
        if seed.to_bool() {
            return *optional_u32::__Cr_op_deref_7b1ba(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> u16 {
        let mut seed =
            DomainBase_ArbitraryImpl_u16_u16::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_u16_u16, prng);
        if seed.to_bool() {
            return *optional_u16::__Cr_op_deref_0606a(&raw mut seed);
        }
        Self::ChooseFromAll(prng)
    }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_i8::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                i8::MIN,
                i8::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.has_value()
                && IntegerDictionary_i8::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                IntegerDictionary_i8::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    *optional_i8::__Cr_op_deref_8fbf7(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_i8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i32, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_i32::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                i32::MIN,
                i32::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.__Cr_has_value_const_aec2f()
                && IntegerDictionary_i32::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                IntegerDictionary_i32::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    *optional_i32::__Cr_op_deref_ddeea(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_i32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const u8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_u8::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u8::MIN,
                u8::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.has_value()
                && IntegerDictionary_u8::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                IntegerDictionary_u8::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    *optional_u8::__Cr_op_deref_3a985(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_u8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const u32, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_u32::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u32::MIN,
                u32::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.has_value()
                && IntegerDictionary_u32::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                IntegerDictionary_u32::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    *optional_u32::__Cr_op_deref_7b1ba(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_u32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const u16, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_u16::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                u16::MIN,
                u16::MAX,
            );
            if (*this).permanent_dict_candidate_.base.base.base.base.base.has_value()
                && IntegerDictionary_u16::Size(&raw const (*this).permanent_dict_) < Self::kPermanentDictMaxSize
            {
                IntegerDictionary_u16::AddEntry(
                    &raw mut (*this).permanent_dict_,
                    *optional_u16::__Cr_op_deref_0606a(&raw mut (*this).permanent_dict_candidate_),
                );
                optional_u16::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
            }
        }
    }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const i8) { OkStatus(ret); }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const i32) { OkStatus(ret); }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const u8) { OkStatus(ret); }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const u32) { OkStatus(ret); }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const u16) { OkStatus(ret); }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn ChooseFromAll(mut prng: BitGenRef) -> i8 {
        Uniform_i8_5775(IntervalClosedClosed, &raw mut prng, i8::MIN, i8::MAX)
    }
}

impl ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn ChooseFromAll(mut prng: BitGenRef) -> i32 {
        Uniform_i32_9d20(IntervalClosedClosed, &raw mut prng, i32::MIN, i32::MAX)
    }
}

impl ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn ChooseFromAll(mut prng: BitGenRef) -> u8 {
        Uniform_u8_506e(IntervalClosedClosed, &raw mut prng, u8::MIN, u8::MAX)
    }
}

impl ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn ChooseFromAll(mut prng: BitGenRef) -> u32 {
        Uniform_u32_a270(IntervalClosedClosed, &raw mut prng, u32::MIN, u32::MAX)
    }
}

impl ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn ChooseFromAll(mut prng: BitGenRef) -> u16 {
        Uniform_u16_2120(IntervalClosedClosed, &raw mut prng, u16::MIN, u16::MAX)
    }
}

impl ArbitraryImpl_i8 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ArbitraryImpl_i32 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ArbitraryImpl_u8 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ArbitraryImpl_u32 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl ArbitraryImpl_u16 {
    pub const kPermanentDictMaxSize: usize = 512;
}

// Arbitrary for floats.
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
        DomainBase_ArbitraryImpl_f64_f64::ctor(
            this as *mut DomainBase_ArbitraryImpl_f64_f64,
            p1 as *const DomainBase_ArbitraryImpl_f64_f64,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainBase_ArbitraryImpl_f64_f64::dtor(this as *mut DomainBase_ArbitraryImpl_f64_f64);
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> f64 {
        let mut seed =
            DomainBase_ArbitraryImpl_f64_f64::MaybeGetRandomSeed(this as *mut DomainBase_ArbitraryImpl_f64_f64, prng);
        if seed.to_bool() {
            return *optional_f64::__Cr_op_deref_d173e(&raw mut seed);
        }
        ChooseOneOr_array_f64_8_Lambda(
            &SpecialValues_f64::Get(),
            prng,
            ArbitraryImpl_f64_Init_Lambda { prng: &raw mut prng },
        )
    }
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

impl ArbitraryImpl_f64 {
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
                RunOne_Lambda_Lambda_Lambda_Lambda_BitGenRef_Lambda_Lambda_Lambda_Lambda_59(
                    prng,
                    ArbitraryImpl_f64_Mutate_Lambda_298 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_299 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_300 { val },
                    ArbitraryImpl_f64_Mutate_Lambda_301 { val },
                );
            }
            if !(*val == prev || (isnan_f64(prev) && isnan_f64(*val))) {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_298 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_298 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val / 2.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_299 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_299 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = -*(*this).val; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl_f64_Mutate_Lambda_300 {
    pub val: *mut f64,
}

impl ArbitraryImpl_f64_Mutate_Lambda_300 {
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

impl ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, p1: *const f64) { OkStatus(ret); }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> FloatingPrinter { FloatingPrinter { _empty: 0 } }
}

// Arbitrary for containers.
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
        SequenceContainerOfImpl_string_ArbitraryImpl_i8::dtor(
            this as *mut SequenceContainerOfImpl_string_ArbitraryImpl_i8,
        );
    }
}

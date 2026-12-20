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

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_bit_gen_ref, uniform_tag};
use crate::lib::absl::random::internal::uniform_helper::IntervalClosedClosedTag;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::heap::memory_pool::ConstructMove;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::New;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Init, Mutate, UpdateMemoryDictionary, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI8ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64, DomainBaseI32ArbitraryImpl, DomainBaseI8ArbitraryImpl,
    DomainBaseU16ArbitraryImpl, DomainBaseU32ArbitraryImpl, DomainBaseU8ArbitraryImpl, GetRandomCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::special_values::{SpecialValues, SpecialValuesF64};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    choose_one_or_f64, choose_one_or_i32_array, choose_one_or_u16, choose_one_or_u32_array, random_bit_flip_i32,
    random_bit_flip_i8, random_bit_flip_u16, random_bit_flip_u32, random_bit_flip_u8,
    random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8, random_walk_or_uniform_or_dict_u16,
    random_walk_or_uniform_or_dict_u32, random_walk_or_uniform_or_dict_u8, run_one_mutate_closure, shrink_towards_f64,
    shrink_towards_i32, shrink_towards_i8, shrink_towards_u16, shrink_towards_u32, shrink_towards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::GetPrinter;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    IntegerDictionary, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{FloatingPrinter, IntegralPrinter};

/// Arbitrary for bool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplBool {
    pub base: DomainBaseBoolArbitraryImpl,
}

impl ArbitraryImplBool {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { base: DomainBaseBoolArbitraryImpl::new_move(other as *mut DomainBaseBoolArbitraryImpl) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        DomainBaseBoolArbitraryImpl::construct_copy(
            this as *mut DomainBaseBoolArbitraryImpl,
            other as *const DomainBaseBoolArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainBaseBoolArbitraryImpl::destroy(this as *mut DomainBaseBoolArbitraryImpl);
    }
}

rt::forward!(ArbitraryImplBool as NewWithZone<*mut ArbitraryImplBool, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ArbitraryImplBool as ConstructMove<*const ArbitraryImplBool, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(ArbitraryImplBool as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ArbitraryImplBool {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> bool {
        let mut seed =
            DomainBaseBoolArbitraryImpl::maybe_get_random_seed(this as *mut DomainBaseBoolArbitraryImpl, prng);
        if seed.to_bool() {
            return *optional::<bool>::deref_mut(&raw mut seed);
        }
        uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, 2) != 0
    }

    #[inline]
    pub unsafe fn mutate(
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
    pub unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> bool { Self::init(this, prng) }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const bool) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl rt::Destroy for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplBool) { ArbitraryImplBool::destroy(this) }
}

rt::forward!(ArbitraryImplBool as Init<bool>: init(this: *mut Self, prng: BitGenRef) -> bool = Self::init);
rt::forward!(ArbitraryImplBool as Mutate<bool, (), (), (), (), false>: mutate(this: *mut Self, val: *mut bool, p2: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImplBool as GetRandomCorpusValue<bool>: get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> bool = Self::get_random_corpus_value);
rt::forward!(ArbitraryImplBool as ValidateCorpusValue<bool, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const bool) = Self::validate_corpus_value);
rt::forward!(ArbitraryImplBool as GetPrinter<IntegralPrinter>: get_printer(this: *const Self) -> IntegralPrinter = Self::get_printer);

/// Arbitrary for integers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImpl<T> {
    pub base: DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
    /// Matched snapshots from table of recent compares.
    /// It's the "unverified" dictionary entries: the mutated
    /// value matched something in this snapshot, but not sure
    /// if it will lead to new coverage.
    pub temporary_dict: IntegerDictionary<T>,
    /// Set of dictionary entries from previous `temporary_dict`
    /// that leads to new coverage. This is based on a heuristic
    /// that such entries may lead to interesting behaviors even
    /// after the first new coverage it triggered.
    pub permanent_dict: IntegerDictionary<T>,
    pub permanent_dict_candidate: optional<T>,
}

impl ArbitraryImpl<i8> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseI8ArbitraryImpl::new_2(),
            temporary_dict: IntegerDictionary::<i8>::new(),
            permanent_dict: IntegerDictionary::<i8>::new(),
            permanent_dict_candidate: optional::<i8>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed = DomainBaseI8ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseI8ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<i8>::deref_mut(&raw mut seed);
        }
        Self::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional::<i8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = shrink_towards_i8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_i8(prng, val, size_of::<i8>() * 8);
            } else {
                random_walk_or_uniform_or_dict_i8(
                    prng,
                    val,
                    i8::MIN,
                    i8::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_i8(this: *mut Self, prng: BitGenRef) -> i8 {
        let mut seed = DomainBaseI8ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseI8ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<i8>::deref_mut(&raw mut seed);
        }
        Self::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, val: *const i8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<i8>::match_entries_from_table_of_recent_compares::<u8, 4096, 1>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                i8::MIN,
                i8::MAX,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<i8>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<i8>::add_entry_2(
                    &raw mut (*this).permanent_dict,
                    *optional::<i8>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<i8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> i8 {
        uniform_tag::<IntervalClosedClosedTag, i8, uniform_int_distribution<i8, u8>>(
            INTERVAL_CLOSED_CLOSED,
            &raw mut prng,
            i8::MIN,
            i8::MAX,
        )
    }
}

impl<T: Copy> ArbitraryImpl<T> {
    #[inline]
    pub unsafe fn new_copy_2(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        Self { base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base_6(other as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>), temporary_dict: IntegerDictionary::<T>::new_copy_2(&raw const (*other).temporary_dict), permanent_dict: IntegerDictionary::<T>::new_copy_2(&raw const (*other).permanent_dict), permanent_dict_candidate: (*other).permanent_dict_candidate }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        Self {
            base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                other as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            ),
            temporary_dict: IntegerDictionary::<T>::new_move(&raw mut (*other).temporary_dict),
            permanent_dict: IntegerDictionary::<T>::new_move(&raw mut (*other).permanent_dict),
            permanent_dict_candidate: (*other).permanent_dict_candidate,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        IntegerDictionary::<T>::destroy(&raw mut (*this).permanent_dict);
        IntegerDictionary::<T>::destroy(&raw mut (*this).temporary_dict);
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::destroy(
            this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        Self { base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base_2(other as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>), temporary_dict: IntegerDictionary::<T>::new_copy(&raw const (*other).temporary_dict), permanent_dict: IntegerDictionary::<T>::new_copy(&raw const (*other).permanent_dict), permanent_dict_candidate: (*other).permanent_dict_candidate }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T
    where
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: MaybeGetRandomSeed<T>,
        Self: ChooseFromAll<T>,
    {
        let mut seed = <DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>> as MaybeGetRandomSeed<T>>::maybe_get_random_seed(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>, prng);
        if seed.to_bool() {
            return *optional::<T>::deref_mut(&raw mut seed);
        }
        <Self as ChooseFromAll<T>>::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const T) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl ArbitraryImpl<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseI32ArbitraryImpl::new_2(),
            temporary_dict: IntegerDictionary::<i32>::new(),
            permanent_dict: IntegerDictionary::<i32>::new(),
            permanent_dict_candidate: optional::<i32>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> i32 {
        let mut seed = DomainBaseI32ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseI32ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<i32>::deref_mut(&raw mut seed);
        }
        choose_one_or_i32_array(&SpecialValues::<i32>::get(), prng, move || Self::choose_from_all(prng))
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional::<i32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = shrink_towards_i32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_i32(prng, val, size_of::<i32>() * 8);
            } else {
                random_walk_or_uniform_or_dict_i32(
                    prng,
                    val,
                    i32::MIN,
                    i32::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const i32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<i32>::match_entries_from_table_of_recent_compares::<u32, 1024, 4>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                i32::MIN,
                i32::MAX,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<i32>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<i32>::add_entry(
                    &raw mut (*this).permanent_dict,
                    *optional::<i32>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<i32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> i32 {
        uniform_tag::<IntervalClosedClosedTag, i32, uniform_int_distribution<i32, u32>>(
            INTERVAL_CLOSED_CLOSED,
            &raw mut prng,
            i32::MIN,
            i32::MAX,
        )
    }
}

impl ArbitraryImpl<u8> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseU8ArbitraryImpl::new_2(),
            temporary_dict: IntegerDictionary::<u8>::new(),
            permanent_dict: IntegerDictionary::<u8>::new(),
            permanent_dict_candidate: optional::<u8>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed = DomainBaseU8ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseU8ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<u8>::deref_mut(&raw mut seed);
        }
        Self::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional::<u8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = shrink_towards_u8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_u8(prng, val, size_of::<u8>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u8(
                    prng,
                    val,
                    u8::MIN,
                    u8::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_u8(this: *mut Self, prng: BitGenRef) -> u8 {
        let mut seed = DomainBaseU8ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseU8ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<u8>::deref_mut(&raw mut seed);
        }
        Self::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, val: *const u8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u8>::match_entries_from_table_of_recent_compares::<u8, 4096, 1>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                u8::MIN,
                u8::MAX,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<u8>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<u8>::add_entry_2(
                    &raw mut (*this).permanent_dict,
                    *optional::<u8>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<u8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u8 {
        uniform_tag::<IntervalClosedClosedTag, u8, uniform_int_distribution<u8>>(
            INTERVAL_CLOSED_CLOSED,
            &raw mut prng,
            u8::MIN,
            u8::MAX,
        )
    }
}

impl ArbitraryImpl<u32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseU32ArbitraryImpl::new_2(),
            temporary_dict: IntegerDictionary::<u32>::new(),
            permanent_dict: IntegerDictionary::<u32>::new(),
            permanent_dict_candidate: optional::<u32>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> u32 {
        let mut seed = DomainBaseU32ArbitraryImpl::maybe_get_random_seed_bit_gen_ref_3(
            this as *mut DomainBaseU32ArbitraryImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<u32>::deref_mut(&raw mut seed);
        }
        choose_one_or_u32_array(&SpecialValues::<u32>::get(), prng, move || Self::choose_from_all(prng))
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional::<u32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = shrink_towards_u32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_u32(prng, val, size_of::<u32>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u32(
                    prng,
                    val,
                    u32::MIN,
                    u32::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const u32,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u32>::match_entries_from_table_of_recent_compares::<u32, 1024, 4>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                u32::MIN,
                u32::MAX,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<u32>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<u32>::add_entry(
                    &raw mut (*this).permanent_dict,
                    *optional::<u32>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<u32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u32 {
        uniform_tag::<IntervalClosedClosedTag, u32, uniform_int_distribution<u32>>(
            INTERVAL_CLOSED_CLOSED,
            &raw mut prng,
            u32::MIN,
            u32::MAX,
        )
    }
}

impl ArbitraryImpl<u16> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseU16ArbitraryImpl::new_2(),
            temporary_dict: IntegerDictionary::<u16>::new(),
            permanent_dict: IntegerDictionary::<u16>::new(),
            permanent_dict_candidate: optional::<u16>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> u16 {
        let mut seed =
            DomainBaseU16ArbitraryImpl::maybe_get_random_seed_u16(this as *mut DomainBaseU16ArbitraryImpl, prng);
        if seed.to_bool() {
            return *optional::<u16>::deref_mut(&raw mut seed);
        }
        choose_one_or_u16(&SpecialValues::<u16>::get(), prng, move || Self::choose_from_all(prng))
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut u16,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        optional::<u16>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val = shrink_towards_u16(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_u16(prng, val, size_of::<u16>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u16(
                    prng,
                    val,
                    u16::MIN,
                    u16::MAX,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const u16,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<u16>::match_entries_from_table_of_recent_compares::<u16, 2048, 2>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                u16::MIN,
                u16::MAX,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<u16>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<u16>::add_entry(
                    &raw mut (*this).permanent_dict,
                    *optional::<u16>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<u16>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u16 {
        uniform_tag::<IntervalClosedClosedTag, u16, uniform_int_distribution<u16>>(
            INTERVAL_CLOSED_CLOSED,
            &raw mut prng,
            u16::MIN,
            u16::MAX,
        )
    }
}

impl<T: Copy> NewWithZone<*mut ArbitraryImpl<T>, (), false, (), (), false> for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { ArbitraryImpl::<T>::new_move(other) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArbitraryImpl::<T>::destroy(this) }
}

rt::forward!(ArbitraryImpl<i32> as New: new() -> Self = ArbitraryImpl::<i32>::new);

impl<T: Copy> NewWithZone<*const ArbitraryImpl<T>, (), false, (), (), false> for ArbitraryImpl<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { ArbitraryImpl::<T>::new_copy(other) }
}

rt::forward!(ArbitraryImpl<u8> as New: new() -> Self = ArbitraryImpl::<u8>::new);
rt::forward!(ArbitraryImpl<u32> as New: new() -> Self = ArbitraryImpl::<u32>::new);
rt::forward!(ArbitraryImpl<u16> as New: new() -> Self = ArbitraryImpl::<u16>::new);

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<T: Copy> rt::Destroy for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<T>) { ArbitraryImpl::<T>::destroy(this) }
}

rt::forward!(ArbitraryImpl<i8> as Init<i8>: init(this: *mut Self, prng: BitGenRef) -> i8 = ArbitraryImpl::<i8>::init);
rt::forward!(ArbitraryImpl<i32> as Init<i32>: init(this: *mut Self, prng: BitGenRef) -> i32 = ArbitraryImpl::<i32>::init);
rt::forward!(ArbitraryImpl<u8> as Init<u8>: init(this: *mut Self, prng: BitGenRef) -> u8 = ArbitraryImpl::<u8>::init);
rt::forward!(ArbitraryImpl<u32> as Init<u32>: init(this: *mut Self, prng: BitGenRef) -> u32 = ArbitraryImpl::<u32>::init);
rt::forward!(ArbitraryImpl<u16> as Init<u16>: init(this: *mut Self, prng: BitGenRef) -> u16 = ArbitraryImpl::<u16>::init);
rt::forward!(ArbitraryImpl<i8> as Mutate<i8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut i8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = ArbitraryImpl::<i8>::mutate);
rt::forward!(ArbitraryImpl<i32> as Mutate<i32, (), (), (), (), false>: mutate(this: *mut Self, val: *mut i32, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = ArbitraryImpl::<i32>::mutate);
rt::forward!(ArbitraryImpl<u8> as Mutate<u8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut u8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = ArbitraryImpl::<u8>::mutate);
rt::forward!(ArbitraryImpl<u32> as Mutate<u32, (), (), (), (), false>: mutate(this: *mut Self, val: *mut u32, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = ArbitraryImpl::<u32>::mutate);
rt::forward!(ArbitraryImpl<u16> as Mutate<u16, (), (), (), (), false>: mutate(this: *mut Self, val: *mut u16, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = ArbitraryImpl::<u16>::mutate);

pub trait ChooseFromAll<T>: Sized {
    unsafe fn choose_from_all(prng: BitGenRef) -> T;
}

pub trait MaybeGetRandomSeed<ValueType>: Sized {
    unsafe fn maybe_get_random_seed(this: *mut Self, prng: BitGenRef) -> optional<ValueType>;
}

impl<T: Copy> GetRandomCorpusValue<T> for ArbitraryImpl<T>
where
    DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: MaybeGetRandomSeed<T>,
    Self: ChooseFromAll<T>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T {
        ArbitraryImpl::<T>::get_random_corpus_value(this, prng)
    }
}

rt::forward!(ArbitraryImpl<i32> as UpdateMemoryDictionary<i32, (), ()>: update_memory_dictionary(this: *mut Self, val: *const i32, cmp_tables: *const TablesOfRecentCompares) = ArbitraryImpl::<i32>::update_memory_dictionary);
rt::forward!(ArbitraryImpl<u8> as UpdateMemoryDictionary<u8, (), ()>: update_memory_dictionary(this: *mut Self, val: *const u8, cmp_tables: *const TablesOfRecentCompares) = ArbitraryImpl::<u8>::update_memory_dictionary);

impl<T: Copy> ValidateCorpusValue<T, (), (), (), (), ()> for ArbitraryImpl<T> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const T) {
        ArbitraryImpl::<T>::validate_corpus_value(ret, this, p1)
    }
}

impl<T: Copy> GetPrinter<IntegralPrinter> for ArbitraryImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> IntegralPrinter { ArbitraryImpl::<T>::get_printer(this) }
}

rt::forward!(ArbitraryImpl<i32> as ChooseFromAll<i32>: choose_from_all(prng: BitGenRef) -> i32 = ArbitraryImpl::<i32>::choose_from_all);
rt::forward!(ArbitraryImpl<u32> as ChooseFromAll<u32>: choose_from_all(prng: BitGenRef) -> u32 = ArbitraryImpl::<u32>::choose_from_all);
rt::forward!(ArbitraryImpl<u16> as ChooseFromAll<u16>: choose_from_all(prng: BitGenRef) -> u16 = ArbitraryImpl::<u16>::choose_from_all);

/// Arbitrary for floats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplF64 {
    pub base: DomainBaseF64,
}

impl ArbitraryImplF64 {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { base: DomainBaseF64::new_copy_domain_base_2(other as *const DomainBaseF64) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { base: DomainBaseF64::new_move(other as *mut DomainBaseF64) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainBaseF64::destroy(this as *mut DomainBaseF64); }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> f64 {
        let mut seed = DomainBaseF64::maybe_get_random_seed_f64(this as *mut DomainBaseF64, prng);
        if seed.to_bool() {
            return *optional::<f64>::deref_mut(&raw mut seed);
        }
        choose_one_or_f64(&SpecialValuesF64::get(), prng, {
            let prng = &raw mut prng;
            move || uniform_bit_gen_ref::<f64, uniform_real_distribution<f64>>(prng, 0.0, 1.0)
        })
    }

    #[inline]
    pub unsafe fn mutate(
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
            *val = shrink_towards_f64(prng, *val, 0.0);
            return;
        }
        let prev = *val;
        loop {
            // If it is not finite we can't change it a bit because it would stay the
            // same. eg inf/2 == inf.
            if !isfinite_f64(*val) {
                *val = Self::init(this, prng);
            } else {
                //
                //
                //
                //
                run_one_mutate_closure(
                    prng,
                    ArbitraryImplMutateClosure { val },
                    ArbitraryImplMutateClosure_2 { val },
                    ArbitraryImplMutateClosure_3 { val },
                    ArbitraryImplMutateClosure_4 { val },
                );
            }
            // Make sure Mutate really mutates.
            if !(*val == prev || (isnan_f64(prev) && isnan_f64(*val))) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const f64) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> FloatingPrinter { FloatingPrinter { _empty: 0 } }
}

rt::forward!(ArbitraryImplF64 as NewWithZone<*const ArbitraryImplF64, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ArbitraryImplF64 as NewWithZone<*mut ArbitraryImplF64, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ArbitraryImplF64 as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val / 2.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_2 {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = -*(*this).val; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_3 {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val + 1.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_4 {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val * 3.0; }
}

impl rt::Destroy for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplF64) { ArbitraryImplF64::destroy(this) }
}

rt::forward!(ArbitraryImplF64 as Init<f64>: init(this: *mut Self, prng: BitGenRef) -> f64 = Self::init);
rt::forward!(ArbitraryImplF64 as Mutate<f64, (), (), (), (), false>: mutate(this: *mut Self, val: *mut f64, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImplF64 as ValidateCorpusValue<f64, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const f64) = Self::validate_corpus_value);
rt::forward!(ArbitraryImplF64 as GetPrinter<FloatingPrinter>: get_printer(this: *const Self) -> FloatingPrinter = Self::get_printer);

/// Arbitrary for containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplString {
    pub base: SequenceContainerOfImplI8ArbitraryImpl,
}

impl ArbitraryImplString {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_copy(
            this as *mut SequenceContainerOfImplI8ArbitraryImpl,
            other as *const SequenceContainerOfImplI8ArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_move(
            this as *mut SequenceContainerOfImplI8ArbitraryImpl,
            other as *mut SequenceContainerOfImplI8ArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SequenceContainerOfImplI8ArbitraryImpl::destroy(this as *mut SequenceContainerOfImplI8ArbitraryImpl);
    }
}

rt::forward!(ArbitraryImplString as ConstructMove<*const ArbitraryImplString, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(ArbitraryImplString as ConstructMove<*mut ArbitraryImplString, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(ArbitraryImplString as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for ArbitraryImplString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplString) { ArbitraryImplString::destroy(this) }
}

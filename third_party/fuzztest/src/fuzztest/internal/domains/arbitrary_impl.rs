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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_bit_gen_ref, uniform_tag};
use crate::lib::absl::random::internal::uniform_helper::IntervalClosedClosedTag;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::array::array;
use crate::lib::functional::{Assign, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, nullopt_t, optional};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::Mutate;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Init, UpdateMemoryDictionary, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI8ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64, DomainBaseI32ArbitraryImpl, DomainBaseI8ArbitraryImpl,
    DomainBaseU16ArbitraryImpl, DomainBaseU32ArbitraryImpl, DomainBaseU8ArbitraryImpl, ReportBadSeedAndExit,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::special_values::{Get, SpecialValues, SpecialValuesF64};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    choose_one_or, choose_one_or_array, random_bit_flip_i32, random_bit_flip_i8, random_bit_flip_u16,
    random_bit_flip_u32, random_bit_flip_u8, random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8,
    random_walk_or_uniform_or_dict_u16, random_walk_or_uniform_or_dict_u32, random_walk_or_uniform_or_dict_u8,
    run_one_mutate_closure, shrink_towards_f64, shrink_towards_i32, shrink_towards_i8, shrink_towards_u16,
    shrink_towards_u32, shrink_towards_u8,
};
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
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { base: DomainBaseBoolArbitraryImpl::new_move(p1 as *mut DomainBaseBoolArbitraryImpl) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseBoolArbitraryImpl::construct_copy(
            this as *mut DomainBaseBoolArbitraryImpl,
            p1 as *const DomainBaseBoolArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainBaseBoolArbitraryImpl::destroy(this as *mut DomainBaseBoolArbitraryImpl);
    }
}

impl modules_fuzztest::New<*mut ArbitraryImplBool, false, (), (), (), false> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ArbitraryImplBool::new_move(p1) }
}

impl ConstructCopy<*const ArbitraryImplBool, 0, (), (), (), (), (), (), (), (), (), (), 0> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArbitraryImplBool::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArbitraryImplBool::destroy(this) }
}

impl ArbitraryImplBool {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> bool {
        let mut seed =
            DomainBaseBoolArbitraryImpl::maybe_get_random_seed_bool(this as *mut DomainBaseBoolArbitraryImpl, prng);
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

impl Init<bool> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> bool { ArbitraryImplBool::init(this, prng) }
}

impl Mutate<bool, (), (), (), ()> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self, val: *mut bool, p2: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) {
        ArbitraryImplBool::mutate(this, val, p2, p3, only_shrink)
    }
}

pub trait GetRandomCorpusValue<T>: Sized {
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T;
}

impl GetRandomCorpusValue<bool> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> bool {
        ArbitraryImplBool::get_random_corpus_value(this, prng)
    }
}

impl ValidateCorpusValue<bool, (), (), (), (), ()> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const bool) {
        ArbitraryImplBool::validate_corpus_value(ret, this, p1)
    }
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

impl GetPrinter<IntegralPrinter> for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> IntegralPrinter { ArbitraryImplBool::get_printer(this) }
}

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
            base: DomainBaseI8ArbitraryImpl::new(),
            temporary_dict: IntegerDictionary::<i8>::new(),
            permanent_dict: IntegerDictionary::<i8>::new(),
            permanent_dict_candidate: optional::<i8>::new_2(),
        }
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
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        Self {
            base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                p1 as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            ),
            temporary_dict: IntegerDictionary::<T>::new_move(&raw mut (*p1).temporary_dict),
            permanent_dict: IntegerDictionary::<T>::new_move(&raw mut (*p1).permanent_dict),
            permanent_dict_candidate: (*p1).permanent_dict_candidate,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<T, allocator<T>>:
            ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::construct_copy(
            this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            p1 as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
        );
        IntegerDictionary::<T>::construct_copy(&raw mut (*this).temporary_dict, &raw const (*p1).temporary_dict);
        IntegerDictionary::<T>::construct_copy(&raw mut (*this).permanent_dict, &raw const (*p1).permanent_dict);
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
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
    pub unsafe fn init_2(this: *mut Self, prng: BitGenRef) -> T
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
        Self: ChooseFromAll_2<T>,
    {
        let mut seed = DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::maybe_get_random_seed_bit_gen_ref_8(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>, prng);
        if seed.to_bool() {
            return *optional::<T>::deref_mut(&raw mut seed);
        }
        <Self as ChooseFromAll_2<T>>::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> T
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
        Self: ChooseFromAll<T>,
        SpecialValues<T>: Get<T>,
    {
        let mut seed = DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::maybe_get_random_seed_bit_gen_ref_9(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>, prng);
        if seed.to_bool() {
            return *optional::<T>::deref_mut(&raw mut seed);
        }
        choose_one_or_array::<T>(
            &<SpecialValues<T> as Get<T>>::get(),
            prng,
            ArbitraryImplInitClosure::<T> { prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_2(this: *mut Self, prng: BitGenRef) -> T
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
        Self: ChooseFromAll_2<T>,
    {
        let mut seed = DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::maybe_get_random_seed_bit_gen_ref_8(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>, prng);
        if seed.to_bool() {
            return *optional::<T>::deref_mut(&raw mut seed);
        }
        <Self as ChooseFromAll_2<T>>::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
        Self: ChooseFromAll<T>,
    {
        let mut seed = DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::maybe_get_random_seed_bit_gen_ref_9(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>, prng);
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

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl ArbitraryImpl<i32> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DomainBaseI32ArbitraryImpl::new(),
            temporary_dict: IntegerDictionary::<i32>::new(),
            permanent_dict: IntegerDictionary::<i32>::new(),
            permanent_dict_candidate: optional::<i32>::new_2(),
        }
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
            base: DomainBaseU8ArbitraryImpl::new(),
            temporary_dict: IntegerDictionary::<u8>::new(),
            permanent_dict: IntegerDictionary::<u8>::new(),
            permanent_dict_candidate: optional::<u8>::new_2(),
        }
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
            base: DomainBaseU32ArbitraryImpl::new(),
            temporary_dict: IntegerDictionary::<u32>::new(),
            permanent_dict: IntegerDictionary::<u32>::new(),
            permanent_dict_candidate: optional::<u32>::new_2(),
        }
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
            base: DomainBaseU16ArbitraryImpl::new(),
            temporary_dict: IntegerDictionary::<u16>::new(),
            permanent_dict: IntegerDictionary::<u16>::new(),
            permanent_dict_candidate: optional::<u16>::new_2(),
        }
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

impl<T: Copy> modules_fuzztest::New<*mut ArbitraryImpl<T>, false, (), (), (), false> for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ArbitraryImpl::<T>::new_move(p1) }
}

impl<T: Copy> ConstructCopy<*const ArbitraryImpl<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for ArbitraryImpl<T>
where
    vector<T, allocator<T>>:
        ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArbitraryImpl::<T>::construct_copy(this, p1) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArbitraryImpl::<T>::destroy(this) }
}

impl New for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn new() -> Self { ArbitraryImpl::<i32>::new() }
}

impl New for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn new() -> Self { ArbitraryImpl::<u8>::new() }
}

impl New for ArbitraryImpl<u32> {
    #[inline(always)]
    unsafe fn new() -> Self { ArbitraryImpl::<u32>::new() }
}

impl New for ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn new() -> Self { ArbitraryImpl::<u16>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplInitClosure<T> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ArbitraryImplInitClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> T
    where
        ArbitraryImpl<T>: ChooseFromAll<T>,
    {
        <ArbitraryImpl<T> as ChooseFromAll<T>>::choose_from_all(*(*this).prng)
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<T: Copy> rt::Destroy for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<T>) { ArbitraryImpl::<T>::destroy(this) }
}

impl Init<i8> for ArbitraryImpl<i8> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> i8 { ArbitraryImpl::<i8>::init_2(this, prng) }
}

impl Init<u8> for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> u8 { ArbitraryImpl::<u8>::init_2(this, prng) }
}

impl Init<i32> for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> i32 { ArbitraryImpl::<i32>::init(this, prng) }
}

impl Init<u32> for ArbitraryImpl<u32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> u32 { ArbitraryImpl::<u32>::init(this, prng) }
}

impl Init<u16> for ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> u16 { ArbitraryImpl::<u16>::init(this, prng) }
}

impl Mutate<i8, (), (), (), ()> for ArbitraryImpl<i8> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ArbitraryImpl::<i8>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<i32, (), (), (), ()> for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ArbitraryImpl::<i32>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<u8, (), (), (), ()> for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ArbitraryImpl::<u8>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<u32, (), (), (), ()> for ArbitraryImpl<u32> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut u32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ArbitraryImpl::<u32>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<u16, (), (), (), ()> for ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut u16,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ArbitraryImpl::<u16>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl<T: Copy> GetRandomCorpusValue<T> for ArbitraryImpl<T>
where
    __split_buffer<T>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    Self: ChooseFromAll<T>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T {
        ArbitraryImpl::<T>::get_random_corpus_value(this, prng)
    }
}

impl UpdateMemoryDictionary<i32> for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(this: *mut Self, val: *const i32, cmp_tables: *const TablesOfRecentCompares) {
        ArbitraryImpl::<i32>::update_memory_dictionary(this, val, cmp_tables)
    }
}

impl UpdateMemoryDictionary<u8> for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn update_memory_dictionary(this: *mut Self, val: *const u8, cmp_tables: *const TablesOfRecentCompares) {
        ArbitraryImpl::<u8>::update_memory_dictionary(this, val, cmp_tables)
    }
}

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

pub trait ChooseFromAll_2<T>: Sized {
    unsafe fn choose_from_all(prng: BitGenRef) -> T;
}

pub trait ChooseFromAll<T>: Sized {
    unsafe fn choose_from_all(prng: BitGenRef) -> T;
}

impl ChooseFromAll_2<i8> for ArbitraryImpl<i8> {
    #[inline(always)]
    unsafe fn choose_from_all(prng: BitGenRef) -> i8 { ArbitraryImpl::<i8>::choose_from_all(prng) }
}

impl ChooseFromAll<i32> for ArbitraryImpl<i32> {
    #[inline(always)]
    unsafe fn choose_from_all(prng: BitGenRef) -> i32 { ArbitraryImpl::<i32>::choose_from_all(prng) }
}

impl ChooseFromAll_2<u8> for ArbitraryImpl<u8> {
    #[inline(always)]
    unsafe fn choose_from_all(prng: BitGenRef) -> u8 { ArbitraryImpl::<u8>::choose_from_all(prng) }
}

impl ChooseFromAll<u32> for ArbitraryImpl<u32> {
    #[inline(always)]
    unsafe fn choose_from_all(prng: BitGenRef) -> u32 { ArbitraryImpl::<u32>::choose_from_all(prng) }
}

impl ChooseFromAll<u16> for ArbitraryImpl<u16> {
    #[inline(always)]
    unsafe fn choose_from_all(prng: BitGenRef) -> u16 { ArbitraryImpl::<u16>::choose_from_all(prng) }
}

/// Arbitrary for floats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplF64 {
    pub base: DomainBaseF64,
}

impl ArbitraryImplF64 {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self { Self { base: DomainBaseF64::new_move(p1 as *mut DomainBaseF64) } }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseF64::construct_copy(this as *mut DomainBaseF64, p1 as *const DomainBaseF64);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainBaseF64::destroy(this as *mut DomainBaseF64); }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> f64 {
        let mut seed = DomainBaseF64::maybe_get_random_seed_bit_gen_ref_9(this as *mut DomainBaseF64, prng);
        if seed.to_bool() {
            return *optional::<f64>::deref_mut(&raw mut seed);
        }
        choose_one_or::<array<f64, 8>, ArbitraryImplInitClosureF64, f64, ()>(
            &SpecialValuesF64::get(),
            prng,
            ArbitraryImplInitClosureF64 { prng: &raw mut prng },
        )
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

impl modules_fuzztest::New<*mut ArbitraryImplF64, false, (), (), (), false> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ArbitraryImplF64::new_move(p1) }
}

impl ConstructCopy<*const ArbitraryImplF64, 0, (), (), (), (), (), (), (), (), (), (), 0> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArbitraryImplF64::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArbitraryImplF64::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplInitClosureF64 {
    pub prng: *mut BitGenRef,
}

impl ArbitraryImplInitClosureF64 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 {
        uniform_bit_gen_ref::<f64, uniform_real_distribution<f64>>((*this).prng, 0.0, 1.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure {
    ///
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = *(*this).val / 2.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_2 {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure_2 {
    ///
    #[inline]
    pub unsafe fn call(this: *const Self) { *(*this).val = -*(*this).val; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_3 {
    pub val: *mut f64,
}

impl ArbitraryImplMutateClosure_3 {
    ///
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

impl Init<f64> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> f64 { ArbitraryImplF64::init(this, prng) }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *const Self) -> T;
}

impl Call<f64, ()> for ArbitraryImplInitClosureF64 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> f64 { ArbitraryImplInitClosureF64::call(this) }
}

impl Mutate<f64, (), (), (), ()> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self, val: *mut f64, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) {
        ArbitraryImplF64::mutate(this, val, prng, p3, only_shrink)
    }
}

impl ValidateCorpusValue<f64, (), (), (), (), ()> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, p1: *const f64) {
        ArbitraryImplF64::validate_corpus_value(ret, this, p1)
    }
}

impl GetPrinter<FloatingPrinter> for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> FloatingPrinter { ArbitraryImplF64::get_printer(this) }
}

/// Arbitrary for containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplString {
    pub base: SequenceContainerOfImplI8ArbitraryImpl,
}

impl ArbitraryImplString {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_copy(
            this as *mut SequenceContainerOfImplI8ArbitraryImpl,
            p1 as *const SequenceContainerOfImplI8ArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_move(
            this as *mut SequenceContainerOfImplI8ArbitraryImpl,
            p1 as *mut SequenceContainerOfImplI8ArbitraryImpl,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SequenceContainerOfImplI8ArbitraryImpl::destroy(this as *mut SequenceContainerOfImplI8ArbitraryImpl);
    }
}

impl ConstructCopy<*const ArbitraryImplString, 0, (), (), (), (), (), (), (), (), (), (), 0> for ArbitraryImplString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArbitraryImplString::construct_copy(this, p1) }
}

impl ConstructCopy<*mut ArbitraryImplString, 0, (), (), (), (), (), (), (), (), (), (), 0> for ArbitraryImplString {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ArbitraryImplString::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ArbitraryImplString {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArbitraryImplString::destroy(this) }
}

impl rt::Destroy for ArbitraryImplString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplString) { ArbitraryImplString::destroy(this) }
}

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

use crate::include::v8_maybe::NewWithZone;
use crate::lib::{functional, optional};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_bit_gen_ref, uniform_tag};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::array::array;
use crate::lib::functional::{Assign, Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator};
use crate::lib::optional::{NULLOPT, __optional_move_assign_base, optional_2};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::Ctor;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::MutateI8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    Init, SequenceContainerOfImplI8ArbitraryImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseF64, HasProbabilityToReturnSeed_3, New, ReportBadSeedAndExit,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, UpdateMemoryDictionaryI8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::special_values::{SpecialValues, SpecialValuesF64};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    choose_one_or_f64, random_bit_flip_i32, random_bit_flip_i8, random_bit_flip_u16, random_bit_flip_u32,
    random_bit_flip_u8, random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8,
    random_walk_or_uniform_or_dict_u16, random_walk_or_uniform_or_dict_u32, random_walk_or_uniform_or_dict_u8,
    run_one_mutate_closure, shrink_towards_f64, shrink_towards_i32, shrink_towards_i8, shrink_towards_u16,
    shrink_towards_u32, shrink_towards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    IntegerDictionary, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{FloatingPrinter, IntegralPrinter};
use rt::{Place as _, Ptr, Text as _};

/// Arbitrary for bool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplBool {
    pub base: DomainBaseBoolArbitraryImpl,
}

rt::derives!(ArbitraryImplBool, base: DomainBaseBoolArbitraryImpl);

impl ArbitraryImplBool {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        DomainBaseBoolArbitraryImpl::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { base: DomainBaseBoolArbitraryImpl::new_move(other.cast()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { DomainBaseBoolArbitraryImpl::destroy(self); }
}

rt::forward!(ArbitraryImplBool as NewWithZone<Ptr<ArbitraryImplBool>, false, (), (), (), false>: new(other: Ptr<ArbitraryImplBool>) -> Self = Self::new_move);

impl ArbitraryImplBool {
    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> bool {
        let seed = self.maybe_get_random_seed(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        uniform_bit_gen_ref::<i32, _>(prng.p(), 0, 2) != 0
    }

    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<bool>, p2: BitGenRef, p3: Ptr<MutationMetadata>, only_shrink: bool) {
        if only_shrink {
            *val.m() = false;
        } else {
            *val.m() = !*val;
        }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> bool { self.init(prng) }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, p1: Ptr<bool>) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl rt::Destroy for ArbitraryImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplBool) { ArbitraryImplBool::destroy(&*this) }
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
    pub permanent_dict_candidate: optional_2<T>,
}

rt::derives!([T: Copy] ArbitraryImpl<T>, base: DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>);

impl<T: Copy> ArbitraryImpl<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        DomainModel<Self, T>: rt::Destroy + New<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __optional_move_assign_base<T>: optional::New,
    {
        Self {
            base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_2(),
            temporary_dict: IntegerDictionary::new(),
            permanent_dict: IntegerDictionary::new(),
            permanent_dict_candidate: optional_2::<T>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        Self { base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base(other.cast()), temporary_dict: IntegerDictionary::new_copy(other.temporary_dict.p()), permanent_dict: IntegerDictionary::new_copy(other.permanent_dict.p()), permanent_dict_candidate: other.permanent_dict_candidate }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        Self {
            base: DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                other.cast(),
            ),
            temporary_dict: IntegerDictionary::new_move(other.temporary_dict.p()),
            permanent_dict: IntegerDictionary::new_move(other.permanent_dict.p()),
            permanent_dict_candidate: other.permanent_dict_candidate,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        self.permanent_dict.destroy();
        self.temporary_dict.destroy();
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn init_2(&self, prng: BitGenRef) -> T
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_3<T, T> + ChooseFromAll<T>,
        __optional_move_assign_base<T>: optional::New,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        <Self as ChooseFromAll<T>>::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn init(&self, prng: BitGenRef) -> T
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        Ptr<array<T, 4>>: ChooseOneOr<T>,
        SpecialValues<T>: Get<T>,
        Self: ChooseFromAll<T> + HasProbabilityToReturnSeed_3<T, T>,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        __optional_move_assign_base<T>: optional::New,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        <Ptr<array<T, 4>> as ChooseOneOr<T>>::choose_one_or(
            Ptr::to(&mut <SpecialValues<T> as Get<T>>::get()),
            prng,
            move || <Self as ChooseFromAll<T>>::choose_from_all(prng),
        )
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> T
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_3<T, T> + ChooseFromAll<T>,
        __optional_move_assign_base<T>: optional::New,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        <Self as ChooseFromAll<T>>::choose_from_all(prng)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, p1: Ptr<T>) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl<T: Copy> NewWithZone<Ptr<ArbitraryImpl<T>>, false, (), (), (), false> for ArbitraryImpl<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<ArbitraryImpl<T>>) -> Self { ArbitraryImpl::<T>::new_copy(other) }
}

impl ArbitraryImpl<i8> {
    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<i8>, mut prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val.m() = shrink_towards_i8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_i8(prng, val, size_of::<i8>() * 8);
            } else {
                random_walk_or_uniform_or_dict_i8(
                    prng,
                    val,
                    i8::MIN,
                    i8::MAX,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<i8>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares::<u8, _, _>(
                *val,
                cmp_tables,
                i8::MIN,
                i8::MAX,
            );
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> i8 {
        uniform_tag::<i8, _, _>(INTERVAL_CLOSED_CLOSED, prng.p(), i8::MIN, i8::MAX)
    }
}

impl ArbitraryImpl<i32> {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<i32>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val.m() = shrink_towards_i32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_i32(prng, val, size_of::<i32>() * 8);
            } else {
                random_walk_or_uniform_or_dict_i32(
                    prng,
                    val,
                    i32::MIN,
                    i32::MAX,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<i32>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares::<u32, _, _>(
                *val,
                cmp_tables,
                i32::MIN,
                i32::MAX,
            );
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> i32 {
        uniform_tag::<i32, _, _>(INTERVAL_CLOSED_CLOSED, prng.p(), i32::MIN, i32::MAX)
    }
}

impl ArbitraryImpl<u8> {
    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<u8>, mut prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val.m() = shrink_towards_u8(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_u8(prng, val, size_of::<u8>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u8(
                    prng,
                    val,
                    u8::MIN,
                    u8::MAX,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<u8>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares::<u8, _, _>(
                *val,
                cmp_tables,
                u8::MIN,
                u8::MAX,
            );
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u8 {
        uniform_tag::<u8, _, uniform_int_distribution<u8>>(INTERVAL_CLOSED_CLOSED, prng.p(), u8::MIN, u8::MAX)
    }
}

impl ArbitraryImpl<u32> {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<u32>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val.m() = shrink_towards_u32(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_u32(prng, val, size_of::<u32>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u32(
                    prng,
                    val,
                    u32::MIN,
                    u32::MAX,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<u32>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares::<u32, _, _>(
                *val,
                cmp_tables,
                u32::MIN,
                u32::MAX,
            );
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u32 {
        uniform_tag::<u32, _, uniform_int_distribution<u32>>(INTERVAL_CLOSED_CLOSED, prng.p(), u32::MIN, u32::MAX)
    }
}

impl ArbitraryImpl<u16> {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<u16>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if only_shrink {
            if *val == 0 {
                return;
            }
            *val.m() = shrink_towards_u16(prng, *val, 0);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 4 kinds of mutations with equal probabilities.
            // Use permanent_dictionary or temporary_dictionary with equal
            // probabilities.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_u16(prng, val, size_of::<u16>() * 8);
            } else {
                random_walk_or_uniform_or_dict_u16(
                    prng,
                    val,
                    u16::MIN,
                    u16::MAX,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            // Make sure Mutate really mutates.
            if *val != prev {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<u16>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares::<u16, _, _>(
                *val,
                cmp_tables,
                u16::MIN,
                u16::MAX,
            );
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn choose_from_all(mut prng: BitGenRef) -> u16 {
        uniform_tag::<u16, _, uniform_int_distribution<u16>>(INTERVAL_CLOSED_CLOSED, prng.p(), u16::MIN, u16::MAX)
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<T: Copy> rt::Destroy for ArbitraryImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImpl<T>) { ArbitraryImpl::<T>::destroy(&*this) }
}

pub trait ChooseFromAll<T>: Sized {
    unsafe fn choose_from_all(prng: BitGenRef) -> T;
}

pub trait Get<T>: Sized {
    unsafe fn get() -> array<T, 4>;
}

pub trait ChooseOneOr<T>: Sized {
    unsafe fn choose_one_or(values: Self, prng: BitGenRef, f: impl Fn() -> T + Copy) -> T;
}

rt::forward!(ArbitraryImpl<i8> as Init<i8>: init(&self, prng: BitGenRef) -> i8 = Self::init_2);
rt::forward!(ArbitraryImpl<u8> as Init<u8>: init(&self, prng: BitGenRef) -> u8 = Self::init_2);
rt::forward!(ArbitraryImpl<i32> as Init<i32>: init(&self, prng: BitGenRef) -> i32 = Self::init);
rt::forward!(ArbitraryImpl<u32> as Init<u32>: init(&self, prng: BitGenRef) -> u32 = Self::init);
rt::forward!(ArbitraryImpl<u16> as Init<u16>: init(&self, prng: BitGenRef) -> u16 = Self::init);
rt::forward!(ArbitraryImpl<i8> as MutateI8<i8>: mutate(&self, val: Ptr<i8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImpl<i32> as MutateI8<i32>: mutate(&self, val: Ptr<i32>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImpl<u8> as MutateI8<u8>: mutate(&self, val: Ptr<u8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImpl<u32> as MutateI8<u32>: mutate(&self, val: Ptr<u32>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImpl<u16> as MutateI8<u16>: mutate(&self, val: Ptr<u16>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ArbitraryImpl<i8> as UpdateMemoryDictionaryI8<i8>: update_memory_dictionary(&self, val: Ptr<i8>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary);
rt::forward!(ArbitraryImpl<i32> as UpdateMemoryDictionaryI8<i32>: update_memory_dictionary(&self, val: Ptr<i32>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary);
rt::forward!(ArbitraryImpl<u8> as UpdateMemoryDictionaryI8<u8>: update_memory_dictionary(&self, val: Ptr<u8>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary);
rt::forward!(ArbitraryImpl<u32> as UpdateMemoryDictionaryI8<u32>: update_memory_dictionary(&self, val: Ptr<u32>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary);
rt::forward!(ArbitraryImpl<u16> as UpdateMemoryDictionaryI8<u16>: update_memory_dictionary(&self, val: Ptr<u16>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary);
rt::forward!(ArbitraryImpl<i8> as ChooseFromAll<i8>: choose_from_all(prng: BitGenRef) -> i8 = Self::choose_from_all);
rt::forward!(ArbitraryImpl<i32> as ChooseFromAll<i32>: choose_from_all(prng: BitGenRef) -> i32 = Self::choose_from_all);
rt::forward!(ArbitraryImpl<u8> as ChooseFromAll<u8>: choose_from_all(prng: BitGenRef) -> u8 = Self::choose_from_all);
rt::forward!(ArbitraryImpl<u32> as ChooseFromAll<u32>: choose_from_all(prng: BitGenRef) -> u32 = Self::choose_from_all);
rt::forward!(ArbitraryImpl<u16> as ChooseFromAll<u16>: choose_from_all(prng: BitGenRef) -> u16 = Self::choose_from_all);

/// Arbitrary for floats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplF64 {
    pub base: DomainBaseF64,
}

rt::derives!(ArbitraryImplF64, base: DomainBaseF64);

impl ArbitraryImplF64 {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: DomainBaseF64::new_copy_domain_base(other.cast()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { base: DomainBaseF64::new_move(other.cast()) } }

    #[inline]
    pub unsafe fn destroy(&self) { DomainBaseF64::destroy_2(self); }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> f64 {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        choose_one_or_f64(Ptr::to(&mut SpecialValuesF64::get()), prng, {
            let prng = prng.p();
            move || uniform_bit_gen_ref::<f64, _>(prng, 0.0, 1.0)
        })
    }

    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<f64>, prng: BitGenRef, p3: Ptr<MutationMetadata>, only_shrink: bool) {
        if only_shrink {
            if !isfinite_f64(*val) || *val == 0.0 {
                return;
            }
            *val.m() = shrink_towards_f64(prng, *val, 0.0);
            return;
        }
        let prev = *val;
        loop {
            // If it is not finite we can't change it a bit because it would stay the
            // same. eg inf/2 == inf.
            if !isfinite_f64(*val) {
                *val.m() = self.init(prng);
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
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, p1: Ptr<f64>) {
        // Nothing to validate.
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> FloatingPrinter { FloatingPrinter { _empty: 0 } }
}

rt::forward!(ArbitraryImplF64 as NewWithZone<Ptr<ArbitraryImplF64>, false, (), (), (), false>: new(other: Ptr<ArbitraryImplF64>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure {
    pub val: Ptr<f64>,
}

impl ArbitraryImplMutateClosure {
    #[inline]
    pub unsafe fn call(&self) { *self.val.m() = *self.val / 2.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_2 {
    pub val: Ptr<f64>,
}

impl ArbitraryImplMutateClosure_2 {
    #[inline]
    pub unsafe fn call(&self) { *self.val.m() = -*self.val; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_3 {
    pub val: Ptr<f64>,
}

impl ArbitraryImplMutateClosure_3 {
    #[inline]
    pub unsafe fn call(&self) { *self.val.m() = *self.val + 1.0; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplMutateClosure_4 {
    pub val: Ptr<f64>,
}

impl ArbitraryImplMutateClosure_4 {
    #[inline]
    pub unsafe fn call(&self) { *self.val.m() = *self.val * 3.0; }
}

impl rt::Destroy for ArbitraryImplF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplF64) { ArbitraryImplF64::destroy(&*this) }
}

/// Arbitrary for containers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryImplString {
    pub base: SequenceContainerOfImplI8ArbitraryImpl,
}

rt::derives!(ArbitraryImplString, base: SequenceContainerOfImplI8ArbitraryImpl);

impl ArbitraryImplString {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        SequenceContainerOfImplI8ArbitraryImpl::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) { SequenceContainerOfImplI8ArbitraryImpl::destroy(self); }
}

rt::forward!(ArbitraryImplString as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<ArbitraryImplString>) = Self::construct_move);

impl rt::Destroy for ArbitraryImplString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArbitraryImplString) { ArbitraryImplString::destroy(&*this) }
}

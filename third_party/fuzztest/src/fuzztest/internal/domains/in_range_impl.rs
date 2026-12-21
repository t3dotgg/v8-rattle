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
// From third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h

use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_tag};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::copy_if;
use crate::lib::array::array;
use crate::lib::functional::{Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{back_inserter, begin_array, end_array};
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_format_raw_sink;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructWithMin, Ctor};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::MutateI8_2;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseI32InRangeImpl, DomainBaseI8InRangeImpl, DomainBaseU32InRangeImpl, DomainBaseU8InRangeImpl,
    Init_2, ValidateCorpusValueI8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    bit_width_i32, bit_width_i8, bit_width_u32, choose_one_or_i32_vector, choose_one_or_i8, choose_one_or_u32_vector,
    choose_one_or_u8, random_bit_flip_i32, random_bit_flip_i8, random_bit_flip_u32, random_bit_flip_u8,
    random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8, random_walk_or_uniform_or_dict_u32,
    random_walk_or_uniform_or_dict_u8, shrink_towards_i32, shrink_towards_i8, shrink_towards_u32, shrink_towards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, print_value_i8_in_range_impl, print_value_in_range_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    Get, GetMatchingIntegerDictionaryEntries, IntegerDictionary, TableOfRecentCompares, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::IntegralPrinter;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl<T> {
    pub base: DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
    pub min: T,
    pub max: T,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict: IntegerDictionary<T>,
    pub permanent_dict: IntegerDictionary<T>,
    pub permanent_dict_candidate: optional_2<T>,
}

rt::derives!([T: Copy] InRangeImpl<T>, base: DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>);

impl<T: Copy> InRangeImpl<T> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        *self.p().cast::<DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>().m() =
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base(
                other.cast(),
            );
        self.m().min = other.min;
        self.m().max = other.max;
        self.m().largest_mutable_bit_positive = other.largest_mutable_bit_positive;
        self.m().largest_mutable_bit_negative = other.largest_mutable_bit_negative;
        self.m().temporary_dict = IntegerDictionary::new_copy(other.temporary_dict.p());
        self.m().permanent_dict = IntegerDictionary::new_copy(other.permanent_dict.p());
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        *self.p().cast::<DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>().m() =
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                other.cast(),
            );
        self.m().min = other.min;
        self.m().max = other.max;
        self.m().largest_mutable_bit_positive = other.largest_mutable_bit_positive;
        self.m().largest_mutable_bit_negative = other.largest_mutable_bit_negative;
        self.m().temporary_dict = IntegerDictionary::new_move(other.temporary_dict.p());
        self.m().permanent_dict = IntegerDictionary::new_move(other.permanent_dict.p());
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        self.permanent_dict.destroy();
        self.temporary_dict.destroy();
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> T
    where
        Self: Init_2<T>,
    {
        <Self as Init_2<T>>::init(self, prng)
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }

    #[inline]
    pub unsafe fn update_memory_dictionary<U: Copy, const N: usize, const M: i32>(
        &self,
        val: Ptr<T>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntries<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        if !cmp_tables.is_null() {
            self.temporary_dict
                .match_entries_from_table_of_recent_compares::<U, N, M>(*val, cmp_tables, self.min, self.max);
            if self.permanent_dict_candidate.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(*self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }
}

impl<T: Copy> Ctor<(), (), (), (), (), (), (), (), (), (), (), ()> for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<InRangeImpl<T>>) { InRangeImpl::<T>::construct_move(self, other) }
}

impl InRangeImpl<i8> {
    #[inline]
    pub unsafe fn construct(&self, min: i8, max: i8) {
        *self.p().cast::<DomainBaseI8InRangeImpl>().m() = DomainBaseI8InRangeImpl::new();
        self.m().min = min;
        self.m().max = max;
        self.m().largest_mutable_bit_positive = 0;
        self.m().largest_mutable_bit_negative = 0;
        self.m().temporary_dict = IntegerDictionary::<i8>::new();
        self.m().permanent_dict = IntegerDictionary::<i8>::new();
        self.m().permanent_dict_candidate = optional_2::<i8>::from_nullopt_t(NULLOPT);
        if !(min <= max) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                57,
                c"min <= max".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<39>(Ptr::new(rt::literal(b"min must be less than or equal to max!\0"))),
            );
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if self.min < 0 && self.max >= 0 {
            self.m().largest_mutable_bit_negative = bit_width_i32(!(min as i32));
            self.m().largest_mutable_bit_positive = bit_width_i8(max);
        } else if self.min >= 0 {
            self.m().largest_mutable_bit_positive = bit_width_i32((min ^ max) as i32);
        } else if self.max < 0 {
            self.m().largest_mutable_bit_negative = bit_width_i32((min ^ max) as i32);
        }
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> i8 {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        rt::scoped!(vector<i8, allocator<i8>>, special = vector::from_initializer_list(initializer_list::of(&[self.min, self.max])));
        copy_if(
            begin_array::<i8, 4>(DEFAULT_SPECIALS_I8.p()),
            end_array::<i8, 4>(DEFAULT_SPECIALS_I8.p()),
            back_inserter(special.p()),
            move |val: i8| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                self.min < val && val < self.max
            },
        );
        choose_one_or_i8(special.p(), prng, {
            let prng = prng.p();
            move || uniform_tag(INTERVAL_CLOSED_CLOSED, prng, self.min, self.max)
        })
    }

    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<i8>, mut prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) {
        if self.min == self.max {
            *val.m() = self.min;
            return;
        }
        self.permanent_dict_candidate.assign(NULLOPT);
        if *val < self.min || *val > self.max {
            *val.m() = self.init(prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i8 = if self.max <= 0 {
                self.max
            } else if self.min >= 0 {
                self.min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val.m() = shrink_towards_i8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(prng.p(), 0.25) {
                if prev >= 0 {
                    random_bit_flip_i8(prng, val, self.largest_mutable_bit_positive);
                } else {
                    random_bit_flip_i8(prng, val, self.largest_mutable_bit_negative);
                }
                if self.max < *val || *val < self.min {
                    *val.m() = uniform_tag(INTERVAL_CLOSED_CLOSED, prng.p(), self.min, self.max);
                }
            } else {
                random_walk_or_uniform_or_dict_i8(
                    prng,
                    val,
                    self.min,
                    self.max,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<i8>) {
        if self.min <= *corpus_value && *corpus_value <= self.max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c"The value ".p())),
        );
        print_value_i8_in_range_impl(
            self.p(),
            *corpus_value,
            FormatRawSink::new(error_message.p()),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c" is not InRange(".p())),
        );
        print_value_i8_in_range_impl(self.p(), self.min, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())),
        );
        print_value_i8_in_range_impl(self.p(), self.max, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(FormatRawSink::new(error_message.p()), Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
        invalid_argument_error(
            ret,
            error_message.to_basic_string_view(),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".p(),
            ),
        );
    }
}

impl InRangeImpl<i32> {
    #[inline]
    pub unsafe fn construct(&self, min: i32, max: i32) {
        *self.p().cast::<DomainBaseI32InRangeImpl>().m() = DomainBaseI32InRangeImpl::new();
        self.m().min = min;
        self.m().max = max;
        self.m().largest_mutable_bit_positive = 0;
        self.m().largest_mutable_bit_negative = 0;
        self.m().temporary_dict = IntegerDictionary::<i32>::new();
        self.m().permanent_dict = IntegerDictionary::<i32>::new();
        self.m().permanent_dict_candidate = optional_2::<i32>::from_nullopt_t(NULLOPT);
        if !(min <= max) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                57,
                c"min <= max".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<39>(Ptr::new(rt::literal(b"min must be less than or equal to max!\0"))),
            );
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if self.min < 0 && self.max >= 0 {
            self.m().largest_mutable_bit_negative = bit_width_i32(!min);
            self.m().largest_mutable_bit_positive = bit_width_i32(max);
        } else if self.min >= 0 {
            self.m().largest_mutable_bit_positive = bit_width_i32(min ^ max);
        } else if self.max < 0 {
            self.m().largest_mutable_bit_negative = bit_width_i32(min ^ max);
        }
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> i32 {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        rt::scoped!(vector<i32, allocator<i32>>, special = vector::from_initializer_list(initializer_list::of(&[self.min, self.max])));
        copy_if(
            begin_array::<i32, 4>(DEFAULT_SPECIALS_I32.p()),
            end_array::<i32, 4>(DEFAULT_SPECIALS_I32.p()),
            back_inserter(special.p()),
            move |val: i32| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                self.min < val && val < self.max
            },
        );
        choose_one_or_i32_vector(special.p(), prng, {
            let prng = prng.p();
            move || uniform_tag(INTERVAL_CLOSED_CLOSED, prng, self.min, self.max)
        })
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<i32>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.min == self.max {
            *val.m() = self.min;
            return;
        }
        self.permanent_dict_candidate.assign(NULLOPT);
        if *val < self.min || *val > self.max {
            *val.m() = self.init(prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i32 = if self.max <= 0 {
                self.max
            } else if self.min >= 0 {
                self.min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val.m() = shrink_towards_i32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(prng.p(), 0.25) {
                if prev >= 0 {
                    random_bit_flip_i32(prng, val, self.largest_mutable_bit_positive);
                } else {
                    random_bit_flip_i32(prng, val, self.largest_mutable_bit_negative);
                }
                if self.max < *val || *val < self.min {
                    *val.m() = uniform_tag(INTERVAL_CLOSED_CLOSED, prng.p(), self.min, self.max);
                }
            } else {
                random_walk_or_uniform_or_dict_i32(
                    prng,
                    val,
                    self.min,
                    self.max,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<i32>) {
        if self.min <= *corpus_value && *corpus_value <= self.max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c"The value ".p())),
        );
        print_value_in_range_impl(
            self.p(),
            *corpus_value,
            FormatRawSink::new(error_message.p()),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c" is not InRange(".p())),
        );
        print_value_in_range_impl(self.p(), self.min, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())),
        );
        print_value_in_range_impl(self.p(), self.max, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(FormatRawSink::new(error_message.p()), Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
        invalid_argument_error(
            ret,
            error_message.to_basic_string_view(),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".p(),
            ),
        );
    }
}

impl InRangeImpl<u8> {
    #[inline]
    pub unsafe fn construct(&self, min: u8, max: u8) {
        *self.p().cast::<DomainBaseU8InRangeImpl>().m() = DomainBaseU8InRangeImpl::new();
        self.m().min = min;
        self.m().max = max;
        self.m().largest_mutable_bit_positive = 0;
        self.m().largest_mutable_bit_negative = 0;
        self.m().temporary_dict = IntegerDictionary::<u8>::new();
        self.m().permanent_dict = IntegerDictionary::<u8>::new();
        self.m().permanent_dict_candidate = optional_2::<u8>::from_nullopt_t(NULLOPT);
        if !(min <= max) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                57,
                c"min <= max".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<39>(Ptr::new(rt::literal(b"min must be less than or equal to max!\0"))),
            );
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        self.m().largest_mutable_bit_positive = bit_width_i32((min ^ max) as i32);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> u8 {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        rt::scoped!(vector<u8, allocator<u8>>, special = vector::from_initializer_list(initializer_list::of(&[self.min, self.max])));
        copy_if(
            begin_array::<u8, 4>(DEFAULT_SPECIALS_U8.p()),
            end_array::<u8, 4>(DEFAULT_SPECIALS_U8.p()),
            back_inserter(special.p()),
            move |val: u8| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                self.min < val && val < self.max
            },
        );
        choose_one_or_u8(special.p(), prng, {
            let prng = prng.p();
            move || uniform_tag::<_, _, uniform_int_distribution<u8>>(INTERVAL_CLOSED_CLOSED, prng, self.min, self.max)
        })
    }

    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<u8>, mut prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) {
        if self.min == self.max {
            *val.m() = self.min;
            return;
        }
        self.permanent_dict_candidate.assign(NULLOPT);
        if *val < self.min || *val > self.max {
            *val.m() = self.init(prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u8 = if self.max <= 0 {
                self.max
            } else if self.min >= 0 {
                self.min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val.m() = shrink_towards_u8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_u8(prng, val, self.largest_mutable_bit_positive);
                if self.max < *val || *val < self.min {
                    *val.m() = uniform_tag::<_, _, uniform_int_distribution<u8>>(
                        INTERVAL_CLOSED_CLOSED,
                        prng.p(),
                        self.min,
                        self.max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_u8(
                    prng,
                    val,
                    self.min,
                    self.max,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<u8>) {
        if self.min <= *corpus_value && *corpus_value <= self.max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c"The value ".p())),
        );
        print_value_in_range_impl(
            self.p(),
            *corpus_value,
            FormatRawSink::new(error_message.p()),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c" is not InRange(".p())),
        );
        print_value_in_range_impl(self.p(), self.min, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())),
        );
        print_value_in_range_impl(self.p(), self.max, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(FormatRawSink::new(error_message.p()), Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
        invalid_argument_error(
            ret,
            error_message.to_basic_string_view(),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".p(),
            ),
        );
    }
}

impl InRangeImpl<u32> {
    #[inline]
    pub unsafe fn construct(&self, min: u32, max: u32) {
        *self.p().cast::<DomainBaseU32InRangeImpl>().m() = DomainBaseU32InRangeImpl::new();
        self.m().min = min;
        self.m().max = max;
        self.m().largest_mutable_bit_positive = 0;
        self.m().largest_mutable_bit_negative = 0;
        self.m().temporary_dict = IntegerDictionary::<u32>::new();
        self.m().permanent_dict = IntegerDictionary::<u32>::new();
        self.m().permanent_dict_candidate = optional_2::<u32>::from_nullopt_t(NULLOPT);
        if !(min <= max) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                57,
                c"min <= max".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<39>(Ptr::new(rt::literal(b"min must be less than or equal to max!\0"))),
            );
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        self.m().largest_mutable_bit_positive = bit_width_u32(min ^ max);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> u32 {
        let seed = self.maybe_get_random_seed_bit_gen_ref_3(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        rt::scoped!(vector<u32, allocator<u32>>, special = vector::from_initializer_list(initializer_list::of(&[self.min, self.max])));
        copy_if(
            begin_array::<u32, 4>(DEFAULT_SPECIALS_U32.p()),
            end_array::<u32, 4>(DEFAULT_SPECIALS_U32.p()),
            back_inserter(special.p()),
            move |val: u32| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                self.min < val && val < self.max
            },
        );
        choose_one_or_u32_vector(special.p(), prng, {
            let prng = prng.p();
            move || uniform_tag::<_, _, uniform_int_distribution<u32>>(INTERVAL_CLOSED_CLOSED, prng, self.min, self.max)
        })
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<u32>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        if self.min == self.max {
            *val.m() = self.min;
            return;
        }
        self.permanent_dict_candidate.assign(NULLOPT);
        if *val < self.min || *val > self.max {
            *val.m() = self.init(prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u32 = if self.max <= 0 {
                self.max
            } else if self.min >= 0 {
                self.min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val.m() = shrink_towards_u32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(prng.p(), 0.25) {
                random_bit_flip_u32(prng, val, self.largest_mutable_bit_positive);
                if self.max < *val || *val < self.min {
                    *val.m() = uniform_tag::<_, _, uniform_int_distribution<u32>>(
                        INTERVAL_CLOSED_CLOSED,
                        prng.p(),
                        self.min,
                        self.max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_u32(
                    prng,
                    val,
                    self.min,
                    self.max,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<u32>) {
        if self.min <= *corpus_value && *corpus_value <= self.max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c"The value ".p())),
        );
        print_value_in_range_impl(
            self.p(),
            *corpus_value,
            FormatRawSink::new(error_message.p()),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c" is not InRange(".p())),
        );
        print_value_in_range_impl(self.p(), self.min, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(
            FormatRawSink::new(error_message.p()),
            Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())),
        );
        print_value_in_range_impl(self.p(), self.max, FormatRawSink::new(error_message.p()), PrintMode::SourceCode);
        format_format_raw_sink(FormatRawSink::new(error_message.p()), Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
        invalid_argument_error(
            ret,
            error_message.to_basic_string_view(),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".p(),
            ),
        );
    }
}

pub static DEFAULT_SPECIALS_U8: rt::Const<array<u8, 4>> = rt::Const::new(array::<u8, 4> { __elems: [0, 1, 255, 127] });

pub static DEFAULT_SPECIALS_I8: rt::Const<array<i8, 4>> = rt::Const::new(array::<i8, 4> { __elems: [0, 1, -1, 127] });

pub static DEFAULT_SPECIALS_I32: rt::Const<array<i32, 4>> =
    rt::Const::new(array::<i32, 4> { __elems: [0, 1, -1, i32::MAX] });

pub static DEFAULT_SPECIALS_U32: rt::Const<array<u32, 4>> =
    rt::Const::new(array::<u32, 4> { __elems: [0, 1, u32::MAX, 0x7fffffff] });

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<T: Copy> rt::Destroy for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<T>) { InRangeImpl::<T>::destroy(&*this) }
}

rt::forward!(InRangeImpl<i8> as ConstructWithMin<i8>: construct(&self, min: i8, max: i8) = Self::construct);
rt::forward!(InRangeImpl<i32> as ConstructWithMin<i32>: construct(&self, min: i32, max: i32) = Self::construct);
rt::forward!(InRangeImpl<u8> as ConstructWithMin<u8>: construct(&self, min: u8, max: u8) = Self::construct);
rt::forward!(InRangeImpl<u32> as ConstructWithMin<u32>: construct(&self, min: u32, max: u32) = Self::construct);
rt::forward!(InRangeImpl<i8> as Init_2<i8>: init(&self, prng: BitGenRef) -> i8 = Self::init);
rt::forward!(InRangeImpl<i32> as Init_2<i32>: init(&self, prng: BitGenRef) -> i32 = Self::init);
rt::forward!(InRangeImpl<u8> as Init_2<u8>: init(&self, prng: BitGenRef) -> u8 = Self::init);
rt::forward!(InRangeImpl<u32> as Init_2<u32>: init(&self, prng: BitGenRef) -> u32 = Self::init);
rt::forward!(InRangeImpl<i8> as MutateI8_2<i8>: mutate(&self, val: Ptr<i8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(InRangeImpl<i32> as MutateI8_2<i32>: mutate(&self, val: Ptr<i32>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(InRangeImpl<u8> as MutateI8_2<u8>: mutate(&self, val: Ptr<u8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(InRangeImpl<u32> as MutateI8_2<u32>: mutate(&self, val: Ptr<u32>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(InRangeImpl<i8> as ValidateCorpusValueI8<i8>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<i8>) = Self::validate_corpus_value);
rt::forward!(InRangeImpl<i32> as ValidateCorpusValueI8<i32>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<i32>) = Self::validate_corpus_value);
rt::forward!(InRangeImpl<u8> as ValidateCorpusValueI8<u8>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<u8>) = Self::validate_corpus_value);
rt::forward!(InRangeImpl<u32> as ValidateCorpusValueI8<u32>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<u32>) = Self::validate_corpus_value);

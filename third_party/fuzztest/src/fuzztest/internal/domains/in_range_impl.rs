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
use crate::include::v8_maybe;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_tag};
use crate::lib::absl::random::internal::uniform_helper::IntervalClosedClosedTag;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::array::array;
use crate::lib::functional::{Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter, begin_2, end_2};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_format_raw_sink;
use crate::test_::unittests::copies::lib::algorithm::{copy_if_i32, copy_if_i8, copy_if_u32, copy_if_u8};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructWithMin;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Init, Mutate, UpdateMemoryDictionary, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseI32InRangeImpl, DomainBaseI8InRangeImpl, DomainBaseU32InRangeImpl, DomainBaseU8InRangeImpl,
    GetRandomCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    bit_width_i32, bit_width_i8, bit_width_u32, choose_one_or_i32_vector, choose_one_or_i8, choose_one_or_u32_vector,
    choose_one_or_u8, random_bit_flip_i32, random_bit_flip_i8, random_bit_flip_u32, random_bit_flip_u8,
    random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8, random_walk_or_uniform_or_dict_u32,
    random_walk_or_uniform_or_dict_u8, shrink_towards_i32, shrink_towards_i8, shrink_towards_u32, shrink_towards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{GetPrinter, PrintMode, print_value, print_value_4};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    GetMatchingIntegerDictionaryEntries, IntegerDictionary, TableOfRecentCompares, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::IntegralPrinter;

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
    pub permanent_dict_candidate: optional<T>,
}

impl<T: Copy> InRangeImpl<T> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        *(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>) = DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base_6(other as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>);
        (*this).min = (*other).min;
        (*this).max = (*other).max;
        (*this).largest_mutable_bit_positive = (*other).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*other).largest_mutable_bit_negative;
        (*this).temporary_dict = IntegerDictionary::<T>::new_copy_2(&raw const (*other).temporary_dict);
        (*this).permanent_dict = IntegerDictionary::<T>::new_copy_2(&raw const (*other).permanent_dict);
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        *(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>) =
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                other as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            );
        (*this).min = (*other).min;
        (*this).max = (*other).max;
        (*this).largest_mutable_bit_positive = (*other).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*other).largest_mutable_bit_negative;
        (*this).temporary_dict = IntegerDictionary::<T>::new_move(&raw mut (*other).temporary_dict);
        (*this).permanent_dict = IntegerDictionary::<T>::new_move(&raw mut (*other).permanent_dict);
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        IntegerDictionary::<T>::destroy(&raw mut (*this).permanent_dict);
        IntegerDictionary::<T>::destroy(&raw mut (*this).temporary_dict);
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::destroy(
            this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy_2(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        *(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>) = DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_copy_domain_base_2(other as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>);
        (*this).min = (*other).min;
        (*this).max = (*other).max;
        (*this).largest_mutable_bit_positive = (*other).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*other).largest_mutable_bit_negative;
        (*this).temporary_dict = IntegerDictionary::<T>::new_copy(&raw const (*other).temporary_dict);
        (*this).permanent_dict = IntegerDictionary::<T>::new_copy(&raw const (*other).permanent_dict);
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T
    where
        Self: Init<T>,
    {
        <Self as Init<T>>::init(this, prng)
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, val: *const T, cmp_tables: *const TablesOfRecentCompares)
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        TableOfRecentCompares<u8, 4096>: GetMatchingIntegerDictionaryEntries<T>,
    {
        if !cmp_tables.is_null() {
            IntegerDictionary::<T>::match_entries_from_table_of_recent_compares::<u8, 4096, 1>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                (*this).min,
                (*this).max,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<T>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<T>::add_entry_2(
                    &raw mut (*this).permanent_dict,
                    *optional::<T>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<T>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_2(this: *mut Self, val: *const T, cmp_tables: *const TablesOfRecentCompares)
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        TableOfRecentCompares<u32, 1024>: GetMatchingIntegerDictionaryEntries<T>,
    {
        if !cmp_tables.is_null() {
            IntegerDictionary::<T>::match_entries_from_table_of_recent_compares::<u32, 1024, 4>(
                &raw mut (*this).temporary_dict,
                *val,
                cmp_tables,
                (*this).min,
                (*this).max,
            );
            if (*this).permanent_dict_candidate.base.base.base.base.base.has_value()
                && IntegerDictionary::<T>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                IntegerDictionary::<T>::add_entry(
                    &raw mut (*this).permanent_dict,
                    *optional::<T>::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional::<T>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }
}

rt::forward!(InRangeImpl<i8> as ConstructMove<*const InRangeImpl<i8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(InRangeImpl<u8> as ConstructMove<*const InRangeImpl<u8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

impl<T: Copy> ConstructMove<*mut InRangeImpl<T>, 0, (), (), (), (), (), (), (), (), (), ()> for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) { InRangeImpl::<T>::construct_move(this, other) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InRangeImpl::<T>::destroy(this) }
}

rt::forward!(InRangeImpl<i32> as ConstructMove<*const InRangeImpl<i32>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);
rt::forward!(InRangeImpl<u32> as ConstructMove<*const InRangeImpl<u32>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);

impl InRangeImpl<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, min: i8, max: i8) {
        *(this as *mut DomainBaseI8InRangeImpl) = DomainBaseI8InRangeImpl::new();
        (*this).min = min;
        (*this).max = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict = IntegerDictionary::<i8>::new();
        (*this).permanent_dict = IntegerDictionary::<i8>::new();
        (*this).permanent_dict_candidate = optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        {
            rt::temp!(t, LogMessageFatal);
            if !(min <= max) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if (*this).min < 0 && (*this).max >= 0 {
            (*this).largest_mutable_bit_negative = bit_width_i32(!(min as i32));
            (*this).largest_mutable_bit_positive = bit_width_i8(max);
        } else if (*this).min >= 0 {
            (*this).largest_mutable_bit_positive = bit_width_i32((min ^ max) as i32);
        } else if (*this).max < 0 {
            (*this).largest_mutable_bit_negative = bit_width_i32((min ^ max) as i32);
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> i8 {
        let mut seed =
            DomainBaseI8InRangeImpl::maybe_get_random_seed_bit_gen_ref_3(this as *mut DomainBaseI8InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<i8>::deref_mut(&raw mut seed);
        }
        rt::scoped!(vector<i8, allocator<i8>>, special = vector::<i8, allocator<i8>>::from_initializer_list_initializer_list(initializer_list::of(&[(*this).min, (*this).max])));
        copy_if_i8(
            begin_2::<array<i8, 4>, __wrap_iter<*const i8>>(DEFAULT_SPECIALS_I8.p()),
            end_2::<array<i8, 4>, __wrap_iter<*const i8>>(DEFAULT_SPECIALS_I8.p()),
            back_inserter::<vector<i8, allocator<i8>>>(&raw mut special),
            move |val: i8| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                (*this).min < val && val < (*this).max
            },
        );
        choose_one_or_i8(&raw const special, prng, {
            let prng = &raw mut prng;
            move || {
                uniform_tag::<IntervalClosedClosedTag, i8, uniform_int_distribution<i8, u8>>(
                    INTERVAL_CLOSED_CLOSED,
                    prng,
                    (*this).min,
                    (*this).max,
                )
            }
        })
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min == (*this).max {
            *val = (*this).min;
            return;
        }
        optional::<i8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if *val < (*this).min || *val > (*this).max {
            *val = Self::init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i8 = if (*this).max <= 0 {
                (*this).max
            } else if (*this).min >= 0 {
                (*this).min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = shrink_towards_i8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(&raw mut prng, 0.25) {
                if prev >= 0 {
                    random_bit_flip_i8(prng, val, (*this).largest_mutable_bit_positive);
                } else {
                    random_bit_flip_i8(prng, val, (*this).largest_mutable_bit_negative);
                }
                if (*this).max < *val || *val < (*this).min {
                    *val = uniform_tag::<IntervalClosedClosedTag, i8, uniform_int_distribution<i8, u8>>(
                        INTERVAL_CLOSED_CLOSED,
                        &raw mut prng,
                        (*this).min,
                        (*this).max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_i8(
                    prng,
                    val,
                    (*this).min,
                    (*this).max,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i8) {
        if (*this).min <= *corpus_value && *corpus_value <= (*this).max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c"The value ".as_ptr()),
        );
        print_value_4::<InRangeImpl<i8>, i8, IntegralPrinter, vector<i8, allocator<i8>>>(
            this,
            *corpus_value,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c" is not InRange(".as_ptr()),
        );
        print_value_4::<InRangeImpl<i8>, i8, IntegralPrinter, vector<i8, allocator<i8>>>(
            this,
            (*this).min,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c", ".as_ptr()),
        );
        print_value_4::<InRangeImpl<i8>, i8, IntegralPrinter, vector<i8, allocator<i8>>>(
            this,
            (*this).max,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, min: i32, max: i32) {
        *(this as *mut DomainBaseI32InRangeImpl) = DomainBaseI32InRangeImpl::new();
        (*this).min = min;
        (*this).max = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict = IntegerDictionary::<i32>::new();
        (*this).permanent_dict = IntegerDictionary::<i32>::new();
        (*this).permanent_dict_candidate = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        {
            rt::temp!(t, LogMessageFatal);
            if !(min <= max) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if (*this).min < 0 && (*this).max >= 0 {
            (*this).largest_mutable_bit_negative = bit_width_i32(!min);
            (*this).largest_mutable_bit_positive = bit_width_i32(max);
        } else if (*this).min >= 0 {
            (*this).largest_mutable_bit_positive = bit_width_i32(min ^ max);
        } else if (*this).max < 0 {
            (*this).largest_mutable_bit_negative = bit_width_i32(min ^ max);
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> i32 {
        let mut seed =
            DomainBaseI32InRangeImpl::maybe_get_random_seed_bit_gen_ref_3(this as *mut DomainBaseI32InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<i32>::deref_mut(&raw mut seed);
        }
        rt::scoped!(vector<i32, allocator<i32>>, special = vector::<i32, allocator<i32>>::from_initializer_list(initializer_list::of(&[(*this).min, (*this).max])));
        copy_if_i32(
            begin_2::<array<i32, 4>, __wrap_iter<*const i32>>(DEFAULT_SPECIALS_I32.p()),
            end_2::<array<i32, 4>, __wrap_iter<*const i32>>(DEFAULT_SPECIALS_I32.p()),
            back_inserter::<vector<i32, allocator<i32>>>(&raw mut special),
            move |val: i32| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                (*this).min < val && val < (*this).max
            },
        );
        choose_one_or_i32_vector(&raw const special, prng, {
            let prng = &raw mut prng;
            move || {
                uniform_tag::<IntervalClosedClosedTag, i32, uniform_int_distribution<i32, u32>>(
                    INTERVAL_CLOSED_CLOSED,
                    prng,
                    (*this).min,
                    (*this).max,
                )
            }
        })
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut i32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min == (*this).max {
            *val = (*this).min;
            return;
        }
        optional::<i32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if *val < (*this).min || *val > (*this).max {
            *val = Self::init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i32 = if (*this).max <= 0 {
                (*this).max
            } else if (*this).min >= 0 {
                (*this).min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = shrink_towards_i32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(&raw mut prng, 0.25) {
                if prev >= 0 {
                    random_bit_flip_i32(prng, val, (*this).largest_mutable_bit_positive);
                } else {
                    random_bit_flip_i32(prng, val, (*this).largest_mutable_bit_negative);
                }
                if (*this).max < *val || *val < (*this).min {
                    *val = uniform_tag::<IntervalClosedClosedTag, i32, uniform_int_distribution<i32, u32>>(
                        INTERVAL_CLOSED_CLOSED,
                        &raw mut prng,
                        (*this).min,
                        (*this).max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_i32(
                    prng,
                    val,
                    (*this).min,
                    (*this).max,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i32) {
        if (*this).min <= *corpus_value && *corpus_value <= (*this).max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c"The value ".as_ptr()),
        );
        print_value::<InRangeImpl<i32>, i32>(
            this,
            *corpus_value,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c" is not InRange(".as_ptr()),
        );
        print_value::<InRangeImpl<i32>, i32>(
            this,
            (*this).min,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c", ".as_ptr()),
        );
        print_value::<InRangeImpl<i32>, i32>(
            this,
            (*this).max,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, min: u8, max: u8) {
        *(this as *mut DomainBaseU8InRangeImpl) = DomainBaseU8InRangeImpl::new();
        (*this).min = min;
        (*this).max = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict = IntegerDictionary::<u8>::new();
        (*this).permanent_dict = IntegerDictionary::<u8>::new();
        (*this).permanent_dict_candidate = optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        {
            rt::temp!(t, LogMessageFatal);
            if !(min <= max) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        (*this).largest_mutable_bit_positive = bit_width_i32((min ^ max) as i32);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> u8 {
        let mut seed =
            DomainBaseU8InRangeImpl::maybe_get_random_seed_bit_gen_ref_3(this as *mut DomainBaseU8InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<u8>::deref_mut(&raw mut seed);
        }
        rt::scoped!(vector<u8, allocator<u8>>, special = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::of(&[(*this).min, (*this).max])));
        copy_if_u8(
            begin_2::<array<u8, 4>, __wrap_iter<*const u8>>(DEFAULT_SPECIALS_U8.p()),
            end_2::<array<u8, 4>, __wrap_iter<*const u8>>(DEFAULT_SPECIALS_U8.p()),
            back_inserter::<vector<u8, allocator<u8>>>(&raw mut special),
            move |val: u8| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                (*this).min < val && val < (*this).max
            },
        );
        choose_one_or_u8(&raw const special, prng, {
            let prng = &raw mut prng;
            move || {
                uniform_tag::<IntervalClosedClosedTag, u8, uniform_int_distribution<u8>>(
                    INTERVAL_CLOSED_CLOSED,
                    prng,
                    (*this).min,
                    (*this).max,
                )
            }
        })
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min == (*this).max {
            *val = (*this).min;
            return;
        }
        optional::<u8>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if *val < (*this).min || *val > (*this).max {
            *val = Self::init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u8 = if (*this).max <= 0 {
                (*this).max
            } else if (*this).min >= 0 {
                (*this).min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = shrink_towards_u8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_u8(prng, val, (*this).largest_mutable_bit_positive);
                if (*this).max < *val || *val < (*this).min {
                    *val = uniform_tag::<IntervalClosedClosedTag, u8, uniform_int_distribution<u8>>(
                        INTERVAL_CLOSED_CLOSED,
                        &raw mut prng,
                        (*this).min,
                        (*this).max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_u8(
                    prng,
                    val,
                    (*this).min,
                    (*this).max,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u8) {
        if (*this).min <= *corpus_value && *corpus_value <= (*this).max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c"The value ".as_ptr()),
        );
        print_value::<InRangeImpl<u8>, u8>(
            this,
            *corpus_value,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c" is not InRange(".as_ptr()),
        );
        print_value::<InRangeImpl<u8>, u8>(
            this,
            (*this).min,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c", ".as_ptr()),
        );
        print_value::<InRangeImpl<u8>, u8>(
            this,
            (*this).max,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, min: u32, max: u32) {
        *(this as *mut DomainBaseU32InRangeImpl) = DomainBaseU32InRangeImpl::new();
        (*this).min = min;
        (*this).max = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict = IntegerDictionary::<u32>::new();
        (*this).permanent_dict = IntegerDictionary::<u32>::new();
        (*this).permanent_dict_candidate = optional::<u32>::from_nullopt_t_u32(NULLOPT);
        {
            rt::temp!(t, LogMessageFatal);
            if !(min <= max) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min and max, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        (*this).largest_mutable_bit_positive = bit_width_u32(min ^ max);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> u32 {
        let mut seed =
            DomainBaseU32InRangeImpl::maybe_get_random_seed_bit_gen_ref_3(this as *mut DomainBaseU32InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<u32>::deref_mut(&raw mut seed);
        }
        rt::scoped!(vector<u32, allocator<u32>>, special = vector::<u32, allocator<u32>>::from_initializer_list(initializer_list::of(&[(*this).min, (*this).max])));
        copy_if_u32(
            begin_2::<array<u32, 4>, __wrap_iter<*const u32>>(DEFAULT_SPECIALS_U32.p()),
            end_2::<array<u32, 4>, __wrap_iter<*const u32>>(DEFAULT_SPECIALS_U32.p()),
            back_inserter::<vector<u32, allocator<u32>>>(&raw mut special),
            move |val: u32| -> bool {
                // Strict inequality so we don't double-count the endpoints.
                (*this).min < val && val < (*this).max
            },
        );
        choose_one_or_u32_vector(&raw const special, prng, {
            let prng = &raw mut prng;
            move || {
                uniform_tag::<IntervalClosedClosedTag, u32, uniform_int_distribution<u32>>(
                    INTERVAL_CLOSED_CLOSED,
                    prng,
                    (*this).min,
                    (*this).max,
                )
            }
        })
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut u32,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min == (*this).max {
            *val = (*this).min;
            return;
        }
        optional::<u32>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if *val < (*this).min || *val > (*this).max {
            *val = Self::init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u32 = if (*this).max <= 0 {
                (*this).max
            } else if (*this).min >= 0 {
                (*this).min
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = shrink_towards_u32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if bernoulli(&raw mut prng, 0.25) {
                random_bit_flip_u32(prng, val, (*this).largest_mutable_bit_positive);
                if (*this).max < *val || *val < (*this).min {
                    *val = uniform_tag::<IntervalClosedClosedTag, u32, uniform_int_distribution<u32>>(
                        INTERVAL_CLOSED_CLOSED,
                        &raw mut prng,
                        (*this).min,
                        (*this).max,
                    );
                }
            } else {
                random_walk_or_uniform_or_dict_u32(
                    prng,
                    val,
                    (*this).min,
                    (*this).max,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict,
                    &raw const (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u32) {
        if (*this).min <= *corpus_value && *corpus_value <= (*this).max {
            ok_status(ret);
            return;
        }
        // We cannot just absl::str_cat() the error message, because it doesn't
        // accept some types (like char).
        rt::scoped!(string, error_message = string::new());
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c"The value ".as_ptr()),
        );
        print_value::<InRangeImpl<u32>, u32>(
            this,
            *corpus_value,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c" is not InRange(".as_ptr()),
        );
        print_value::<InRangeImpl<u32>, u32>(
            this,
            (*this).min,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c", ".as_ptr()),
        );
        print_value::<InRangeImpl<u32>, u32>(
            this,
            (*this).max,
            FormatRawSink::new::<string>(&raw mut error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<string>(&raw mut error_message),
            &FormatSpecTemplate0::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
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
    unsafe fn destroy(this: *mut InRangeImpl<T>) { InRangeImpl::<T>::destroy(this) }
}

rt::forward!(InRangeImpl<i8> as ConstructWithMin<i8>: construct(this: *mut Self, min: i8, max: i8) = InRangeImpl::<i8>::construct);
rt::forward!(InRangeImpl<i32> as ConstructWithMin<i32>: construct(this: *mut Self, min: i32, max: i32) = InRangeImpl::<i32>::construct);
rt::forward!(InRangeImpl<u8> as ConstructWithMin<u8>: construct(this: *mut Self, min: u8, max: u8) = InRangeImpl::<u8>::construct);
rt::forward!(InRangeImpl<u32> as ConstructWithMin<u32>: construct(this: *mut Self, min: u32, max: u32) = InRangeImpl::<u32>::construct);
rt::forward!(InRangeImpl<i8> as Init<i8>: init(this: *mut Self, prng: BitGenRef) -> i8 = InRangeImpl::<i8>::init);
rt::forward!(InRangeImpl<i32> as Init<i32>: init(this: *mut Self, prng: BitGenRef) -> i32 = InRangeImpl::<i32>::init);
rt::forward!(InRangeImpl<u8> as Init<u8>: init(this: *mut Self, prng: BitGenRef) -> u8 = InRangeImpl::<u8>::init);
rt::forward!(InRangeImpl<u32> as Init<u32>: init(this: *mut Self, prng: BitGenRef) -> u32 = InRangeImpl::<u32>::init);
rt::forward!(InRangeImpl<i8> as Mutate<i8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut i8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = InRangeImpl::<i8>::mutate);
rt::forward!(InRangeImpl<i32> as Mutate<i32, (), (), (), (), false>: mutate(this: *mut Self, val: *mut i32, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = InRangeImpl::<i32>::mutate);
rt::forward!(InRangeImpl<u8> as Mutate<u8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut u8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = InRangeImpl::<u8>::mutate);

impl<T: Copy> GetRandomCorpusValue<T> for InRangeImpl<T>
where
    Self: Init<T>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T {
        InRangeImpl::<T>::get_random_corpus_value(this, prng)
    }
}

rt::forward!(InRangeImpl<i8> as ValidateCorpusValue<i8, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i8) = InRangeImpl::<i8>::validate_corpus_value);
rt::forward!(InRangeImpl<i32> as ValidateCorpusValue<i32, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i32) = InRangeImpl::<i32>::validate_corpus_value);
rt::forward!(InRangeImpl<u8> as ValidateCorpusValue<u8, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u8) = InRangeImpl::<u8>::validate_corpus_value);
rt::forward!(InRangeImpl<u32> as ValidateCorpusValue<u32, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u32) = InRangeImpl::<u32>::validate_corpus_value);

impl<T: Copy> GetPrinter<IntegralPrinter> for InRangeImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> IntegralPrinter { InRangeImpl::<T>::get_printer(this) }
}

impl<T: Copy> UpdateMemoryDictionary<T, (), ()> for InRangeImpl<T>
where
    vector<T, allocator<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    TableOfRecentCompares<u32, 1024>: GetMatchingIntegerDictionaryEntries<T>,
{
    #[inline(always)]
    unsafe fn update_memory_dictionary(this: *mut Self, val: *const T, cmp_tables: *const TablesOfRecentCompares) {
        InRangeImpl::<T>::update_memory_dictionary_2(this, val, cmp_tables)
    }
}

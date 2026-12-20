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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{INTERVAL_CLOSED_CLOSED, bernoulli, uniform_tag};
use crate::lib::absl::random::internal::distribution_caller::{DistributionCaller, Impl};
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IsUniformRangeValid, UniformDistributionWrapper,
};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_format::FormatRawSink;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::copy_if;
use crate::lib::array::array;
use crate::lib::functional::{Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter, begin_2, end_2};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorI32Allocator, VectorI8Allocator, VectorU32Allocator, VectorWasmType, vector};
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_format_raw_sink;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::Mutate;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Init, UpdateMemoryDictionary, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{GetPrinter, GetRandomCorpusValue};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseI32InRangeImpl, DomainBaseI8InRangeImpl, DomainBaseU32InRangeImpl, DomainBaseU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    bit_width_i32, bit_width_i8, bit_width_u32, choose_one_or, random_bit_flip_i32, random_bit_flip_i8,
    random_bit_flip_u32, random_bit_flip_u8, random_walk_or_uniform_or_dict_i32, random_walk_or_uniform_or_dict_i8,
    random_walk_or_uniform_or_dict_u32, random_walk_or_uniform_or_dict_u8, shrink_towards_i32, shrink_towards_i8,
    shrink_towards_u32, shrink_towards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{PrintMode, print_value_2, print_value_3};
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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<T, allocator<T>>:
            ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::construct_copy(
            this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            p1 as *const DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
        );
        (*this).min = (*p1).min;
        (*this).max = (*p1).max;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        IntegerDictionary::<T>::construct_copy(&raw mut (*this).temporary_dict, &raw const (*p1).temporary_dict);
        IntegerDictionary::<T>::construct_copy(&raw mut (*this).permanent_dict, &raw const (*p1).permanent_dict);
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        *(this as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>) =
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::new_move(
                p1 as *mut DomainBase<Self, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            );
        (*this).min = (*p1).min;
        (*this).max = (*p1).max;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict = IntegerDictionary::<T>::new_move(&raw mut (*p1).temporary_dict);
        (*this).permanent_dict = IntegerDictionary::<T>::new_move(&raw mut (*p1).permanent_dict);
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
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

impl<T: Copy> ConstructCopy<*const InRangeImpl<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for InRangeImpl<T>
where
    vector<T, allocator<T>>:
        ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { InRangeImpl::<T>::construct_copy(this, p1) }
}

impl<T: Copy> ConstructCopy<*mut InRangeImpl<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { InRangeImpl::<T>::construct_move(this, p1) }
}

impl<T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InRangeImpl::<T>::destroy(this) }
}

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
            DomainBaseI8InRangeImpl::maybe_get_random_seed_bit_gen_ref_8(this as *mut DomainBaseI8InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<i8>::deref_mut(&raw mut seed);
        }
        rt::object!(
            special = VectorI8Allocator::construct_from_initializer_list_initializer_list_2(initializer_list::<i8> {
                __begin: &[(*this).min, (*this).max] as *const [i8; 2] as *const i8,
                __size: 2
            })
        );
        copy_if::<__wrap_iter<*const i8>, back_insert_iterator<VectorI8Allocator>, InRangeImplInitClosure<i8>>(
            begin_2::<array<i8, 4>, __wrap_iter<*const i8>>(DEFAULT_SPECIALS_I8.p()),
            end_2::<array<i8, 4>, __wrap_iter<*const i8>>(DEFAULT_SPECIALS_I8.p()),
            back_inserter::<VectorI8Allocator>(special),
            InRangeImplInitClosure::<i8> { this_: this },
        );
        choose_one_or::<VectorI8Allocator, InRangeImplInitClosure_2<i8>, i8, u8>(
            special,
            prng,
            InRangeImplInitClosure_2::<i8> { prng: &raw mut prng, this_: this },
        )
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
        rt::object!(basic_string<i8>, error_message = <basic_string<i8>>::construct());
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        print_value_2::<InRangeImpl<i8>, i8, IntegralPrinter, VectorI8Allocator>(
            this,
            *corpus_value,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        print_value_2::<InRangeImpl<i8>, i8, IntegralPrinter, VectorI8Allocator>(
            this,
            (*this).min,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c", ".as_ptr()),
        );
        print_value_2::<InRangeImpl<i8>, i8, IntegralPrinter, VectorI8Allocator>(
            this,
            (*this).max,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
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
            DomainBaseI32InRangeImpl::maybe_get_random_seed_bit_gen_ref_9(this as *mut DomainBaseI32InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<i32>::deref_mut(&raw mut seed);
        }
        rt::object!(
            special = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[(*this).min, (*this).max] as *const [i32; 2] as *const i32,
                __size: 2
            })
        );
        copy_if::<__wrap_iter<*const i32>, back_insert_iterator<VectorI32Allocator>, InRangeImplInitClosure<i32>>(
            begin_2::<array<i32, 4>, __wrap_iter<*const i32>>(DEFAULT_SPECIALS_I32.p()),
            end_2::<array<i32, 4>, __wrap_iter<*const i32>>(DEFAULT_SPECIALS_I32.p()),
            back_inserter::<VectorI32Allocator>(special),
            InRangeImplInitClosure::<i32> { this_: this },
        );
        choose_one_or::<VectorI32Allocator, InRangeImplInitClosure_2<i32>, i32, u32>(
            special,
            prng,
            InRangeImplInitClosure_2::<i32> { prng: &raw mut prng, this_: this },
        )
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
        rt::object!(basic_string<i8>, error_message = <basic_string<i8>>::construct());
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        print_value_3::<InRangeImpl<i32>, i32>(
            this,
            *corpus_value,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        print_value_3::<InRangeImpl<i32>, i32>(
            this,
            (*this).min,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c", ".as_ptr()),
        );
        print_value_3::<InRangeImpl<i32>, i32>(
            this,
            (*this).max,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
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
            DomainBaseU8InRangeImpl::maybe_get_random_seed_bit_gen_ref_8(this as *mut DomainBaseU8InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<u8>::deref_mut(&raw mut seed);
        }
        rt::object!(
            special = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[(*this).min, (*this).max] as *const [u8; 2] as *const u8,
                __size: 2
            })
        );
        copy_if::<__wrap_iter<*const u8>, back_insert_iterator<VectorWasmType>, InRangeImplInitClosure<u8>>(
            begin_2::<array<u8, 4>, __wrap_iter<*const u8>>(DEFAULT_SPECIALS_U8.p()),
            end_2::<array<u8, 4>, __wrap_iter<*const u8>>(DEFAULT_SPECIALS_U8.p()),
            back_inserter::<VectorWasmType>(special),
            InRangeImplInitClosure::<u8> { this_: this },
        );
        choose_one_or::<VectorWasmType, InRangeImplInitClosure_2<u8>, u8, u8>(
            special,
            prng,
            InRangeImplInitClosure_2::<u8> { prng: &raw mut prng, this_: this },
        )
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
        rt::object!(basic_string<i8>, error_message = <basic_string<i8>>::construct());
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        print_value_3::<InRangeImpl<u8>, u8>(
            this,
            *corpus_value,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        print_value_3::<InRangeImpl<u8>, u8>(
            this,
            (*this).min,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c", ".as_ptr()),
        );
        print_value_3::<InRangeImpl<u8>, u8>(
            this,
            (*this).max,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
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
            DomainBaseU32InRangeImpl::maybe_get_random_seed_bit_gen_ref_9(this as *mut DomainBaseU32InRangeImpl, prng);
        if seed.to_bool() {
            return *optional::<u32>::deref_mut(&raw mut seed);
        }
        rt::object!(
            special = VectorU32Allocator::construct_from_initializer_list(initializer_list::<u32> {
                __begin: &[(*this).min, (*this).max] as *const [u32; 2] as *const u32,
                __size: 2
            })
        );
        copy_if::<__wrap_iter<*const u32>, back_insert_iterator<VectorU32Allocator>, InRangeImplInitClosure<u32>>(
            begin_2::<array<u32, 4>, __wrap_iter<*const u32>>(DEFAULT_SPECIALS_U32.p()),
            end_2::<array<u32, 4>, __wrap_iter<*const u32>>(DEFAULT_SPECIALS_U32.p()),
            back_inserter::<VectorU32Allocator>(special),
            InRangeImplInitClosure::<u32> { this_: this },
        );
        choose_one_or::<VectorU32Allocator, InRangeImplInitClosure_2<u32>, u32, u32>(
            special,
            prng,
            InRangeImplInitClosure_2::<u32> { prng: &raw mut prng, this_: this },
        )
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
        rt::object!(basic_string<i8>, error_message = <basic_string<i8>>::construct());
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        print_value_3::<InRangeImpl<u32>, u32>(
            this,
            *corpus_value,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        print_value_3::<InRangeImpl<u32>, u32>(
            this,
            (*this).min,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c", ".as_ptr()),
        );
        print_value_3::<InRangeImpl<u32>, u32>(
            this,
            (*this).max,
            FormatRawSink::new::<basic_string<i8>>(error_message),
            PrintMode::SourceCode,
        );
        format_format_raw_sink(
            FormatRawSink::new::<basic_string<i8>>(error_message),
            &FormatSpecTemplate::new(c")".as_ptr()),
        );
        invalid_argument_error(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImplInitClosure<T> {
    pub this_: *mut InRangeImpl<T>,
}

impl InRangeImplInitClosure<i8> {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min < val && val < (*(*this).this_).max
    }
}

impl InRangeImplInitClosure<i32> {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min < val && val < (*(*this).this_).max
    }
}

impl InRangeImplInitClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min < val && val < (*(*this).this_).max
    }
}

impl InRangeImplInitClosure<u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min < val && val < (*(*this).this_).max
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImplInitClosure_2<T> {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl<T>,
}

impl<T: Copy> InRangeImplInitClosure_2<T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self) -> T
    where
        T: IsUniformRangeValid,
        DistributionCaller<BitGenRef>: Impl<
                IntervalClosedClosedTag,
                T,
                T,
                UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
                *mut IntervalClosedClosedTag,
                *mut T,
            >,
    {
        uniform_tag::<IntervalClosedClosedTag, T, uniform_int_distribution<T, U>>(
            INTERVAL_CLOSED_CLOSED,
            (*this).prng,
            (*(*this).this_).min,
            (*(*this).this_).max,
        )
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<T: Copy> rt::Destroy for InRangeImpl<T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<T>) { InRangeImpl::<T>::destroy(this) }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, min: T, max: T);
}

impl Construct<i8> for InRangeImpl<i8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, min: i8, max: i8) { InRangeImpl::<i8>::construct(this, min, max) }
}

impl Construct<i32> for InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, min: i32, max: i32) { InRangeImpl::<i32>::construct(this, min, max) }
}

impl Construct<u8> for InRangeImpl<u8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, min: u8, max: u8) { InRangeImpl::<u8>::construct(this, min, max) }
}

impl Construct<u32> for InRangeImpl<u32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, min: u32, max: u32) { InRangeImpl::<u32>::construct(this, min, max) }
}

impl Init<i8> for InRangeImpl<i8> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> i8 { InRangeImpl::<i8>::init(this, prng) }
}

impl Init<i32> for InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> i32 { InRangeImpl::<i32>::init(this, prng) }
}

impl Init<u8> for InRangeImpl<u8> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> u8 { InRangeImpl::<u8>::init(this, prng) }
}

impl Init<u32> for InRangeImpl<u32> {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> u32 { InRangeImpl::<u32>::init(this, prng) }
}

impl Call<i8, bool, 0, (), 0> for InRangeImplInitClosure<i8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: i8) -> bool { InRangeImplInitClosure::<i8>::call(this, val) }
}

impl Call<i32, bool, 0, (), 0> for InRangeImplInitClosure<i32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: i32) -> bool { InRangeImplInitClosure::<i32>::call(this, val) }
}

impl Call<u8, bool, 0, (), 0> for InRangeImplInitClosure<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: u8) -> bool { InRangeImplInitClosure::<u8>::call(this, val) }
}

impl Call<u32, bool, 0, (), 0> for InRangeImplInitClosure<u32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: u32) -> bool { InRangeImplInitClosure::<u32>::call(this, val) }
}

impl<T: Copy, U: Copy> arbitrary_impl::Call<T, U> for InRangeImplInitClosure_2<T>
where
    T: IsUniformRangeValid,
    DistributionCaller<BitGenRef>: Impl<
            IntervalClosedClosedTag,
            T,
            T,
            UniformDistributionWrapper<T, uniform_int_distribution<T, U>>,
            *mut IntervalClosedClosedTag,
            *mut T,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> T { InRangeImplInitClosure_2::<T>::call::<U>(this) }
}

impl Mutate<i8, (), (), (), ()> for InRangeImpl<i8> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut i8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        InRangeImpl::<i8>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<i32, (), (), (), ()> for InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut i32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        InRangeImpl::<i32>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<u8, (), (), (), ()> for InRangeImpl<u8> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut u8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        InRangeImpl::<u8>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<u32, (), (), (), ()> for InRangeImpl<u32> {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut u32,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        InRangeImpl::<u32>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl<T: Copy> GetRandomCorpusValue<T> for InRangeImpl<T>
where
    Self: Init<T>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T {
        InRangeImpl::<T>::get_random_corpus_value(this, prng)
    }
}

impl ValidateCorpusValue<i8, (), (), (), (), ()> for InRangeImpl<i8> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i8) {
        InRangeImpl::<i8>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<i32, (), (), (), (), ()> for InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const i32) {
        InRangeImpl::<i32>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<u8, (), (), (), (), ()> for InRangeImpl<u8> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u8) {
        InRangeImpl::<u8>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<u32, (), (), (), (), ()> for InRangeImpl<u32> {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const u32) {
        InRangeImpl::<u32>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<T: Copy> GetPrinter<IntegralPrinter> for InRangeImpl<T> {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> IntegralPrinter { InRangeImpl::<T>::get_printer(this) }
}

impl<T: Copy> UpdateMemoryDictionary<T> for InRangeImpl<T>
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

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

use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::__iterator::access::{__Cr_begin_T_42_275bd, __Cr_end_T_57_d37cf};
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_BigO, vector_JsType, vector_i32, vector_i8};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, IntervalClosedClosed, Uniform_i32_9d20, Uniform_i8_5775, Uniform_u32_a270, Uniform_u8_506e,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::__algorithm::copy_if::{copy_if_1fb8, copy_if_4179, copy_if_41ec, copy_if_b829};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::Format;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32,
    DomainBase_InRangeImpl_u8_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{
    BitWidth_i32, BitWidth_i8, BitWidth_u32, ChooseOneOr_vector_i32_Lambda, ChooseOneOr_vector_i8_Lambda,
    ChooseOneOr_vector_u32_Lambda, ChooseOneOr_vector_u8_Lambda, RandomBitFlip_i32, RandomBitFlip_i8,
    RandomBitFlip_u32, RandomBitFlip_u8, RandomWalkOrUniformOrDict_5_i32_IntegerDictionary_i32,
    RandomWalkOrUniformOrDict_5_i8_IntegerDictionary_i8, RandomWalkOrUniformOrDict_5_u32_IntegerDictionary_u32,
    RandomWalkOrUniformOrDict_5_u8_IntegerDictionary_u8, ShrinkTowards_i32, ShrinkTowards_i8, ShrinkTowards_u32,
    ShrinkTowards_u8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintValue_InRangeImpl_i32, PrintValue_InRangeImpl_i8, PrintValue_InRangeImpl_u32, PrintValue_InRangeImpl_u8,
    print_mode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    IntegerDictionary, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::IntegralPrinter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl<T> {
    pub base: DomainBase<InRangeImpl<T>, T, T, __Cr_vector_a38e9<T, allocator<T>>, __Cr_vector_a38e9<T, allocator<T>>>,
    pub min_: T,
    pub max_: T,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict_: IntegerDictionary<T>,
    pub permanent_dict_: IntegerDictionary<T>,
    pub permanent_dict_candidate_: __Cr_optional_15d95<T>,
}

impl rt::Destroy for InRangeImpl<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<i8>) { InRangeImpl::<i8>::internal_dtor_8e6f1(this) }
}

impl InRangeImpl<i8> {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i8_ref_24541(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_i8_i8::domain_implementor_ctor_T_2fe49(
            this as *mut DomainBase_InRangeImpl_i8_i8,
            p1 as *const DomainBase_InRangeImpl_i8_i8,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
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
    pub unsafe fn internal_ctor_InRangeImpl_i8_ref_d4002(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_i8_i8) =
            DomainBase_InRangeImpl_i8_i8::domain_implementor_new_T_0aead(p1 as *mut DomainBase_InRangeImpl_i8_i8);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary::<i8>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary::<i8>::new_T(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_8e6f1(this: *mut Self) {
        IntegerDictionary::<i8>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<i8>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_i8_i8::domain_implementor_dtor_82bd1(this as *mut DomainBase_InRangeImpl_i8_i8);
    }

    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, min: i8, max: i8) {
        *(this as *mut DomainBase_InRangeImpl_i8_i8) = DomainBase_InRangeImpl_i8_i8::domain_implementor_new_a803f();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary::<i8>::new();
        (*this).permanent_dict_ = IntegerDictionary::<i8>::new();
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<i8>::__Cr_new_nullopt_t_06fbd(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min_ and max_, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if (*this).min_ < 0 && (*this).max_ >= 0 {
            (*this).largest_mutable_bit_negative = BitWidth_i32(!(min as i32));
            (*this).largest_mutable_bit_positive = BitWidth_i8(max);
        } else if (*this).min_ >= 0 {
            (*this).largest_mutable_bit_positive = BitWidth_i32((min ^ max) as i32);
        } else if (*this).max_ < 0 {
            (*this).largest_mutable_bit_negative = BitWidth_i32((min ^ max) as i32);
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_7a4ff(this: *mut Self, mut prng: BitGenRef) -> i8 {
        let mut seed = DomainBase_InRangeImpl_i8_i8::domain_implementor_MaybeGetRandomSeed_BitGenRef_81a12(
            this as *mut DomainBase_InRangeImpl_i8_i8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i8>::__Cr_op_deref_67575(&raw mut seed);
        }
        rt::local!(special, vector_i8);
        vector_i8::__Cr_ctor_T_25fe7(
            special,
            initializer_list::<i8> {
                __begin_: &[(*this).min_, (*this).max_] as *const [i8; 2] as *const i8,
                __size_: 2,
            },
        );
        let _special = rt::guard(special);
        copy_if_41ec(
            __Cr_begin_T_42_275bd::<i8, 4>(InRangeImpl_i8_Init_default_specials.p()),
            __Cr_end_T_57_d37cf::<i8, 4>(InRangeImpl_i8_Init_default_specials.p()),
            back_inserter::<vector_i8>(special),
            InRangeImpl_Init_Lambda_96::<i8> { this_: this },
        );
        ChooseOneOr_vector_i8_Lambda(
            special,
            prng,
            InRangeImpl_Init_Lambda_101::<i8> { prng: &raw mut prng, this_: this },
        )
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut i8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min_ == (*this).max_ {
            *val = (*this).min_;
            return;
        }
        __Cr_optional_15d95::<i8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::internal_Init_BitGenRef_7a4ff(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i8 = if (*this).max_ <= 0 {
                (*this).max_
            } else if (*this).min_ >= 0 {
                (*this).min_
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = ShrinkTowards_i8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                if prev >= 0 {
                    RandomBitFlip_i8(prng, val, (*this).largest_mutable_bit_positive);
                } else {
                    RandomBitFlip_i8(prng, val, (*this).largest_mutable_bit_negative);
                }
                if (*this).max_ < *val || *val < (*this).min_ {
                    *val = Uniform_i8_5775(IntervalClosedClosed, &raw mut prng, (*this).min_, (*this).max_);
                }
            } else {
                RandomWalkOrUniformOrDict_5_i8_IntegerDictionary_i8(
                    prng,
                    val,
                    (*this).min_,
                    (*this).max_,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_e439a(this: *mut Self, prng: BitGenRef) -> i8 {
        Self::internal_Init_BitGenRef_7a4ff(this, prng)
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const i8) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        rt::local!(error_message, basic_string<i8>);
        <basic_string<i8>>::ctor(error_message);
        let _error_message = rt::guard(error_message);
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c"The value ".as_ptr()));
        PrintValue_InRangeImpl_i8(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c" is not InRange(".as_ptr()));
        PrintValue_InRangeImpl_i8(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_i8(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary::<i8>::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                (*this).min_,
                (*this).max_,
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
}

impl rt::Destroy for InRangeImpl<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<i32>) { InRangeImpl::<i32>::internal_dtor_48646(this) }
}

impl InRangeImpl<i32> {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i32_ref_e14d0(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_i32_i32::domain_implementor_ctor_T_90171(
            this as *mut DomainBase_InRangeImpl_i32_i32,
            p1 as *const DomainBase_InRangeImpl_i32_i32,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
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
    pub unsafe fn internal_ctor_InRangeImpl_i32_ref_7193b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_i32_i32) =
            DomainBase_InRangeImpl_i32_i32::domain_implementor_new_T_4401b(p1 as *mut DomainBase_InRangeImpl_i32_i32);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary::<i32>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary::<i32>::new_T(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_48646(this: *mut Self) {
        IntegerDictionary::<i32>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<i32>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_i32_i32::domain_implementor_dtor_d1367(this as *mut DomainBase_InRangeImpl_i32_i32);
    }

    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, min: i32, max: i32) {
        *(this as *mut DomainBase_InRangeImpl_i32_i32) = DomainBase_InRangeImpl_i32_i32::domain_implementor_new_24ad1();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary::<i32>::new();
        (*this).permanent_dict_ = IntegerDictionary::<i32>::new();
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min_ and max_, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        if (*this).min_ < 0 && (*this).max_ >= 0 {
            (*this).largest_mutable_bit_negative = BitWidth_i32(!min);
            (*this).largest_mutable_bit_positive = BitWidth_i32(max);
        } else if (*this).min_ >= 0 {
            (*this).largest_mutable_bit_positive = BitWidth_i32(min ^ max);
        } else if (*this).max_ < 0 {
            (*this).largest_mutable_bit_negative = BitWidth_i32(min ^ max);
        }
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_77b4f(this: *mut Self, mut prng: BitGenRef) -> i32 {
        let mut seed = DomainBase_InRangeImpl_i32_i32::domain_implementor_MaybeGetRandomSeed_BitGenRef_dc789(
            this as *mut DomainBase_InRangeImpl_i32_i32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut seed);
        }
        rt::local!(special, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            special,
            initializer_list::<i32> {
                __begin_: &[(*this).min_, (*this).max_] as *const [i32; 2] as *const i32,
                __size_: 2,
            },
        );
        let _special = rt::guard(special);
        copy_if_4179(
            __Cr_begin_T_42_275bd::<i32, 4>(InRangeImpl_i32_Init_default_specials.p()),
            __Cr_end_T_57_d37cf::<i32, 4>(InRangeImpl_i32_Init_default_specials.p()),
            back_inserter::<vector_i32>(special),
            InRangeImpl_Init_Lambda_96::<i32> { this_: this },
        );
        ChooseOneOr_vector_i32_Lambda(
            special,
            prng,
            InRangeImpl_Init_Lambda_101::<i32> { prng: &raw mut prng, this_: this },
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
        if (*this).min_ == (*this).max_ {
            *val = (*this).min_;
            return;
        }
        __Cr_optional_15d95::<i32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::internal_Init_BitGenRef_77b4f(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: i32 = if (*this).max_ <= 0 {
                (*this).max_
            } else if (*this).min_ >= 0 {
                (*this).min_
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = ShrinkTowards_i32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                if prev >= 0 {
                    RandomBitFlip_i32(prng, val, (*this).largest_mutable_bit_positive);
                } else {
                    RandomBitFlip_i32(prng, val, (*this).largest_mutable_bit_negative);
                }
                if (*this).max_ < *val || *val < (*this).min_ {
                    *val = Uniform_i32_9d20(IntervalClosedClosed, &raw mut prng, (*this).min_, (*this).max_);
                }
            } else {
                RandomWalkOrUniformOrDict_5_i32_IntegerDictionary_i32(
                    prng,
                    val,
                    (*this).min_,
                    (*this).max_,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_50ced(this: *mut Self, prng: BitGenRef) -> i32 {
        Self::internal_Init_BitGenRef_77b4f(this, prng)
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_i32_ref(ret: *mut Status, this: *const Self, corpus_value: *const i32) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        rt::local!(error_message, basic_string<i8>);
        <basic_string<i8>>::ctor(error_message);
        let _error_message = rt::guard(error_message);
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c"The value ".as_ptr()));
        PrintValue_InRangeImpl_i32(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c" is not InRange(".as_ptr()));
        PrintValue_InRangeImpl_i32(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_i32(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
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
                (*this).min_,
                (*this).max_,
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
}

impl rt::Destroy for InRangeImpl<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<u8>) { InRangeImpl::<u8>::internal_dtor_227f6(this) }
}

impl InRangeImpl<u8> {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u8_ref_b7501(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_u8_u8::domain_implementor_ctor_T_0e187(
            this as *mut DomainBase_InRangeImpl_u8_u8,
            p1 as *const DomainBase_InRangeImpl_u8_u8,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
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
    pub unsafe fn internal_ctor_InRangeImpl_u8_ref_1af5f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_u8_u8) =
            DomainBase_InRangeImpl_u8_u8::domain_implementor_new_T_530b5(p1 as *mut DomainBase_InRangeImpl_u8_u8);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary::<u8>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary::<u8>::new_T(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_227f6(this: *mut Self) {
        IntegerDictionary::<u8>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<u8>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_u8_u8::domain_implementor_dtor_e3551(this as *mut DomainBase_InRangeImpl_u8_u8);
    }

    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, min: u8, max: u8) {
        *(this as *mut DomainBase_InRangeImpl_u8_u8) = DomainBase_InRangeImpl_u8_u8::domain_implementor_new_b99a6();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary::<u8>::new();
        (*this).permanent_dict_ = IntegerDictionary::<u8>::new();
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min_ and max_, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        (*this).largest_mutable_bit_positive = BitWidth_i32((min ^ max) as i32);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_8b47b(this: *mut Self, mut prng: BitGenRef) -> u8 {
        let mut seed = DomainBase_InRangeImpl_u8_u8::domain_implementor_MaybeGetRandomSeed_BitGenRef_594ca(
            this as *mut DomainBase_InRangeImpl_u8_u8,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut seed);
        }
        rt::local!(special, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
            special,
            initializer_list::<u8> {
                __begin_: &[(*this).min_, (*this).max_] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        let _special = rt::guard(special);
        copy_if_b829(
            __Cr_begin_T_42_275bd::<u8, 4>(InRangeImpl_u8_Init_default_specials.p()),
            __Cr_end_T_57_d37cf::<u8, 4>(InRangeImpl_u8_Init_default_specials.p()),
            back_inserter::<vector_JsType>(special),
            InRangeImpl_Init_Lambda_96::<u8> { this_: this },
        );
        ChooseOneOr_vector_u8_Lambda(
            special,
            prng,
            InRangeImpl_Init_Lambda_101::<u8> { prng: &raw mut prng, this_: this },
        )
    }

    #[inline]
    pub unsafe fn Mutate_u8_ref(
        this: *mut Self,
        val: *mut u8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if (*this).min_ == (*this).max_ {
            *val = (*this).min_;
            return;
        }
        __Cr_optional_15d95::<u8>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::internal_Init_BitGenRef_8b47b(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u8 = if (*this).max_ <= 0 {
                (*this).max_
            } else if (*this).min_ >= 0 {
                (*this).min_
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = ShrinkTowards_u8(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_u8(prng, val, (*this).largest_mutable_bit_positive);
                if (*this).max_ < *val || *val < (*this).min_ {
                    *val = Uniform_u8_506e(IntervalClosedClosed, &raw mut prng, (*this).min_, (*this).max_);
                }
            } else {
                RandomWalkOrUniformOrDict_5_u8_IntegerDictionary_u8(
                    prng,
                    val,
                    (*this).min_,
                    (*this).max_,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_06770(this: *mut Self, prng: BitGenRef) -> u8 {
        Self::internal_Init_BitGenRef_8b47b(this, prng)
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_u8_ref(ret: *mut Status, this: *const Self, corpus_value: *const u8) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        rt::local!(error_message, basic_string<i8>);
        <basic_string<i8>>::ctor(error_message);
        let _error_message = rt::guard(error_message);
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c"The value ".as_ptr()));
        PrintValue_InRangeImpl_u8(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c" is not InRange(".as_ptr()));
        PrintValue_InRangeImpl_u8(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_u8(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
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
                (*this).min_,
                (*this).max_,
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
}

impl rt::Destroy for InRangeImpl<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl<u32>) { InRangeImpl::<u32>::internal_dtor_167e7(this) }
}

impl InRangeImpl<u32> {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u32_ref_8d00d(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_u32_u32::domain_implementor_ctor_T_f5769(
            this as *mut DomainBase_InRangeImpl_u32_u32,
            p1 as *const DomainBase_InRangeImpl_u32_u32,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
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
    pub unsafe fn internal_ctor_InRangeImpl_u32_ref_f1f7b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_u32_u32) =
            DomainBase_InRangeImpl_u32_u32::domain_implementor_new_T_496c3(p1 as *mut DomainBase_InRangeImpl_u32_u32);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary::<u32>::new_T(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary::<u32>::new_T(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_dtor_167e7(this: *mut Self) {
        IntegerDictionary::<u32>::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary::<u32>::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_u32_u32::domain_implementor_dtor_de75d(this as *mut DomainBase_InRangeImpl_u32_u32);
    }

    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, min: u32, max: u32) {
        *(this as *mut DomainBase_InRangeImpl_u32_u32) = DomainBase_InRangeImpl_u32_u32::domain_implementor_new_64f94();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary::<u32>::new();
        (*this).permanent_dict_ = IntegerDictionary::<u32>::new();
        (*this).permanent_dict_candidate_ = __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::op_shl_i8_array_ref::<40>(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"min must be less than or equal to max!\0"),
                ));
            }
        }
        // Find the longest common prefix
        // (from the most significant bit to the least significant bit) of
        // min_ and max_, and we only mutate the bits after the prefix.
        // This way it can somehow restrict the bit flipping range, but it
        // may still fail for range like [0b10000000, 0b01111111] which has
        // no valid bit flipping mutations.
        // We need to split the signed type range to positve range and
        // negative range because of their two's complement representation.
        (*this).largest_mutable_bit_positive = BitWidth_u32(min ^ max);
    }

    #[inline]
    pub unsafe fn internal_Init_BitGenRef_f213c(this: *mut Self, mut prng: BitGenRef) -> u32 {
        let mut seed = DomainBase_InRangeImpl_u32_u32::domain_implementor_MaybeGetRandomSeed_BitGenRef_8f1fd(
            this as *mut DomainBase_InRangeImpl_u32_u32,
            prng,
        );
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut seed);
        }
        rt::local!(special, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            special,
            initializer_list::<u32> {
                __begin_: &[(*this).min_, (*this).max_] as *const [u32; 2] as *const u32,
                __size_: 2,
            },
        );
        let _special = rt::guard(special);
        copy_if_1fb8(
            __Cr_begin_T_42_275bd::<u32, 4>(InRangeImpl_u32_Init_default_specials.p()),
            __Cr_end_T_57_d37cf::<u32, 4>(InRangeImpl_u32_Init_default_specials.p()),
            back_inserter::<vector_BigO>(special),
            InRangeImpl_Init_Lambda_96::<u32> { this_: this },
        );
        ChooseOneOr_vector_u32_Lambda(
            special,
            prng,
            InRangeImpl_Init_Lambda_101::<u32> { prng: &raw mut prng, this_: this },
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
        if (*this).min_ == (*this).max_ {
            *val = (*this).min_;
            return;
        }
        __Cr_optional_15d95::<u32>::op_assign_nullopt_t(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::internal_Init_BitGenRef_f213c(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let limit: u32 = if (*this).max_ <= 0 {
                (*this).max_
            } else if (*this).min_ >= 0 {
                (*this).min_
            } else {
                0
            };
            if *val == limit {
                return;
            }
            *val = ShrinkTowards_u32(prng, *val, limit);
            return;
        }
        let prev = *val;
        loop {
            // Randomly apply 3 types of mutations, similarly to Arbitrary.
            // Random bit flip.
            if Bernoulli_BitGenRef_ref(&raw mut prng, 0.25) {
                RandomBitFlip_u32(prng, val, (*this).largest_mutable_bit_positive);
                if (*this).max_ < *val || *val < (*this).min_ {
                    *val = Uniform_u32_a270(IntervalClosedClosed, &raw mut prng, (*this).min_, (*this).max_);
                }
            } else {
                RandomWalkOrUniformOrDict_5_u32_IntegerDictionary_u32(
                    prng,
                    val,
                    (*this).min_,
                    (*this).max_,
                    (*metadata).cmp_tables,
                    &raw const (*this).temporary_dict_,
                    &raw const (*this).permanent_dict_,
                    &raw mut (*this).permanent_dict_candidate_,
                );
            }
            if *val != prev {
                break;
            }
        } // Make sure Mutate really mutates.
    }

    #[inline]
    pub unsafe fn internal_GetRandomCorpusValue_BitGenRef_46ae7(this: *mut Self, prng: BitGenRef) -> u32 {
        Self::internal_Init_BitGenRef_f213c(this, prng)
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue_u32_ref(ret: *mut Status, this: *const Self, corpus_value: *const u32) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        rt::local!(error_message, basic_string<i8>);
        <basic_string<i8>>::ctor(error_message);
        let _error_message = rt::guard(error_message);
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c"The value ".as_ptr()));
        PrintValue_InRangeImpl_u32(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c" is not InRange(".as_ptr()));
        PrintValue_InRangeImpl_u32(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_u32(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            <basic_string<i8>>::to_string_view(error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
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
                (*this).min_,
                (*this).max_,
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
}

pub static InRangeImpl_u8_Init_default_specials: rt::Const<__Cr_array_b7f31<u8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 4> { __elems_: [0, 1, 255, 127] });

pub static InRangeImpl_i8_Init_default_specials: rt::Const<__Cr_array_b7f31<i8, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i8, 4> { __elems_: [0, 1, -1, 127] });

pub static InRangeImpl_i32_Init_default_specials: rt::Const<__Cr_array_b7f31<i32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<i32, 4> { __elems_: [0, 1, -1, i32::MAX] });

pub static InRangeImpl_u32_Init_default_specials: rt::Const<__Cr_array_b7f31<u32, 4>> =
    rt::Const::new(__Cr_array_b7f31::<u32, 4> { __elems_: [0, 1, u32::MAX, 0x7fffffff] });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_Init_Lambda_96<T> {
    pub this_: *mut InRangeImpl<T>,
}

impl InRangeImpl_Init_Lambda_96<i8> {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_Init_Lambda_96<i32> {
    #[inline]
    pub unsafe fn call_i32_ref(this: *const Self, val: i32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_Init_Lambda_96<u8> {
    #[inline]
    pub unsafe fn call_u8_ref(this: *const Self, val: u8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_Init_Lambda_96<u32> {
    #[inline]
    pub unsafe fn call_u32_ref(this: *const Self, val: u32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_Init_Lambda_101<T> {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl<T>,
}

impl InRangeImpl_Init_Lambda_101<i8> {
    #[inline]
    pub unsafe fn internal_call_const_e4ccd(this: *const Self) -> i8 {
        Uniform_i8_5775(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_Init_Lambda_101<i32> {
    #[inline]
    pub unsafe fn internal_call_const_49f2b(this: *const Self) -> i32 {
        Uniform_i32_9d20(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_Init_Lambda_101<u8> {
    #[inline]
    pub unsafe fn internal_call_const_757aa(this: *const Self) -> u8 {
        Uniform_u8_506e(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_Init_Lambda_101<u32> {
    #[inline]
    pub unsafe fn internal_call_const_f266b(this: *const Self) -> u32 {
        Uniform_u32_a270(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl<T: Copy> InRangeImpl<T> {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

pub const kPermanentDictMaxSize: usize = 512;

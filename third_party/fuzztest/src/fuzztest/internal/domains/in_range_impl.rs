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
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::array::array_i32_4;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::{
    Bernoulli_BitGenRef_ref, IntervalClosedClosed, Uniform_i32_9d20, Uniform_i8_5775, Uniform_u32_a270, Uniform_u8_506e,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_vector_u32;
use crate::src::copies::lib::__optional::optional::{optional_u32, optional_u8};
use crate::src::copies::lib::__vector::vector::{vector_i32, vector_i8, vector_u32, vector_u8};
use crate::src::copies::lib::array::array_u8_4;
use crate::src::copies::lib::initializer_list::{
    initializer_list_i32, initializer_list_i8, initializer_list_u32, initializer_list_u8,
};
use crate::test_::unittests::copies::lib::__algorithm::copy_if::{copy_if_1fb8, copy_if_4179, copy_if_41ec, copy_if_b829};
use crate::test_::unittests::copies::lib::__iterator::access::{
    begin_array_i32_4, begin_array_i8_4, begin_array_u32_4, begin_array_u8_4, end_array_i32_4, end_array_i8_4,
    end_array_u32_4, end_array_u8_4,
};
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_inserter_vector_i32, back_inserter_vector_i8, back_inserter_vector_u8,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_i8;
use crate::test_::unittests::copies::lib::array::{array_i8_4, array_u32_4};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::Format;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_InRangeImpl_i32_i32, DomainBase_InRangeImpl_i8_i8, DomainBase_InRangeImpl_u32_u32,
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
    IntegerDictionary_i32, IntegerDictionary_i8, IntegerDictionary_u32, IntegerDictionary_u8, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::IntegralPrinter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i8 {
    pub base: DomainBase_InRangeImpl_i8_i8,
    pub min_: i8,
    pub max_: i8,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict_: IntegerDictionary_i8,
    pub permanent_dict_: IntegerDictionary_i8,
    pub permanent_dict_candidate_: optional_i8,
}

impl rt::Destroy for InRangeImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl_i8) { InRangeImpl_i8::dtor(this) }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i8_ref_24541(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_i8_i8::ctor(
            this as *mut DomainBase_InRangeImpl_i8_i8,
            p1 as *const DomainBase_InRangeImpl_i8_i8,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        IntegerDictionary_i8::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_i8::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i8_ref_d4002(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_i8_i8) =
            DomainBase_InRangeImpl_i8_i8::new_DomainBase_InRangeImpl_i8_i8_ref(p1 as *mut DomainBase_InRangeImpl_i8_i8);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary_i8::new_IntegerDictionary_i8_ref(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary_i8::new_IntegerDictionary_i8_ref(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_i8::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_i8::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_i8_i8::dtor(this as *mut DomainBase_InRangeImpl_i8_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i32 {
    pub base: DomainBase_InRangeImpl_i32_i32,
    pub min_: i32,
    pub max_: i32,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict_: IntegerDictionary_i32,
    pub permanent_dict_: IntegerDictionary_i32,
    pub permanent_dict_candidate_: optional_i32,
}

impl rt::Destroy for InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl_i32) { InRangeImpl_i32::dtor(this) }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i32_ref_e14d0(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_i32_i32::ctor(
            this as *mut DomainBase_InRangeImpl_i32_i32,
            p1 as *const DomainBase_InRangeImpl_i32_i32,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        IntegerDictionary_i32::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_i32::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_i32_ref_7193b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_i32_i32) =
            DomainBase_InRangeImpl_i32_i32::new_DomainBase_InRangeImpl_i32_i32_ref(
                p1 as *mut DomainBase_InRangeImpl_i32_i32,
            );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary_i32::new_IntegerDictionary_i32_ref(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary_i32::new_IntegerDictionary_i32_ref(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_i32::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_i32::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_i32_i32::dtor(this as *mut DomainBase_InRangeImpl_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u8 {
    pub base: DomainBase_InRangeImpl_u8_u8,
    pub min_: u8,
    pub max_: u8,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict_: IntegerDictionary_u8,
    pub permanent_dict_: IntegerDictionary_u8,
    pub permanent_dict_candidate_: optional_u8,
}

impl rt::Destroy for InRangeImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl_u8) { InRangeImpl_u8::dtor(this) }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u8_ref_b7501(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_u8_u8::ctor(
            this as *mut DomainBase_InRangeImpl_u8_u8,
            p1 as *const DomainBase_InRangeImpl_u8_u8,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        IntegerDictionary_u8::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_u8::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u8_ref_1af5f(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_u8_u8) =
            DomainBase_InRangeImpl_u8_u8::new_DomainBase_InRangeImpl_u8_u8_ref(p1 as *mut DomainBase_InRangeImpl_u8_u8);
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary_u8::new_IntegerDictionary_u8_ref(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary_u8::new_IntegerDictionary_u8_ref(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_u8::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_u8::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_u8_u8::dtor(this as *mut DomainBase_InRangeImpl_u8_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u32 {
    pub base: DomainBase_InRangeImpl_u32_u32,
    pub min_: u32,
    pub max_: u32,
    pub largest_mutable_bit_positive: usize,
    pub largest_mutable_bit_negative: usize,
    pub temporary_dict_: IntegerDictionary_u32,
    pub permanent_dict_: IntegerDictionary_u32,
    pub permanent_dict_candidate_: optional_u32,
}

impl rt::Destroy for InRangeImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InRangeImpl_u32) { InRangeImpl_u32::dtor(this) }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u32_ref_8d00d(this: *mut Self, p1: *const Self) {
        DomainBase_InRangeImpl_u32_u32::ctor(
            this as *mut DomainBase_InRangeImpl_u32_u32,
            p1 as *const DomainBase_InRangeImpl_u32_u32,
        );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        IntegerDictionary_u32::ctor(&raw mut (*this).temporary_dict_, &raw const (*p1).temporary_dict_);
        IntegerDictionary_u32::ctor(&raw mut (*this).permanent_dict_, &raw const (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn internal_ctor_InRangeImpl_u32_ref_f1f7b(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBase_InRangeImpl_u32_u32) =
            DomainBase_InRangeImpl_u32_u32::new_DomainBase_InRangeImpl_u32_u32_ref(
                p1 as *mut DomainBase_InRangeImpl_u32_u32,
            );
        (*this).min_ = (*p1).min_;
        (*this).max_ = (*p1).max_;
        (*this).largest_mutable_bit_positive = (*p1).largest_mutable_bit_positive;
        (*this).largest_mutable_bit_negative = (*p1).largest_mutable_bit_negative;
        (*this).temporary_dict_ = IntegerDictionary_u32::new_IntegerDictionary_u32_ref(&raw mut (*p1).temporary_dict_);
        (*this).permanent_dict_ = IntegerDictionary_u32::new_IntegerDictionary_u32_ref(&raw mut (*p1).permanent_dict_);
        (*this).permanent_dict_candidate_ = (*p1).permanent_dict_candidate_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IntegerDictionary_u32::dtor(&raw mut (*this).permanent_dict_);
        IntegerDictionary_u32::dtor(&raw mut (*this).temporary_dict_);
        DomainBase_InRangeImpl_u32_u32::dtor(this as *mut DomainBase_InRangeImpl_u32_u32);
    }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, min: i8, max: i8) {
        *(this as *mut DomainBase_InRangeImpl_i8_i8) = DomainBase_InRangeImpl_i8_i8::new();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary_i8::new();
        (*this).permanent_dict_ = IntegerDictionary_i8::new();
        (*this).permanent_dict_candidate_ = optional_i8::new_nullopt_t(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_39(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"min must be less than or equal to max!".as_ptr() as *const [i8; 39],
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
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, min: i32, max: i32) {
        *(this as *mut DomainBase_InRangeImpl_i32_i32) = DomainBase_InRangeImpl_i32_i32::new();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary_i32::new();
        (*this).permanent_dict_ = IntegerDictionary_i32::new();
        (*this).permanent_dict_candidate_ = optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_39(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"min must be less than or equal to max!".as_ptr() as *const [i8; 39],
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
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, min: u8, max: u8) {
        *(this as *mut DomainBase_InRangeImpl_u8_u8) = DomainBase_InRangeImpl_u8_u8::new();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary_u8::new();
        (*this).permanent_dict_ = IntegerDictionary_u8::new();
        (*this).permanent_dict_candidate_ = optional_u8::new_nullopt_t(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_39(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"min must be less than or equal to max!".as_ptr() as *const [i8; 39],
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
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, min: u32, max: u32) {
        *(this as *mut DomainBase_InRangeImpl_u32_u32) = DomainBase_InRangeImpl_u32_u32::new();
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).largest_mutable_bit_positive = 0;
        (*this).largest_mutable_bit_negative = 0;
        (*this).temporary_dict_ = IntegerDictionary_u32::new();
        (*this).permanent_dict_ = IntegerDictionary_u32::new();
        (*this).permanent_dict_candidate_ = optional_u32::new_nullopt_t(nullopt);
        {
            rt::temp!(t_1, LogMessageFatal);
            if min > max {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
                    57,
                    c"min <= max".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_39(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"min must be less than or equal to max!".as_ptr() as *const [i8; 39],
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
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> i8 {
        let mut seed =
            DomainBase_InRangeImpl_i8_i8::MaybeGetRandomSeed(this as *mut DomainBase_InRangeImpl_i8_i8, prng);
        if seed.to_bool() {
            return *optional_i8::__Cr_op_deref_8fbf7(&raw mut seed);
        }
        let mut special = rt::room!(vector_i8);
        vector_i8::ctor_initializer_list_i8(
            &raw mut special,
            initializer_list_i8 { __begin_: &[(*this).min_, (*this).max_] as *const [i8; 2] as *const i8, __size_: 2 },
        );
        let _special = rt::guard(&raw mut special);
        copy_if_41ec(
            begin_array_i8_4(InRangeImpl_i8_Init_default_specials.p()),
            end_array_i8_4(InRangeImpl_i8_Init_default_specials.p()),
            back_inserter_vector_i8(&raw mut special),
            InRangeImpl_i8_Init_Lambda_96 { this_: this },
        );
        ChooseOneOr_vector_i8_Lambda(
            &raw const special,
            prng,
            InRangeImpl_i8_Init_Lambda_101 { prng: &raw mut prng, this_: this },
        )
    }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> i32 {
        let mut seed =
            DomainBase_InRangeImpl_i32_i32::MaybeGetRandomSeed(this as *mut DomainBase_InRangeImpl_i32_i32, prng);
        if seed.__Cr_to_bool_const_7d003() {
            return *optional_i32::__Cr_op_deref_ddeea(&raw mut seed);
        }
        let mut special = rt::room!(vector_i32);
        vector_i32::ctor_initializer_list_i32(
            &raw mut special,
            initializer_list_i32 {
                __begin_: &[(*this).min_, (*this).max_] as *const [i32; 2] as *const i32,
                __size_: 2,
            },
        );
        let _special = rt::guard(&raw mut special);
        copy_if_4179(
            begin_array_i32_4(InRangeImpl_i32_Init_default_specials.p()),
            end_array_i32_4(InRangeImpl_i32_Init_default_specials.p()),
            back_inserter_vector_i32(&raw mut special),
            InRangeImpl_i32_Init_Lambda_96 { this_: this },
        );
        ChooseOneOr_vector_i32_Lambda(
            &raw const special,
            prng,
            InRangeImpl_i32_Init_Lambda_101 { prng: &raw mut prng, this_: this },
        )
    }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> u8 {
        let mut seed =
            DomainBase_InRangeImpl_u8_u8::MaybeGetRandomSeed(this as *mut DomainBase_InRangeImpl_u8_u8, prng);
        if seed.to_bool() {
            return *optional_u8::__Cr_op_deref_3a985(&raw mut seed);
        }
        let mut special = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(
            &raw mut special,
            initializer_list_u8 { __begin_: &[(*this).min_, (*this).max_] as *const [u8; 2] as *const u8, __size_: 2 },
        );
        let _special = rt::guard(&raw mut special);
        copy_if_b829(
            begin_array_u8_4(InRangeImpl_u8_Init_default_specials.p()),
            end_array_u8_4(InRangeImpl_u8_Init_default_specials.p()),
            back_inserter_vector_u8(&raw mut special),
            InRangeImpl_u8_Init_Lambda_96 { this_: this },
        );
        ChooseOneOr_vector_u8_Lambda(
            &raw const special,
            prng,
            InRangeImpl_u8_Init_Lambda_101 { prng: &raw mut prng, this_: this },
        )
    }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> u32 {
        let mut seed =
            DomainBase_InRangeImpl_u32_u32::MaybeGetRandomSeed(this as *mut DomainBase_InRangeImpl_u32_u32, prng);
        if seed.to_bool() {
            return *optional_u32::__Cr_op_deref_7b1ba(&raw mut seed);
        }
        let mut special = rt::room!(vector_u32);
        vector_u32::ctor_initializer_list_u32(
            &raw mut special,
            initializer_list_u32 {
                __begin_: &[(*this).min_, (*this).max_] as *const [u32; 2] as *const u32,
                __size_: 2,
            },
        );
        let _special = rt::guard(&raw mut special);
        copy_if_1fb8(
            begin_array_u32_4(InRangeImpl_u32_Init_default_specials.p()),
            end_array_u32_4(InRangeImpl_u32_Init_default_specials.p()),
            back_inserter_vector_u32(&raw mut special),
            InRangeImpl_u32_Init_Lambda_96 { this_: this },
        );
        ChooseOneOr_vector_u32_Lambda(
            &raw const special,
            prng,
            InRangeImpl_u32_Init_Lambda_101 { prng: &raw mut prng, this_: this },
        )
    }
}

pub static InRangeImpl_u8_Init_default_specials: rt::Const<array_u8_4> =
    rt::Const::new(array_u8_4 { __elems_: [0, 1, 255, 127] });

pub static InRangeImpl_i8_Init_default_specials: rt::Const<array_i8_4> =
    rt::Const::new(array_i8_4 { __elems_: [0, 1, -1, 127] });

pub static InRangeImpl_i32_Init_default_specials: rt::Const<array_i32_4> =
    rt::Const::new(array_i32_4 { __elems_: [0, 1, -1, i32::MAX] });

pub static InRangeImpl_u32_Init_default_specials: rt::Const<array_u32_4> =
    rt::Const::new(array_u32_4 { __elems_: [0, 1, u32::MAX, 0x7fffffff] });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u8_Init_Lambda_96 {
    pub this_: *mut InRangeImpl_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u32_Init_Lambda_96 {
    pub this_: *mut InRangeImpl_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i8_Init_Lambda_96 {
    pub this_: *mut InRangeImpl_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i32_Init_Lambda_96 {
    pub this_: *mut InRangeImpl_i32,
}

impl InRangeImpl_i8_Init_Lambda_96 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_i32_Init_Lambda_96 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: i32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_u8_Init_Lambda_96 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u8) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

impl InRangeImpl_u32_Init_Lambda_96 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u32) -> bool {
        // Strict inequality so we don't double-count the endpoints.
        (*(*this).this_).min_ < val && val < (*(*this).this_).max_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u8_Init_Lambda_101 {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_u32_Init_Lambda_101 {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i8_Init_Lambda_101 {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InRangeImpl_i32_Init_Lambda_101 {
    pub prng: *mut BitGenRef,
    pub this_: *mut InRangeImpl_i32,
}

impl InRangeImpl_i8_Init_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i8 {
        Uniform_i8_5775(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_i32_Init_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        Uniform_i32_9d20(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_u8_Init_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u8 {
        Uniform_u8_506e(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_u32_Init_Lambda_101 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 {
        Uniform_u32_a270(IntervalClosedClosed, (*this).prng, (*(*this).this_).min_, (*(*this).this_).max_)
    }
}

impl InRangeImpl_i8 {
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
        optional_i8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::Init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let mut limit: i8 = 0;
            if (*this).max_ <= 0 {
                limit = (*this).max_;
            } else if (*this).min_ >= 0 {
                limit = (*this).min_;
            } else {
                limit = 0;
            }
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
        }
    }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Mutate(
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
        optional_i32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::Init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let mut limit: i32 = 0;
            if (*this).max_ <= 0 {
                limit = (*this).max_;
            } else if (*this).min_ >= 0 {
                limit = (*this).min_;
            } else {
                limit = 0;
            }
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
        }
    }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Mutate(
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
        optional_u8::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::Init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let mut limit: u8 = 0;
            if (*this).max_ <= 0 {
                limit = (*this).max_;
            } else if (*this).min_ >= 0 {
                limit = (*this).min_;
            } else {
                limit = 0;
            }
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
        }
    }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn Mutate(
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
        optional_u32::op_assign(&raw mut (*this).permanent_dict_candidate_, nullopt);
        if *val < (*this).min_ || *val > (*this).max_ {
            *val = Self::Init(this, prng);
            return;
        }
        if only_shrink {
            // Shrink towards zero, limiting to the range.
            let mut limit: u32 = 0;
            if (*this).max_ <= 0 {
                limit = (*this).max_;
            } else if (*this).min_ >= 0 {
                limit = (*this).min_;
            } else {
                limit = 0;
            }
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
        }
    }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> i8 { Self::Init(this, prng) }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> i32 { Self::Init(this, prng) }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> u8 { Self::Init(this, prng) }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn GetRandomCorpusValue(this: *mut Self, prng: BitGenRef) -> u32 { Self::Init(this, prng) }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const i8) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        let mut error_message = rt::room!(string);
        string::ctor(&raw mut error_message);
        let _error_message = rt::guard(&raw mut error_message);
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        PrintValue_InRangeImpl_i8(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        PrintValue_InRangeImpl_i8(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_i8(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const i32) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        let mut error_message = rt::room!(string);
        string::ctor(&raw mut error_message);
        let _error_message = rt::guard(&raw mut error_message);
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        PrintValue_InRangeImpl_i32(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        PrintValue_InRangeImpl_i32(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_i32(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const u8) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        let mut error_message = rt::room!(string);
        string::ctor(&raw mut error_message);
        let _error_message = rt::guard(&raw mut error_message);
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        PrintValue_InRangeImpl_u8(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        PrintValue_InRangeImpl_u8(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_u8(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const u32) {
        if (*this).min_ <= *corpus_value && *corpus_value <= (*this).max_ {
            OkStatus(ret);
            return;
        }
        // We cannot just absl::StrCat() the error message, because it doesn't
        // accept some types (like char).
        let mut error_message = rt::room!(string);
        string::ctor(&raw mut error_message);
        let _error_message = rt::guard(&raw mut error_message);
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c"The value ".as_ptr()),
        );
        PrintValue_InRangeImpl_u32(
            this,
            *corpus_value,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(
            FormatRawSink::new_string_void(&raw mut error_message),
            &FormatSpecTemplate::new(c" is not InRange(".as_ptr()),
        );
        PrintValue_InRangeImpl_u32(
            this,
            (*this).min_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c", ".as_ptr()));
        PrintValue_InRangeImpl_u32(
            this,
            (*this).max_,
            FormatRawSink::new_string_void(&raw mut error_message),
            print_mode::kSourceCode,
        );
        Format(FormatRawSink::new_string_void(&raw mut error_message), &FormatSpecTemplate::new(c")".as_ptr()));
        InvalidArgumentError(
            ret,
            string::to_string_view(&raw const error_message),
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                189,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/in_range_impl.h".as_ptr(),
            ),
        );
    }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { IntegralPrinter { _empty: 0 } }
}

impl InRangeImpl_i8 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_i8::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                (*this).min_,
                (*this).max_,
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

impl InRangeImpl_i32 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const i32, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_i32::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                (*this).min_,
                (*this).max_,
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

impl InRangeImpl_u8 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const u8, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_u8::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                (*this).min_,
                (*this).max_,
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

impl InRangeImpl_u32 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(this: *mut Self, val: *const u32, cmp_tables: *const TablesOfRecentCompares) {
        if !cmp_tables.is_null() {
            IntegerDictionary_u32::MatchEntriesFromTableOfRecentCompares(
                &raw mut (*this).temporary_dict_,
                *val,
                cmp_tables,
                (*this).min_,
                (*this).max_,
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

impl InRangeImpl_i8 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl InRangeImpl_i32 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl InRangeImpl_u8 {
    pub const kPermanentDictMaxSize: usize = 512;
}

impl InRangeImpl_u32 {
    pub const kPermanentDictMaxSize: usize = 512;
}

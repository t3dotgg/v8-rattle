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
// From third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::construct_with_file_and_failure_msg;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::src::regexp::regexp_flags::Flag;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core::Mutate;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Init;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseFlagBitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::choose_offset;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{IntegralPrinter, autodetect_type_printer};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFlagCombinationOfImpl {
    pub base: DomainBaseFlagBitFlagCombinationOfImpl,
    pub flags: VectorI32Allocator,
    pub all_flags_combo: Flag,
}

impl BitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: DomainBaseFlagBitFlagCombinationOfImpl::new_move_domain_base_move(
                p1 as *mut DomainBaseFlagBitFlagCombinationOfImpl,
            ),
            flags: VectorI32Allocator::new_move(&raw mut (*p1).flags),
            all_flags_combo: (*p1).all_flags_combo,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseFlagBitFlagCombinationOfImpl::construct_copy_domain_base(
            this as *mut DomainBaseFlagBitFlagCombinationOfImpl,
            p1 as *const DomainBaseFlagBitFlagCombinationOfImpl,
        );
        VectorI32Allocator::construct_copy(&raw mut (*this).flags, &raw const (*p1).flags);
        (*this).all_flags_combo = (*p1).all_flags_combo;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).flags);
        DomainBaseFlagBitFlagCombinationOfImpl::destroy_6(this as *mut DomainBaseFlagBitFlagCombinationOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, flags: Span<i32>) {
        *(this as *mut DomainBaseFlagBitFlagCombinationOfImpl) = DomainBaseFlagBitFlagCombinationOfImpl::new_2();
        VectorI32Allocator::construct_with_first_first::<*const Flag, *const Flag>(
            &raw mut (*this).flags,
            flags.begin(),
            flags.end(),
        );
        (*this).all_flags_combo = 0;
        {
            rt::temp!(t, LogMessageFatal);
            if !!flags.empty() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                    39,
                    c"!flags.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<48>(
                    LogMessage::shl_i8::<40>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                    ),
                    rt::literal(b"BitFlagCombinationOf requires a non empty list.\0"),
                ));
            }
        }
        // Make sure they are mutually exclusive metadata, only_shrink and none are
        // empty.
        let mut i: i32 = 0;
        while (i as usize) < flags.size() {
            let v1 = *flags.index(i as usize);
            {
                rt::temp!(t, LogMessageFatal);
                if !(v1 != 0) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h"
                            .as_ptr(),
                        45,
                        c"v1 != T{}".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<46>(
                        LogMessage::shl_i8::<40>(
                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                            rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                        ),
                        rt::literal(b"BitFlagCombinationOf requires non zero flags.\0"),
                    ));
                }
            }
            let mut j = i.wrapping_add(1);
            while (j as usize) < flags.size() {
                let v2 = *flags.index(j as usize);
                {
                    rt::temp!(t, LogMessageFatal);
                    if !(Self::bit_and_flag(v1, v2) == 0) {
                        construct_with_file_and_failure_msg(
                            t.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h"
                                .as_ptr(),
                            49,
                            c"BitAnd(v1, v2) == T{}".as_ptr(),
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<62>(
                            LogMessage::shl_i8::<40>(
                                LogMessage::internal_stream(t.live() as *mut LogMessage),
                                rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                            ),
                            rt::literal(b"BitFlagCombinationOf requires flags to be mutually exclusive.\0"),
                        ));
                    }
                }
                j = j.wrapping_add(1);
            }
            (*this).all_flags_combo = Self::bit_or_flag((*this).all_flags_combo, v1);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, prng: BitGenRef) -> Flag {
        let mut seed = DomainBaseFlagBitFlagCombinationOfImpl::maybe_get_random_seed_flag_bit_flag_combination_of_impl(
            this as *mut DomainBaseFlagBitFlagCombinationOfImpl,
            prng,
        );
        if seed.to_bool() {
            return *optional::<i32>::deref_mut(&raw mut seed);
        }
        0
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut Flag,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let to_switch = *VectorI32Allocator::index(
            &raw mut (*this).flags,
            choose_offset(VectorI32Allocator::size(&raw const (*this).flags), prng),
        );
        if !only_shrink || Self::bit_and_flag(*val, to_switch) != 0 {
            *val = Self::bit_xor_flag(*val, to_switch);
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, val: Flag) {
        if Self::bit_or_flag(val, (*this).all_flags_combo) != (*this).all_flags_combo {
            invalid_argument_error(
                ret,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Invalid bit flag combination.".as_ptr(),
                    __size: 29,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    72,
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                ),
            );
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> IntegralPrinter { autodetect_type_printer() }

    #[inline]
    pub unsafe fn bit_and_i32(a: i32, b: i32) -> Flag { a & b }

    #[inline]
    pub unsafe fn bit_and_flag(a: Flag, b: Flag) -> Flag { Self::bit_and_i32(a, b) }

    #[inline]
    pub unsafe fn bit_or_i32(a: i32, b: i32) -> Flag { a | b }

    #[inline]
    pub unsafe fn bit_or_flag(a: Flag, b: Flag) -> Flag { Self::bit_or_i32(a, b) }

    #[inline]
    pub unsafe fn bit_xor_i32(a: i32, b: i32) -> Flag { a ^ b }

    #[inline]
    pub unsafe fn bit_xor_flag(a: Flag, b: Flag) -> Flag { Self::bit_xor_i32(a, b) }
}

impl New<*mut BitFlagCombinationOfImpl, false, (), (), (), false> for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { BitFlagCombinationOfImpl::new_move(p1) }
}

impl ConstructCopy<*const BitFlagCombinationOfImpl, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for BitFlagCombinationOfImpl
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BitFlagCombinationOfImpl::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BitFlagCombinationOfImpl::destroy(this) }
}

impl rt::Destroy for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFlagCombinationOfImpl) { BitFlagCombinationOfImpl::destroy(this) }
}

impl Init<Flag> for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> Flag { BitFlagCombinationOfImpl::init(this, prng) }
}

impl Mutate<Flag, (), (), (), ()> for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn mutate(this: *mut Self, val: *mut Flag, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) {
        BitFlagCombinationOfImpl::mutate(this, val, prng, p3, only_shrink)
    }
}

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: T);
}

impl ValidateCorpusValue<Flag> for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, val: Flag) {
        BitFlagCombinationOfImpl::validate_corpus_value(ret, this, val)
    }
}

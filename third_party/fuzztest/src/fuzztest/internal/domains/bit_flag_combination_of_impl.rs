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

use crate::imports::construct_with_file_and_failure_msg;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::regexp::regexp_flags::Flag;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{Init, Mutate};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseFlag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::choose_offset;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{IntegralPrinter, autodetect_type_printer};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFlagCombinationOfImpl {
    pub base: DomainBaseFlag,
    pub flags: vector<i32, allocator<i32>>,
    pub all_flags_combo: Flag,
}

impl BitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: DomainBaseFlag::new_copy_domain_base_7(other as *const DomainBaseFlag),
            flags: vector::<i32, allocator<i32>>::new_copy(&raw const (*other).flags),
            all_flags_combo: (*other).all_flags_combo,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: DomainBaseFlag::new_move_domain_base_move(other as *mut DomainBaseFlag),
            flags: vector::<i32, allocator<i32>>::new_move(&raw mut (*other).flags),
            all_flags_combo: (*other).all_flags_combo,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).flags);
        DomainBaseFlag::destroy_4(this as *mut DomainBaseFlag);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, flags: Span<i32>) {
        *(this as *mut DomainBaseFlag) = DomainBaseFlag::new_flag();
        (*this).flags =
            vector::<i32, allocator<i32>>::with_first_first::<*const Flag, *const Flag>(flags.begin(), flags.end());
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
        let mut seed = DomainBaseFlag::maybe_get_random_seed_flag(this as *mut DomainBaseFlag, prng);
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
        let to_switch = *vector::<i32, allocator<i32>>::index_mut(
            &raw mut (*this).flags,
            choose_offset(vector::<i32, allocator<i32>>::size(&raw const (*this).flags), prng),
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
                string_view::of(c"Invalid bit flag combination."),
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

rt::forward!(BitFlagCombinationOfImpl as NewWithZone<*const BitFlagCombinationOfImpl, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(BitFlagCombinationOfImpl as NewWithZone<*mut BitFlagCombinationOfImpl, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(BitFlagCombinationOfImpl as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFlagCombinationOfImpl) { BitFlagCombinationOfImpl::destroy(this) }
}

rt::forward!(BitFlagCombinationOfImpl as Init<Flag>: init(this: *mut Self, prng: BitGenRef) -> Flag = Self::init);
rt::forward!(BitFlagCombinationOfImpl as Mutate<Flag, (), (), (), (), false>: mutate(this: *mut Self, val: *mut Flag, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool) = Self::mutate);

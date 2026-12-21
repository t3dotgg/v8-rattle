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
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::regexp::regexp_flags::Flag;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, ok_status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBaseFlag;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::choose_offset;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{IntegralPrinter, autodetect_type_printer};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFlagCombinationOfImpl {
    pub base: DomainBaseFlag,
    pub flags: vector<i32, allocator<i32>>,
    pub all_flags_combo: Flag,
}

rt::derives!(BitFlagCombinationOfImpl, base: DomainBaseFlag);

impl BitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: DomainBaseFlag::new_copy_domain_base_3(other.cast()),
            flags: vector::new_copy(other.flags.p()),
            all_flags_combo: other.all_flags_combo,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base: DomainBaseFlag::new_move_domain_base_move(other.cast()),
            flags: vector::new_move(other.flags.p()),
            all_flags_combo: other.all_flags_combo,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.flags.destroy();
        DomainBaseFlag::destroy_3(self);
    }

    #[inline]
    pub unsafe fn construct(&self, flags: Span<i32>) {
        *self.p().cast::<DomainBaseFlag>().m() = DomainBaseFlag::new_flag();
        self.m().flags = vector::with_first_first(flags.begin(), flags.end());
        self.m().all_flags_combo = 0;
        if !!flags.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                39,
                c"!flags.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<48>(Ptr::new(rt::literal(b"BitFlagCombinationOf requires a non empty list.\0"))),
            );
        }
        // Make sure they are mutually exclusive metadata, only_shrink and none are
        // empty.
        let mut i: i32 = 0;
        while (i as usize) < flags.size() {
            let v1 = *flags.index(i as usize);
            if !(v1 != 0) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                    45,
                    c"v1 != T{}".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                        .shl_i8::<46>(Ptr::new(rt::literal(b"BitFlagCombinationOf requires non zero flags.\0"))),
                );
            }
            let mut j = i.wrapping_add(1);
            while (j as usize) < flags.size() {
                let v2 = *flags.index(j as usize);
                if !(Self::bit_and_flag(v1, v2) == 0) {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h"
                            .as_ptr(),
                        49,
                        c"BitAnd(v1, v2) == T{}".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                            .shl_i8::<62>(Ptr::new(rt::literal(
                                b"BitFlagCombinationOf requires flags to be mutually exclusive.\0",
                            ))),
                    );
                }
                j = j.wrapping_add(1);
            }
            self.m().all_flags_combo = Self::bit_or_flag(self.all_flags_combo, v1);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn init(&self, prng: BitGenRef) -> Flag {
        let seed = self.maybe_get_random_seed_flag(prng);
        if seed.to_bool() {
            return *seed.deref_mut();
        }
        0
    }

    #[inline]
    pub unsafe fn mutate(&self, val: Ptr<Flag>, prng: BitGenRef, p3: Ptr<MutationMetadata>, only_shrink: bool) {
        let to_switch = *self.flags.index_mut(choose_offset(self.flags.size(), prng));
        if !only_shrink || Self::bit_and_flag(*val, to_switch) != 0 {
            *val.m() = Self::bit_xor_flag(*val, to_switch);
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, val: Flag) {
        if Self::bit_or_flag(val, self.all_flags_combo) != self.all_flags_combo {
            invalid_argument_error(
                ret,
                string_view::of(c"Invalid bit flag combination."),
                SourceLocation::current(
                    rt::zeroed!(PrivateTag),
                    72,
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".p(),
                ),
            );
            return;
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> IntegralPrinter { autodetect_type_printer() }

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

rt::forward!(BitFlagCombinationOfImpl as NewWithZone<Ptr<BitFlagCombinationOfImpl>, false, (), (), (), false>: new(other: Ptr<BitFlagCombinationOfImpl>) -> Self = Self::new_copy);

impl rt::Destroy for BitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFlagCombinationOfImpl) { BitFlagCombinationOfImpl::destroy(&*this) }
}

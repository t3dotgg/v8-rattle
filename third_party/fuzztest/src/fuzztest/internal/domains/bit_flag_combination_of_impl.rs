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

use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::copies::lib::__optional::optional::optional_Flag;
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Flag;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_Flag;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_1128;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ChooseOffset;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{AutodetectTypePrinter_Flag, IntegralPrinter};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFlagCombinationOfImpl_Flag {
    pub base: DomainBase_1128,
    pub flags_: vector_Flag,
    pub all_flags_combo_: Flag,
}

impl rt::Destroy for BitFlagCombinationOfImpl_Flag {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFlagCombinationOfImpl_Flag) { BitFlagCombinationOfImpl_Flag::dtor(this) }
}

impl BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_1128::new_DomainBase_1128_ref(p1 as *mut DomainBase_1128),
            flags_: vector_Flag::new_vector_Flag_ref(&raw mut (*p1).flags_),
            all_flags_combo_: (*p1).all_flags_combo_,
        }
    }

    #[inline]
    pub unsafe fn ctor_BitFlagCombinationOfImpl_Flag_ref(this: *mut Self, p1: *const Self) {
        DomainBase_1128::ctor(this as *mut DomainBase_1128, p1 as *const DomainBase_1128);
        vector_Flag::ctor(&raw mut (*this).flags_, &raw const (*p1).flags_);
        (*this).all_flags_combo_ = (*p1).all_flags_combo_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Flag::dtor(&raw mut (*this).flags_);
        DomainBase_1128::dtor(this as *mut DomainBase_1128);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, flags: Span_const_Flag) {
        *(this as *mut DomainBase_1128) = DomainBase_1128::new();
        vector_Flag::ctor_const_Flag_ptr_0(&raw mut (*this).flags_, flags.begin(), flags.end());
        (*this).all_flags_combo_ = 0;
        {
            rt::temp!(t_1, LogMessageFatal);
            if flags.empty() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                    39,
                    c"!flags.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_48(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"BitFlagCombinationOf requires a non empty list.".as_ptr() as *const [i8; 48],
                ));
            }
        }
        // Make sure they are mutually exclusive metadata, only_shrink and none are
        // empty.
        let mut i: i32 = 0;
        while (i as usize) < flags.size() {
            let v1 = *flags.op_index(i as usize);
            {
                rt::temp!(t_2, LogMessageFatal);
                if v1 == 0 {
                    ctor_i8_ptr_i32_i8_ptr(
                        t_2.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h"
                            .as_ptr(),
                        45,
                        c"v1 != T{}".as_ptr(),
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_46(
                        LogMessage::op_shl_40(
                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                            c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                        ),
                        c"BitFlagCombinationOf requires non zero flags.".as_ptr() as *const [i8; 46],
                    ));
                }
            }
            let mut j: i32 = i.wrapping_add(1);
            while (j as usize) < flags.size() {
                let v2 = *flags.op_index(j as usize);
                {
                    rt::temp!(t_3, LogMessageFatal);
                    if Self::BitAnd_Flag(v1, v2) != 0 {
                        ctor_i8_ptr_i32_i8_ptr(
                            t_3.p(),
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h"
                                .as_ptr(),
                            49,
                            c"BitAnd(v1, v2) == T{}".as_ptr(),
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_62(
                            LogMessage::op_shl_40(
                                LogMessage::InternalStream(t_3.live() as *mut LogMessage),
                                c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                            ),
                            c"BitFlagCombinationOf requires flags to be mutually exclusive.".as_ptr()
                                as *const [i8; 62],
                        ));
                    }
                }
                j = j.wrapping_add(1);
            }
            (*this).all_flags_combo_ = Self::BitOr_Flag((*this).all_flags_combo_, v1);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, prng: BitGenRef) -> Flag {
        let mut seed = DomainBase_1128::MaybeGetRandomSeed(this as *mut DomainBase_1128, prng);
        if seed.to_bool() {
            return *optional_Flag::__Cr_op_deref_71c9e(&raw mut seed);
        }
        0
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut Flag,
        prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let to_switch = *vector_Flag::op_index(
            &raw mut (*this).flags_,
            ChooseOffset(vector_Flag::size(&raw const (*this).flags_), prng),
        );
        if !only_shrink || Self::BitAnd_Flag(*val, to_switch) != 0 {
            *val = Self::BitXor_Flag(*val, to_switch);
        }
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, val: Flag) {
        if Self::BitOr_Flag(val, (*this).all_flags_combo_) != (*this).all_flags_combo_ {
            InvalidArgumentError(
                ret,
                string_view { __data_: c"Invalid bit flag combination.".as_ptr(), __size_: 29 },
                SourceLocation::current(
                    rt::zeroed!(SourceLocation_PrivateTag),
                    72,
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/bit_flag_combination_of_impl.h".as_ptr(),
                ),
            );
            return;
        }
        OkStatus(ret);
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_Flag() }

    #[inline]
    pub unsafe fn BitAnd_i32(a: i32, b: i32) -> Flag { a & b }

    #[inline]
    pub unsafe fn BitAnd_Flag(a: Flag, b: Flag) -> Flag { Self::BitAnd_i32(a, b) }

    #[inline]
    pub unsafe fn BitOr_i32(a: i32, b: i32) -> Flag { a | b }

    #[inline]
    pub unsafe fn BitOr_Flag(a: Flag, b: Flag) -> Flag { Self::BitOr_i32(a, b) }

    #[inline]
    pub unsafe fn BitXor_i32(a: i32, b: i32) -> Flag { a ^ b }

    #[inline]
    pub unsafe fn BitXor_Flag(a: Flag, b: Flag) -> Flag { Self::BitXor_i32(a, b) }
}

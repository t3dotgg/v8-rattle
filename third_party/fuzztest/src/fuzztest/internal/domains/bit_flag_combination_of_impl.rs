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
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::src::regexp::regexp_flags::Flag;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase_1128;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ChooseOffset;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, internal_AutodetectTypePrinter_658_46841,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFlagCombinationOfImpl_Flag {
    pub base: DomainBase_1128,
    pub flags_: vector_i32,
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
            base: DomainBase_1128::domain_implementor_new_T_a1dd5(p1 as *mut DomainBase_1128),
            flags_: vector_i32::__Cr_new_T_8c437(&raw mut (*p1).flags_),
            all_flags_combo_: (*p1).all_flags_combo_,
        }
    }

    #[inline]
    pub unsafe fn ctor_BitFlagCombinationOfImpl_Flag_ref(this: *mut Self, p1: *const Self) {
        DomainBase_1128::domain_implementor_ctor_T_3799d(this as *mut DomainBase_1128, p1 as *const DomainBase_1128);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).flags_, &raw const (*p1).flags_);
        (*this).all_flags_combo_ = (*p1).all_flags_combo_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).flags_);
        DomainBase_1128::domain_implementor_dtor_67ebf(this as *mut DomainBase_1128);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, flags: Span<i32, *const i32>) {
        *(this as *mut DomainBase_1128) = DomainBase_1128::domain_implementor_new_4635a();
        vector_i32::__Cr_ctor_T_T_211_ffbdf(&raw mut (*this).flags_, flags.begin(), flags.end());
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
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<48>(
                    LogMessage::op_shl_i8_array_ref::<40>(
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
            let v1 = *flags.absl_op_index_usize_const_f35fb(i as usize);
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
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<46>(
                        LogMessage::op_shl_i8_array_ref::<40>(
                            LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                            c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                        ),
                        c"BitFlagCombinationOf requires non zero flags.".as_ptr() as *const [i8; 46],
                    ));
                }
            }
            let mut j = i.wrapping_add(1);
            while (j as usize) < flags.size() {
                let v2 = *flags.absl_op_index_usize_const_f35fb(j as usize);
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
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<62>(
                            LogMessage::op_shl_i8_array_ref::<40>(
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
        let mut seed =
            DomainBase_1128::domain_implementor_MaybeGetRandomSeed_BitGenRef_41c5a(this as *mut DomainBase_1128, prng);
        if seed.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut seed);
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
        let to_switch = *vector_i32::op_index(
            &raw mut (*this).flags_,
            ChooseOffset(vector_i32::size(&raw const (*this).flags_), prng),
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Invalid bit flag combination.".as_ptr(),
                    __size_: 29,
                    _of: std::marker::PhantomData,
                },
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
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { internal_AutodetectTypePrinter_658_46841() }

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

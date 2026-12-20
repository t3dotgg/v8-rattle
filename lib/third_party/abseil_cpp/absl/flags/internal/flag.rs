//
// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/flags/internal/flag.h

use crate::imports::{FlagImpl_VTABLE, Name, Read, ReadOneBool, ReadOneWord, RegisterCommandLineFlag, SetCallback};
use crate::lib::__atomic::atomic::{__atomic_base_isize_0, atomic_isize, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__optional::optional::{optional_string, optional_usize};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::once_flag;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{
    FastTypeId_Duration, FastTypeId_TimeBudgetType, FastTypeId_bool, FastTypeId_optional_bool,
    FastTypeId_optional_string, FastTypeId_optional_usize, FastTypeId_string, FastTypeId_usize,
};
use crate::lib::third_party::abseil_cpp::absl::flags::commandlineflag::CommandLineFlag;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::sequence_lock::SequenceLock;
use crate::lib::third_party::abseil_cpp::absl::flags::marshalling::{
    ParseFlag_Duration, ParseFlag_TimeBudgetType, ParseFlag_bool, ParseFlag_optional_bool, ParseFlag_optional_string,
    ParseFlag_optional_usize, ParseFlag_string, ParseFlag_usize, UnparseFlag_Duration, UnparseFlag_TimeBudgetType,
    UnparseFlag_bool, UnparseFlag_optional_bool, UnparseFlag_optional_string, UnparseFlag_optional_usize,
    UnparseFlag_string, UnparseFlag_usize,
};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::Mutex;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::test_::unittests::copies::lib::__atomic::atomic::{__atomic_base_MaskedPointer_0, atomic_MaskedPointer};
use crate::test_::unittests::copies::lib::__bit::bit_cast::{
    bit_cast_3d99, bit_cast_68ea, bit_cast_FlagValueAndInitBit_bool_isize, bit_cast_void_ptr_FastTypeIdType,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_AlignedSpace_0b67f, __Cr_allocator_AlignedSpace_0f074, __Cr_allocator_AlignedSpace_36c80,
    __Cr_allocator_AlignedSpace_3cb66, __Cr_allocator_AlignedSpace_3edb0, __Cr_allocator_AlignedSpace_6a8d4,
    __Cr_allocator_AlignedSpace_a841a, __Cr_allocator_AlignedSpace_f7226,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_AlignedSpace_19c1b, __Cr_allocator_traits_allocator_AlignedSpace_212ce,
    __Cr_allocator_traits_allocator_AlignedSpace_26597, __Cr_allocator_traits_allocator_AlignedSpace_2e40c,
    __Cr_allocator_traits_allocator_AlignedSpace_38224, __Cr_allocator_traits_allocator_AlignedSpace_a8904,
    __Cr_allocator_traits_allocator_AlignedSpace_ce619, __Cr_allocator_traits_allocator_AlignedSpace_f875d,
};
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{
    AbslFlagDefaultGenForcontinue_after_crash, AbslFlagDefaultGenForcorpus_database, AbslFlagDefaultGenForexecution_id,
    AbslFlagDefaultGenForfuzz, AbslFlagDefaultGenForfuzz_for, AbslFlagDefaultGenForinternal_centipede_command,
    AbslFlagDefaultGenForinternal_crashing_input_to_reproduce, AbslFlagDefaultGenForinternal_override_fuzz_test,
    AbslFlagDefaultGenForinternal_override_total_time_limit, AbslFlagDefaultGenForjobs,
    AbslFlagDefaultGenForlist_fuzz_tests, AbslFlagDefaultGenForprint_subprocess_log,
    AbslFlagDefaultGenForreplay_corpus, AbslFlagDefaultGenForreplay_corpus_for,
    AbslFlagDefaultGenForreplay_crash_attempts, AbslFlagDefaultGenForreproduce_findings_as_separate_tests,
    AbslFlagDefaultGenForrss_limit_mb, AbslFlagDefaultGenForstack_limit_kb,
    AbslFlagDefaultGenForsubprocess_cleanup_timeout, AbslFlagDefaultGenFortime_budget_type,
    AbslFlagDefaultGenFortime_limit_per_input, AbslFlagDefaultGenForunguided,
    AbslFlagDefaultGenForupdate_corpus_database,
};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;

pub type FlagOp = i32;
pub mod flag_op {
    pub const kAlloc: i32 = 0;
    pub const kDelete: i32 = 1;
    pub const kCopy: i32 = 2;
    pub const kCopyConstruct: i32 = 3;
    pub const kSizeof: i32 = 4;
    pub const kFastTypeId: i32 = 5;
    pub const kRuntimeTypeId: i32 = 6;
    pub const kParse: i32 = 7;
    pub const kUnparse: i32 = 8;
    pub const kValueOffset: i32 = 9;
}

// Returns an address of RTTI's typeid(T).
#[inline]
pub unsafe fn GenRuntimeTypeId_Duration() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_bool() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_TimeBudgetType() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_optional_bool() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_optional_string() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_optional_usize() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_string() -> *const type_info { std::ptr::null::<type_info>() }

#[inline]
pub unsafe fn GenRuntimeTypeId_usize() -> *const type_info { std::ptr::null::<type_info>() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_100 {
    pub value: [i8; 100],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_103 {
    pub value: [i8; 103],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_105 {
    pub value: [i8; 105],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_115 {
    pub value: [i8; 115],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_121 {
    pub value: [i8; 121],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_125 {
    pub value: [i8; 125],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_137 {
    pub value: [i8; 137],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_153 {
    pub value: [i8; 153],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_161 {
    pub value: [i8; 161],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_162 {
    pub value: [i8; 162],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_177 {
    pub value: [i8; 177],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_185 {
    pub value: [i8; 185],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_224 {
    pub value: [i8; 224],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_237 {
    pub value: [i8; 237],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_507 {
    pub value: [i8; 507],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_530 {
    pub value: [i8; 530],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_598 {
    pub value: [i8; 598],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_59 {
    pub value: [i8; 59],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_63 {
    pub value: [i8; 63],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_713 {
    pub value: [i8; 713],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_752 {
    pub value: [i8; 752],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedCharArray_846 {
    pub value: [i8; 846],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpMsg {
    pub literal: *const i8,
}

impl FlagHelpMsg {
    #[inline(always)]
    pub unsafe fn gen_func(&self) -> *mut Option<unsafe extern "C" fn(*mut string)> {
        &raw const *self as *mut Option<unsafe extern "C" fn(*mut string)>
    }
}

impl FlagHelpMsg {
    #[inline]
    pub unsafe fn new(help_msg: *const i8) -> Self { Self { literal: help_msg } }
}

pub type FlagHelpKind = u8;
pub mod flag_help_kind {
    pub const kLiteral: u8 = 0;
    pub const kGenFunc: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpArg {
    pub source: FlagHelpMsg,
    pub kind: FlagHelpKind,
}

// These two HelpArg overloads allows us to select at compile time one of two
// way to pass Help argument to absl::Flag. We'll be passing
// AbslFlagHelpGenFor##name as Gen and integer 0 as a single argument to prefer
// first overload if possible. If help message is evaluatable on constexpr
// context We'll be able to make FixedCharArray out of it and we'll choose first
// overload. In this case the help message expression is immediately evaluated
// and is used to construct the absl::Flag. No additional code is generated by
// ABSL_FLAG Otherwise SFINAE kicks in and first overload is dropped from the
// consideration, in which case the second overload will be used. The second
// overload does not attempt to evaluate the help message expression
// immediately and instead delays the evaluation by returning the function
// pointer (&T::NonConst) generating the help message when necessary. This is
// evaluatable in constexpr context, but the cost is an extra function being
// generated in the ABSL_FLAG code.
#[inline]
pub unsafe fn HelpArg_b30a(value: *const FixedCharArray_507) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_afce(value: *const FixedCharArray_752) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_4ce5(value: *const FixedCharArray_121) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_AbslFlagHelpGenForfuzz_713(value: *const FixedCharArray_713) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_AbslFlagHelpGenForfuzz_for_530(value: *const FixedCharArray_530) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_9b71(value: *const FixedCharArray_115) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_b9f7(value: *const FixedCharArray_161) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_7999(value: *const FixedCharArray_125) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_51ef(value: *const FixedCharArray_185) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_AbslFlagHelpGenForjobs_237(value: *const FixedCharArray_237) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_73b2(value: *const FixedCharArray_162) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_ceed(value: *const FixedCharArray_63) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_2530(value: *const FixedCharArray_846) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_6347(value: *const FixedCharArray_598) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_60cb(value: *const FixedCharArray_59) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_9298(value: *const FixedCharArray_100) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_beaf(value: *const FixedCharArray_103) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_b761(value: *const FixedCharArray_105) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_9ecc(value: *const FixedCharArray_137) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_accc(value: *const FixedCharArray_224) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_cfb9(value: *const FixedCharArray_177) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_AbslFlagHelpGenForunguided_153(value: *const FixedCharArray_153) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[inline]
pub unsafe fn HelpArg_53c7(value: *const FixedCharArray_237) -> FlagHelpArg {
    FlagHelpArg { source: FlagHelpMsg::new(&raw const (*value).value as *const i8), kind: flag_help_kind::kLiteral }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultSrc {
    pub long_value: isize,
}

impl FlagDefaultSrc {
    #[inline(always)]
    pub unsafe fn bool_value(&self) -> *mut bool { &raw const *self as *mut bool }

    #[inline(always)]
    pub unsafe fn short_value(&self) -> *mut i16 { &raw const *self as *mut i16 }

    #[inline(always)]
    pub unsafe fn unsigned_short_value(&self) -> *mut u16 { &raw const *self as *mut u16 }

    #[inline(always)]
    pub unsafe fn int_value(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn unsigned_int_value(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn unsigned_long_value(&self) -> *mut usize { &raw const *self as *mut usize }

    #[inline(always)]
    pub unsafe fn long_long_value(&self) -> *mut i64 { &raw const *self as *mut i64 }

    #[inline(always)]
    pub unsafe fn unsigned_long_long_value(&self) -> *mut u64 { &raw const *self as *mut u64 }

    #[inline(always)]
    pub unsafe fn double_value(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn float_value(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn dynamic_value(&self) -> *mut *mut rt::c_void { &raw const *self as *mut *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn gen_func(&self) -> *mut Option<unsafe extern "C" fn(*mut rt::c_void)> {
        &raw const *self as *mut Option<unsafe extern "C" fn(*mut rt::c_void)>
    }
}

impl FlagDefaultSrc {
    #[inline]
    pub unsafe fn new(gen_func_arg: Option<unsafe fn(*mut rt::c_void)>) -> Self {
        let mut this = Self { long_value: 0 };
        *this.gen_func() = rt::c_callback(gen_func_arg);
        this
    }

    #[inline]
    pub unsafe fn new_bool(value: bool) -> Self {
        let mut this = Self { long_value: 0 };
        *this.bool_value() = value;
        this
    }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self {
        let mut this = Self { long_value: 0 };
        *this.unsigned_long_value() = value;
        this
    }
}

pub type FlagDefaultKind = u8;
pub mod flag_default_kind {
    pub const kDynamicValue: u8 = 0;
    pub const kGenFunc: u8 = 1;
    pub const kOneWord: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagDefaultArg {
    pub source: FlagDefaultSrc,
    pub kind: FlagDefaultKind,
}

#[inline]
pub unsafe fn InitDefaultValue_Duration(t: Duration) -> Duration { t }

#[inline]
pub unsafe fn InitDefaultValue_bool(t: bool) -> bool { t }

#[inline]
pub unsafe fn InitDefaultValue_TimeBudgetType(t: TimeBudgetType) -> TimeBudgetType { t }

#[inline]
pub unsafe fn InitDefaultValue_optional_bool(t: optional_bool) -> optional_bool { t }

#[inline]
pub unsafe fn InitDefaultValue_optional_string(ret: *mut optional_string, t: *mut optional_string) {
    optional_string::__Cr_ctor_optional_string_ref_861b4(ret, t);
}

#[inline]
pub unsafe fn InitDefaultValue_optional_usize(t: optional_usize) -> optional_usize { t }

#[inline]
pub unsafe fn InitDefaultValue_string(ret: *mut string, t: *mut string) { string::__Cr_ctor_string_ref_c350e(ret, t); }

#[inline]
pub unsafe fn InitDefaultValue_usize(t: usize) -> usize { t }

#[inline]
pub unsafe fn DefaultArg_bool_b9ee(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(
            AbslFlagDefaultGenForcontinue_after_crash { value: InitDefaultValue_bool(false) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_3511(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(
            AbslFlagDefaultGenForlist_fuzz_tests { value: InitDefaultValue_bool(false) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_63fa(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(
            AbslFlagDefaultGenForprint_subprocess_log { value: InitDefaultValue_bool(false) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_4d2a(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(
            AbslFlagDefaultGenForreproduce_findings_as_separate_tests { value: InitDefaultValue_bool(false) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_bool_dc5d(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_bool(AbslFlagDefaultGenForunguided { value: InitDefaultValue_bool(false) }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_14fb(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(
            AbslFlagDefaultGenForreplay_crash_attempts { value: InitDefaultValue_usize(1) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_7997(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(AbslFlagDefaultGenForrss_limit_mb { value: InitDefaultValue_usize(0) }.value),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_usize_c629(p1: i32) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new_usize(
            AbslFlagDefaultGenForstack_limit_kb { value: InitDefaultValue_usize(128) }.value,
        ),
        kind: flag_default_kind::kOneWord,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_a03c(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz_for::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_a4c7(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_override_total_time_limit::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_75c0(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplay_corpus_for::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_c972(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForsubprocess_cleanup_timeout::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_Duration_0b55(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortime_limit_per_input::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_TimeBudgetType_79d5(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenFortime_budget_type::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_bool_a38a(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForupdate_corpus_database::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_9931(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForexecution_id::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_6ea2(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_centipede_command::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_d29e(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_crashing_input_to_reproduce::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_string_9047(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForinternal_override_fuzz_test::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_optional_usize_b621(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForjobs::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_86cd(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForcorpus_database::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_AbslFlagDefaultGenForfuzz(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForfuzz::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

#[inline]
pub unsafe fn DefaultArg_string_98a1(p1: i8) -> FlagDefaultArg {
    FlagDefaultArg {
        source: FlagDefaultSrc::new(Some(AbslFlagDefaultGenForreplay_corpus::Gen)),
        kind: flag_default_kind::kGenFunc,
    }
}

pub type FlagValueStorageKind = u8;
pub mod flag_value_storage_kind {
    pub const kValueAndInitBit: u8 = 0;
    pub const kOneWordAtomic: u8 = 1;
    pub const kSequenceLocked: u8 = 2;
    pub const kHeapAllocated: u8 = 3;
}

// This constexpr function returns the storage kind for the given flag value
// type.
#[inline]
pub unsafe fn StorageKind_Duration() -> FlagValueStorageKind { flag_value_storage_kind::kSequenceLocked }

#[inline]
pub unsafe fn StorageKind_bool() -> FlagValueStorageKind { flag_value_storage_kind::kValueAndInitBit }

#[inline]
pub unsafe fn StorageKind_TimeBudgetType() -> FlagValueStorageKind { flag_value_storage_kind::kValueAndInitBit }

#[inline]
pub unsafe fn StorageKind_optional_bool() -> FlagValueStorageKind { flag_value_storage_kind::kValueAndInitBit }

#[inline]
pub unsafe fn StorageKind_optional_string() -> FlagValueStorageKind { flag_value_storage_kind::kHeapAllocated }

#[inline]
pub unsafe fn StorageKind_optional_usize() -> FlagValueStorageKind { flag_value_storage_kind::kSequenceLocked }

#[inline]
pub unsafe fn StorageKind_string() -> FlagValueStorageKind { flag_value_storage_kind::kHeapAllocated }

#[inline]
pub unsafe fn StorageKind_usize() -> FlagValueStorageKind { flag_value_storage_kind::kOneWordAtomic }

// This is a base class for the storage classes used by kOneWordAtomic and
// kValueAndInitBit storage kinds. It literally just stores the one word value
// as an atomic. By default, it is initialized to a magic value that is unlikely
// a valid value for the flag value type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagOneWordValue {
    pub value: atomic_isize,
}

impl FlagOneWordValue {
    #[inline]
    pub unsafe fn Uninitialized() -> isize { -6076574518398440533 }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: atomic_isize::new(Self::Uninitialized()) } }

    #[inline]
    pub unsafe fn new_isize(v: isize) -> Self { Self { value: atomic_isize::new(v) } }
}

// This class represents a memory layout used by kValueAndInitBit storage kind.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagValueAndInitBit_bool {
    pub value: bool,
    // Use an int instead of a bool to guarantee that a non-zero value has
    // a bit set.
    pub init: u8,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagValueAndInitBit_TimeBudgetType {
    pub value: TimeBudgetType,
    // Use an int instead of a bool to guarantee that a non-zero value has
    // a bit set.
    pub init: u8,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagValueAndInitBit_optional_bool {
    pub value: optional_bool,
    // Use an int instead of a bool to guarantee that a non-zero value has
    // a bit set.
    pub init: u8,
}

// This class implements an aligned pointer with two options stored via masks
// in unused bits of the pointer value (due to alignment requirement).
//  - IsUnprotectedReadCandidate - indicates that the value can be switched to
//    unprotected read without a lock.
//  - HasBeenRead - indicates that the value has been read at least once.
//  - AllowsUnprotectedRead - combination of the two options above and indicates
//    that the value can now be read without a lock.
// Further details of these options and their use is covered in the description
// of the FlagValue<T, FlagValueStorageKind::kHeapAllocated> specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskedPointer {
    pub ptr_: *mut rt::c_void,
}

impl MaskedPointer {
    #[inline]
    pub unsafe fn new(rhs: *mut rt::c_void) -> Self { Self { ptr_: rhs } }

    #[inline(always)]
    pub unsafe fn Ptr(self) -> *mut rt::c_void { (self.ptr_ as usize & Self::kPtrValueMask) as *mut rt::c_void }

    #[inline(always)]
    pub unsafe fn AllowsUnprotectedRead(self) -> bool {
        (self.ptr_ as usize & Self::kAllowsUnprotectedRead) == Self::kAllowsUnprotectedRead
    }

    // Masks
    // Indicates that the flag value either default or originated from command
    // line.
    pub const kUnprotectedReadCandidate: usize = 1;

    // Indicates that flag has been read.
    pub const kHasBeenRead: usize = 2;

    pub const kAllowsUnprotectedRead: usize = Self::kUnprotectedReadCandidate | Self::kHasBeenRead;

    pub const kPtrValueMask: usize = !Self::kAllowsUnprotectedRead;
}

// This class implements a type erased storage of the heap allocated flag value.
// It is used as a base class for the storage class for kHeapAllocated storage
// kind. The initial_buffer is expected to have an alignment of at least
// MaskedPointer::RequiredAlignment(), so that the bits used by the
// MaskedPointer to store masks are set to 0. This guarantees that value starts
// in an uninitialized state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagMaskedPointerValue {
    pub value: atomic_MaskedPointer,
}

impl FlagMaskedPointerValue {
    #[inline]
    pub unsafe fn new(initial_buffer: *mut rt::c_void) -> Self {
        Self { value: atomic_MaskedPointer::new(MaskedPointer::new(initial_buffer)) }
    }
}

// This specialization represents the storage of flag values types with the
// kValueAndInitBit storage kind. It is based on the FlagOneWordValue class
// and relies on memory layout in FlagValueAndInitBit<T> to indicate that the
// value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_bool_0 {
    pub base: FlagOneWordValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_TimeBudgetType_0 {
    pub base: FlagOneWordValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_optional_bool_0 {
    pub base: FlagOneWordValue,
}

impl FlagValue_bool_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new_isize(0) } }
}

impl FlagValue_TimeBudgetType_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new_isize(0) } }
}

impl FlagValue_optional_bool_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new_isize(0) } }
}

impl FlagValue_bool_0 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut bool) -> bool {
        let storage = __atomic_base_isize_0::load(&raw const (*this).base.value.base.base, memory_order_acquire);
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst = bit_cast_FlagValueAndInitBit_bool_isize(&raw const storage).value;
        true
    }
}

impl FlagValue_TimeBudgetType_0 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut TimeBudgetType) -> bool {
        let storage = __atomic_base_isize_0::load(&raw const (*this).base.value.base.base, memory_order_acquire);
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst = bit_cast_68ea(&raw const storage).value;
        true
    }
}

impl FlagValue_optional_bool_0 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut optional_bool) -> bool {
        let storage = __atomic_base_isize_0::load(&raw const (*this).base.value.base.base, memory_order_acquire);
        if storage == 0 {
            // This assert is to ensure that the initialization inside FlagImpl::Init
            // is able to set init member correctly.
            return false;
        }
        *dst = bit_cast_3d99(&raw const storage).value;
        true
    }
}

// This specialization represents the storage of flag values types with the
// kOneWordAtomic storage kind. It is based on the FlagOneWordValue class
// and relies on the magic uninitialized state of default constructed instead of
// FlagOneWordValue to indicate that the value has been initialized or not.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_usize_1 {
    pub base: FlagOneWordValue,
}

impl FlagValue_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: FlagOneWordValue::new() } }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut usize) -> bool {
        let one_word_val = __atomic_base_isize_0::load(&raw const (*this).base.value.base.base, memory_order_acquire);
        if one_word_val == FlagOneWordValue::Uninitialized() {
            return false;
        }
        *dst = rt::bit_cast(one_word_val);
        true
    }
}

// This specialization represents the storage of flag values types with the
// kSequenceLocked storage kind. This storage is used by trivially copyable
// types with size greater than 8 bytes. This storage relies on uninitialized
// state of the SequenceLock to indicate that the value has been initialized or
// not. This storage also provides lock-free read access to the underlying
// value once it is initialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_Duration_2 {
    pub value_words: [atomic_usize; 2],
}

impl FlagValue_Duration_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { value_words: [rt::zeroed!(atomic_usize); 2] };
        rt::construct_array(&raw mut this.value_words as *mut atomic_usize, 2usize, |e_1| *e_1 = atomic_usize::new());
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_optional_usize_2 {
    pub value_words: [atomic_usize; 2],
}

impl FlagValue_optional_usize_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { value_words: [rt::zeroed!(atomic_usize); 2] };
        rt::construct_array(&raw mut this.value_words as *mut atomic_usize, 2usize, |e_1| *e_1 = atomic_usize::new());
        this
    }
}

impl FlagValue_Duration_2 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, lock: *const SequenceLock, dst: *mut Duration) -> bool {
        SequenceLock::TryRead(
            lock,
            dst as *mut rt::c_void,
            &raw const (*this).value_words as *const atomic_usize,
            size_of::<Duration>(),
        )
    }
}

impl FlagValue_optional_usize_2 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, lock: *const SequenceLock, dst: *mut optional_usize) -> bool {
        SequenceLock::TryRead(
            lock,
            dst as *mut rt::c_void,
            &raw const (*this).value_words as *const atomic_usize,
            size_of::<optional_usize>(),
        )
    }
}

// This specialization represents the storage of flag values types with the
// kHeapAllocated storage kind. This is a storage of last resort and is used
// if none of other storage kinds are applicable.
//
// Generally speaking the values with this storage kind can't be accessed
// atomically and thus can't be read without holding a lock. If we would ever
// want to avoid the lock, we'd need to leak the old value every time new flag
// value is being set (since we are in danger of having a race condition
// otherwise).
//
// Instead of doing that, this implementation attempts to cater to some common
// use cases by allowing at most 2 values to be leaked - default value and
// value set from the command line.
//
// This specialization provides an initial buffer for the first flag value. This
// is where the default value is going to be stored. We attempt to reuse this
// buffer if possible, including storing the value set from the command line
// there.
//
// As long as we only read this value, we can access it without a lock (in
// practice we still use the lock for the very first read to be able set
// "has been read" option on this flag).
//
// If flag is specified on the command line we store the parsed value either
// in the internal buffer (if the default value never been read) or we leak the
// default value and allocate the new storage for the parse value. This value is
// also a candidate for an unprotected read. If flag is set programmatically
// after the command line is parsed, the storage for this value is going to be
// leaked. Note that in both scenarios we are not going to have a real leak.
// Instead we'll store the leaked value pointers in the internal freelist to
// avoid triggering the memory leak checker complains.
//
// If the flag is ever set programmatically, it stops being the candidate for an
// unprotected read, and any follow up access to the flag value requires a lock.
// Note that if the value if set programmatically before the command line is
// parsed, we can switch back to enabling unprotected reads for that value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_optional_string_3 {
    pub base: FlagMaskedPointerValue,
    pub buffer: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagValue_string_3 {
    pub base: FlagMaskedPointerValue,
    pub buffer: [i8; 24],
}

impl FlagValue_optional_string_3 {
    // We const initialize the value with unmasked pointer to the internal buffer,
    // making sure it is not a candidate for unprotected read. This way we can
    // ensure Init is done before any access to the flag value.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut FlagMaskedPointerValue) =
            FlagMaskedPointerValue::new(&raw mut (*this).buffer[0] as *mut rt::c_void);
        (*this).buffer = [0; 32];
    }
}

impl FlagValue_string_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut FlagMaskedPointerValue) =
            FlagMaskedPointerValue::new(&raw mut (*this).buffer[0] as *mut rt::c_void);
        (*this).buffer = [0; 24];
    }
}

impl FlagValue_optional_string_3 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut optional_string) -> bool {
        let ptr_value = __atomic_base_MaskedPointer_0::load(&raw const (*this).base.value.base, memory_order_acquire);
        if ptr_value.AllowsUnprotectedRead() {
            optional_string::__Cr_ctor_optional_string_ref_430f6(dst, ptr_value.Ptr() as *const optional_string);
            dst;
            return true;
        }
        false
    }
}

impl FlagValue_string_3 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, p1: *const SequenceLock, dst: *mut string) -> bool {
        let ptr_value = __atomic_base_MaskedPointer_0::load(&raw const (*this).base.value.base, memory_order_acquire);
        if ptr_value.AllowsUnprotectedRead() {
            string::__Cr_ctor_string_ref_366d5(dst, ptr_value.Ptr() as *const string);
            dst;
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagCallback {
    pub func: Option<unsafe extern "C" fn()>,
    pub guard: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImpl {
    pub base: CommandLineFlag,
    // Flags name passed to ABSL_FLAG as second arg.
    pub name_: *const i8,
    // Flags type passed to ABSL_FLAG as first arg.
    pub type_name_: *const i8,
    // The file name where ABSL_FLAG resides.
    pub filename_: *const i8,
    // Type-specific operations vtable.
    pub op_:
        Option<unsafe extern "C" fn(FlagOp, *const rt::c_void, *mut rt::c_void, *mut rt::c_void) -> *mut rt::c_void>,
    // Help message literal or function to generate it.
    pub help_: FlagHelpMsg,
    pub bits_48: u8,
    pub bits_49: u8,
    // Unique tag for absl::call_once call to initialize this flag.
    pub init_control_: once_flag,
    // Sequence lock / mutation counter.
    pub seq_lock_: SequenceLock,
    // Optional flag's callback and absl::Mutex to guard the invocations.
    pub callback_: *mut FlagCallback,
    // Either a pointer to the function generating the default value based on the
    // value specified in ABSL_FLAG or pointer to the dynamically set default
    // value via SetCommandLineOptionWithMode. def_kind_ is used to distinguish
    // these two cases.
    pub default_value_: FlagDefaultSrc,
    // This is reserved space for an absl::Mutex to guard flag data. It will be
    // initialized in FlagImpl::Init via placement new.
    // We can't use "absl::Mutex data_guard_", since this class is not literal.
    // We do not want to use "absl::Mutex* data_guard_", since this would require
    // heap allocation during initialization, which is both slows program startup
    // and can fail. Using reserved space + placement new allows us to avoid both
    // problems.
    pub data_guard_: [u8; 8],
}

impl FlagImpl {
    // Indicates if help message was supplied as literal or generator func.
    #[inline(always)]
    pub unsafe fn help_source_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 0, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set_help_source_kind_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_48, 0, 1, value as u8) }

    // Kind of storage this flag is using for the flag's value.
    #[inline(always)]
    pub unsafe fn value_storage_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_48, 1, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_value_storage_kind_(&mut self, value: u8) {
        rt::bits_set(&raw mut self.bits_48, 1, 2, value as u8)
    }

    // def_kind_ is not guard by DataGuard() since it is accessed in Init without
    // locks.
    #[inline(always)]
    pub unsafe fn def_kind_(&self) -> u8 { rt::bits_get(&raw const self.bits_49, 0, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set_def_kind_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_49, 0, 2, value as u8) }

    // Has this flag's value been modified?
    #[inline(always)]
    pub unsafe fn modified_(&self) -> bool { rt::bits_get(&raw const self.bits_49, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_modified_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_49, 2, 1, value as u8) }

    // Has this flag been specified on command line.
    #[inline(always)]
    pub unsafe fn on_command_line_(&self) -> bool { rt::bits_get(&raw const self.bits_49, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_on_command_line_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_49, 3, 1, value as u8)
    }
}

impl FlagImpl {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        op: Option<unsafe fn(FlagOp, *const rt::c_void, *mut rt::c_void, *mut rt::c_void) -> *mut rt::c_void>,
        help: FlagHelpArg,
        value_kind: FlagValueStorageKind,
        default_arg: FlagDefaultArg,
    ) -> Self {
        let mut this = Self {
            base: CommandLineFlag::new(),
            name_: name,
            type_name_: type_name,
            filename_: filename,
            op_: rt::c_callback(op),
            help_: help.source,
            bits_48: 0,
            bits_49: 0,
            init_control_: rt::room!(once_flag),
            seq_lock_: rt::room!(SequenceLock),
            callback_: std::ptr::null_mut::<FlagCallback>(),
            default_value_: rt::room!(FlagDefaultSrc),
            data_guard_: rt::room!([u8; 8]),
        };
        this.base.vptr = (FlagImpl_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this.set_help_source_kind_(help.kind);
        this.set_value_storage_kind_(value_kind);
        this.set_def_kind_(default_arg.kind);
        this.init_control_ = once_flag::new();
        this.seq_lock_ = SequenceLock::new();
        this.callback_ = std::ptr::null_mut::<FlagCallback>();
        this.default_value_ = default_arg.source;
        this.data_guard_ = [0; 8];
        this
    }

    #[inline]
    pub unsafe fn Read(this: *const Self, value: *mut bool) { *value = ReadOneBool(this); }

    #[inline]
    pub unsafe fn Read_usize_0(this: *const Self, value: *mut usize) {
        let v = ReadOneWord(this);
        (value as *mut isize).write_unaligned(v);
    }

    #[inline]
    pub unsafe fn Read_TimeBudgetType_0(this: *const Self, value: *mut TimeBudgetType) {
        *value = bit_cast_68ea(&ReadOneWord(this)).value;
    }

    #[inline]
    pub unsafe fn Read_optional_bool_0(this: *const Self, value: *mut optional_bool) {
        *value = bit_cast_3d99(&ReadOneWord(this)).value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_Duration {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_Duration_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_bool {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_bool_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_TimeBudgetType {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_TimeBudgetType_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_bool {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_optional_bool_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_string {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_optional_string_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_usize {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_optional_usize_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_string {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_string_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_usize {
    // Flag's data
    // The implementation depends on value_ field to be placed exactly after the
    // impl_ field, so that impl_ can figure out the offset to the value and
    // access it.
    pub impl_: FlagImpl,
    pub value_: FlagValue_usize_1,
}

impl Flag_Duration {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(FlagOps_Duration),
                help,
                StorageKind_Duration(),
                default_arg,
            ),
            value_: FlagValue_Duration_2::new(),
        }
    }
}

impl Flag_bool {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(name, type_name, filename, Some(FlagOps_bool), help, StorageKind_bool(), default_arg),
            value_: FlagValue_bool_0::new(),
        }
    }
}

impl Flag_TimeBudgetType {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(FlagOps_TimeBudgetType),
                help,
                StorageKind_TimeBudgetType(),
                default_arg,
            ),
            value_: FlagValue_TimeBudgetType_0::new(),
        }
    }
}

impl Flag_optional_bool {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(FlagOps_optional_bool),
                help,
                StorageKind_optional_bool(),
                default_arg,
            ),
            value_: FlagValue_optional_bool_0::new(),
        }
    }
}

impl Flag_optional_string {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        (*this).impl_ = FlagImpl::new(
            name,
            type_name,
            filename,
            Some(FlagOps_optional_string),
            help,
            StorageKind_optional_string(),
            default_arg,
        );
        FlagValue_optional_string_3::ctor(&raw mut (*this).value_);
    }
}

impl Flag_optional_usize {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(FlagOps_optional_usize),
                help,
                StorageKind_optional_usize(),
                default_arg,
            ),
            value_: FlagValue_optional_usize_2::new(),
        }
    }
}

impl Flag_string {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) {
        (*this).impl_ =
            FlagImpl::new(name, type_name, filename, Some(FlagOps_string), help, StorageKind_string(), default_arg);
        FlagValue_string_3::ctor(&raw mut (*this).value_);
    }
}

impl Flag_usize {
    #[inline]
    pub unsafe fn new(
        name: *const i8,
        type_name: *const i8,
        filename: *const i8,
        help: FlagHelpArg,
        default_arg: FlagDefaultArg,
    ) -> Self {
        Self {
            impl_: FlagImpl::new(
                name,
                type_name,
                filename,
                Some(FlagOps_usize),
                help,
                StorageKind_usize(),
                default_arg,
            ),
            value_: FlagValue_usize_1::new(),
        }
    }
}

impl Flag_optional_usize {
    // CommandLineFlag interface
    #[inline]
    pub unsafe fn Name(this: *const Self) -> string_view { Name(&raw const (*this).impl_) }
}

impl Flag_Duration {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> Duration {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_Duration_Get_U::new();
        if !FlagValue_Duration_2::Get(&raw const (*this).value_, &raw const (*this).impl_.seq_lock_, &raw mut u.value) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        u.value
    }
}

impl Flag_bool {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> bool {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_bool_Get_U::new();
        if !FlagValue_bool_0::Get(&raw const (*this).value_, &raw const (*this).impl_.seq_lock_, &raw mut u.value) {
            FlagImpl::Read(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_TimeBudgetType {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> TimeBudgetType {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_TimeBudgetType_Get_U::new();
        if !FlagValue_TimeBudgetType_0::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            FlagImpl::Read_TimeBudgetType_0(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_optional_bool {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> optional_bool {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_optional_bool_Get_U::new();
        if !FlagValue_optional_bool_0::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            FlagImpl::Read_optional_bool_0(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

impl Flag_optional_string {
    #[inline(always)]
    pub unsafe fn Get(ret: *mut optional_string, this: *const Self) {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_optional_string_Get_U::new();
        let _u = rt::guard(&raw mut u);
        if !FlagValue_optional_string_3::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        optional_string::__Cr_ctor_optional_string_ref_861b4(ret, &raw mut u.value);
    }
}

impl Flag_optional_usize {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> optional_usize {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_optional_usize_Get_U::new();
        if !FlagValue_optional_usize_2::Get(
            &raw const (*this).value_,
            &raw const (*this).impl_.seq_lock_,
            &raw mut u.value,
        ) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        u.value
    }
}

impl Flag_string {
    #[inline(always)]
    pub unsafe fn Get(ret: *mut string, this: *const Self) {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_string_Get_U::new();
        let _u = rt::guard(&raw mut u);
        if !FlagValue_string_3::Get(&raw const (*this).value_, &raw const (*this).impl_.seq_lock_, &raw mut u.value) {
            Read(&raw const (*this).impl_, &raw mut u.value as *mut rt::c_void);
        }
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut u.value);
    }
}

impl Flag_usize {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> usize {
        // See implementation notes in CommandLineFlag::Get().
        let mut u = Flag_usize_Get_U::new();
        if !FlagValue_usize_1::Get(&raw const (*this).value_, &raw const (*this).impl_.seq_lock_, &raw mut u.value) {
            FlagImpl::Read_usize_0(&raw const (*this).impl_, &raw mut u.value);
        }
        u.value
    }
}

// See implementation notes in CommandLineFlag::Get().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_Duration_Get_U {
    pub value: Duration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_bool_Get_U {
    pub value: optional_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_TimeBudgetType_Get_U {
    pub value: TimeBudgetType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_string_Get_U {
    pub value: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_string_Get_U {
    pub value: optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_optional_usize_Get_U {
    pub value: optional_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_bool_Get_U {
    pub value: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag_usize_Get_U {
    pub value: usize,
}

impl rt::Destroy for Flag_string_Get_U {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flag_string_Get_U) { Flag_string_Get_U::dtor(this) }
}

impl rt::Destroy for Flag_optional_string_Get_U {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flag_optional_string_Get_U) { Flag_optional_string_Get_U::dtor(this) }
}

impl Flag_Duration_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(Duration) } }
}

impl Flag_bool_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: false } }
}

impl Flag_TimeBudgetType_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }
}

impl Flag_optional_bool_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(optional_bool) } }
}

impl Flag_optional_string_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(optional_string) } }
}

impl Flag_optional_usize_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(optional_usize) } }
}

impl Flag_string_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: rt::room!(string) } }
}

impl Flag_usize_Get_U {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }
}

impl Flag_optional_string_Get_U {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_string::dtor(&raw mut (*this).value); }
}

impl Flag_string_Get_U {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagImplPeer {
    pub _empty: u8,
}

impl FlagImplPeer {
    #[inline(always)]
    pub unsafe fn InvokeGet_Duration_Flag_Duration(flag: *const Flag_Duration) -> Duration { Flag_Duration::Get(flag) }

    #[inline(always)]
    pub unsafe fn InvokeGet_bool_Flag_bool(flag: *const Flag_bool) -> bool { Flag_bool::Get(flag) }

    #[inline(always)]
    pub unsafe fn InvokeGet_TimeBudgetType_23db(flag: *const Flag_TimeBudgetType) -> TimeBudgetType {
        Flag_TimeBudgetType::Get(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_optional_bool_Flag_optional_bool(flag: *const Flag_optional_bool) -> optional_bool {
        Flag_optional_bool::Get(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_optional_string_6f18(ret: *mut optional_string, flag: *const Flag_optional_string) {
        Flag_optional_string::Get(ret, flag);
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_optional_usize_e074(flag: *const Flag_optional_usize) -> optional_usize {
        Flag_optional_usize::Get(flag)
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_string_Flag_string(ret: *mut string, flag: *const Flag_string) {
        Flag_string::Get(ret, flag);
    }

    #[inline(always)]
    pub unsafe fn InvokeGet_usize_Flag_usize(flag: *const Flag_usize) -> usize { Flag_usize::Get(flag) }
}

//
// Implementation of Flag value specific operations routine.
pub unsafe fn FlagOps_Duration(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0b67f);
            return __Cr_allocator_traits_allocator_AlignedSpace_2e40c::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut Duration;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0b67f);
            __Cr_allocator_traits_allocator_AlignedSpace_2e40c::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_Duration_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut Duration) = *(v1 as *const Duration);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut Duration, *(v1 as *const Duration));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<Duration>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_Duration()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_Duration() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut Duration);
            if !ParseFlag_Duration(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut Duration) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_Duration(t_2.p(), *(v1 as *const Duration));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_Duration_2>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_bool(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_a841a);
            return __Cr_allocator_traits_allocator_AlignedSpace_f875d::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut bool;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_a841a);
            __Cr_allocator_traits_allocator_AlignedSpace_f875d::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_bool_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut bool) = *(v1 as *const bool);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut bool, *(v1 as *const bool));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<bool>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_bool()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_bool() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut bool);
            if !ParseFlag_bool(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut bool) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_bool(t_2.p(), *(v1 as *const bool));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_bool_0>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_TimeBudgetType(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0f074);
            return __Cr_allocator_traits_allocator_AlignedSpace_26597::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut TimeBudgetType;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_0f074);
            __Cr_allocator_traits_allocator_AlignedSpace_26597::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_TimeBudgetType_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut TimeBudgetType) = *(v1 as *const TimeBudgetType);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut TimeBudgetType, *(v1 as *const TimeBudgetType));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<TimeBudgetType>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_TimeBudgetType()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_TimeBudgetType() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut TimeBudgetType);
            if !ParseFlag_TimeBudgetType(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut TimeBudgetType) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_TimeBudgetType(t_2.p(), *(v1 as *const TimeBudgetType));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_TimeBudgetType_0>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_bool(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3edb0);
            return __Cr_allocator_traits_allocator_AlignedSpace_212ce::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut optional_bool;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3edb0);
            __Cr_allocator_traits_allocator_AlignedSpace_212ce::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_optional_bool_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut optional_bool) = *(v1 as *const optional_bool);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut optional_bool, *(v1 as *const optional_bool));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<optional_bool>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_optional_bool()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_optional_bool() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut optional_bool);
            if !ParseFlag_optional_bool(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut optional_bool) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_bool(t_2.p(), v1 as *const optional_bool);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_optional_bool_0>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_string(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_6a8d4);
            return __Cr_allocator_traits_allocator_AlignedSpace_19c1b::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut optional_string;
            optional_string::dtor(p);
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_6a8d4);
            __Cr_allocator_traits_allocator_AlignedSpace_19c1b::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_optional_string_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            optional_string::__Cr_op_assign_optional_string_ref_d1428(
                v2 as *mut optional_string,
                v1 as *const optional_string,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            let p_1 = v2 as *mut optional_string;
            optional_string::__Cr_ctor_optional_string_ref_430f6(p_1, v1 as *const optional_string);
            p_1;
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<optional_string>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_optional_string()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_optional_string() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = rt::room!(optional_string);
            optional_string::__Cr_ctor_optional_string_ref_430f6(&raw mut temp, v2 as *const optional_string);
            let _temp = rt::guard(&raw mut temp);
            if !ParseFlag_optional_string(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            optional_string::__Cr_op_assign_optional_string_ref_da719(v2 as *mut optional_string, &raw mut temp);
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_string(t_2.p(), v1 as *const optional_string);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_optional_string_3>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_optional_usize(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_36c80);
            return __Cr_allocator_traits_allocator_AlignedSpace_a8904::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut optional_usize;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_36c80);
            __Cr_allocator_traits_allocator_AlignedSpace_a8904::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_optional_usize_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            optional_usize::__Cr_op_assign_optional_usize_ref_2dd8a(
                v2 as *mut optional_usize,
                v1 as *const optional_usize,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut optional_usize, *(v1 as *const optional_usize));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<optional_usize>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_optional_usize()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_optional_usize() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut optional_usize);
            if !ParseFlag_optional_usize(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            optional_usize::__Cr_op_assign_optional_usize_ref_3a44f(v2 as *mut optional_usize, &raw mut temp);
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_optional_usize(t_2.p(), v1 as *const optional_usize);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_optional_usize_2>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_string(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3cb66);
            return __Cr_allocator_traits_allocator_AlignedSpace_ce619::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut string;
            string::dtor(p);
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_3cb66);
            __Cr_allocator_traits_allocator_AlignedSpace_ce619::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_string_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            string::__Cr_op_assign_string_ref_d0e05(v2 as *mut string, v1 as *const string);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            let p_1 = v2 as *mut string;
            string::__Cr_ctor_string_ref_366d5(p_1, v1 as *const string);
            p_1;
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<string>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_string()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_string() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(&raw mut temp, v2 as *const string);
            let _temp = rt::guard(&raw mut temp);
            if !ParseFlag_string(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, &raw mut temp);
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_string(t_2.p(), v1 as *const string);
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_string_3>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn FlagOps_usize(
    op: FlagOp,
    v1: *const rt::c_void,
    v2: *mut rt::c_void,
    v3: *mut rt::c_void,
) -> *mut rt::c_void {
    match op {
        flag_op::kAlloc => {
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_f7226);
            return __Cr_allocator_traits_allocator_AlignedSpace_38224::allocate(&raw mut alloc_, 1) as *mut rt::c_void;
        }
        flag_op::kDelete => {
            let p = v2 as *mut usize;
            let mut alloc_ = rt::room!(__Cr_allocator_AlignedSpace_f7226);
            __Cr_allocator_traits_allocator_AlignedSpace_38224::deallocate(
                &raw mut alloc_,
                p as *mut FlagOps_usize_AlignedSpace,
                1,
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopy => {
            *(v2 as *mut usize) = *(v1 as *const usize);
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kCopyConstruct => {
            rt::new_at(v2 as *mut usize, *(v1 as *const usize));
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kSizeof => return size_of::<usize>() as *mut rt::c_void,
        flag_op::kFastTypeId => return bit_cast_void_ptr_FastTypeIdType(&FastTypeId_usize()),
        flag_op::kRuntimeTypeId => return GenRuntimeTypeId_usize() as *mut rt::c_void,
        flag_op::kParse => {
            // Initialize the temporary instance of type T based on current value in
            // destination (which is going to be flag's default value).
            let mut temp = *(v2 as *mut usize);
            if !ParseFlag_usize(*(v1 as *const string_view), &raw mut temp, v3 as *mut string) {
                return std::ptr::null_mut::<rt::c_void>();
            }
            *(v2 as *mut usize) = temp;
            return v2;
        }
        flag_op::kUnparse => {
            {
                rt::temp!(t_2, string);
                UnparseFlag_usize(t_2.p(), *(v1 as *const usize));
                string::__Cr_op_assign_string_ref_7549b(v2 as *mut string, t_2.live())
            };
            return std::ptr::null_mut::<rt::c_void>();
        }
        flag_op::kValueOffset => {
            // Round sizeof(FlagImp) to a multiple of alignof(FlagValue<T>) to get the
            // offset of the data.
            let round_to: usize = align_of::<FlagValue_usize_1>();
            let offset: usize =
                rt::div(size_of::<FlagImpl>().wrapping_add(round_to).wrapping_sub(1), round_to).wrapping_mul(round_to);
            return offset as *mut rt::c_void;
        }
        _ => {}
    }
    std::ptr::null_mut::<rt::c_void>()
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FlagOps_Duration_AlignedSpace {
    pub buf: [u8; 12],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FlagOps_bool_AlignedSpace {
    pub buf: [u8; 1],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FlagOps_optional_bool_AlignedSpace {
    pub buf: [u8; 2],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FlagOps_TimeBudgetType_AlignedSpace {
    pub buf: [u8; 4],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagOps_optional_usize_AlignedSpace {
    pub buf: [u8; 16],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagOps_string_AlignedSpace {
    pub buf: [u8; 24],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagOps_optional_string_AlignedSpace {
    pub buf: [u8; 32],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FlagOps_usize_AlignedSpace {
    pub buf: [u8; 8],
}

//
// This class facilitates Flag object registration and tail expression-based
// flag definition, for example:
// ABSL_FLAG(int, foo, 42, "Foo help").OnUpdate(NotifyFooWatcher);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrarEmpty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_Duration_1 {
    pub flag_: *mut Flag_Duration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_bool_1 {
    pub flag_: *mut Flag_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_TimeBudgetType_1 {
    pub flag_: *mut Flag_TimeBudgetType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_optional_bool_1 {
    pub flag_: *mut Flag_optional_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_optional_string_1 {
    pub flag_: *mut Flag_optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_optional_usize_1 {
    pub flag_: *mut Flag_optional_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_string_1 {
    pub flag_: *mut Flag_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagRegistrar_usize_1 {
    pub flag_: *mut Flag_usize,
}

impl FlagRegistrar_Duration_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_Duration, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_bool_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_bool, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_TimeBudgetType_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_TimeBudgetType, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_optional_bool_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_optional_bool, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_optional_string_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_optional_string, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_optional_usize_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_optional_usize, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_string_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_string, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_usize_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flag: *mut Flag_usize, filename: *const i8) {
        (*this).flag_ = flag;
        RegisterCommandLineFlag(&raw mut (*(*this).flag_).impl_.base, filename);
    }
}

impl FlagRegistrar_Duration_1 {
    #[inline]
    pub unsafe fn OnUpdate(this: *mut Self, cb: Option<unsafe fn()>) -> Self {
        SetCallback(&raw mut (*(*this).flag_).impl_, rt::c_callback(cb));
        *this
    }
}

impl FlagRegistrar_bool_1 {
    #[inline]
    pub unsafe fn OnUpdate(this: *mut Self, cb: Option<unsafe fn()>) -> Self {
        SetCallback(&raw mut (*(*this).flag_).impl_, rt::c_callback(cb));
        *this
    }
}

impl FlagRegistrar_optional_string_1 {
    #[inline]
    pub unsafe fn OnUpdate(this: *mut Self, cb: Option<unsafe fn()>) -> Self {
        SetCallback(&raw mut (*(*this).flag_).impl_, rt::c_callback(cb));
        *this
    }
}

impl FlagRegistrar_Duration_1 {
    // Makes the registrar die gracefully as an empty struct on a line where
    // registration happens. Registrar objects are intended to live only as
    // temporary.
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_bool_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_TimeBudgetType_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_optional_bool_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_optional_string_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_optional_usize_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_string_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

impl FlagRegistrar_usize_1 {
    #[inline]
    pub unsafe fn to_FlagRegistrarEmpty(self) -> FlagRegistrarEmpty { FlagRegistrarEmpty { _empty: 0 } }
}

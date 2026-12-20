// Copyright 2003-2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/re2.cc, third_party/re2/src/re2/re2.h

use crate::imports::{
    __errno_location, ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl, op_shl_string_view, strtod,
    strtof, strtol, strtoll, strtoul, strtoull,
};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_fn_0_25283, __Cr___atomic_base_fn_0_a05bb, __Cr_atomic_d8969,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__atomic::support::{__Cr___cxx_atomic_impl_fn_df2fd, __Cr___cxx_atomic_impl_fn_df35f};
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::map::{map_i32_string, map_string_i32};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, swap_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::call_once::once_flag;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::ascii::{ascii_isdigit, ascii_isspace};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_9b98b;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::call_once::{
    absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_14434,
    absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_2fd11,
    absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_92b45,
    absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_768ee,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_i32_i32;
use crate::third_party::abseil_cpp::absl::container::fixed_array::FixedArray_string_view_17;
use crate::third_party::re2::src::re2::prog::{BeginPtr, EndPtr, Prog, Prog_MatchKind};
use crate::third_party::re2::src::re2::regexp::{
    Regexp, RegexpStatus, RegexpStatusCode, Regexp_ParseFlags, kRegexpBadCharClass, kRegexpBadCharRange,
    kRegexpBadEscape, kRegexpBadNamedCapture, kRegexpBadPerlOp, kRegexpBadUTF8, kRegexpInternalError,
    kRegexpMissingBracket, kRegexpMissingParen, kRegexpRepeatArgument, kRegexpRepeatOp, kRegexpRepeatSize,
    kRegexpSuccess, kRegexpTrailingBackslash, kRegexpUnexpectedParen,
};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray, SparseArray_IndexValue};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use crate::third_party::re2::src::util::rune::{chartorune, fullrune};
use crate::third_party::re2::src::util::strutil::PrefixSuccessor;
use crate::third_party::re2::src::util::utf::{Runeerror, Runemax};

// Regular expression interface RE2.
//
// Originally the PCRE C++ wrapper, but adapted to use
// the new automata-based regular expression engines.

/// Controls the maximum count permitted by GlobalReplace(); -1 is unlimited.
pub static maximum_global_replace_count: rt::Global<i32> = rt::Global::new(-1);

impl RE2 {
    /// Controls the maximum count permitted by GlobalReplace(); -1 is unlimited.
    /// FOR FUZZING ONLY.
    pub unsafe fn FUZZING_ONLY_set_maximum_global_replace_count(i: i32) { *maximum_global_replace_count.p() = i; }
}

/// Maximum number of args we can set
pub const kMaxArgs: i32 = 16;

pub const kVecSize: i32 = 1 + kMaxArgs;

impl RE2_Options {
    /// implicit
    pub unsafe fn ctor(this: *mut Self, opt: RE2_CannedOptions) {
        (*this).max_mem_ = Self::kDefaultMaxMem as isize;
        (*this).encoding_ = if opt == RE2::Latin1 { Self::EncodingLatin1 } else { Self::EncodingUTF8 };
        (*this).posix_syntax_ = opt == RE2::POSIX;
        (*this).longest_match_ = opt == RE2::POSIX;
        (*this).log_errors_ = opt != RE2::Quiet;
        (*this).literal_ = false;
        (*this).never_nl_ = false;
        (*this).dot_nl_ = false;
        (*this).never_capture_ = false;
        (*this).case_sensitive_ = true;
        (*this).perl_classes_ = false;
        (*this).word_boundary_ = false;
        (*this).one_line_ = false;
    }
}

/// Empty objects for use as const references.
/// Statically allocating the storage and then
/// lazily constructing the objects (in a once
/// in RE2::Init()) avoids global constructors
/// and the false positives (thanks, Valgrind)
/// about memory leaks at program termination.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStorage {
    pub empty_string: basic_string<i8>,
    pub empty_named_groups: map_string_i32,
    pub empty_group_names: map_i32_string,
}

impl EmptyStorage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).empty_string);
        map_string_i32::ctor(&raw mut (*this).empty_named_groups);
        map_i32_string::ctor(&raw mut (*this).empty_group_names);
    }
}

pub static empty_storage: rt::Aligned<rt::Align8<()>, rt::Global<[i8; size_of::<EmptyStorage>()]>> =
    rt::Aligned::new(rt::Global::zeroed());

#[inline]
pub unsafe fn empty_string() -> *mut basic_string<i8> {
    &raw mut (*(empty_storage.p() as *mut EmptyStorage)).empty_string
}

#[inline]
pub unsafe fn empty_named_groups() -> *mut map_string_i32 {
    &raw mut (*(empty_storage.p() as *mut EmptyStorage)).empty_named_groups
}

#[inline]
pub unsafe fn empty_group_names() -> *mut map_i32_string {
    &raw mut (*(empty_storage.p() as *mut EmptyStorage)).empty_group_names
}

/// Converts from Regexp error code to RE2 error code.
/// Maybe some day they will diverge.  In any event, this
/// hides the existence of Regexp from RE2 users.
pub unsafe fn RegexpErrorToRE2(code: RegexpStatusCode) -> RE2_ErrorCode {
    match code {
        kRegexpSuccess => return RE2::NoError,
        kRegexpInternalError => return RE2::ErrorInternal,
        kRegexpBadEscape => return RE2::ErrorBadEscape,
        kRegexpBadCharClass => return RE2::ErrorBadCharClass,
        kRegexpBadCharRange => return RE2::ErrorBadCharRange,
        kRegexpMissingBracket => return RE2::ErrorMissingBracket,
        kRegexpMissingParen => return RE2::ErrorMissingParen,
        kRegexpUnexpectedParen => return RE2::ErrorUnexpectedParen,
        kRegexpTrailingBackslash => return RE2::ErrorTrailingBackslash,
        kRegexpRepeatArgument => return RE2::ErrorRepeatArgument,
        kRegexpRepeatSize => return RE2::ErrorRepeatSize,
        kRegexpRepeatOp => return RE2::ErrorRepeatOp,
        kRegexpBadPerlOp => return RE2::ErrorBadPerlOp,
        kRegexpBadUTF8 => return RE2::ErrorBadUTF8,
        kRegexpBadNamedCapture => return RE2::ErrorBadNamedCapture,
        _ => {}
    }
    RE2::ErrorInternal
}

pub unsafe fn trunc(ret: *mut basic_string<i8>, pattern: basic_string_view<i8, char_traits_i8>) {
    if pattern.size() < 100 {
        <basic_string<i8>>::ctor_string_view_0(ret, pattern, rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            t_1.p(),
            pattern.__Cr_substr_usize_usize_const_620df(0, 100),
            rt::zeroed!(allocator<i8>),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"...".as_ptr());
    }
}

impl RE2 {
    /// Need to have the const char* and const std::string& forms for implicit
    /// conversions when passing string literals to FullMatch and PartialMatch.
    /// Otherwise the absl::string_view form would be sufficient.
    pub unsafe fn ctor(this: *mut Self, mut pattern: *const i8) {
        (*this).options_ = RE2_Options::new();
        <basic_string<i8>>::ctor(&raw mut (*this).prefix_);
        (*this).rprog_once_ = once_flag::new();
        (*this).named_groups_once_ = once_flag::new();
        (*this).group_names_once_ = once_flag::new();
        // If absl::string_view becomes an alias for std::string_view,
        // it will stop allowing NULL to be converted.
        // Handle NULL explicitly to keep callers working no matter what.
        if pattern.is_null() {
            pattern = rt::EMPTY.as_ptr();
        }
        {
            rt::local!(t_1, RE2_Options);
            Self::Init(this, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(pattern), {
                RE2_Options::ctor(t_1, Self::DefaultOptions);
                t_1
            });
        }
    }

    pub unsafe fn ctor_string_ref(this: *mut Self, pattern: *const basic_string<i8>) {
        (*this).options_ = RE2_Options::new();
        <basic_string<i8>>::ctor(&raw mut (*this).prefix_);
        (*this).rprog_once_ = once_flag::new();
        (*this).named_groups_once_ = once_flag::new();
        (*this).group_names_once_ = once_flag::new();
        {
            rt::local!(t_1, RE2_Options);
            Self::Init(this, <basic_string<i8>>::to_string_view(pattern), {
                RE2_Options::ctor(t_1, Self::DefaultOptions);
                t_1
            });
        }
    }

    pub unsafe fn ctor_string_view(this: *mut Self, pattern: basic_string_view<i8, char_traits_i8>) {
        (*this).options_ = RE2_Options::new();
        <basic_string<i8>>::ctor(&raw mut (*this).prefix_);
        (*this).rprog_once_ = once_flag::new();
        (*this).named_groups_once_ = once_flag::new();
        (*this).group_names_once_ = once_flag::new();
        {
            rt::local!(t_1, RE2_Options);
            RE2_Options::ctor(t_1, Self::DefaultOptions);
            Self::Init(this, pattern, t_1);
        }
    }

    pub unsafe fn ctor_string_view_Options_ref(
        this: *mut Self,
        pattern: basic_string_view<i8, char_traits_i8>,
        options: *const RE2_Options,
    ) {
        (*this).options_ = RE2_Options::new();
        <basic_string<i8>>::ctor(&raw mut (*this).prefix_);
        (*this).rprog_once_ = once_flag::new();
        (*this).named_groups_once_ = once_flag::new();
        (*this).group_names_once_ = once_flag::new();
        Self::Init(this, pattern, options);
    }
}

impl RE2_Options {
    pub unsafe fn ParseFlags(this: *const Self) -> i32 {
        let mut flags = Regexp::ClassNL as i32;
        match Self::encoding(this) {
            Self::EncodingUTF8 => {}
            Self::EncodingLatin1 => {
                flags |= Regexp::Latin1 as i32;
            }
            _ => {
                if Self::log_errors(this) {
                    {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 171);
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                            LogMessage::op_shl_i8_array_ref::<18>(
                                LogMessage::InternalStream(t_1.live()),
                                c"Unknown encoding ".as_ptr() as *const [i8; 18],
                            ),
                            &Self::encoding(this),
                        ));
                    }
                }
            }
        }
        if !Self::posix_syntax(this) {
            flags |= Regexp::LikePerl as i32;
        }
        if Self::literal(this) {
            flags |= Regexp::Literal as i32;
        }
        if Self::never_nl(this) {
            flags |= Regexp::NeverNL as i32;
        }
        if Self::dot_nl(this) {
            flags |= Regexp::DotNL as i32;
        }
        if Self::never_capture(this) {
            flags |= Regexp::NeverCapture as i32;
        }
        if !Self::case_sensitive(this) {
            flags |= Regexp::FoldCase as i32;
        }
        if Self::perl_classes(this) {
            flags |= Regexp::PerlClasses as i32;
        }
        if Self::word_boundary(this) {
            flags |= Regexp::PerlB as i32;
        }
        if Self::one_line(this) {
            flags |= Regexp::OneLine as i32;
        }
        flags
    }
}

impl RE2 {
    pub unsafe fn Init(this: *mut Self, pattern: basic_string_view<i8, char_traits_i8>, options: *const RE2_Options) {
        absl_call_once_Lambda_once_flag_ref_Lambda_ref_215_768ee(
            RE2_Init_empty_once.p(),
            &mut RE2_Init_Lambda { _empty: 0 },
        );
        let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
        <basic_string<i8>>::ctor_string_view_0(p_1, pattern, rt::zeroed!(allocator<i8>));
        (*this).pattern_ = p_1;
        RE2_Options::Copy_(&raw mut (*this).options_, options);
        (*this).entire_regexp_ = std::ptr::null_mut::<Regexp>();
        (*this).suffix_regexp_ = std::ptr::null_mut::<Regexp>();
        (*this).error_ = empty_string();
        (*this).error_arg_ = empty_string();
        (*this).num_captures_ = -1;
        (*this).set_error_code_(Self::NoError);
        (*this).set_longest_match_(RE2_Options::longest_match(&raw const (*this).options_));
        (*this).set_is_one_pass_(false);
        (*this).set_prefix_foldcase_(false);
        <basic_string<i8>>::clear(&raw mut (*this).prefix_);
        (*this).prog_ = std::ptr::null_mut::<Prog>();
        (*this).rprog_ = std::ptr::null_mut::<Prog>();
        (*this).named_groups_ = std::ptr::null::<map_string_i32>();
        (*this).group_names_ = std::ptr::null::<map_i32_string>();
        let mut status = RegexpStatus::new();
        let _status = rt::guard(&raw mut status);
        (*this).entire_regexp_ = Regexp::Parse(
            <basic_string<i8>>::to_string_view((*this).pattern_),
            RE2_Options::ParseFlags(&raw const (*this).options_) as Regexp_ParseFlags,
            &raw mut status,
        );
        if (*this).entire_regexp_.is_null() {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_2, LogMessage);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 242);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<4>(
                            op_shl(
                                LogMessage::op_shl_i8_array_ref::<16>(
                                    LogMessage::InternalStream(t_2.live()),
                                    c"Error parsing '".as_ptr() as *const [i8; 16],
                                ),
                                {
                                    trunc(t_3.p(), <basic_string<i8>>::to_string_view((*this).pattern_));
                                    t_3.live()
                                },
                            ),
                            c"': ".as_ptr() as *const [i8; 4],
                        ),
                        {
                            RegexpStatus::Text(t_4.p(), &raw const status);
                            t_4.live()
                        },
                    ));
                }
            }
            let p_5 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            RegexpStatus::Text(p_5, &raw const status);
            (*this).error_ = p_5;
            (*this).set_error_code_(RegexpErrorToRE2(RegexpStatus::code(&raw const status)));
            let p_6 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_string_view_0(
                p_6,
                RegexpStatus::error_arg(&raw const status),
                rt::zeroed!(allocator<i8>),
            );
            (*this).error_arg_ = p_6;
            return;
        }
        let mut foldcase = false;
        let mut suffix = std::ptr::null_mut::<Regexp>();
        if Regexp::RequiredPrefix((*this).entire_regexp_, &raw mut (*this).prefix_, &raw mut foldcase, &raw mut suffix)
        {
            (*this).set_prefix_foldcase_(foldcase);
            (*this).suffix_regexp_ = suffix;
        } else {
            (*this).suffix_regexp_ = Regexp::Incref((*this).entire_regexp_);
        }
        // Two thirds of the memory goes to the forward Prog,
        // one third to the reverse prog, because the forward
        // Prog has two DFAs but the reverse prog has one.
        (*this).prog_ = Regexp::CompileToProg(
            (*this).suffix_regexp_,
            RE2_Options::max_mem(&raw const (*this).options_).wrapping_mul(2) / 3,
        );
        if (*this).prog_.is_null() {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_7, LogMessage);
                    rt::temp!(t_8, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_7.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 267);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                        op_shl(
                            LogMessage::op_shl_i8_array_ref::<18>(
                                LogMessage::InternalStream(t_7.live()),
                                c"Error compiling '".as_ptr() as *const [i8; 18],
                            ),
                            {
                                trunc(t_8.p(), <basic_string<i8>>::to_string_view((*this).pattern_));
                                t_8.live()
                            },
                        ),
                        c"'".as_ptr() as *const [i8; 2],
                    ));
                }
            }
            let p_9 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(p_9, c"pattern too large - compile failed".as_ptr(), rt::zeroed!(allocator<i8>));
            (*this).error_ = p_9;
            (*this).set_error_code_(Self::ErrorPatternTooLarge);
            return;
        }
        // We used to compute this lazily, but it's used during the
        // typical control flow for a match call, so we now compute
        // it eagerly, which avoids the overhead of absl::once_flag.
        (*this).num_captures_ = Regexp::NumCaptures((*this).suffix_regexp_);
        // Could delay this until the first match call that
        // cares about submatch information, but the one-pass
        // machine's memory gets cut from the DFA memory budget,
        // and that is harder to do if the DFA has already
        // been built.
        (*this).set_is_one_pass_(Prog::IsOnePass((*this).prog_));
    }
}

pub static RE2_Init_empty_once: rt::Global<once_flag> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Init_Lambda {
    pub _empty: u8,
}

impl RE2_Init_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { EmptyStorage::ctor(empty_storage.p() as *mut EmptyStorage); }
}

impl RE2 {
    /// Returns rprog_, computing it if needed.
    pub unsafe fn ReverseProg(this: *const Self) -> *mut Prog {
        absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_92b45(
            &raw mut (*(this as *mut Self)).rprog_once_,
            &mut RE2_ReverseProg_Lambda { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).rprog_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_ReverseProg_Lambda {
    pub _empty: u8,
}

impl RE2_ReverseProg_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        (*(re as *mut RE2)).rprog_ =
            Regexp::CompileToReverseProg((*re).suffix_regexp_, RE2_Options::max_mem(&raw const (*re).options_) / 3);
        if (*(re as *mut RE2)).rprog_.is_null() {
            if RE2_Options::log_errors(&raw const (*re).options_) {
                {
                    rt::temp!(t_1, LogMessage);
                    rt::temp!(t_2, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 293);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                        op_shl(
                            LogMessage::op_shl_i8_array_ref::<26>(
                                LogMessage::InternalStream(t_1.live()),
                                c"Error reverse compiling '".as_ptr() as *const [i8; 26],
                            ),
                            {
                                trunc(t_2.p(), <basic_string<i8>>::to_string_view((*re).pattern_));
                                t_2.live()
                            },
                        ),
                        c"'".as_ptr() as *const [i8; 2],
                    ));
                }
            }
            // We no longer touch error_ and error_code_ because failing to compile
            // the reverse Prog is not a showstopper: falling back to NFA execution
            // is fine. More importantly, an RE2 object is supposed to be logically
            // immutable: whatever ok() would have returned after Init() completed,
            // it should continue to return that no matter what ReverseProg() does.
        }
    }
}

impl RE2 {
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).group_names_ != empty_group_names() as *const map_i32_string {
            if !((*this).group_names_ as *mut map_i32_string).is_null() {
                map_i32_string::__Cr_dtor_36a41((*this).group_names_ as *mut map_i32_string);
                rt::operator_delete((*this).group_names_ as *mut rt::c_void);
            }
        }
        if (*this).named_groups_ != empty_named_groups() as *const map_string_i32 {
            if !((*this).named_groups_ as *mut map_string_i32).is_null() {
                map_string_i32::__Cr_dtor_10063((*this).named_groups_ as *mut map_string_i32);
                rt::operator_delete((*this).named_groups_ as *mut rt::c_void);
            }
        }
        if !(*this).rprog_.is_null() {
            Prog::dtor((*this).rprog_);
            rt::operator_delete((*this).rprog_ as *mut rt::c_void);
        }
        if !(*this).prog_.is_null() {
            Prog::dtor((*this).prog_);
            rt::operator_delete((*this).prog_ as *mut rt::c_void);
        }
        if (*this).error_arg_ != empty_string() as *const basic_string<i8> {
            if !((*this).error_arg_ as *mut basic_string<i8>).is_null() {
                <basic_string<i8>>::__Cr_dtor_8796b((*this).error_arg_ as *mut basic_string<i8>);
                rt::operator_delete((*this).error_arg_ as *mut rt::c_void);
            }
        }
        if (*this).error_ != empty_string() as *const basic_string<i8> {
            if !((*this).error_ as *mut basic_string<i8>).is_null() {
                <basic_string<i8>>::__Cr_dtor_8796b((*this).error_ as *mut basic_string<i8>);
                rt::operator_delete((*this).error_ as *mut rt::c_void);
            }
        }
        if !(*this).suffix_regexp_.is_null() {
            Regexp::Decref((*this).suffix_regexp_);
        }
        if !(*this).entire_regexp_.is_null() {
            Regexp::Decref((*this).entire_regexp_);
        }
        if !((*this).pattern_ as *mut basic_string<i8>).is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b((*this).pattern_ as *mut basic_string<i8>);
            rt::operator_delete((*this).pattern_ as *mut rt::c_void);
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).prefix_);
    }

    /// Returns the program size, a very approximate measure of a regexp's "cost".
    /// Larger numbers are more expensive than smaller numbers.
    pub unsafe fn ProgramSize(this: *const Self) -> i32 {
        if (*this).prog_.is_null() {
            return -1;
        }
        Prog::size((*this).prog_)
    }

    pub unsafe fn ReverseProgramSize(this: *const Self) -> i32 {
        if (*this).prog_.is_null() {
            return -1;
        }
        let prog = Self::ReverseProg(this);
        if prog.is_null() {
            return -1;
        }
        Prog::size(prog)
    }
}

/// Finds the most significant non-zero bit in n.
pub unsafe fn FindMSBSet(n: u32) -> i32 { 31 ^ rt::clz(n) }

pub unsafe fn Fanout(prog: *mut Prog, histogram: *mut vector_i32) -> i32 {
    let mut fanout = SparseArray::<i32>::new_i32(Prog::size(prog));
    let _fanout = rt::guard(&raw mut fanout);
    Prog::Fanout(prog, &raw mut fanout);
    let mut data: [i32; 32] = [0; 32];
    let mut size: i32 = 0;
    let mut i = SparseArray::<i32>::begin(&raw mut fanout);
    while i != SparseArray::<i32>::end(&raw mut fanout) {
        'next: {
            if *SparseArray_IndexValue::<i32>::value(i) == 0 {
                break 'next;
            }
            let value = *SparseArray_IndexValue::<i32>::value(i) as u32;
            let mut bucket = FindMSBSet(value);
            bucket = bucket.wrapping_add(if (value & value.wrapping_sub(1)) != 0 { 1 } else { 0 });
            let p_1 = (&raw mut data as *mut i32).offset(bucket as isize);
            *p_1 = (*p_1).wrapping_add(1);
            size = size.max(bucket.wrapping_add(1));
        }
        i = i.add(1);
    }
    if !histogram.is_null() {
        vector_i32::__Cr_assign_T_T_319_1d1c1(
            histogram,
            &raw mut data as *mut i32,
            (&raw mut data as *mut i32).offset(size as isize),
        );
    }
    size.wrapping_sub(1)
}

impl RE2 {
    /// If histogram is not null, outputs the program fanout
    /// as a histogram bucketed by powers of 2.
    /// Returns the number of the largest non-empty bucket.
    pub unsafe fn ProgramFanout(this: *const Self, histogram: *mut vector_i32) -> i32 {
        if (*this).prog_.is_null() {
            return -1;
        }
        Fanout((*this).prog_, histogram)
    }

    pub unsafe fn ReverseProgramFanout(this: *const Self, histogram: *mut vector_i32) -> i32 {
        if (*this).prog_.is_null() {
            return -1;
        }
        let prog = Self::ReverseProg(this);
        if prog.is_null() {
            return -1;
        }
        Fanout(prog, histogram)
    }

    /// Return a map from names to capturing indices.
    /// The map records the index of the leftmost group
    /// with the given name.
    /// Only valid until the re is deleted.
    /// Returns named_groups_, computing it if needed.
    pub unsafe fn NamedCapturingGroups(this: *const Self) -> *const map_string_i32 {
        absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_14434(
            &raw mut (*(this as *mut Self)).named_groups_once_,
            &mut RE2_NamedCapturingGroups_Lambda { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).named_groups_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_NamedCapturingGroups_Lambda {
    pub _empty: u8,
}

impl RE2_NamedCapturingGroups_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        if !(*re).suffix_regexp_.is_null() {
            (*(re as *mut RE2)).named_groups_ = Regexp::NamedCaptures((*re).suffix_regexp_);
        }
        if (*(re as *mut RE2)).named_groups_.is_null() {
            (*(re as *mut RE2)).named_groups_ = empty_named_groups();
        }
    }
}

impl RE2 {
    /// Return a map from capturing indices to names.
    /// The map has no entries for unnamed groups.
    /// Only valid until the re is deleted.
    /// Returns group_names_, computing it if needed.
    pub unsafe fn CapturingGroupNames(this: *const Self) -> *const map_i32_string {
        absl_call_once_Lambda_const_RE2_ptr_once_flag_ref_Lambda_ref_RE2_ptr_ref_215_2fd11(
            &raw mut (*(this as *mut Self)).group_names_once_,
            &mut RE2_CapturingGroupNames_Lambda { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).group_names_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_CapturingGroupNames_Lambda {
    pub _empty: u8,
}

impl RE2_CapturingGroupNames_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        if !(*re).suffix_regexp_.is_null() {
            (*(re as *mut RE2)).group_names_ = Regexp::CaptureNames((*re).suffix_regexp_);
        }
        if (*(re as *mut RE2)).group_names_.is_null() {
            (*(re as *mut RE2)).group_names_ = empty_group_names();
        }
    }
}

impl RE2 {
    // **** The array-based matching interface *****

    // **** Convenience interfaces ****

    /// The functions here have names ending in 'N' and are used to implement
    /// the functions whose names are the prefix before the 'N'. It is sometimes
    /// useful to invoke them directly, but the syntax is awkward, so the 'N'-less
    /// versions should be preferred.
    pub unsafe fn FullMatchN(
        text: basic_string_view<i8, char_traits_i8>,
        re: *const Self,
        args: *const *const RE2_Arg,
        n: i32,
    ) -> bool {
        Self::DoMatch(re, text, Self::ANCHOR_BOTH, std::ptr::null_mut::<usize>(), args, n)
    }

    pub unsafe fn PartialMatchN(
        text: basic_string_view<i8, char_traits_i8>,
        re: *const Self,
        args: *const *const RE2_Arg,
        n: i32,
    ) -> bool {
        Self::DoMatch(re, text, Self::UNANCHORED, std::ptr::null_mut::<usize>(), args, n)
    }

    pub unsafe fn ConsumeN(
        input: *mut basic_string_view<i8, char_traits_i8>,
        re: *const Self,
        args: *const *const RE2_Arg,
        n: i32,
    ) -> bool {
        let mut consumed: usize = 0;
        if Self::DoMatch(re, *input, Self::ANCHOR_START, &raw mut consumed, args, n) {
            basic_string_view::<i8, char_traits_i8>::remove_prefix(input, consumed);
            true
        } else {
            false
        }
    }

    pub unsafe fn FindAndConsumeN(
        input: *mut basic_string_view<i8, char_traits_i8>,
        re: *const Self,
        args: *const *const RE2_Arg,
        n: i32,
    ) -> bool {
        let mut consumed: usize = 0;
        if Self::DoMatch(re, *input, Self::UNANCHORED, &raw mut consumed, args, n) {
            basic_string_view::<i8, char_traits_i8>::remove_prefix(input, consumed);
            true
        } else {
            false
        }
    }

    /// Replace the first match of "re" in "str" with "rewrite".
    /// Within "rewrite", backslash-escaped digits (\1 to \9) can be
    /// used to insert text matching corresponding parenthesized group
    /// from the pattern.  \0 in "rewrite" refers to the entire matching
    /// text.  E.g.,
    ///
    ///   std::string s = "yabba dabba doo";
    ///   ABSL_CHECK(RE2::Replace(&s, "b+", "d"));
    ///
    /// will leave "s" containing "yada dabba doo"
    ///
    /// Returns true if the pattern matches and a replacement occurs,
    /// false otherwise.
    pub unsafe fn Replace(
        str_: *mut basic_string<i8>,
        re: *const Self,
        rewrite: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        rt::local!(vec, [basic_string_view<i8, char_traits_i8>; kVecSize as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, char_traits_i8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, char_traits_i8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::MaxSubmatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::NumberOfCapturingGroups(re)) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !Self::Match(
            re,
            <basic_string<i8>>::to_string_view(str_),
            0,
            <basic_string<i8>>::__Cr_size_const_a6eef(str_),
            Self::UNANCHORED,
            vec as *mut basic_string_view<i8, char_traits_i8>,
            nvec,
        ) {
            return false;
        }
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor(s);
        let _s = rt::guard(s);
        if !Self::Rewrite(re, s, rewrite, vec as *const basic_string_view<i8, char_traits_i8>, nvec) {
            return false;
        }
        <basic_string<i8>>::replace_usize_usize_string_ref(
            str_,
            rt::ptr_diff((*vec)[0].data(), <basic_string<i8>>::__Cr_data_2ff9e(str_)) as usize,
            (*vec)[0].size(),
            s,
        );
        true
    }

    /// Like Replace(), except replaces successive non-overlapping occurrences
    /// of the pattern in the string with the rewrite. E.g.
    ///
    ///   std::string s = "yabba dabba doo";
    ///   ABSL_CHECK(RE2::GlobalReplace(&s, "b+", "d"));
    ///
    /// will leave "s" containing "yada dada doo"
    /// Replacements are not subject to re-matching.
    ///
    /// Because GlobalReplace only replaces non-overlapping matches,
    /// replacing "ana" within "banana" makes only one replacement, not two.
    ///
    /// Returns the number of replacements made.
    pub unsafe fn GlobalReplace(
        str_: *mut basic_string<i8>,
        re: *const Self,
        rewrite: basic_string_view<i8, char_traits_i8>,
    ) -> i32 {
        rt::local!(vec, [basic_string_view<i8, char_traits_i8>; kVecSize as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, char_traits_i8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, char_traits_i8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::MaxSubmatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::NumberOfCapturingGroups(re)) {
            return false as i32;
        }
        if nvec > rt::len(vec) as i32 {
            return false as i32;
        }
        let mut p = <basic_string<i8>>::__Cr_data_2ff9e(str_) as *const i8;
        let ep = p.add(<basic_string<i8>>::__Cr_size_const_a6eef(str_));
        let mut lastend: *const i8 = std::ptr::null::<i8>();
        rt::local!(out, basic_string<i8>);
        <basic_string<i8>>::ctor(out);
        let _out = rt::guard(out);
        let mut count: i32 = 0;
        while p <= ep {
            if *maximum_global_replace_count.p() != -1 && count >= *maximum_global_replace_count.p() {
                break;
            }
            if !Self::Match(
                re,
                <basic_string<i8>>::to_string_view(str_),
                rt::ptr_diff(p, <basic_string<i8>>::__Cr_data_2ff9e(str_)) as usize,
                <basic_string<i8>>::__Cr_size_const_a6eef(str_),
                Self::UNANCHORED,
                vec as *mut basic_string_view<i8, char_traits_i8>,
                nvec,
            ) {
                break;
            }
            if p < (*vec)[0].data() {
                <basic_string<i8>>::append_i8_ptr_usize(out, p, rt::ptr_diff((*vec)[0].data(), p) as usize);
            }
            if (*vec)[0].data() == lastend && (*vec)[0].empty() {
                // Disallow empty match at end of last match: skip ahead.
                //
                // fullrune() takes int, not ptrdiff_t. However, it just looks
                // at the leading byte and treats any length >= 4 the same.
                if RE2_Options::encoding(Self::options(re)) == RE2_Options::EncodingUTF8
                    && fullrune(p, rt::ptr_diff(ep, p).min(4) as i32) != 0
                {
                    // re is in UTF-8 mode and there is enough left of str
                    // to allow us to advance by up to UTFmax bytes.
                    let mut r: i32 = 0;
                    let mut n = chartorune(&raw mut r, p);
                    // Some copies of chartorune have a bug that accepts
                    // encodings of values in (10FFFF, 1FFFFF] as valid.
                    if r > Runemax as i32 {
                        n = 1;
                        r = Runeerror as i32;
                    }
                    if !(n == 1 && r == Runeerror as i32) {
                        // no decoding error
                        <basic_string<i8>>::append_i8_ptr_usize(out, p, n as usize);
                        p = p.offset(n as isize);
                        continue;
                    }
                }
                // Most likely, re is in Latin-1 mode. If it is in UTF-8 mode,
                // we fell through from above and the GIGO principle applies.
                if p < ep {
                    <basic_string<i8>>::append_i8_ptr_usize(out, p, 1);
                }
                p = p.add(1);
                continue;
            }
            Self::Rewrite(re, out, rewrite, vec as *const basic_string_view<i8, char_traits_i8>, nvec);
            p = (*vec)[0].data().add((*vec)[0].size());
            lastend = p;
            count = count.wrapping_add(1);
        }
        if count == 0 {
            return 0;
        }
        if p < ep {
            <basic_string<i8>>::append_i8_ptr_usize(out, p, rt::ptr_diff(ep, p) as usize);
        }
        swap_i8_char_traits_i8_allocator_i8(out, str_);
        count
    }

    /// Like Replace, except that if the pattern matches, "rewrite"
    /// is copied into "out" with substitutions.  The non-matching
    /// portions of "text" are ignored.
    ///
    /// Returns true iff a match occurred and the extraction happened
    /// successfully;  if no match occurs, the string is left unaffected.
    ///
    /// REQUIRES: "text" must not alias any part of "*out".
    pub unsafe fn Extract(
        text: basic_string_view<i8, char_traits_i8>,
        re: *const Self,
        rewrite: basic_string_view<i8, char_traits_i8>,
        out: *mut basic_string<i8>,
    ) -> bool {
        rt::local!(vec, [basic_string_view<i8, char_traits_i8>; kVecSize as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, char_traits_i8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, char_traits_i8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::MaxSubmatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::NumberOfCapturingGroups(re)) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !Self::Match(
            re,
            text,
            0,
            text.size(),
            Self::UNANCHORED,
            vec as *mut basic_string_view<i8, char_traits_i8>,
            nvec,
        ) {
            return false;
        }
        <basic_string<i8>>::clear(out);
        Self::Rewrite(re, out, rewrite, vec as *const basic_string_view<i8, char_traits_i8>, nvec)
    }

    /// Escapes all potentially meaningful regexp characters in
    /// 'unquoted'.  The returned string, used as a regular expression,
    /// will match exactly the original string.  For example,
    ///           1.5-2.0?
    /// may become:
    ///           1\.5\-2\.0\?
    pub unsafe fn QuoteMeta(ret: *mut basic_string<i8>, unquoted: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, unquoted.size() << 1);
        // Escape any ascii character not in [A-Za-z_0-9].
        //
        // Note that it's legal to escape a character even if it has no
        // special meaning in a regular expression -- so this function does
        // that.  (This also makes it identical to the perl function of the
        // same name except for the null-character special case;
        // see `perldoc -f quotemeta`.)
        for ii in 0..unquoted.size() {
            // Note that using 'isalnum' here raises the benchmark time from
            // 32ns to 58ns:
            // If this is the part of a UTF8 or Latin1 character, we need
            // to copy this byte without escaping.  Experimentally this is
            // what works correctly with the regexp library.
            if (*unquoted.op_index(ii) < b'a' as i8 || *unquoted.op_index(ii) > b'z' as i8)
                && (*unquoted.op_index(ii) < b'A' as i8 || *unquoted.op_index(ii) > b'Z' as i8)
                && (*unquoted.op_index(ii) < b'0' as i8 || *unquoted.op_index(ii) > b'9' as i8)
                && *unquoted.op_index(ii) as u8 != b'_'
                && (*unquoted.op_index(ii) as i32 & 128) == 0
            {
                if *unquoted.op_index(ii) == 0 {
                    // Special handling for null chars.
                    // Note that this special handling is not strictly required for RE2,
                    // but this quoting is required for other regexp libraries such as
                    // PCRE.
                    // Can't use "\\0" since the next character might be a digit.
                    <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\x00".as_ptr());
                    continue;
                }
                <basic_string<i8>>::op_add_assign(ret, 92);
            }
            <basic_string<i8>>::op_add_assign(ret, *unquoted.op_index(ii));
        }
        core::mem::forget(_result);
    }

    /// Computes range for any strings matching regexp. The min and max can in
    /// some cases be arbitrarily precise, so the caller gets to specify the
    /// maximum desired length of string returned.
    ///
    /// Assuming PossibleMatchRange(&min, &max, N) returns successfully, any
    /// string s that is an anchored match for this regexp satisfies
    ///   min <= s && s <= max.
    ///
    /// Note that PossibleMatchRange() will only consider the first copy of an
    /// infinitely repeated element (i.e., any regexp element followed by a '*' or
    /// '+' operator). Regexps with "{N}" constructions are not affected, as those
    /// do not compile down to infinite repetitions.
    ///
    /// Returns true on success, false on error.
    pub unsafe fn PossibleMatchRange(
        this: *const Self,
        min: *mut basic_string<i8>,
        max: *mut basic_string<i8>,
        mut maxlen: i32,
    ) -> bool {
        if (*this).prog_.is_null() {
            return false;
        }
        let mut n = <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).prefix_) as i32;
        if n > maxlen {
            n = maxlen;
        }
        // Determine initial min max from prefix_ literal.
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), &raw const (*this).prefix_, 0, n as usize);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(min, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), &raw const (*this).prefix_, 0, n as usize);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(max, t_2.live());
        }
        if (*this).prefix_foldcase_() {
            // prefix is ASCII lowercase; change *min to uppercase.
            for i in 0..n {
                let c = <basic_string<i8>>::__Cr_op_index_usize_7901d(min, i as usize);
                if b'a' as i8 <= *c && *c <= b'z' as i8 {
                    *c = (*c).wrapping_add((b'A' as i32 - b'a' as i32) as i8);
                }
            }
        }
        // Add to prefix min max using PossibleMatchRange on regexp.
        rt::local!(dmin, basic_string<i8>);
        <basic_string<i8>>::ctor(dmin);
        let _dmin = rt::guard(dmin);
        rt::local!(dmax, basic_string<i8>);
        <basic_string<i8>>::ctor(dmax);
        let _dmax = rt::guard(dmax);
        maxlen = maxlen.wrapping_sub(n);
        if maxlen > 0 && Prog::PossibleMatchRange((*this).prog_, dmin, dmax, maxlen) {
            <basic_string<i8>>::append_string_ref(min, dmin);
            <basic_string<i8>>::append_string_ref(max, dmax);
        } else if !<basic_string<i8>>::__Cr_empty_const_672c8(max) {
            // prog_->PossibleMatchRange has failed us,
            // but we still have useful information from prefix_.
            // Round up *max to allow any possible suffix.
            PrefixSuccessor(max);
        } else {
            // Nothing useful.
            <basic_string<i8>>::op_assign_i8_ptr(min, rt::EMPTY.as_ptr());
            <basic_string<i8>>::op_assign_i8_ptr(max, rt::EMPTY.as_ptr());
            return false;
        }
        true
    }
}

/// Avoid possible locale nonsense in standard strcasecmp.
/// The string a is known to be all lowercase.
pub unsafe fn ascii_strcasecmp(mut a: *const i8, mut b: *const i8, len: usize) -> i32 {
    let ae = a.add(len);
    while a < ae {
        let x = *a as u8;
        let mut y = *b as u8;
        if b'A' <= y && y <= b'Z' {
            y = y.wrapping_add((b'a' as i32 - b'A' as i32) as u8);
        }
        if x != y {
            return (x as i32).wrapping_sub(y as i32);
        }
        a = a.add(1);
        b = b.add(1);
    }
    0
}

impl RE2 {
    // **** Actual matching and rewriting code ****

    /// General matching routine.
    /// Match against text starting at offset startpos
    /// and stopping the search at offset endpos.
    /// Returns true if match found, false if not.
    /// On a successful match, fills in submatch[] (up to nsubmatch entries)
    /// with information about submatches.
    /// I.e. matching RE2("(foo)|(bar)baz") on "barbazbla" will return true, with
    /// submatch[0] = "barbaz", submatch[1].data() = NULL, submatch[2] = "bar",
    /// submatch[3].data() = NULL, ..., up to submatch[nsubmatch-1].data() = NULL.
    /// Caveat: submatch[] may be clobbered even on match failure.
    ///
    /// Don't ask for more match information than you will use:
    /// runs much faster with nsubmatch == 1 than nsubmatch > 1, and
    /// runs even faster if nsubmatch == 0.
    /// Doesn't make sense to use nsubmatch > 1 + NumberOfCapturingGroups(),
    /// but will be handled correctly.
    ///
    /// Passing text == absl::string_view() will be handled like any other
    /// empty string, but note that on return, it will not be possible to tell
    /// whether submatch i matched the empty string or did not match:
    /// either way, submatch[i].data() == NULL.
    pub unsafe fn Match(
        this: *const Self,
        text: basic_string_view<i8, char_traits_i8>,
        startpos: usize,
        endpos: usize,
        mut re_anchor: RE2_Anchor,
        submatch: *mut basic_string_view<i8, char_traits_i8>,
        nsubmatch: i32,
    ) -> bool {
        if !Self::ok(this) {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 666);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<14>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Invalid RE2: ".as_ptr() as *const [i8; 14],
                        ),
                        (*this).error_,
                    ));
                }
            }
            return false;
        }
        if startpos > endpos || endpos > text.size() {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_2, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 672);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<2>(
                        LogMessage::op_shl_usize(
                            LogMessage::op_shl_i8_array_ref::<12>(
                                LogMessage::op_shl_i8_array_ref::<3>(
                                    LogMessage::op_shl_usize(
                                        LogMessage::op_shl_i8_array_ref::<9>(
                                            LogMessage::op_shl_i8_array_ref::<3>(
                                                LogMessage::op_shl_usize(
                                                    LogMessage::op_shl_i8_array_ref::<11>(
                                                        LogMessage::op_shl_i8_array_ref::<38>(
                                                            LogMessage::InternalStream(t_2.live()),
                                                            c"RE2: invalid startpos, endpos pair. [".as_ptr()
                                                                as *const [i8; 38],
                                                        ),
                                                        c"startpos: ".as_ptr() as *const [i8; 11],
                                                    ),
                                                    startpos,
                                                ),
                                                c", ".as_ptr() as *const [i8; 3],
                                            ),
                                            c"endpos: ".as_ptr() as *const [i8; 9],
                                        ),
                                        endpos,
                                    ),
                                    c", ".as_ptr() as *const [i8; 3],
                                ),
                                c"text size: ".as_ptr() as *const [i8; 12],
                            ),
                            text.size(),
                        ),
                        c"]".as_ptr() as *const [i8; 2],
                    ));
                }
            }
            return false;
        }
        let mut subtext = text;
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut subtext, startpos);
        basic_string_view::<i8, char_traits_i8>::remove_suffix(&raw mut subtext, text.size().wrapping_sub(endpos));
        // Use DFAs to find exact location of match, filter out non-matches.

        // Don't ask for the location if we won't use it.
        // SearchDFA can do extra optimizations in that case.
        let mut match_ = basic_string_view::<i8, char_traits_i8>::new();
        let mut matchp = &raw mut match_;
        if nsubmatch == 0 {
            matchp = std::ptr::null_mut::<basic_string_view<i8, char_traits_i8>>();
        }
        let mut ncap: i32 = 1i32.wrapping_add(Self::NumberOfCapturingGroups(this));
        if ncap > nsubmatch {
            ncap = nsubmatch;
        }
        // If the regexp is anchored explicitly, must not be in middle of text.
        if Prog::anchor_start((*this).prog_) && startpos != 0 {
            return false;
        }
        if Prog::anchor_end((*this).prog_) && endpos != text.size() {
            return false;
        }
        // If the regexp is anchored explicitly, update re_anchor
        // so that we can potentially fall into a faster case below.
        if Prog::anchor_start((*this).prog_) && Prog::anchor_end((*this).prog_) {
            re_anchor = Self::ANCHOR_BOTH;
        } else if Prog::anchor_start((*this).prog_) && re_anchor != Self::ANCHOR_BOTH {
            re_anchor = Self::ANCHOR_START;
        }
        // Check for the required prefix, if any.
        let mut prefixlen: usize = 0;
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).prefix_) {
            if startpos != 0 {
                return false;
            }
            prefixlen = <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).prefix_);
            if prefixlen > subtext.size() {
                return false;
            }
            if (*this).prefix_foldcase_() {
                if ascii_strcasecmp(
                    <basic_string<i8>>::__Cr_op_index_usize_const_95e27(&raw const (*this).prefix_, 0),
                    subtext.data(),
                    prefixlen,
                ) != 0
                {
                    return false;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::__Cr_op_index_usize_const_95e27(&raw const (*this).prefix_, 0) as *const rt::c_void,
                subtext.data() as *const rt::c_void,
                prefixlen,
            ) != 0
            {
                return false;
            }
            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut subtext, prefixlen);
            // If there is a required prefix, the anchor must be at least ANCHOR_START.
            if re_anchor != Self::ANCHOR_BOTH {
                re_anchor = Self::ANCHOR_START;
            }
        }
        let mut anchor = Prog::kUnanchored;
        let mut kind: Prog_MatchKind = if (*this).longest_match_() { Prog::kLongestMatch } else { Prog::kFirstMatch };
        let can_one_pass = (*this).is_one_pass_() && ncap <= Prog::kMaxOnePassCapture;
        let can_bit_state = Prog::CanBitState((*this).prog_);
        let bit_state_text_max_size = Prog::bit_state_text_max_size((*this).prog_);
        *context.p() = this;
        let mut dfa_failed = false;
        let mut skipped_test = false;
        match re_anchor {
            Self::UNANCHORED => 'switch: {
                if Prog::anchor_end((*this).prog_) {
                    // This is a very special case: we don't need the forward DFA because
                    // we already know where the match must end! Instead, the reverse DFA
                    // can say whether there is a match and (optionally) where it starts.
                    let prog = Self::ReverseProg(this);
                    if prog.is_null() {
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if !Prog::SearchDFA(
                        prog,
                        subtext,
                        text,
                        Prog::kAnchored,
                        Prog::kLongestMatch,
                        matchp,
                        &raw mut dfa_failed,
                        std::ptr::null_mut::<SparseSet>(),
                    ) {
                        if dfa_failed {
                            if RE2_Options::log_errors(&raw const (*this).options_) {
                                {
                                    rt::temp!(t_4, LogMessage);
                                    ctor_i8_ptr_i32_ErrorTag(
                                        t_4.p(),
                                        c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                        763,
                                    );
                                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                        LogMessage::op_shl_i8_array_ref::<15>(
                                            LogMessage::op_shl_i8_array_ref::<3>(
                                                LogMessage::op_shl_i32(
                                                    LogMessage::op_shl_i8_array_ref::<12>(
                                                        LogMessage::op_shl_i8_array_ref::<3>(
                                                            LogMessage::op_shl_i32(
                                                                LogMessage::op_shl_i8_array_ref::<14>(
                                                                    LogMessage::op_shl_i8_array_ref::<3>(
                                                                        LogMessage::op_shl_usize(
                                                                            LogMessage::op_shl_i8_array_ref::<16>(
                                                                                LogMessage::op_shl_i8_array_ref::<20>(
                                                                                    LogMessage::InternalStream(
                                                                                        t_4.live(),
                                                                                    ),
                                                                                    c"DFA out of memory: ".as_ptr()
                                                                                        as *const [i8; 20],
                                                                                ),
                                                                                c"pattern length ".as_ptr()
                                                                                    as *const [i8; 16],
                                                                            ),
                                                                            <basic_string<i8>>::__Cr_size_const_a6eef(
                                                                                (*this).pattern_,
                                                                            ),
                                                                        ),
                                                                        c", ".as_ptr() as *const [i8; 3],
                                                                    ),
                                                                    c"program size ".as_ptr() as *const [i8; 14],
                                                                ),
                                                                Prog::size(prog),
                                                            ),
                                                            c", ".as_ptr() as *const [i8; 3],
                                                        ),
                                                        c"list count ".as_ptr() as *const [i8; 12],
                                                    ),
                                                    Prog::list_count(prog),
                                                ),
                                                c", ".as_ptr() as *const [i8; 3],
                                            ),
                                            c"bytemap range ".as_ptr() as *const [i8; 15],
                                        ),
                                        Prog::bytemap_range(prog),
                                    ));
                                }
                            }
                            // Fall back to NFA below.
                            skipped_test = true;
                            break 'switch;
                        }
                        return false;
                    }
                    // Matched.  Don't care where.
                    if matchp.is_null() {
                        return true;
                    }
                    break 'switch;
                }
                if !Prog::SearchDFA(
                    (*this).prog_,
                    subtext,
                    text,
                    anchor,
                    kind,
                    matchp,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSet>(),
                ) {
                    if dfa_failed {
                        if RE2_Options::log_errors(&raw const (*this).options_) {
                            {
                                rt::temp!(t_5, LogMessage);
                                ctor_i8_ptr_i32_ErrorTag(
                                    t_5.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    783,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                    LogMessage::op_shl_i8_array_ref::<15>(
                                        LogMessage::op_shl_i8_array_ref::<3>(
                                            LogMessage::op_shl_i32(
                                                LogMessage::op_shl_i8_array_ref::<12>(
                                                    LogMessage::op_shl_i8_array_ref::<3>(
                                                        LogMessage::op_shl_i32(
                                                            LogMessage::op_shl_i8_array_ref::<14>(
                                                                LogMessage::op_shl_i8_array_ref::<3>(
                                                                    LogMessage::op_shl_usize(
                                                                        LogMessage::op_shl_i8_array_ref::<16>(
                                                                            LogMessage::op_shl_i8_array_ref::<20>(
                                                                                LogMessage::InternalStream(t_5.live()),
                                                                                c"DFA out of memory: ".as_ptr()
                                                                                    as *const [i8; 20],
                                                                            ),
                                                                            c"pattern length ".as_ptr()
                                                                                as *const [i8; 16],
                                                                        ),
                                                                        <basic_string<i8>>::__Cr_size_const_a6eef(
                                                                            (*this).pattern_,
                                                                        ),
                                                                    ),
                                                                    c", ".as_ptr() as *const [i8; 3],
                                                                ),
                                                                c"program size ".as_ptr() as *const [i8; 14],
                                                            ),
                                                            Prog::size((*this).prog_),
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c"list count ".as_ptr() as *const [i8; 12],
                                                ),
                                                Prog::list_count((*this).prog_),
                                            ),
                                            c", ".as_ptr() as *const [i8; 3],
                                        ),
                                        c"bytemap range ".as_ptr() as *const [i8; 15],
                                    ),
                                    Prog::bytemap_range((*this).prog_),
                                ));
                            }
                        }
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    return false;
                }
                // Matched.  Don't care where.
                if matchp.is_null() {
                    return true;
                }
                // SearchDFA set match.end() but didn't know where the
                // match started.  Run the regexp backward from match.end()
                // to find the longest possible match -- that's where it started.
                let prog = Self::ReverseProg(this);
                if prog.is_null() {
                    // Fall back to NFA below.
                    skipped_test = true;
                    break 'switch;
                }
                if !Prog::SearchDFA(
                    prog,
                    match_,
                    text,
                    Prog::kAnchored,
                    Prog::kLongestMatch,
                    &raw mut match_,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSet>(),
                ) {
                    if dfa_failed {
                        if RE2_Options::log_errors(&raw const (*this).options_) {
                            {
                                rt::temp!(t_6, LogMessage);
                                ctor_i8_ptr_i32_ErrorTag(
                                    t_6.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    809,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                    LogMessage::op_shl_i8_array_ref::<15>(
                                        LogMessage::op_shl_i8_array_ref::<3>(
                                            LogMessage::op_shl_i32(
                                                LogMessage::op_shl_i8_array_ref::<12>(
                                                    LogMessage::op_shl_i8_array_ref::<3>(
                                                        LogMessage::op_shl_i32(
                                                            LogMessage::op_shl_i8_array_ref::<14>(
                                                                LogMessage::op_shl_i8_array_ref::<3>(
                                                                    LogMessage::op_shl_usize(
                                                                        LogMessage::op_shl_i8_array_ref::<16>(
                                                                            LogMessage::op_shl_i8_array_ref::<20>(
                                                                                LogMessage::InternalStream(t_6.live()),
                                                                                c"DFA out of memory: ".as_ptr()
                                                                                    as *const [i8; 20],
                                                                            ),
                                                                            c"pattern length ".as_ptr()
                                                                                as *const [i8; 16],
                                                                        ),
                                                                        <basic_string<i8>>::__Cr_size_const_a6eef(
                                                                            (*this).pattern_,
                                                                        ),
                                                                    ),
                                                                    c", ".as_ptr() as *const [i8; 3],
                                                                ),
                                                                c"program size ".as_ptr() as *const [i8; 14],
                                                            ),
                                                            Prog::size(prog),
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c"list count ".as_ptr() as *const [i8; 12],
                                                ),
                                                Prog::list_count(prog),
                                            ),
                                            c", ".as_ptr() as *const [i8; 3],
                                        ),
                                        c"bytemap range ".as_ptr() as *const [i8; 15],
                                    ),
                                    Prog::bytemap_range(prog),
                                ));
                            }
                        }
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if RE2_Options::log_errors(&raw const (*this).options_) {
                        {
                            rt::temp!(t_7, LogMessage);
                            ctor_i8_ptr_i32_ErrorTag(t_7.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 819);
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                                LogMessage::InternalStream(t_7.live()),
                                c"SearchDFA inconsistency".as_ptr() as *const [i8; 24],
                            ));
                        }
                    }
                    return false;
                }
            }
            Self::ANCHOR_BOTH | Self::ANCHOR_START => 'switch: {
                if re_anchor == Self::ANCHOR_BOTH {
                    kind = Prog::kFullMatch;
                }
                anchor = Prog::kAnchored;
                // If only a small amount of text and need submatch
                // information anyway and we're going to use OnePass or BitState
                // to get it, we might as well not even bother with the DFA:
                // OnePass or BitState will be fast enough.
                // On tiny texts, OnePass outruns even the DFA, and
                // it doesn't have the shared state and occasional mutex that
                // the DFA does.
                if can_one_pass && text.size() <= 4096 && (ncap > 1 || text.size() <= 16) {
                    skipped_test = true;
                    break 'switch;
                }
                if can_bit_state && text.size() <= bit_state_text_max_size && ncap > 1 {
                    skipped_test = true;
                    break 'switch;
                }
                if !Prog::SearchDFA(
                    (*this).prog_,
                    subtext,
                    text,
                    anchor,
                    kind,
                    &raw mut match_,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSet>(),
                ) {
                    if dfa_failed {
                        if RE2_Options::log_errors(&raw const (*this).options_) {
                            {
                                rt::temp!(t_8, LogMessage);
                                ctor_i8_ptr_i32_ErrorTag(
                                    t_8.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    852,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                    LogMessage::op_shl_i8_array_ref::<15>(
                                        LogMessage::op_shl_i8_array_ref::<3>(
                                            LogMessage::op_shl_i32(
                                                LogMessage::op_shl_i8_array_ref::<12>(
                                                    LogMessage::op_shl_i8_array_ref::<3>(
                                                        LogMessage::op_shl_i32(
                                                            LogMessage::op_shl_i8_array_ref::<14>(
                                                                LogMessage::op_shl_i8_array_ref::<3>(
                                                                    LogMessage::op_shl_usize(
                                                                        LogMessage::op_shl_i8_array_ref::<16>(
                                                                            LogMessage::op_shl_i8_array_ref::<20>(
                                                                                LogMessage::InternalStream(t_8.live()),
                                                                                c"DFA out of memory: ".as_ptr()
                                                                                    as *const [i8; 20],
                                                                            ),
                                                                            c"pattern length ".as_ptr()
                                                                                as *const [i8; 16],
                                                                        ),
                                                                        <basic_string<i8>>::__Cr_size_const_a6eef(
                                                                            (*this).pattern_,
                                                                        ),
                                                                    ),
                                                                    c", ".as_ptr() as *const [i8; 3],
                                                                ),
                                                                c"program size ".as_ptr() as *const [i8; 14],
                                                            ),
                                                            Prog::size((*this).prog_),
                                                        ),
                                                        c", ".as_ptr() as *const [i8; 3],
                                                    ),
                                                    c"list count ".as_ptr() as *const [i8; 12],
                                                ),
                                                Prog::list_count((*this).prog_),
                                            ),
                                            c", ".as_ptr() as *const [i8; 3],
                                        ),
                                        c"bytemap range ".as_ptr() as *const [i8; 15],
                                    ),
                                    Prog::bytemap_range((*this).prog_),
                                ));
                            }
                        }
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    return false;
                }
            }
            _ => {
                {
                    rt::temp!(t_3, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_3.p(),
                        c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                        745,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<29>(
                            LogMessage::InternalStream(t_3.live()),
                            c"Unexpected re_anchor value: ".as_ptr() as *const [i8; 29],
                        ),
                        &raw const re_anchor,
                    ));
                }
                return false;
            }
        }
        if !skipped_test && ncap <= 1 {
            // We know exactly where it matches.  That's enough.
            if ncap == 1 {
                *submatch.add(0) = match_;
            }
        } else {
            let subtext1: basic_string_view<i8, char_traits_i8>;
            if skipped_test {
                // DFA ran out of memory or was skipped:
                // need to search in entire original text.
                subtext1 = subtext;
            } else {
                // DFA found the exact match location:
                // let NFA run an anchored, full match search
                // to find submatch locations.
                subtext1 = match_;
                anchor = Prog::kAnchored;
                kind = Prog::kFullMatch;
            }
            if can_one_pass && anchor != Prog::kUnanchored {
                if !Prog::SearchOnePass((*this).prog_, subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && RE2_Options::log_errors(&raw const (*this).options_) {
                        {
                            rt::temp!(t_9, LogMessage);
                            ctor_i8_ptr_i32_ErrorTag(t_9.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 888);
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<28>(
                                LogMessage::InternalStream(t_9.live()),
                                c"SearchOnePass inconsistency".as_ptr() as *const [i8; 28],
                            ));
                        }
                    }
                    return false;
                }
            } else if can_bit_state && subtext1.size() <= bit_state_text_max_size {
                if !Prog::SearchBitState((*this).prog_, subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && RE2_Options::log_errors(&raw const (*this).options_) {
                        {
                            rt::temp!(t_10, LogMessage);
                            ctor_i8_ptr_i32_ErrorTag(t_10.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 895);
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<29>(
                                LogMessage::InternalStream(t_10.live()),
                                c"SearchBitState inconsistency".as_ptr() as *const [i8; 29],
                            ));
                        }
                    }
                    return false;
                }
            } else if !Prog::SearchNFA((*this).prog_, subtext1, text, anchor, kind, submatch, ncap) {
                if !skipped_test && RE2_Options::log_errors(&raw const (*this).options_) {
                    {
                        rt::temp!(t_11, LogMessage);
                        ctor_i8_ptr_i32_ErrorTag(t_11.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 901);
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                            LogMessage::InternalStream(t_11.live()),
                            c"SearchNFA inconsistency".as_ptr() as *const [i8; 24],
                        ));
                    }
                }
                return false;
            }
        }
        // Adjust overall match for required prefix that we stripped off.
        if prefixlen > 0 && nsubmatch > 0 {
            *submatch.add(0) = basic_string_view::<i8, char_traits_i8>::new_T(
                (*submatch.add(0)).data().offset((prefixlen as isize).wrapping_neg()),
                (*submatch.add(0)).size().wrapping_add(prefixlen),
            );
        }
        // Zero submatches that don't exist in the regexp.
        for i in ncap..nsubmatch {
            *submatch.offset(i as isize) = basic_string_view::<i8, char_traits_i8>::new();
        }
        true
    }

    /// Internal matcher - like Match() but takes Args not string_views.
    pub unsafe fn DoMatch(
        this: *const Self,
        text: basic_string_view<i8, char_traits_i8>,
        re_anchor: RE2_Anchor,
        consumed: *mut usize,
        args: *const *const RE2_Arg,
        n: i32,
    ) -> bool {
        if !Self::ok(this) {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 926);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<14>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Invalid RE2: ".as_ptr() as *const [i8; 14],
                        ),
                        (*this).error_,
                    ));
                }
            }
            return false;
        }
        if Self::NumberOfCapturingGroups(this) < n {
            // RE has fewer capturing groups than number of Arg pointers passed in.
            return false;
        }
        // Count number of capture groups needed.
        let nvec: i32 = if n == 0 && consumed.is_null() { 0 } else { n.wrapping_add(1) };
        rt::local!(vec_storage, FixedArray_string_view_17);
        FixedArray_string_view_17::ctor_allocator_string_view_ref(
            vec_storage,
            nvec as usize,
            rt::zeroed!(allocator_string_view),
        );
        let _vec_storage = rt::guard(vec_storage);
        let vec = FixedArray_string_view_17::data(vec_storage);
        if !Self::Match(this, text, 0, text.size(), re_anchor, vec, nvec) {
            return false;
        }
        if !consumed.is_null() {
            *consumed = rt::ptr_diff(EndPtr(*vec.add(0)), BeginPtr(text)) as usize;
        }
        if n == 0 || args.is_null() {
            // We are not interested in results
            return true;
        }
        // If we got here, we must have matched the whole pattern.
        for i in 0..n {
            let s = *vec.offset(i.wrapping_add(1) as isize);
            if !(**args.offset(i as isize)).Parse(s.data(), s.size()) {
                // TODO: Should we indicate what the error was?
                return false;
            }
        }
        true
    }

    /// Check that the given rewrite string is suitable for use with this
    /// regular expression.  It checks that:
    ///   * The regular expression has enough parenthesized subexpressions
    ///     to satisfy all of the \N tokens in rewrite
    ///   * The rewrite string doesn't have any syntax errors.  E.g.,
    ///     '\' followed by anything other than a digit or '\'.
    /// A true return value guarantees that Replace() and Extract() won't
    /// fail because of a bad rewrite string.
    /// Checks that the rewrite string is well-formed with respect to this
    /// regular expression.
    pub unsafe fn CheckRewriteString(
        this: *const Self,
        rewrite: basic_string_view<i8, char_traits_i8>,
        error: *mut basic_string<i8>,
    ) -> bool {
        let mut max_token: i32 = -1;
        let mut s = rewrite.data();
        let end = s.add(rewrite.size());
        while s < end {
            'next: {
                let mut c = *s as i32;
                if c != 92 {
                    break 'next;
                }
                s = s.add(1);
                if s == end {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"Rewrite schema error: '\\' not allowed at end.".as_ptr(),
                    );
                    return false;
                }
                c = *s as i32;
                if c == 92 {
                    break 'next;
                }
                if !ascii_isdigit(c as u8) {
                    <basic_string<i8>>::op_assign_i8_ptr(
                        error,
                        c"Rewrite schema error: '\\' must be followed by a digit or '\\'.".as_ptr(),
                    );
                    return false;
                }
                let n = c.wrapping_sub(b'0' as i32);
                if max_token < n {
                    max_token = n;
                }
            }
            s = s.add(1);
        }
        if max_token > Self::NumberOfCapturingGroups(this) {
            {
                let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                let mut t_3 = rt::room!(i32);
                rt::temp!(t_1, basic_string<i8>);
                StrFormat_i32_i32(
                    t_1.p(),
                    {
                        t_2 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"Rewrite schema requests %d matches, but the regexp only has %d parenthesized subexpressions.".as_ptr());
                        &raw const t_2
                    },
                    &raw const max_token,
                    {
                        t_3 = Self::NumberOfCapturingGroups(this);
                        &raw const t_3
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        true
    }

    /// Returns the maximum submatch needed for the rewrite to be done by
    /// Replace(). E.g. if rewrite == "foo \\2,\\1", returns 2.
    /// Returns the maximum submatch needed for the rewrite to be done by Replace().
    /// E.g. if rewrite == "foo \\2,\\1", returns 2.
    pub unsafe fn MaxSubmatch(rewrite: basic_string_view<i8, char_traits_i8>) -> i32 {
        let mut max: i32 = 0;
        let mut s = rewrite.data();
        let end = s.add(rewrite.size());
        while s < end {
            if *s == 92 {
                s = s.add(1);
                let c: i32 = if s < end { *s as i32 } else { -1 };
                if ascii_isdigit(c as u8) {
                    let n = c.wrapping_sub(b'0' as i32);
                    if n > max {
                        max = n;
                    }
                }
            }
            s = s.add(1);
        }
        max
    }

    /// Append the "rewrite" string, with backslash substitutions from "vec",
    /// to string "out".
    /// Returns true on success.  This method can fail because of a malformed
    /// rewrite string.  CheckRewriteString guarantees that the rewrite will
    /// be sucessful.
    pub unsafe fn Rewrite(
        this: *const Self,
        out: *mut basic_string<i8>,
        rewrite: basic_string_view<i8, char_traits_i8>,
        vec: *const basic_string_view<i8, char_traits_i8>,
        veclen: i32,
    ) -> bool {
        let mut s = rewrite.data();
        let end = s.add(rewrite.size());
        while s < end {
            'next: {
                if *s != 92 {
                    <basic_string<i8>>::push_back(out, *s);
                    break 'next;
                }
                s = s.add(1);
                let c: i32 = if s < end { *s as i32 } else { -1 };
                if ascii_isdigit(c as u8) {
                    let n = c.wrapping_sub(b'0' as i32);
                    if n >= veclen {
                        if RE2_Options::log_errors(&raw const (*this).options_) {
                            {
                                rt::temp!(t_1, LogMessage);
                                ctor_i8_ptr_i32_ErrorTag(
                                    t_1.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    1046,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<8>(
                                    LogMessage::op_shl_i32(
                                        LogMessage::op_shl_i8_array_ref::<7>(
                                            LogMessage::op_shl_i32(
                                                LogMessage::op_shl_i8_array_ref::<23>(
                                                    LogMessage::InternalStream(t_1.live()),
                                                    c"invalid substitution \\".as_ptr() as *const [i8; 23],
                                                ),
                                                n,
                                            ),
                                            c" from ".as_ptr() as *const [i8; 7],
                                        ),
                                        veclen,
                                    ),
                                    c" groups".as_ptr() as *const [i8; 8],
                                ));
                            }
                        }
                        return false;
                    }
                    let snip = *vec.offset(n as isize);
                    if !snip.empty() {
                        <basic_string<i8>>::append_i8_ptr_usize(out, snip.data(), snip.size());
                    }
                } else if c == 92 {
                    <basic_string<i8>>::push_back(out, 92);
                } else {
                    if RE2_Options::log_errors(&raw const (*this).options_) {
                        {
                            rt::temp!(t_2, LogMessage);
                            ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 1058);
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl_string_view(
                                LogMessage::op_shl_i8_array_ref::<26>(
                                    LogMessage::InternalStream(t_2.live()),
                                    c"invalid rewrite pattern: ".as_ptr() as *const [i8; 26],
                                ),
                                rewrite,
                            ));
                        }
                    }
                    return false;
                }
            }
            s = s.add(1);
        }
        true
    }
}

// **** Parsers for various types ****

pub unsafe fn Parse_void(str_: *const i8, n: usize, dest: *mut rt::c_void) -> bool {
    // We fail if somebody asked us to store into a non-NULL void* pointer
    dest.is_null()
}

pub unsafe fn Parse_string(str_: *const i8, n: usize, dest: *mut basic_string<i8>) -> bool {
    if dest.is_null() {
        return true;
    }
    <basic_string<i8>>::assign_i8_ptr_usize(dest, str_, n);
    true
}

pub unsafe fn Parse_string_view(str_: *const i8, n: usize, dest: *mut basic_string_view<i8, char_traits_i8>) -> bool {
    if dest.is_null() {
        return true;
    }
    *dest = basic_string_view::<i8, char_traits_i8>::new_T(str_, n);
    true
}

pub unsafe fn Parse_i8(str_: *const i8, n: usize, dest: *mut i8) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = *str_.add(0);
    true
}

pub unsafe fn Parse_i8_1098(str_: *const i8, n: usize, dest: *mut i8) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = *str_.add(0);
    true
}

pub unsafe fn Parse_u8(str_: *const i8, n: usize, dest: *mut u8) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = *str_.add(0) as u8;
    true
}

/// Largest number spec that we are willing to parse
pub const kMaxNumberLength: i32 = 32;

/// REQUIRES "buf" must have length at least nbuf.
/// Copies "str" into "buf" and null-terminates.
/// Overwrites *np with the new length.
pub unsafe fn TerminateNumber(
    buf: *mut i8,
    nbuf: usize,
    mut str_: *const i8,
    np: *mut usize,
    accept_spaces: bool,
) -> *const i8 {
    let mut n = *np;
    if n == 0 {
        return rt::EMPTY.as_ptr();
    }
    if n > 0 && ascii_isspace(*str_ as u8) {
        // We are less forgiving than the strtoxxx() routines and do not
        // allow leading spaces. We do allow leading spaces for floats.
        if !accept_spaces {
            return rt::EMPTY.as_ptr();
        }
        while n > 0 && ascii_isspace(*str_ as u8) {
            n = n.wrapping_sub(1);
            str_ = str_.add(1);
        }
    }
    // Although buf has a fixed maximum size, we can still handle
    // arbitrarily large integers correctly by omitting leading zeros.
    // (Numbers that are still too long will be out of range.)
    // Before deciding whether str is too long,
    // remove leading zeros with s/000+/00/.
    // Leaving the leading two zeros in place means that
    // we don't change 0000x123 (invalid) into 0x123 (valid).
    // Skip over leading - before replacing.
    let mut neg = false;
    if n >= 1 && *str_.add(0) as u8 == b'-' {
        neg = true;
        n = n.wrapping_sub(1);
        str_ = str_.add(1);
    }
    if n >= 3 && *str_.add(0) as u8 == b'0' && *str_.add(1) as u8 == b'0' {
        while n >= 3 && *str_.add(2) as u8 == b'0' {
            n = n.wrapping_sub(1);
            str_ = str_.add(1);
        }
    }
    if neg {
        // make room in buf for -
        n = n.wrapping_add(1);
        str_ = str_.sub(1);
    }
    if n > nbuf.wrapping_sub(1) {
        return rt::EMPTY.as_ptr();
    }
    rt::memmove(buf as *mut rt::c_void, str_ as *const rt::c_void, n);
    if neg {
        *buf.add(0) = b'-' as i8;
    }
    *buf.add(n) = 0;
    *np = n;
    buf
}

pub unsafe fn Parse_f32(mut str_: *const i8, mut n: usize, dest: *mut f32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (Parse_f32_kMaxLength + 1) as usize]);
    str_ =
        TerminateNumber(buf as *mut i8, size_of::<[i8; (Parse_f32_kMaxLength + 1) as usize]>(), str_, &raw mut n, true);
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtof(str_, &raw mut end);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

pub const Parse_f32_kMaxLength: i32 = 200;

pub unsafe fn Parse_f64(mut str_: *const i8, mut n: usize, dest: *mut f64) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (Parse_f64_kMaxLength + 1) as usize]);
    str_ =
        TerminateNumber(buf as *mut i8, size_of::<[i8; (Parse_f64_kMaxLength + 1) as usize]>(), str_, &raw mut n, true);
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtod(str_, &raw mut end);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

pub const Parse_f64_kMaxLength: i32 = 200;

pub unsafe fn Parse_isize(mut str_: *const i8, mut n: usize, dest: *mut isize, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (kMaxNumberLength + 1) as usize]);
    str_ = TerminateNumber(buf as *mut i8, size_of::<[i8; (kMaxNumberLength + 1) as usize]>(), str_, &raw mut n, false);
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtol(str_, &raw mut end, radix);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

pub unsafe fn Parse_usize(mut str_: *const i8, mut n: usize, dest: *mut usize, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (kMaxNumberLength + 1) as usize]);
    str_ = TerminateNumber(buf as *mut i8, size_of::<[i8; (kMaxNumberLength + 1) as usize]>(), str_, &raw mut n, false);
    if *str_.add(0) as u8 == b'-' {
        // strtoul() will silently accept negative numbers and parse
        // them.  This module is more strict and treats them as errors.
        return false;
    }
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtoul(str_, &raw mut end, radix);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

pub unsafe fn Parse_i16(str_: *const i8, n: usize, dest: *mut i16, radix: i32) -> bool {
    let mut r: isize = 0;
    if !Parse_isize(str_, n, &raw mut r, radix) {
        // Could not parse
        return false;
    }
    if r as i16 as isize != r {
        // Out of range
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r as i16;
    true
}

pub unsafe fn Parse_u16(str_: *const i8, n: usize, dest: *mut u16, radix: i32) -> bool {
    let mut r: usize = 0;
    if !Parse_usize(str_, n, &raw mut r, radix) {
        // Could not parse
        return false;
    }
    if r as u16 as usize != r {
        // Out of range
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r as u16;
    true
}

pub unsafe fn Parse_i32(str_: *const i8, n: usize, dest: *mut i32, radix: i32) -> bool {
    let mut r: isize = 0;
    if !Parse_isize(str_, n, &raw mut r, radix) {
        // Could not parse
        return false;
    }
    if r as i32 as isize != r {
        // Out of range
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r as i32;
    true
}

pub unsafe fn Parse_u32(str_: *const i8, n: usize, dest: *mut u32, radix: i32) -> bool {
    let mut r: usize = 0;
    if !Parse_usize(str_, n, &raw mut r, radix) {
        // Could not parse
        return false;
    }
    if r as u32 as usize != r {
        // Out of range
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r as u32;
    true
}

pub unsafe fn Parse_i64(mut str_: *const i8, mut n: usize, dest: *mut i64, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (kMaxNumberLength + 1) as usize]);
    str_ = TerminateNumber(buf as *mut i8, size_of::<[i8; (kMaxNumberLength + 1) as usize]>(), str_, &raw mut n, false);
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtoll(str_, &raw mut end, radix);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

pub unsafe fn Parse_u64(mut str_: *const i8, mut n: usize, dest: *mut u64, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (kMaxNumberLength + 1) as usize]);
    str_ = TerminateNumber(buf as *mut i8, size_of::<[i8; (kMaxNumberLength + 1) as usize]>(), str_, &raw mut n, false);
    if *str_.add(0) as u8 == b'-' {
        // strtoull() will silently accept negative numbers and parse
        // them.  This module is more strict and treats them as errors.
        return false;
    }
    let mut end = std::ptr::null_mut::<i8>();
    *__errno_location() = 0;
    let r = strtoull(str_, &raw mut end, radix);
    if end as *const i8 != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = r;
    true
}

rt::thread_local! { pub static context: *const RE2; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hook<T> {
    pub cb_: __Cr_atomic_d8969<Option<unsafe fn(*const T)>>,
}

impl<T: Copy> Hook<T> {
    #[inline]
    pub unsafe fn Store(this: *mut Self, cb: Option<unsafe fn(*const T)>) {
        __Cr___atomic_base_65f19::<
            Option<unsafe fn(*const T)>,
            __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const T)>>,
        >::store(&raw mut (*this).cb_.base, cb, memory_order_release);
    }

    #[inline]
    pub unsafe fn Load(this: *const Self) -> Option<unsafe fn(*const T)> {
        __Cr___atomic_base_65f19::<
            Option<unsafe fn(*const T)>,
            __Cr___cxx_atomic_base_impl_4cd1b<Option<unsafe fn(*const T)>>,
        >::__Cr_load_memory_order_const_a0a8f(&raw const (*this).cb_.base, memory_order_acquire)
    }
}

pub unsafe fn DoNothing_DFASearchFailure_plain(p0: *const DFASearchFailure) { DoNothing_DFASearchFailure(*p0) }

pub unsafe fn DoNothing_DFASearchFailure(p1: DFASearchFailure) {}

pub unsafe fn DoNothing_DFAStateCacheReset(p1: *const DFAStateCacheReset) {}

pub unsafe fn GetDFAStateCacheResetHook() -> Option<unsafe fn(*const DFAStateCacheReset)> {
    Hook::<DFAStateCacheReset>::Load(dfa_state_cache_reset_hook.p())
}

pub unsafe fn SetDFAStateCacheResetHook(cb: Option<unsafe fn(*const DFAStateCacheReset)>) {
    Hook::<DFAStateCacheReset>::Store(dfa_state_cache_reset_hook.p(), cb);
}

pub static dfa_state_cache_reset_hook: rt::Global<Hook<DFAStateCacheReset>> =
    rt::Global::new(Hook::<DFAStateCacheReset> {
        cb_: __Cr_atomic_d8969::<Option<unsafe fn(*const DFAStateCacheReset)>> {
            base: __Cr___atomic_base_fn_0_25283 {
                __a_: __Cr___cxx_atomic_impl_fn_df35f {
                    base: __Cr___cxx_atomic_base_impl_4cd1b::<Option<unsafe fn(*const DFAStateCacheReset)>> {
                        __a_value: Some(DoNothing_DFAStateCacheReset),
                    },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
    });

pub unsafe fn GetDFASearchFailureHook() -> Option<unsafe fn(*const DFASearchFailure)> {
    Hook::<DFASearchFailure>::Load(dfa_search_failure_hook.p())
}

pub unsafe fn SetDFASearchFailureHook(cb: Option<unsafe fn(*const DFASearchFailure)>) {
    Hook::<DFASearchFailure>::Store(dfa_search_failure_hook.p(), cb);
}

pub static dfa_search_failure_hook: rt::Global<Hook<DFASearchFailure>> = rt::Global::new(Hook::<DFASearchFailure> {
    cb_: __Cr_atomic_d8969::<Option<unsafe fn(*const DFASearchFailure)>> {
        base: __Cr___atomic_base_fn_0_a05bb {
            __a_: __Cr___cxx_atomic_impl_fn_df2fd {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<Option<unsafe fn(*const DFASearchFailure)>> {
                    __a_value: Some(DoNothing_DFASearchFailure_plain),
                },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
});

/// Interface for regular expression matching.  Also corresponds to a
/// pre-compiled regular expression.  An "RE2" object is safe for
/// concurrent use by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2 {
    /// First cache line is relatively cold fields.
    /// string regular expression
    pub pattern_: *const basic_string<i8>,
    /// option flags
    pub options_: RE2_Options,
    /// parsed regular expression
    pub entire_regexp_: *mut Regexp,
    /// parsed regular expression, prefix_ removed
    pub suffix_regexp_: *mut Regexp,
    /// error indicator (or points to empty string)
    pub error_: *const basic_string<i8>,
    /// fragment of regexp showing error (or ditto)
    pub error_arg_: *const basic_string<i8>,
    /// Second cache line is relatively hot fields.
    /// These are ordered oddly to pack everything.
    /// number of capturing groups
    pub num_captures_: i32,
    pub bits: u32,
    /// required prefix (before suffix_regexp_)
    pub prefix_: basic_string<i8>,
    /// compiled program for regexp
    pub prog_: *mut Prog,
    /// Reverse Prog for DFA execution only
    pub rprog_: *mut Prog,
    /// Map from capture names to indices
    pub named_groups_: *const map_string_i32,
    /// Map from capture indices to names
    pub group_names_: *const map_i32_string,
    pub rprog_once_: once_flag,
    pub named_groups_once_: once_flag,
    pub group_names_once_: once_flag,
}

impl RE2 {
    /// error code (29 bits is more than enough)
    #[inline(always)]
    pub unsafe fn error_code_(&self) -> RE2_ErrorCode { rt::bits_get(&raw const self.bits, 0, 29) as RE2_ErrorCode }

    #[inline(always)]
    pub unsafe fn set_error_code_(&mut self, value: RE2_ErrorCode) {
        rt::bits_set(&raw mut self.bits, 0, 29, value as u32)
    }

    /// cached copy of options_.longest_match()
    #[inline(always)]
    pub unsafe fn longest_match_(&self) -> bool { rt::bits_get(&raw const self.bits, 29, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_longest_match_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 29, 1, value as u32) }

    /// can use prog_->SearchOnePass?
    #[inline(always)]
    pub unsafe fn is_one_pass_(&self) -> bool { rt::bits_get(&raw const self.bits, 30, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_one_pass_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 30, 1, value as u32) }

    /// prefix_ is ASCII case-insensitive
    #[inline(always)]
    pub unsafe fn prefix_foldcase_(&self) -> bool { rt::bits_get(&raw const self.bits, 31, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_prefix_foldcase_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 31, 1, value as u32) }
}

pub type RE2_ErrorCode = u32;
impl RE2 {
    pub const NoError: RE2_ErrorCode = 0;
    /// Unexpected error
    pub const ErrorInternal: RE2_ErrorCode = 1;
    /// Parse errors
    /// bad escape sequence
    pub const ErrorBadEscape: RE2_ErrorCode = 2;
    /// bad character class
    pub const ErrorBadCharClass: RE2_ErrorCode = 3;
    /// bad character class range
    pub const ErrorBadCharRange: RE2_ErrorCode = 4;
    /// missing closing ]
    pub const ErrorMissingBracket: RE2_ErrorCode = 5;
    /// missing closing )
    pub const ErrorMissingParen: RE2_ErrorCode = 6;
    /// unexpected closing )
    pub const ErrorUnexpectedParen: RE2_ErrorCode = 7;
    /// trailing \ at end of regexp
    pub const ErrorTrailingBackslash: RE2_ErrorCode = 8;
    /// repeat argument missing, e.g. "*"
    pub const ErrorRepeatArgument: RE2_ErrorCode = 9;
    /// bad repetition argument
    pub const ErrorRepeatSize: RE2_ErrorCode = 10;
    /// bad repetition operator
    pub const ErrorRepeatOp: RE2_ErrorCode = 11;
    /// bad perl operator
    pub const ErrorBadPerlOp: RE2_ErrorCode = 12;
    /// invalid UTF-8 in regexp
    pub const ErrorBadUTF8: RE2_ErrorCode = 13;
    /// bad named capture group
    pub const ErrorBadNamedCapture: RE2_ErrorCode = 14;
    /// pattern too large (compile failed)
    pub const ErrorPatternTooLarge: RE2_ErrorCode = 15;
}

/// Predefined common options.
/// If you need more complicated things, instantiate
/// an Option class, possibly passing one of these to
/// the Option constructor, change the settings, and pass that
/// Option class to the RE2 constructor.
pub type RE2_CannedOptions = u32;
impl RE2 {
    pub const DefaultOptions: RE2_CannedOptions = 0;
    /// treat input as Latin-1 (default UTF-8)
    pub const Latin1: RE2_CannedOptions = 1;
    /// POSIX syntax, leftmost-longest match
    pub const POSIX: RE2_CannedOptions = 2;
    /// do not log about regexp parse errors
    pub const Quiet: RE2_CannedOptions = 3;

    /// Returns whether RE2 was created properly.
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Self::error_code(this) == Self::NoError }

    /// If RE2 could not be created properly, returns an error string.
    /// Else returns the empty string.
    #[inline]
    pub unsafe fn error(this: *const Self) -> *const basic_string<i8> { (*this).error_ }

    /// If RE2 could not be created properly, returns an error code.
    /// Else returns RE2::NoError (== 0).
    #[inline]
    pub unsafe fn error_code(this: *const Self) -> RE2_ErrorCode { (*this).error_code_() }

    /// Returns the underlying Regexp; not for general use.
    /// Returns entire_regexp_ so that callers don't need
    /// to know about prefix_ and prefix_foldcase_.
    #[inline]
    pub unsafe fn Regexp(this: *const Self) -> *mut Regexp { (*this).entire_regexp_ }

    #[inline]
    pub unsafe fn Apply_fn_string_view(
        f: Option<unsafe fn(basic_string_view<i8, char_traits_i8>, *const Self, *const *const RE2_Arg, i32) -> bool>,
        sp: basic_string_view<i8, char_traits_i8>,
        re: *const Self,
    ) -> bool {
        rt::known(f)(sp, re, std::ptr::null::<*const RE2_Arg>(), 0)
    }

    /// Like FullMatch(), except that "re" is allowed to match a substring
    /// of "text".
    ///
    /// Returns true iff all of the following conditions are satisfied:
    ///   a. "text" matches "re" partially - for some substring of "text".
    ///   b. The number of matched sub-patterns is >= number of supplied pointers.
    ///   c. The "i"th argument has a suitable type for holding the
    ///      string captured as the "i"th sub-pattern.  If you pass in
    ///      NULL for the "i"th argument, or pass fewer arguments than
    ///      number of sub-patterns, the "i"th captured sub-pattern is
    ///      ignored.
    #[inline]
    pub unsafe fn PartialMatch(text: basic_string_view<i8, char_traits_i8>, re: *const Self) -> bool {
        Self::Apply_fn_string_view(Some(Self::PartialMatchN), text, re)
    }
}

// Generic matching interface

/// Type of match.
pub type RE2_Anchor = u32;
impl RE2 {
    /// No anchoring
    pub const UNANCHORED: RE2_Anchor = 0;
    /// Anchor at start only
    pub const ANCHOR_START: RE2_Anchor = 1;
    /// Anchor at start and end
    pub const ANCHOR_BOTH: RE2_Anchor = 2;

    /// Return the number of capturing sub-patterns, or -1 if the
    /// regexp wasn't valid on construction.  The overall match ($0)
    /// does not count: if the regexp is "(a)(b)", returns 2.
    #[inline]
    pub unsafe fn NumberOfCapturingGroups(this: *const Self) -> i32 { (*this).num_captures_ }
}

/// Constructor options
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Options {
    pub max_mem_: isize,
    pub encoding_: RE2_Options_Encoding,
    pub posix_syntax_: bool,
    pub longest_match_: bool,
    pub log_errors_: bool,
    pub literal_: bool,
    pub never_nl_: bool,
    pub dot_nl_: bool,
    pub never_capture_: bool,
    pub case_sensitive_: bool,
    pub perl_classes_: bool,
    pub word_boundary_: bool,
    pub one_line_: bool,
}

impl RE2_Options {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).max_mem_ = (*p1).max_mem_;
        (*this).encoding_ = (*p1).encoding_;
        (*this).posix_syntax_ = (*p1).posix_syntax_;
        (*this).longest_match_ = (*p1).longest_match_;
        (*this).log_errors_ = (*p1).log_errors_;
        (*this).literal_ = (*p1).literal_;
        (*this).never_nl_ = (*p1).never_nl_;
        (*this).dot_nl_ = (*p1).dot_nl_;
        (*this).never_capture_ = (*p1).never_capture_;
        (*this).case_sensitive_ = (*p1).case_sensitive_;
        (*this).perl_classes_ = (*p1).perl_classes_;
        (*this).word_boundary_ = (*p1).word_boundary_;
        (*this).one_line_ = (*p1).one_line_;
        this
    }

    // The options are (defaults in parentheses):
    //
    //   utf8             (true)  text and pattern are UTF-8; otherwise Latin-1
    //   posix_syntax     (false) restrict regexps to POSIX egrep syntax
    //   longest_match    (false) search for longest match, not first match
    //   log_errors       (true)  log syntax and execution errors to ERROR
    //   max_mem          (see below)  approx. max memory footprint of RE2
    //   literal          (false) interpret string as literal, not regexp
    //   never_nl         (false) never match \n, even if it is in regexp
    //   dot_nl           (false) dot matches everything including new line
    //   never_capture    (false) parse all parens as non-capturing
    //   case_sensitive   (true)  match is case-sensitive (regexp can override
    //                              with (?i) unless in posix_syntax mode)
    //
    // The following options are only consulted when posix_syntax == true.
    // When posix_syntax == false, these features are always enabled and
    // cannot be turned off; to perform multi-line matching in that case,
    // begin the regexp with (?m).
    //   perl_classes     (false) allow Perl's \d \s \w \D \S \W
    //   word_boundary    (false) allow Perl's \b \B (word boundary and not)
    //   one_line         (false) ^ and $ only match beginning and end of text
    //
    // The max_mem option controls how much memory can be used
    // to hold the compiled form of the regexp (the Prog) and
    // its cached DFA graphs.  Code Search placed limits on the number
    // of Prog instructions and DFA states: 10,000 for both.
    // In RE2, those limits would translate to about 240 KB per Prog
    // and perhaps 2.5 MB per DFA (DFA state sizes vary by regexp; RE2 does a
    // better job of keeping them small than Code Search did).
    // Each RE2 has two Progs (one forward, one reverse), and each Prog
    // can have two DFAs (one first match, one longest match).
    // That makes 4 DFAs:
    //
    //   forward, first-match    - used for UNANCHORED or ANCHOR_START searches
    //                               if opt.longest_match() == false
    //   forward, longest-match  - used for all ANCHOR_BOTH searches,
    //                               and the other two kinds if
    //                               opt.longest_match() == true
    //   reverse, first-match    - never used
    //   reverse, longest-match  - used as second phase for unanchored searches
    //
    // The RE2 memory budget is statically divided between the two
    // Progs and then the DFAs: two thirds to the forward Prog
    // and one third to the reverse Prog.  The forward Prog gives half
    // of what it has left over to each of its DFAs.  The reverse Prog
    // gives it all to its longest-match DFA.
    //
    // Once a DFA fills its budget, it flushes its cache and starts over.
    // If this happens too often, RE2 falls back on the NFA implementation.

    /// For now, make the default budget something close to Code Search.
    pub const kDefaultMaxMem: i32 = 8 << 20;
}

pub type RE2_Options_Encoding = u32;
impl RE2_Options {
    pub const EncodingUTF8: RE2_Options_Encoding = 1;
    pub const EncodingLatin1: RE2_Options_Encoding = 2;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            max_mem_: Self::kDefaultMaxMem as isize,
            encoding_: Self::EncodingUTF8,
            posix_syntax_: false,
            longest_match_: false,
            log_errors_: true,
            literal_: false,
            never_nl_: false,
            dot_nl_: false,
            never_capture_: false,
            case_sensitive_: true,
            perl_classes_: false,
            word_boundary_: false,
            one_line_: false,
        }
    }

    #[inline]
    pub unsafe fn max_mem(this: *const Self) -> isize { (*this).max_mem_ }

    #[inline]
    pub unsafe fn encoding(this: *const Self) -> RE2_Options_Encoding { (*this).encoding_ }

    #[inline]
    pub unsafe fn posix_syntax(this: *const Self) -> bool { (*this).posix_syntax_ }

    #[inline]
    pub unsafe fn longest_match(this: *const Self) -> bool { (*this).longest_match_ }

    #[inline]
    pub unsafe fn log_errors(this: *const Self) -> bool { (*this).log_errors_ }

    #[inline]
    pub unsafe fn literal(this: *const Self) -> bool { (*this).literal_ }

    #[inline]
    pub unsafe fn never_nl(this: *const Self) -> bool { (*this).never_nl_ }

    #[inline]
    pub unsafe fn dot_nl(this: *const Self) -> bool { (*this).dot_nl_ }

    #[inline]
    pub unsafe fn never_capture(this: *const Self) -> bool { (*this).never_capture_ }

    #[inline]
    pub unsafe fn set_never_capture(this: *mut Self, b: bool) { (*this).never_capture_ = b; }

    #[inline]
    pub unsafe fn case_sensitive(this: *const Self) -> bool { (*this).case_sensitive_ }

    #[inline]
    pub unsafe fn perl_classes(this: *const Self) -> bool { (*this).perl_classes_ }

    #[inline]
    pub unsafe fn word_boundary(this: *const Self) -> bool { (*this).word_boundary_ }

    #[inline]
    pub unsafe fn one_line(this: *const Self) -> bool { (*this).one_line_ }

    #[inline]
    pub unsafe fn Copy_(this: *mut Self, src: *const Self) { Self::op_assign(this, src); }
}

impl RE2 {
    /// Returns the options set in the constructor.
    #[inline]
    pub unsafe fn options(this: *const Self) -> *const RE2_Options { &raw const (*this).options_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Arg {
    pub arg_: *mut rt::c_void,
    pub parser_: Option<unsafe fn(*const i8, usize, *mut rt::c_void) -> bool>,
}

impl RE2_Arg {
    #[inline]
    pub unsafe fn Parse(self, str_: *const i8, n: usize) -> bool { rt::known(self.parser_)(str_, n, self.arg_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFAStateCacheReset {
    pub state_budget: isize,
    pub state_cache_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DFASearchFailure {
    pub _empty: u8,
}

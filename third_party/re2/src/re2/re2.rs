// Copyright 2003-2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/re2.cc, third_party/re2/src/re2/re2.h

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::imports::{
    __errno_location, construct_with_file_and_error_tag, shl, shl_string_view, strtod, strtof, strtol, strtoll,
    strtoul, strtoull,
};
use crate::lib::absl::base::call_once::{call_once, call_once_ptr, once_flag};
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::ascii::{ascii_isdigit, ascii_isspace};
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate_2;
use crate::lib::absl::strings::str_format::str_format_3;
use crate::lib::atomic::{
    AtomicBaseFn_6, AtomicBaseFn_7, AtomicPtr, CxxAtomicImplFn_6, CxxAtomicImplFn_7, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl,
};
use crate::lib::map::{MapI32String, MapStringBasicStringI32};
use crate::lib::memory::{AllocatorStringViewBasicStringView, allocator};
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string, swap};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::__tree_node;
use crate::lib::utility::PairI32ConstString;
use crate::lib::vector::VectorI32Allocator;
use crate::opaque::ValueTypeStringBasicStringI32;
use crate::src::builtins::builtins_array_gen;
use crate::third_party::abseil_cpp::absl::container::fixed_array::FixedArrayStringView;
use crate::third_party::re2::src::re2::prog::{Prog, ProgAnchor, ProgMatchKind, begin_ptr, end_ptr};
use crate::third_party::re2::src::re2::regexp::{ParseFlags, Regexp, RegexpStatus, RegexpStatusCode};
use crate::third_party::re2::src::re2::sparse_array::{IndexValue, SparseArray};
use crate::third_party::re2::src::re2::sparse_set::SparseSetT;
use crate::third_party::re2::src::util::rune::{chartorune, fullrune};
use crate::third_party::re2::src::util::strutil::prefix_successor;
use crate::third_party::re2::src::util::utf::{RUNEERROR, RUNEMAX};

/// Interface for regular expression matching.  Also corresponds to a
/// pre-compiled regular expression.  An "RE2" object is safe for
/// concurrent use by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2 {
    /// First cache line is relatively cold fields.
    /// string regular expression
    pub pattern: *const basic_string<i8>,
    /// option flags
    pub options: RE2Options,
    /// parsed regular expression
    pub entire_regexp: *mut Regexp,
    /// parsed regular expression, prefix removed
    pub suffix_regexp: *mut Regexp,
    /// error indicator (or points to empty string)
    pub error: *const basic_string<i8>,
    /// fragment of regexp showing error (or ditto)
    pub error_arg: *const basic_string<i8>,
    /// Second cache line is relatively hot fields.
    /// These are ordered oddly to pack everything.
    /// number of capturing groups
    pub num_captures: i32,
    pub bits: u32,
    /// required prefix (before suffix_regexp)
    pub prefix: basic_string<i8>,
    /// compiled program for regexp
    pub prog: *mut Prog,
    /// Reverse Prog for DFA execution only
    pub rprog: *mut Prog,
    /// Map from capture names to indices
    pub named_groups: *const MapI32String,
    /// Map from capture indices to names
    pub group_names: *const MapStringBasicStringI32,
    pub rprog_once: once_flag,
    pub named_groups_once: once_flag,
    pub group_names_once: once_flag,
}

impl RE2 {
    /// error code (29 bits is more than enough)
    #[inline(always)]
    pub unsafe fn error_code_bits(&self) -> ErrorCode {
        ErrorCode::error_code(rt::bits_get(&raw const self.bits, 0, 29) as u32)
    }

    #[inline(always)]
    pub unsafe fn set_error_code(&mut self, value: ErrorCode) { rt::bits_set(&raw mut self.bits, 0, 29, value as u32) }

    /// cached copy of options.longest_match()
    #[inline(always)]
    pub unsafe fn longest_match(&self) -> bool { rt::bits_get(&raw const self.bits, 29, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_longest_match(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 29, 1, value as u32) }

    /// can use prog->search_one_pass?
    #[inline(always)]
    pub unsafe fn is_one_pass(&self) -> bool { rt::bits_get(&raw const self.bits, 30, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_one_pass(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 30, 1, value as u32) }

    /// prefix is ASCII case-insensitive
    #[inline(always)]
    pub unsafe fn prefix_foldcase(&self) -> bool { rt::bits_get(&raw const self.bits, 31, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_prefix_foldcase(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 31, 1, value as u32) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    NoError = 0,
    /// Unexpected error
    ErrorInternal,
    /// Parse errors
    /// bad escape sequence
    ErrorBadEscape,
    /// bad character class
    ErrorBadCharClass,
    /// bad character class range
    ErrorBadCharRange,
    /// missing closing ]
    ErrorMissingBracket,
    /// missing closing )
    ErrorMissingParen,
    /// unexpected closing )
    ErrorUnexpectedParen,
    /// trailing \ at end of regexp
    ErrorTrailingBackslash,
    /// repeat argument missing, e.g. "*"
    ErrorRepeatArgument,
    /// bad repetition argument
    ErrorRepeatSize,
    /// bad repetition operator
    ErrorRepeatOp,
    /// bad perl operator
    ErrorBadPerlOp,
    /// invalid UTF-8 in regexp
    ErrorBadUTF8,
    /// bad named capture group
    ErrorBadNamedCapture,
    /// pattern too large (compile failed)
    ErrorPatternTooLarge,
}

/// Predefined common options.
/// If you need more complicated things, instantiate
/// an Option class, possibly passing one of these to
/// the Option constructor, change the settings, and pass that
/// Option class to the RE2 constructor.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CannedOptions {
    DefaultOptions = 0,
    /// treat input as Latin-1 (default UTF-8)
    Latin1,
    /// POSIX syntax, leftmost-longest match
    POSIX,
    /// do not log about regexp parse errors
    Quiet,
}

// Generic matching interface

/// Type of match.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RE2Anchor {
    /// No anchoring
    UNANCHORED,
    /// Anchor at start only
    ANCHOR_START,
    /// Anchor at start and end
    ANCHOR_BOTH,
}

/// Constructor options
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2Options {
    pub max_mem: isize,
    pub encoding: OptionsEncoding,
    pub posix_syntax: bool,
    pub longest_match: bool,
    pub log_errors: bool,
    pub literal: bool,
    pub never_nl: bool,
    pub dot_nl: bool,
    pub never_capture: bool,
    pub case_sensitive: bool,
    pub perl_classes: bool,
    pub word_boundary: bool,
    pub one_line: bool,
}

pub type OptionsEncoding = u32;
impl RE2Options {
    pub const ENCODING_UTF8: OptionsEncoding = 1;
    pub const ENCODING_LATIN1: OptionsEncoding = 2;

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
    pub const DEFAULT_MAX_MEM: i32 = 8 << 20;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            max_mem: Self::DEFAULT_MAX_MEM as isize,
            encoding: Self::ENCODING_UTF8,
            posix_syntax: false,
            longest_match: false,
            log_errors: true,
            literal: false,
            never_nl: false,
            dot_nl: false,
            never_capture: false,
            case_sensitive: true,
            perl_classes: false,
            word_boundary: false,
            one_line: false,
        }
    }

    #[inline]
    pub unsafe fn max_mem(this: *const Self) -> isize { (*this).max_mem }

    #[inline]
    pub unsafe fn encoding(this: *const Self) -> OptionsEncoding { (*this).encoding }

    #[inline]
    pub unsafe fn posix_syntax(this: *const Self) -> bool { (*this).posix_syntax }

    #[inline]
    pub unsafe fn longest_match(this: *const Self) -> bool { (*this).longest_match }

    #[inline]
    pub unsafe fn log_errors(this: *const Self) -> bool { (*this).log_errors }

    #[inline]
    pub unsafe fn literal(this: *const Self) -> bool { (*this).literal }

    #[inline]
    pub unsafe fn never_nl(this: *const Self) -> bool { (*this).never_nl }

    #[inline]
    pub unsafe fn dot_nl(this: *const Self) -> bool { (*this).dot_nl }

    #[inline]
    pub unsafe fn never_capture(this: *const Self) -> bool { (*this).never_capture }

    #[inline]
    pub unsafe fn set_never_capture(this: *mut Self, b: bool) { (*this).never_capture = b; }

    #[inline]
    pub unsafe fn case_sensitive(this: *const Self) -> bool { (*this).case_sensitive }

    #[inline]
    pub unsafe fn perl_classes(this: *const Self) -> bool { (*this).perl_classes }

    #[inline]
    pub unsafe fn word_boundary(this: *const Self) -> bool { (*this).word_boundary }

    #[inline]
    pub unsafe fn one_line(this: *const Self) -> bool { (*this).one_line }

    #[inline]
    pub unsafe fn copy(this: *mut Self, src: *const Self) { Self::assign(this, src); }
}

impl ErrorCode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn error_code(number: u32) -> Self {
        if !matches!(number, 0..=15) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RE2 {
    /// Returns whether RE2 was created properly.
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { matches!(Self::error_code(this), ErrorCode::NoError) }

    /// If RE2 could not be created properly, returns an error string.
    /// Else returns the empty string.
    #[inline]
    pub unsafe fn error(this: *const Self) -> *const basic_string<i8> { (*this).error }

    /// If RE2 could not be created properly, returns an error code.
    /// Else returns RE2::NoError (== 0).
    #[inline]
    pub unsafe fn error_code(this: *const Self) -> ErrorCode { (*this).error_code_bits() }

    /// Returns the underlying Regexp; not for general use.
    /// Returns entire_regexp so that callers don't need
    /// to know about prefix and prefix_foldcase.
    #[inline]
    pub unsafe fn regexp(this: *const Self) -> *mut Regexp { (*this).entire_regexp }

    #[inline]
    pub unsafe fn apply(
        f: Option<unsafe fn(basic_string_view<i8, CharTraitsI8>, *const Self, *const *const RE2Arg, i32) -> bool>,
        sp: basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
    ) -> bool {
        rt::known(f)(sp, re, std::ptr::null::<*const RE2Arg>(), 0)
    }

    /// Like full_match(), except that "re" is allowed to match a substring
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
    pub unsafe fn partial_match(text: basic_string_view<i8, CharTraitsI8>, re: *const Self) -> bool {
        Self::apply(Some(Self::partial_match_n), text, re)
    }

    /// Return the number of capturing sub-patterns, or -1 if the
    /// regexp wasn't valid on construction.  The overall match ($0)
    /// does not count: if the regexp is "(a)(b)", returns 2.
    #[inline]
    pub unsafe fn number_of_capturing_groups(this: *const Self) -> i32 { (*this).num_captures }
}

impl RE2Options {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).max_mem = (*p1).max_mem;
        (*this).encoding = (*p1).encoding;
        (*this).posix_syntax = (*p1).posix_syntax;
        (*this).longest_match = (*p1).longest_match;
        (*this).log_errors = (*p1).log_errors;
        (*this).literal = (*p1).literal;
        (*this).never_nl = (*p1).never_nl;
        (*this).dot_nl = (*p1).dot_nl;
        (*this).never_capture = (*p1).never_capture;
        (*this).case_sensitive = (*p1).case_sensitive;
        (*this).perl_classes = (*p1).perl_classes;
        (*this).word_boundary = (*p1).word_boundary;
        (*this).one_line = (*p1).one_line;
        this
    }
}

impl RE2 {
    /// Returns the options set in the constructor.
    #[inline]
    pub unsafe fn options(this: *const Self) -> *const RE2Options { &raw const (*this).options }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2Arg {
    pub arg: *mut rt::c_void,
    pub parser: Option<unsafe fn(*const i8, usize, *mut rt::c_void) -> bool>,
}

impl RE2Arg {
    #[inline]
    pub unsafe fn parse(self, str_: *const i8, n: usize) -> bool { rt::known(self.parser)(str_, n, self.arg) }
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

// Regular expression interface RE2.
//
// Originally the PCRE C++ wrapper, but adapted to use
// the new automata-based regular expression engines.

/// Controls the maximum count permitted by global_replace(); -1 is unlimited.
pub static MAXIMUM_GLOBAL_REPLACE_COUNT: rt::Global<i32> = rt::Global::new(-1);

impl RE2 {
    /// Controls the maximum count permitted by global_replace(); -1 is unlimited.
    /// FOR FUZZING ONLY.
    pub unsafe fn fuzzing_only_set_maximum_global_replace_count(i: i32) { *MAXIMUM_GLOBAL_REPLACE_COUNT.p() = i; }
}

/// Maximum number of args we can set
pub const MAX_ARGS: i32 = 16;

pub const VEC_SIZE: i32 = 1 + MAX_ARGS;

impl RE2Options {
    /// implicit
    pub unsafe fn construct(this: *mut Self, opt: CannedOptions) {
        (*this).max_mem = Self::DEFAULT_MAX_MEM as isize;
        (*this).encoding =
            if matches!(opt, CannedOptions::Latin1) { Self::ENCODING_LATIN1 } else { Self::ENCODING_UTF8 };
        (*this).posix_syntax = matches!(opt, CannedOptions::POSIX);
        (*this).longest_match = matches!(opt, CannedOptions::POSIX);
        (*this).log_errors = !matches!(opt, CannedOptions::Quiet);
        (*this).literal = false;
        (*this).never_nl = false;
        (*this).dot_nl = false;
        (*this).never_capture = false;
        (*this).case_sensitive = true;
        (*this).perl_classes = false;
        (*this).word_boundary = false;
        (*this).one_line = false;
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
    pub empty_named_groups: MapI32String,
    pub empty_group_names: MapStringBasicStringI32,
}

impl EmptyStorage {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).empty_string);
        MapI32String::construct(&raw mut (*this).empty_named_groups);
        MapStringBasicStringI32::construct(&raw mut (*this).empty_group_names);
    }
}

pub static EMPTY_STORAGE: rt::Aligned<rt::Align8<()>, rt::Global<[i8; size_of::<EmptyStorage>()]>> =
    rt::Aligned::new(rt::Global::zeroed());

#[inline]
pub unsafe fn empty_string() -> *mut basic_string<i8> {
    &raw mut (*(EMPTY_STORAGE.p() as *mut EmptyStorage)).empty_string
}

#[inline]
pub unsafe fn empty_named_groups() -> *mut MapI32String {
    &raw mut (*(EMPTY_STORAGE.p() as *mut EmptyStorage)).empty_named_groups
}

#[inline]
pub unsafe fn empty_group_names() -> *mut MapStringBasicStringI32 {
    &raw mut (*(EMPTY_STORAGE.p() as *mut EmptyStorage)).empty_group_names
}

/// Converts from Regexp error code to RE2 error code.
/// Maybe some day they will diverge.  In any event, this
/// hides the existence of Regexp from RE2 users.
pub unsafe fn regexp_error_to_re2(code: RegexpStatusCode) -> ErrorCode {
    match code {
        RegexpStatusCode::RegexpSuccess => ErrorCode::NoError,
        RegexpStatusCode::RegexpInternalError => ErrorCode::ErrorInternal,
        RegexpStatusCode::RegexpBadEscape => ErrorCode::ErrorBadEscape,
        RegexpStatusCode::RegexpBadCharClass => ErrorCode::ErrorBadCharClass,
        RegexpStatusCode::RegexpBadCharRange => ErrorCode::ErrorBadCharRange,
        RegexpStatusCode::RegexpMissingBracket => ErrorCode::ErrorMissingBracket,
        RegexpStatusCode::RegexpMissingParen => ErrorCode::ErrorMissingParen,
        RegexpStatusCode::RegexpUnexpectedParen => ErrorCode::ErrorUnexpectedParen,
        RegexpStatusCode::RegexpTrailingBackslash => ErrorCode::ErrorTrailingBackslash,
        RegexpStatusCode::RegexpRepeatArgument => ErrorCode::ErrorRepeatArgument,
        RegexpStatusCode::RegexpRepeatSize => ErrorCode::ErrorRepeatSize,
        RegexpStatusCode::RegexpRepeatOp => ErrorCode::ErrorRepeatOp,
        RegexpStatusCode::RegexpBadPerlOp => ErrorCode::ErrorBadPerlOp,
        RegexpStatusCode::RegexpBadUTF8 => ErrorCode::ErrorBadUTF8,
        RegexpStatusCode::RegexpBadNamedCapture => ErrorCode::ErrorBadNamedCapture,
    }
}

pub unsafe fn trunc(ret: *mut basic_string<i8>, pattern: basic_string_view<i8, CharTraitsI8>) {
    if pattern.size() < 100 {
        <basic_string<i8>>::construct_with_t(ret, pattern, rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), pattern.substr_i8(0, 100), rt::zeroed!(allocator<i8>));
        add_move_str(ret, t.live(), c"...".as_ptr());
    }
}

impl RE2 {
    /// Need to have the const char* and const std::string& forms for implicit
    /// conversions when passing string literals to full_match and partial_match.
    /// Otherwise the absl::string_view form would be sufficient.
    pub unsafe fn construct(this: *mut Self, mut pattern: *const i8) {
        (*this).options = RE2Options::new();
        <basic_string<i8>>::construct(&raw mut (*this).prefix);
        (*this).rprog_once = once_flag::new();
        (*this).named_groups_once = once_flag::new();
        (*this).group_names_once = once_flag::new();
        // If absl::string_view becomes an alias for std::string_view,
        // it will stop allowing NULL to be converted.
        // Handle NULL explicitly to keep callers working no matter what.
        if pattern.is_null() {
            pattern = rt::EMPTY.as_ptr();
        }
        {
            rt::local!(t, RE2Options);
            Self::init(this, basic_string_view::<i8, CharTraitsI8>::from_s(pattern), {
                RE2Options::construct(t, CannedOptions::DefaultOptions);
                t
            });
        }
    }

    pub unsafe fn construct_from_string(this: *mut Self, pattern: *const basic_string<i8>) {
        (*this).options = RE2Options::new();
        <basic_string<i8>>::construct(&raw mut (*this).prefix);
        (*this).rprog_once = once_flag::new();
        (*this).named_groups_once = once_flag::new();
        (*this).group_names_once = once_flag::new();
        {
            rt::local!(t, RE2Options);
            Self::init(this, <basic_string<i8>>::to_string_view(pattern), {
                RE2Options::construct(t, CannedOptions::DefaultOptions);
                t
            });
        }
    }

    pub unsafe fn construct_from_string_view(this: *mut Self, pattern: basic_string_view<i8, CharTraitsI8>) {
        (*this).options = RE2Options::new();
        <basic_string<i8>>::construct(&raw mut (*this).prefix);
        (*this).rprog_once = once_flag::new();
        (*this).named_groups_once = once_flag::new();
        (*this).group_names_once = once_flag::new();
        {
            rt::local!(t = RE2Options::construct(CannedOptions::DefaultOptions));
            Self::init(this, pattern, t);
        }
    }

    pub unsafe fn construct_string_view(
        this: *mut Self,
        pattern: basic_string_view<i8, CharTraitsI8>,
        options: *const RE2Options,
    ) {
        (*this).options = RE2Options::new();
        <basic_string<i8>>::construct(&raw mut (*this).prefix);
        (*this).rprog_once = once_flag::new();
        (*this).named_groups_once = once_flag::new();
        (*this).group_names_once = once_flag::new();
        Self::init(this, pattern, options);
    }
}

impl RE2Options {
    pub unsafe fn parse_flags(this: *const Self) -> i32 {
        let mut flags = Regexp::CLASS_NL as i32;
        match Self::encoding(this) {
            Self::ENCODING_UTF8 => {}
            Self::ENCODING_LATIN1 => {
                flags |= Regexp::LATIN1 as i32;
            }
            _ => {
                if Self::log_errors(this) {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 171);
                        rt::zeroed!(Voidify).and(LogMessage::shl_v(
                            LogMessage::shl_i8::<18>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Unknown encoding \0"),
                            ),
                            &Self::encoding(this),
                        ));
                    }
                }
            }
        }
        if !Self::posix_syntax(this) {
            flags |= Regexp::LIKE_PERL as i32;
        }
        if Self::literal(this) {
            flags |= Regexp::LITERAL as i32;
        }
        if Self::never_nl(this) {
            flags |= Regexp::NEVER_NL as i32;
        }
        if Self::dot_nl(this) {
            flags |= Regexp::DOT_NL as i32;
        }
        if Self::never_capture(this) {
            flags |= Regexp::NEVER_CAPTURE as i32;
        }
        if !Self::case_sensitive(this) {
            flags |= Regexp::FOLD_CASE as i32;
        }
        if Self::perl_classes(this) {
            flags |= Regexp::PERL_CLASSES as i32;
        }
        if Self::word_boundary(this) {
            flags |= Regexp::PERL_B as i32;
        }
        if Self::one_line(this) {
            flags |= Regexp::ONE_LINE as i32;
        }
        flags
    }
}

impl RE2 {
    pub unsafe fn init(this: *mut Self, pattern: basic_string_view<i8, CharTraitsI8>, options: *const RE2Options) {
        call_once::<RE2InitClosure>(EMPTY_ONCE.p(), &mut RE2InitClosure { _empty: 0 });
        let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_t(p, pattern, rt::zeroed!(allocator<i8>));
        (*this).pattern = p;
        RE2Options::copy(&raw mut (*this).options, options);
        (*this).entire_regexp = std::ptr::null_mut::<Regexp>();
        (*this).suffix_regexp = std::ptr::null_mut::<Regexp>();
        (*this).error = empty_string();
        (*this).error_arg = empty_string();
        (*this).num_captures = -1;
        (*this).set_error_code(ErrorCode::NoError);
        (*this).set_longest_match(RE2Options::longest_match(&raw const (*this).options));
        (*this).set_is_one_pass(false);
        (*this).set_prefix_foldcase(false);
        <basic_string<i8>>::clear(&raw mut (*this).prefix);
        (*this).prog = std::ptr::null_mut::<Prog>();
        (*this).rprog = std::ptr::null_mut::<Prog>();
        (*this).named_groups = std::ptr::null::<MapI32String>();
        (*this).group_names = std::ptr::null::<MapStringBasicStringI32>();
        rt::scoped!(RegexpStatus, status = RegexpStatus::new());
        (*this).entire_regexp = Regexp::parse(
            <basic_string<i8>>::to_string_view((*this).pattern),
            RE2Options::parse_flags(&raw const (*this).options) as ParseFlags,
            &raw mut status,
        );
        if (*this).entire_regexp.is_null() {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 242);
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<4>(
                            shl(
                                LogMessage::shl_i8::<16>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Error parsing '\0"),
                                ),
                                {
                                    trunc(t_2.p(), <basic_string<i8>>::to_string_view((*this).pattern));
                                    t_2.live()
                                },
                            ),
                            rt::literal(b"': \0"),
                        ),
                        {
                            RegexpStatus::text(t_3.p(), &raw const status);
                            t_3.live()
                        },
                    ));
                }
            }
            let p_2 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            RegexpStatus::text(p_2, &raw const status);
            (*this).error = p_2;
            (*this).set_error_code(regexp_error_to_re2(RegexpStatus::code(&raw const status)));
            let p_3 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_t(
                p_3,
                RegexpStatus::error_arg(&raw const status),
                rt::zeroed!(allocator<i8>),
            );
            (*this).error_arg = p_3;
            return;
        }
        let mut foldcase = false;
        let mut suffix = std::ptr::null_mut::<Regexp>();
        if Regexp::required_prefix((*this).entire_regexp, &raw mut (*this).prefix, &raw mut foldcase, &raw mut suffix) {
            (*this).set_prefix_foldcase(foldcase);
            (*this).suffix_regexp = suffix;
        } else {
            (*this).suffix_regexp = Regexp::incref((*this).entire_regexp);
        }
        // Two thirds of the memory goes to the forward Prog,
        // one third to the reverse prog, because the forward
        // Prog has two DFAs but the reverse prog has one.
        (*this).prog = Regexp::compile_to_prog(
            (*this).suffix_regexp,
            RE2Options::max_mem(&raw const (*this).options).wrapping_mul(2) / 3,
        );
        if (*this).prog.is_null() {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    rt::temp!(t_2, basic_string<i8>);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 267);
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                        shl(
                            LogMessage::shl_i8::<18>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Error compiling '\0"),
                            ),
                            {
                                trunc(t_2.p(), <basic_string<i8>>::to_string_view((*this).pattern));
                                t_2.live()
                            },
                        ),
                        rt::literal(b"'\0"),
                    ));
                }
            }
            let p_2 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(
                p_2,
                c"pattern too large - compile failed".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*this).error = p_2;
            (*this).set_error_code(ErrorCode::ErrorPatternTooLarge);
            return;
        }
        // We used to compute this lazily, but it's used during the
        // typical control flow for a match call, so we now compute
        // it eagerly, which avoids the overhead of absl::once_flag.
        (*this).num_captures = Regexp::num_captures((*this).suffix_regexp);
        // Could delay this until the first match call that
        // cares about submatch information, but the one-pass
        // machine's memory gets cut from the DFA memory budget,
        // and that is harder to do if the DFA has already
        // been built.
        (*this).set_is_one_pass(Prog::is_one_pass((*this).prog));
    }
}

pub static EMPTY_ONCE: rt::Global<once_flag> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2InitClosure {
    pub _empty: u8,
}

impl RE2InitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { EmptyStorage::construct(EMPTY_STORAGE.p() as *mut EmptyStorage); }
}

impl Call for RE2InitClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RE2InitClosure::call(this) }
}

impl RE2 {
    /// Returns rprog, computing it if needed.
    pub unsafe fn reverse_prog(this: *const Self) -> *mut Prog {
        call_once_ptr::<ReverseProgClosure, *const Self>(
            &raw mut (*(this as *mut Self)).rprog_once,
            &mut ReverseProgClosure { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).rprog
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReverseProgClosure {
    pub _empty: u8,
}

impl ReverseProgClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        (*(re as *mut RE2)).rprog =
            Regexp::compile_to_reverse_prog((*re).suffix_regexp, RE2Options::max_mem(&raw const (*re).options) / 3);
        if (*(re as *mut RE2)).rprog.is_null() {
            if RE2Options::log_errors(&raw const (*re).options) {
                {
                    rt::temp!(t, LogMessage);
                    rt::temp!(t_2, basic_string<i8>);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 293);
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                        shl(
                            LogMessage::shl_i8::<26>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Error reverse compiling '\0"),
                            ),
                            {
                                trunc(t_2.p(), <basic_string<i8>>::to_string_view((*re).pattern));
                                t_2.live()
                            },
                        ),
                        rt::literal(b"'\0"),
                    ));
                }
            }
            // We no longer touch error and error_code because failing to compile
            // the reverse Prog is not a showstopper: falling back to NFA execution
            // is fine. More importantly, an RE2 object is supposed to be logically
            // immutable: whatever ok() would have returned after Init() completed,
            // it should continue to return that no matter what reverse_prog() does.
        }
    }
}

impl builtins_array_gen::Call<*const RE2, ()> for ReverseProgClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, re: *const RE2) { ReverseProgClosure::call(this, re) }
}

impl RE2 {
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).group_names != empty_group_names() as *const MapStringBasicStringI32 {
            if !((*this).group_names as *mut MapStringBasicStringI32).is_null() {
                MapStringBasicStringI32::destroy::<__tree_node<ValueTypeStringBasicStringI32, PairI32ConstString>, ()>(
                    (*this).group_names as *mut MapStringBasicStringI32,
                );
                rt::operator_delete((*this).group_names as *mut rt::c_void);
            }
        }
        if (*this).named_groups != empty_named_groups() as *const MapI32String {
            if !((*this).named_groups as *mut MapI32String).is_null() {
                MapI32String::destroy_7((*this).named_groups as *mut MapI32String);
                rt::operator_delete((*this).named_groups as *mut rt::c_void);
            }
        }
        if !(*this).rprog.is_null() {
            Prog::destroy((*this).rprog);
            rt::operator_delete((*this).rprog as *mut rt::c_void);
        }
        if !(*this).prog.is_null() {
            Prog::destroy((*this).prog);
            rt::operator_delete((*this).prog as *mut rt::c_void);
        }
        if (*this).error_arg != empty_string() as *const basic_string<i8> {
            if !((*this).error_arg as *mut basic_string<i8>).is_null() {
                <basic_string<i8>>::destroy((*this).error_arg as *mut basic_string<i8>);
                rt::operator_delete((*this).error_arg as *mut rt::c_void);
            }
        }
        if (*this).error != empty_string() as *const basic_string<i8> {
            if !((*this).error as *mut basic_string<i8>).is_null() {
                <basic_string<i8>>::destroy((*this).error as *mut basic_string<i8>);
                rt::operator_delete((*this).error as *mut rt::c_void);
            }
        }
        if !(*this).suffix_regexp.is_null() {
            Regexp::decref((*this).suffix_regexp);
        }
        if !(*this).entire_regexp.is_null() {
            Regexp::decref((*this).entire_regexp);
        }
        if !((*this).pattern as *mut basic_string<i8>).is_null() {
            <basic_string<i8>>::destroy((*this).pattern as *mut basic_string<i8>);
            rt::operator_delete((*this).pattern as *mut rt::c_void);
        }
        <basic_string<i8>>::destroy(&raw mut (*this).prefix);
    }

    /// Returns the program size, a very approximate measure of a regexp's "cost".
    /// Larger numbers are more expensive than smaller numbers.
    pub unsafe fn program_size(this: *const Self) -> i32 {
        if (*this).prog.is_null() {
            return -1;
        }
        Prog::size((*this).prog)
    }

    pub unsafe fn reverse_program_size(this: *const Self) -> i32 {
        if (*this).prog.is_null() {
            return -1;
        }
        let prog = Self::reverse_prog(this);
        if prog.is_null() {
            return -1;
        }
        Prog::size(prog)
    }
}

/// Finds the most significant non-zero bit in n.
pub unsafe fn find_msb_set(n: u32) -> i32 { 31 ^ rt::clz(n) }

pub unsafe fn fanout(prog: *mut Prog, histogram: *mut VectorI32Allocator) -> i32 {
    rt::scoped!(SparseArray<i32>, fanout = SparseArray::<i32>::with_max_size(Prog::size(prog)));
    Prog::fanout(prog, &raw mut fanout);
    let mut data: [i32; 32] = [0; 32];
    let mut size: i32 = 0;
    let mut i = SparseArray::<i32>::begin(&raw mut fanout);
    while i != SparseArray::<i32>::end(&raw mut fanout) {
        'next: {
            if *IndexValue::<i32>::value(i) == 0 {
                break 'next;
            }
            let value = *IndexValue::<i32>::value(i) as u32;
            let mut bucket = find_msb_set(value);
            bucket = bucket.wrapping_add(if (value & value.wrapping_sub(1)) != 0 { 1 } else { 0 });
            let p = (&raw mut data as *mut i32).offset(bucket as isize);
            *p = (*p).wrapping_add(1);
            size = size.max(bucket.wrapping_add(1));
        }
        i = i.add(1);
    }
    if !histogram.is_null() {
        VectorI32Allocator::assign_first::<*mut i32, *mut i32, ()>(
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
    pub unsafe fn program_fanout(this: *const Self, histogram: *mut VectorI32Allocator) -> i32 {
        if (*this).prog.is_null() {
            return -1;
        }
        fanout((*this).prog, histogram)
    }

    pub unsafe fn reverse_program_fanout(this: *const Self, histogram: *mut VectorI32Allocator) -> i32 {
        if (*this).prog.is_null() {
            return -1;
        }
        let prog = Self::reverse_prog(this);
        if prog.is_null() {
            return -1;
        }
        fanout(prog, histogram)
    }

    /// Return a map from names to capturing indices.
    /// The map records the index of the leftmost group
    /// with the given name.
    /// Only valid until the re is deleted.
    /// Returns named_groups, computing it if needed.
    pub unsafe fn named_capturing_groups(this: *const Self) -> *const MapI32String {
        call_once_ptr::<NamedCapturingGroupsClosure, *const Self>(
            &raw mut (*(this as *mut Self)).named_groups_once,
            &mut NamedCapturingGroupsClosure { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).named_groups
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturingGroupsClosure {
    pub _empty: u8,
}

impl NamedCapturingGroupsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        if !(*re).suffix_regexp.is_null() {
            (*(re as *mut RE2)).named_groups = Regexp::named_captures((*re).suffix_regexp);
        }
        if (*(re as *mut RE2)).named_groups.is_null() {
            (*(re as *mut RE2)).named_groups = empty_named_groups();
        }
    }
}

impl builtins_array_gen::Call<*const RE2, ()> for NamedCapturingGroupsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, re: *const RE2) { NamedCapturingGroupsClosure::call(this, re) }
}

impl RE2 {
    /// Return a map from capturing indices to names.
    /// The map has no entries for unnamed groups.
    /// Only valid until the re is deleted.
    /// Returns group_names, computing it if needed.
    pub unsafe fn capturing_group_names(this: *const Self) -> *const MapStringBasicStringI32 {
        call_once_ptr::<CapturingGroupNamesClosure, *const Self>(
            &raw mut (*(this as *mut Self)).group_names_once,
            &mut CapturingGroupNamesClosure { _empty: 0 },
            &mut { this },
        );
        (*(this as *mut Self)).group_names
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturingGroupNamesClosure {
    pub _empty: u8,
}

impl CapturingGroupNamesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, re: *const RE2) {
        if !(*re).suffix_regexp.is_null() {
            (*(re as *mut RE2)).group_names = Regexp::capture_names((*re).suffix_regexp);
        }
        if (*(re as *mut RE2)).group_names.is_null() {
            (*(re as *mut RE2)).group_names = empty_group_names();
        }
    }
}

impl builtins_array_gen::Call<*const RE2, ()> for CapturingGroupNamesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, re: *const RE2) { CapturingGroupNamesClosure::call(this, re) }
}

impl RE2 {
    // **** The array-based matching interface *****

    // **** Convenience interfaces ****

    /// The functions here have names ending in 'N' and are used to implement
    /// the functions whose names are the prefix before the 'N'. It is sometimes
    /// useful to invoke them directly, but the syntax is awkward, so the 'N'-less
    /// versions should be preferred.
    pub unsafe fn full_match_n(
        text: basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
        args: *const *const RE2Arg,
        n: i32,
    ) -> bool {
        Self::do_match(re, text, RE2Anchor::ANCHOR_BOTH, std::ptr::null_mut::<usize>(), args, n)
    }

    pub unsafe fn partial_match_n(
        text: basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
        args: *const *const RE2Arg,
        n: i32,
    ) -> bool {
        Self::do_match(re, text, RE2Anchor::UNANCHORED, std::ptr::null_mut::<usize>(), args, n)
    }

    pub unsafe fn consume_n(
        input: *mut basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
        args: *const *const RE2Arg,
        n: i32,
    ) -> bool {
        let mut consumed: usize = 0;
        if Self::do_match(re, *input, RE2Anchor::ANCHOR_START, &raw mut consumed, args, n) {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(input, consumed);
            true
        } else {
            false
        }
    }

    pub unsafe fn find_and_consume_n(
        input: *mut basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
        args: *const *const RE2Arg,
        n: i32,
    ) -> bool {
        let mut consumed: usize = 0;
        if Self::do_match(re, *input, RE2Anchor::UNANCHORED, &raw mut consumed, args, n) {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(input, consumed);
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
    ///   ABSL_CHECK(RE2::replace(&s, "b+", "d"));
    ///
    /// will leave "s" containing "yada dabba doo"
    ///
    /// Returns true if the pattern matches and a replacement occurs,
    /// false otherwise.
    pub unsafe fn replace(
        str_: *mut basic_string<i8>,
        re: *const Self,
        rewrite: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        rt::local!(vec, [basic_string_view<i8, CharTraitsI8>; VEC_SIZE as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, CharTraitsI8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, CharTraitsI8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::number_of_capturing_groups(re)) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !Self::match_(
            re,
            <basic_string<i8>>::to_string_view(str_),
            0,
            <basic_string<i8>>::size(str_),
            RE2Anchor::UNANCHORED,
            vec as *mut basic_string_view<i8, CharTraitsI8>,
            nvec,
        ) {
            return false;
        }
        rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct());
        if !Self::rewrite(re, s, rewrite, vec as *const basic_string_view<i8, CharTraitsI8>, nvec) {
            return false;
        }
        <basic_string<i8>>::replace(
            str_,
            rt::ptr_diff((*vec)[0].data(), <basic_string<i8>>::data_mut(str_)) as usize,
            (*vec)[0].size(),
            s,
        );
        true
    }

    /// Like replace(), except replaces successive non-overlapping occurrences
    /// of the pattern in the string with the rewrite. E.g.
    ///
    ///   std::string s = "yabba dabba doo";
    ///   ABSL_CHECK(RE2::global_replace(&s, "b+", "d"));
    ///
    /// will leave "s" containing "yada dada doo"
    /// Replacements are not subject to re-matching.
    ///
    /// Because global_replace only replaces non-overlapping matches,
    /// replacing "ana" within "banana" makes only one replacement, not two.
    ///
    /// Returns the number of replacements made.
    pub unsafe fn global_replace(
        str_: *mut basic_string<i8>,
        re: *const Self,
        rewrite: basic_string_view<i8, CharTraitsI8>,
    ) -> i32 {
        rt::local!(vec, [basic_string_view<i8, CharTraitsI8>; VEC_SIZE as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, CharTraitsI8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, CharTraitsI8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::number_of_capturing_groups(re)) {
            return false as i32;
        }
        if nvec > rt::len(vec) as i32 {
            return false as i32;
        }
        let mut p = <basic_string<i8>>::data_mut(str_) as *const i8;
        let ep = p.add(<basic_string<i8>>::size(str_));
        let mut lastend: *const i8 = std::ptr::null::<i8>();
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut count: i32 = 0;
        while p <= ep {
            if *MAXIMUM_GLOBAL_REPLACE_COUNT.p() != -1 && count >= *MAXIMUM_GLOBAL_REPLACE_COUNT.p() {
                break;
            }
            if !Self::match_(
                re,
                <basic_string<i8>>::to_string_view(str_),
                rt::ptr_diff(p, <basic_string<i8>>::data_mut(str_)) as usize,
                <basic_string<i8>>::size(str_),
                RE2Anchor::UNANCHORED,
                vec as *mut basic_string_view<i8, CharTraitsI8>,
                nvec,
            ) {
                break;
            }
            if p < (*vec)[0].data() {
                <basic_string<i8>>::append_with_n(out, p, rt::ptr_diff((*vec)[0].data(), p) as usize);
            }
            if (*vec)[0].data() == lastend && (*vec)[0].empty() {
                // Disallow empty match at end of last match: skip ahead.
                //
                // fullrune() takes int, not ptrdiff_t. However, it just looks
                // at the leading byte and treats any length >= 4 the same.
                if RE2Options::encoding(Self::options(re)) == RE2Options::ENCODING_UTF8
                    && fullrune(p, rt::ptr_diff(ep, p).min(4) as i32) != 0
                {
                    // re is in UTF-8 mode and there is enough left of str
                    // to allow us to advance by up to UT_FMAX bytes.
                    let mut r: i32 = 0;
                    let mut n = chartorune(&raw mut r, p);
                    // Some copies of chartorune have a bug that accepts
                    // encodings of values in (10FFFF, 1FFFFF] as valid.
                    if r > RUNEMAX as i32 {
                        n = 1;
                        r = RUNEERROR as i32;
                    }
                    if !(n == 1 && r == RUNEERROR as i32) {
                        // no decoding error
                        <basic_string<i8>>::append_with_n(out, p, n as usize);
                        p = p.offset(n as isize);
                        continue;
                    }
                }
                // Most likely, re is in Latin-1 mode. If it is in UTF-8 mode,
                // we fell through from above and the GIGO principle applies.
                if p < ep {
                    <basic_string<i8>>::append_with_n(out, p, 1);
                }
                p = p.add(1);
                continue;
            }
            Self::rewrite(re, out, rewrite, vec as *const basic_string_view<i8, CharTraitsI8>, nvec);
            p = (*vec)[0].data().add((*vec)[0].size());
            lastend = p;
            count = count.wrapping_add(1);
        }
        if count == 0 {
            return 0;
        }
        if p < ep {
            <basic_string<i8>>::append_with_n(out, p, rt::ptr_diff(ep, p) as usize);
        }
        swap(out, str_);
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
    pub unsafe fn extract(
        text: basic_string_view<i8, CharTraitsI8>,
        re: *const Self,
        rewrite: basic_string_view<i8, CharTraitsI8>,
        out: *mut basic_string<i8>,
    ) -> bool {
        rt::local!(vec, [basic_string_view<i8, CharTraitsI8>; VEC_SIZE as usize]);
        rt::construct_array(vec as *mut basic_string_view<i8, CharTraitsI8>, rt::len(vec), |e_1| {
            *e_1 = basic_string_view::<i8, CharTraitsI8>::new()
        });
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(Self::number_of_capturing_groups(re)) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !Self::match_(
            re,
            text,
            0,
            text.size(),
            RE2Anchor::UNANCHORED,
            vec as *mut basic_string_view<i8, CharTraitsI8>,
            nvec,
        ) {
            return false;
        }
        <basic_string<i8>>::clear(out);
        Self::rewrite(re, out, rewrite, vec as *const basic_string_view<i8, CharTraitsI8>, nvec)
    }

    /// Escapes all potentially meaningful regexp characters in
    /// 'unquoted'.  The returned string, used as a regular expression,
    /// will match exactly the original string.  For example,
    ///           1.5-2.0?
    /// may become:
    ///           1\.5\-2\.0\?
    pub unsafe fn quote_meta(ret: *mut basic_string<i8>, unquoted: basic_string_view<i8, CharTraitsI8>) {
        <basic_string<i8>>::construct(ret);
        let _result = rt::guard(ret);
        <basic_string<i8>>::reserve(ret, unquoted.size() << 1);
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
            if (*unquoted.index(ii) < b'a' as i8 || *unquoted.index(ii) > b'z' as i8)
                && (*unquoted.index(ii) < b'A' as i8 || *unquoted.index(ii) > b'Z' as i8)
                && (*unquoted.index(ii) < b'0' as i8 || *unquoted.index(ii) > b'9' as i8)
                && *unquoted.index(ii) as u8 != b'_'
                && (*unquoted.index(ii) as i32 & 128) == 0
            {
                if *unquoted.index(ii) == 0 {
                    // Special handling for null chars.
                    // Note that this special handling is not strictly required for RE2,
                    // but this quoting is required for other regexp libraries such as
                    // PCRE.
                    // Can't use "\\0" since the next character might be a digit.
                    <basic_string<i8>>::add_assign_2(ret, c"\\x00".as_ptr());
                    continue;
                }
                <basic_string<i8>>::add_assign_i8(ret, 92);
            }
            <basic_string<i8>>::add_assign_i8(ret, *unquoted.index(ii));
        }
        core::mem::forget(_result);
    }

    /// Computes range for any strings matching regexp. The min and max can in
    /// some cases be arbitrarily precise, so the caller gets to specify the
    /// maximum desired length of string returned.
    ///
    /// Assuming possible_match_range(&min, &max, N) returns successfully, any
    /// string s that is an anchored match for this regexp satisfies
    ///   min <= s && s <= max.
    ///
    /// Note that possible_match_range() will only consider the first copy of an
    /// infinitely repeated element (i.e., any regexp element followed by a '*' or
    /// '+' operator). Regexps with "{N}" constructions are not affected, as those
    /// do not compile down to infinite repetitions.
    ///
    /// Returns true on success, false on error.
    pub unsafe fn possible_match_range(
        this: *const Self,
        min: *mut basic_string<i8>,
        max: *mut basic_string<i8>,
        mut maxlen: i32,
    ) -> bool {
        if (*this).prog.is_null() {
            return false;
        }
        let mut n = <basic_string<i8>>::size(&raw const (*this).prefix) as i32;
        if n > maxlen {
            n = maxlen;
        }
        // Determine initial min max from prefix literal.
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), &raw const (*this).prefix, 0, n as usize);
            <basic_string<i8>>::assign_move(min, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), &raw const (*this).prefix, 0, n as usize);
            <basic_string<i8>>::assign_move(max, t.live());
        }
        if (*this).prefix_foldcase() {
            // prefix is ASCII lowercase; change *min to uppercase.
            for i in 0..n {
                let c = <basic_string<i8>>::index_mut(min, i as usize);
                if b'a' as i8 <= *c && *c <= b'z' as i8 {
                    *c = (*c).wrapping_add((b'A' as i8).wrapping_sub(b'a' as i8));
                }
            }
        }
        // Add to prefix min max using possible_match_range on regexp.
        rt::object!(basic_string<i8>, dmin = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, dmax = <basic_string<i8>>::construct());
        maxlen = maxlen.wrapping_sub(n);
        if maxlen > 0 && Prog::possible_match_range((*this).prog, dmin, dmax, maxlen) {
            <basic_string<i8>>::append(min, dmin);
            <basic_string<i8>>::append(max, dmax);
        } else if !<basic_string<i8>>::empty(max) {
            // prog->possible_match_range has failed us,
            // but we still have useful information from prefix.
            // Round up *max to allow any possible suffix.
            prefix_successor(max);
        } else {
            // Nothing useful.
            <basic_string<i8>>::assign_str_2(min, rt::EMPTY.as_ptr());
            <basic_string<i8>>::assign_str_2(max, rt::EMPTY.as_ptr());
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
            y += (b'a' as i32 - b'A' as i32) as u8;
        }
        if x != y {
            return x as i32 - y as i32;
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
    /// Doesn't make sense to use nsubmatch > 1 + number_of_capturing_groups(),
    /// but will be handled correctly.
    ///
    /// Passing text == absl::string_view() will be handled like any other
    /// empty string, but note that on return, it will not be possible to tell
    /// whether submatch i matched the empty string or did not match:
    /// either way, submatch[i].data() == NULL.
    pub unsafe fn match_(
        this: *const Self,
        text: basic_string_view<i8, CharTraitsI8>,
        startpos: usize,
        endpos: usize,
        mut re_anchor: RE2Anchor,
        submatch: *mut basic_string_view<i8, CharTraitsI8>,
        nsubmatch: i32,
    ) -> bool {
        if !Self::ok(this) {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 666);
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<14>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"Invalid RE2: \0"),
                        ),
                        (*this).error,
                    ));
                }
            }
            return false;
        }
        if startpos > endpos || endpos > text.size() {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 672);
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<2>(
                        LogMessage::shl_usize(
                            LogMessage::shl_i8::<12>(
                                LogMessage::shl_i8::<3>(
                                    LogMessage::shl_usize(
                                        LogMessage::shl_i8::<9>(
                                            LogMessage::shl_i8::<3>(
                                                LogMessage::shl_usize(
                                                    LogMessage::shl_i8::<11>(
                                                        LogMessage::shl_i8::<38>(
                                                            LogMessage::internal_stream(t.live()),
                                                            rt::literal(b"RE2: invalid startpos, endpos pair. [\0"),
                                                        ),
                                                        rt::literal(b"startpos: \0"),
                                                    ),
                                                    startpos,
                                                ),
                                                rt::literal(b", \0"),
                                            ),
                                            rt::literal(b"endpos: \0"),
                                        ),
                                        endpos,
                                    ),
                                    rt::literal(b", \0"),
                                ),
                                rt::literal(b"text size: \0"),
                            ),
                            text.size(),
                        ),
                        rt::literal(b"]\0"),
                    ));
                }
            }
            return false;
        }
        let mut subtext = text;
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut subtext, startpos);
        basic_string_view::<i8, CharTraitsI8>::remove_suffix(&raw mut subtext, text.size().wrapping_sub(endpos));
        // Use DFAs to find exact location of match, filter out non-matches.

        // Don't ask for the location if we won't use it.
        // search_dfa can do extra optimizations in that case.
        let mut match_ = basic_string_view::<i8, CharTraitsI8>::new();
        let mut matchp = &raw mut match_;
        if nsubmatch == 0 {
            matchp = std::ptr::null_mut::<basic_string_view<i8, CharTraitsI8>>();
        }
        let mut ncap: i32 = 1i32.wrapping_add(Self::number_of_capturing_groups(this));
        if ncap > nsubmatch {
            ncap = nsubmatch;
        }
        // If the regexp is anchored explicitly, must not be in middle of text.
        if Prog::anchor_start((*this).prog) && startpos != 0 {
            return false;
        }
        if Prog::anchor_end((*this).prog) && endpos != text.size() {
            return false;
        }
        // If the regexp is anchored explicitly, update re_anchor
        // so that we can potentially fall into a faster case below.
        if Prog::anchor_start((*this).prog) && Prog::anchor_end((*this).prog) {
            re_anchor = RE2Anchor::ANCHOR_BOTH;
        } else if Prog::anchor_start((*this).prog) && !matches!(re_anchor, RE2Anchor::ANCHOR_BOTH) {
            re_anchor = RE2Anchor::ANCHOR_START;
        }
        // Check for the required prefix, if any.
        let mut prefixlen: usize = 0;
        if !<basic_string<i8>>::empty(&raw const (*this).prefix) {
            if startpos != 0 {
                return false;
            }
            prefixlen = <basic_string<i8>>::size(&raw const (*this).prefix);
            if prefixlen > subtext.size() {
                return false;
            }
            if (*this).prefix_foldcase() {
                if ascii_strcasecmp(<basic_string<i8>>::index(&raw const (*this).prefix, 0), subtext.data(), prefixlen)
                    != 0
                {
                    return false;
                }
            } else if rt::memcmp(
                <basic_string<i8>>::index(&raw const (*this).prefix, 0) as *const rt::c_void,
                subtext.data() as *const rt::c_void,
                prefixlen,
            ) != 0
            {
                return false;
            }
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut subtext, prefixlen);
            // If there is a required prefix, the anchor must be at least ANCHOR_START.
            if !matches!(re_anchor, RE2Anchor::ANCHOR_BOTH) {
                re_anchor = RE2Anchor::ANCHOR_START;
            }
        }
        let mut anchor = ProgAnchor::Unanchored;
        let mut kind: ProgMatchKind =
            if (*this).longest_match() { ProgMatchKind::LongestMatch } else { ProgMatchKind::FirstMatch };
        let can_one_pass = (*this).is_one_pass() && ncap <= Prog::MAX_ONE_PASS_CAPTURE;
        let can_bit_state = Prog::can_bit_state((*this).prog);
        let bit_state_text_max_size = Prog::bit_state_text_max_size((*this).prog);
        *CONTEXT.p() = this;
        let mut dfa_failed = false;
        let mut skipped_test = false;
        match re_anchor {
            RE2Anchor::UNANCHORED => 'switch: {
                if Prog::anchor_end((*this).prog) {
                    // This is a very special case: we don't need the forward DFA because
                    // we already know where the match must end! Instead, the reverse DFA
                    // can say whether there is a match and (optionally) where it starts.
                    let prog = Self::reverse_prog(this);
                    if prog.is_null() {
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if !Prog::search_dfa(
                        prog,
                        subtext,
                        text,
                        ProgAnchor::Anchored,
                        ProgMatchKind::LongestMatch,
                        matchp,
                        &raw mut dfa_failed,
                        std::ptr::null_mut::<SparseSetT>(),
                    ) {
                        if dfa_failed {
                            if RE2Options::log_errors(&raw const (*this).options) {
                                {
                                    rt::temp!(t, LogMessage);
                                    construct_with_file_and_error_tag(
                                        t.p(),
                                        c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                        763,
                                    );
                                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                        LogMessage::shl_i8::<15>(
                                            LogMessage::shl_i8::<3>(
                                                LogMessage::shl_i32(
                                                    LogMessage::shl_i8::<12>(
                                                        LogMessage::shl_i8::<3>(
                                                            LogMessage::shl_i32(
                                                                LogMessage::shl_i8::<14>(
                                                                    LogMessage::shl_i8::<3>(
                                                                        LogMessage::shl_usize(
                                                                            LogMessage::shl_i8::<16>(
                                                                                LogMessage::shl_i8::<20>(
                                                                                    LogMessage::internal_stream(
                                                                                        t.live(),
                                                                                    ),
                                                                                    rt::literal(
                                                                                        b"DFA out of memory: \0",
                                                                                    ),
                                                                                ),
                                                                                rt::literal(b"pattern length \0"),
                                                                            ),
                                                                            <basic_string<i8>>::size((*this).pattern),
                                                                        ),
                                                                        rt::literal(b", \0"),
                                                                    ),
                                                                    rt::literal(b"program size \0"),
                                                                ),
                                                                Prog::size(prog),
                                                            ),
                                                            rt::literal(b", \0"),
                                                        ),
                                                        rt::literal(b"list count \0"),
                                                    ),
                                                    Prog::list_count(prog),
                                                ),
                                                rt::literal(b", \0"),
                                            ),
                                            rt::literal(b"bytemap range \0"),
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
                if !Prog::search_dfa(
                    (*this).prog,
                    subtext,
                    text,
                    anchor,
                    kind,
                    matchp,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSetT>(),
                ) {
                    if dfa_failed {
                        if RE2Options::log_errors(&raw const (*this).options) {
                            {
                                rt::temp!(t, LogMessage);
                                construct_with_file_and_error_tag(
                                    t.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    783,
                                );
                                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                    LogMessage::shl_i8::<15>(
                                        LogMessage::shl_i8::<3>(
                                            LogMessage::shl_i32(
                                                LogMessage::shl_i8::<12>(
                                                    LogMessage::shl_i8::<3>(
                                                        LogMessage::shl_i32(
                                                            LogMessage::shl_i8::<14>(
                                                                LogMessage::shl_i8::<3>(
                                                                    LogMessage::shl_usize(
                                                                        LogMessage::shl_i8::<16>(
                                                                            LogMessage::shl_i8::<20>(
                                                                                LogMessage::internal_stream(t.live()),
                                                                                rt::literal(b"DFA out of memory: \0"),
                                                                            ),
                                                                            rt::literal(b"pattern length \0"),
                                                                        ),
                                                                        <basic_string<i8>>::size((*this).pattern),
                                                                    ),
                                                                    rt::literal(b", \0"),
                                                                ),
                                                                rt::literal(b"program size \0"),
                                                            ),
                                                            Prog::size((*this).prog),
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    rt::literal(b"list count \0"),
                                                ),
                                                Prog::list_count((*this).prog),
                                            ),
                                            rt::literal(b", \0"),
                                        ),
                                        rt::literal(b"bytemap range \0"),
                                    ),
                                    Prog::bytemap_range((*this).prog),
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
                // search_dfa set match.end() but didn't know where the
                // match started.  Run the regexp backward from match.end()
                // to find the longest possible match -- that's where it started.
                let prog = Self::reverse_prog(this);
                if prog.is_null() {
                    // Fall back to NFA below.
                    skipped_test = true;
                    break 'switch;
                }
                if !Prog::search_dfa(
                    prog,
                    match_,
                    text,
                    ProgAnchor::Anchored,
                    ProgMatchKind::LongestMatch,
                    &raw mut match_,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSetT>(),
                ) {
                    if dfa_failed {
                        if RE2Options::log_errors(&raw const (*this).options) {
                            {
                                rt::temp!(t, LogMessage);
                                construct_with_file_and_error_tag(
                                    t.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    809,
                                );
                                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                    LogMessage::shl_i8::<15>(
                                        LogMessage::shl_i8::<3>(
                                            LogMessage::shl_i32(
                                                LogMessage::shl_i8::<12>(
                                                    LogMessage::shl_i8::<3>(
                                                        LogMessage::shl_i32(
                                                            LogMessage::shl_i8::<14>(
                                                                LogMessage::shl_i8::<3>(
                                                                    LogMessage::shl_usize(
                                                                        LogMessage::shl_i8::<16>(
                                                                            LogMessage::shl_i8::<20>(
                                                                                LogMessage::internal_stream(t.live()),
                                                                                rt::literal(b"DFA out of memory: \0"),
                                                                            ),
                                                                            rt::literal(b"pattern length \0"),
                                                                        ),
                                                                        <basic_string<i8>>::size((*this).pattern),
                                                                    ),
                                                                    rt::literal(b", \0"),
                                                                ),
                                                                rt::literal(b"program size \0"),
                                                            ),
                                                            Prog::size(prog),
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    rt::literal(b"list count \0"),
                                                ),
                                                Prog::list_count(prog),
                                            ),
                                            rt::literal(b", \0"),
                                        ),
                                        rt::literal(b"bytemap range \0"),
                                    ),
                                    Prog::bytemap_range(prog),
                                ));
                            }
                        }
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if RE2Options::log_errors(&raw const (*this).options) {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                819,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"SearchDFA inconsistency\0"),
                            ));
                        }
                    }
                    return false;
                }
            }
            RE2Anchor::ANCHOR_BOTH | RE2Anchor::ANCHOR_START => 'switch: {
                if matches!(re_anchor, RE2Anchor::ANCHOR_BOTH) {
                    kind = ProgMatchKind::FullMatch;
                }
                anchor = ProgAnchor::Anchored;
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
                if !Prog::search_dfa(
                    (*this).prog,
                    subtext,
                    text,
                    anchor,
                    kind,
                    &raw mut match_,
                    &raw mut dfa_failed,
                    std::ptr::null_mut::<SparseSetT>(),
                ) {
                    if dfa_failed {
                        if RE2Options::log_errors(&raw const (*this).options) {
                            {
                                rt::temp!(t, LogMessage);
                                construct_with_file_and_error_tag(
                                    t.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    852,
                                );
                                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                    LogMessage::shl_i8::<15>(
                                        LogMessage::shl_i8::<3>(
                                            LogMessage::shl_i32(
                                                LogMessage::shl_i8::<12>(
                                                    LogMessage::shl_i8::<3>(
                                                        LogMessage::shl_i32(
                                                            LogMessage::shl_i8::<14>(
                                                                LogMessage::shl_i8::<3>(
                                                                    LogMessage::shl_usize(
                                                                        LogMessage::shl_i8::<16>(
                                                                            LogMessage::shl_i8::<20>(
                                                                                LogMessage::internal_stream(t.live()),
                                                                                rt::literal(b"DFA out of memory: \0"),
                                                                            ),
                                                                            rt::literal(b"pattern length \0"),
                                                                        ),
                                                                        <basic_string<i8>>::size((*this).pattern),
                                                                    ),
                                                                    rt::literal(b", \0"),
                                                                ),
                                                                rt::literal(b"program size \0"),
                                                            ),
                                                            Prog::size((*this).prog),
                                                        ),
                                                        rt::literal(b", \0"),
                                                    ),
                                                    rt::literal(b"list count \0"),
                                                ),
                                                Prog::list_count((*this).prog),
                                            ),
                                            rt::literal(b", \0"),
                                        ),
                                        rt::literal(b"bytemap range \0"),
                                    ),
                                    Prog::bytemap_range((*this).prog),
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
        }
        if !skipped_test && ncap <= 1 {
            // We know exactly where it matches.  That's enough.
            if ncap == 1 {
                *submatch.add(0) = match_;
            }
        } else {
            let subtext1: basic_string_view<i8, CharTraitsI8>;
            if skipped_test {
                // DFA ran out of memory or was skipped:
                // need to search in entire original text.
                subtext1 = subtext;
            } else {
                // DFA found the exact match location:
                // let NFA run an anchored, full match search
                // to find submatch locations.
                subtext1 = match_;
                anchor = ProgAnchor::Anchored;
                kind = ProgMatchKind::FullMatch;
            }
            if can_one_pass && !matches!(anchor, ProgAnchor::Unanchored) {
                if !Prog::search_one_pass((*this).prog, subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && RE2Options::log_errors(&raw const (*this).options) {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                888,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<28>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"SearchOnePass inconsistency\0"),
                            ));
                        }
                    }
                    return false;
                }
            } else if can_bit_state && subtext1.size() <= bit_state_text_max_size {
                if !Prog::search_bit_state((*this).prog, subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && RE2Options::log_errors(&raw const (*this).options) {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                895,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<29>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"SearchBitState inconsistency\0"),
                            ));
                        }
                    }
                    return false;
                }
            } else if !Prog::search_nfa((*this).prog, subtext1, text, anchor, kind, submatch, ncap) {
                if !skipped_test && RE2Options::log_errors(&raw const (*this).options) {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 901);
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"SearchNFA inconsistency\0"),
                        ));
                    }
                }
                return false;
            }
        }
        // Adjust overall match for required prefix that we stripped off.
        if prefixlen > 0 && nsubmatch > 0 {
            *submatch.add(0) = basic_string_view::<i8, CharTraitsI8>::with_s(
                (*submatch.add(0)).data().offset((prefixlen as isize).wrapping_neg()),
                (*submatch.add(0)).size().wrapping_add(prefixlen),
            );
        }
        // Zero submatches that don't exist in the regexp.
        for i in ncap..nsubmatch {
            *submatch.offset(i as isize) = basic_string_view::<i8, CharTraitsI8>::new();
        }
        true
    }

    /// Internal matcher - like Match() but takes Args not string_views.
    pub unsafe fn do_match(
        this: *const Self,
        text: basic_string_view<i8, CharTraitsI8>,
        re_anchor: RE2Anchor,
        consumed: *mut usize,
        args: *const *const RE2Arg,
        n: i32,
    ) -> bool {
        if !Self::ok(this) {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 926);
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<14>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"Invalid RE2: \0"),
                        ),
                        (*this).error,
                    ));
                }
            }
            return false;
        }
        if Self::number_of_capturing_groups(this) < n {
            // RE has fewer capturing groups than number of Arg pointers passed in.
            return false;
        }
        // Count number of capture groups needed.
        let nvec: i32 = if n == 0 && consumed.is_null() { 0 } else { n.wrapping_add(1) };
        rt::object!(
            FixedArrayStringView,
            vec_storage = FixedArrayStringView::construct::<{ FixedArrayStringView::INLINE_ELEMENTS }, true>(
                nvec as usize,
                rt::zeroed!(AllocatorStringViewBasicStringView)
            )
        );
        let vec = FixedArrayStringView::data(vec_storage);
        if !Self::match_(this, text, 0, text.size(), re_anchor, vec, nvec) {
            return false;
        }
        if !consumed.is_null() {
            *consumed = rt::ptr_diff(end_ptr(*vec.add(0)), begin_ptr(text)) as usize;
        }
        if n == 0 || args.is_null() {
            // We are not interested in results
            return true;
        }
        // If we got here, we must have matched the whole pattern.
        for i in 0..n {
            let s = *vec.offset((i + 1) as isize);
            if !(**args.offset(i as isize)).parse(s.data(), s.size()) {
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
    /// A true return value guarantees that replace() and extract() won't
    /// fail because of a bad rewrite string.
    /// Checks that the rewrite string is well-formed with respect to this
    /// regular expression.
    pub unsafe fn check_rewrite_string(
        this: *const Self,
        rewrite: basic_string_view<i8, CharTraitsI8>,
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
                    <basic_string<i8>>::assign_str_2(error, c"Rewrite schema error: '\\' not allowed at end.".as_ptr());
                    return false;
                }
                c = *s as i32;
                if c == 92 {
                    break 'next;
                }
                if !ascii_isdigit(c as u8) {
                    <basic_string<i8>>::assign_str_2(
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
        if max_token > Self::number_of_capturing_groups(this) {
            {
                let mut t = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, basic_string<i8>);
                str_format_3::<655355, 655355, i32, i32>(
                    t_3.p(),
                    {
                        t = FormatSpecTemplate_2::<655355, 655355>::new(c"Rewrite schema requests %d matches, but the regexp only has %d parenthesized subexpressions.".as_ptr());
                        &raw const t
                    },
                    &raw const max_token,
                    {
                        t_2 = Self::number_of_capturing_groups(this);
                        &raw const t_2
                    },
                );
                <basic_string<i8>>::assign_move(error, t_3.live());
            }
            return false;
        }
        true
    }

    /// Returns the maximum submatch needed for the rewrite to be done by
    /// replace(). E.g. if rewrite == "foo \\2,\\1", returns 2.
    /// Returns the maximum submatch needed for the rewrite to be done by replace().
    /// E.g. if rewrite == "foo \\2,\\1", returns 2.
    pub unsafe fn max_submatch(rewrite: basic_string_view<i8, CharTraitsI8>) -> i32 {
        let mut max: i32 = 0;
        let mut s = rewrite.data();
        let end = s.add(rewrite.size());
        while s < end {
            if *s == 92 {
                s = s.add(1);
                let c: i32 = if s < end { *s as i32 } else { -1 };
                if ascii_isdigit(c as u8) {
                    let n = c - b'0' as i32;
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
    /// rewrite string.  check_rewrite_string guarantees that the rewrite will
    /// be sucessful.
    pub unsafe fn rewrite(
        this: *const Self,
        out: *mut basic_string<i8>,
        rewrite: basic_string_view<i8, CharTraitsI8>,
        vec: *const basic_string_view<i8, CharTraitsI8>,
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
                    let n = c - b'0' as i32;
                    if n >= veclen {
                        if RE2Options::log_errors(&raw const (*this).options) {
                            {
                                rt::temp!(t, LogMessage);
                                construct_with_file_and_error_tag(
                                    t.p(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    1046,
                                );
                                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<8>(
                                    LogMessage::shl_i32(
                                        LogMessage::shl_i8::<7>(
                                            LogMessage::shl_i32(
                                                LogMessage::shl_i8::<23>(
                                                    LogMessage::internal_stream(t.live()),
                                                    rt::literal(b"invalid substitution \\\0"),
                                                ),
                                                n,
                                            ),
                                            rt::literal(b" from \0"),
                                        ),
                                        veclen,
                                    ),
                                    rt::literal(b" groups\0"),
                                ));
                            }
                        }
                        return false;
                    }
                    let snip = *vec.offset(n as isize);
                    if !snip.empty() {
                        <basic_string<i8>>::append_with_n(out, snip.data(), snip.size());
                    }
                } else if c == 92 {
                    <basic_string<i8>>::push_back(out, 92);
                } else {
                    if RE2Options::log_errors(&raw const (*this).options) {
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                1058,
                            );
                            rt::zeroed!(Voidify).and(shl_string_view(
                                LogMessage::shl_i8::<26>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"invalid rewrite pattern: \0"),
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

pub unsafe fn parse(str_: *const i8, n: usize, dest: *mut rt::c_void) -> bool {
    // We fail if somebody asked us to store into a non-NULL void* pointer
    dest.is_null()
}

pub unsafe fn parse_string(str_: *const i8, n: usize, dest: *mut basic_string<i8>) -> bool {
    if dest.is_null() {
        return true;
    }
    <basic_string<i8>>::assign_s::<{ <basic_string<i8>>::MIN_CAP }, CharTraitsI8>(dest, str_, n);
    true
}

pub unsafe fn parse_string_view(str_: *const i8, n: usize, dest: *mut basic_string_view<i8, CharTraitsI8>) -> bool {
    if dest.is_null() {
        return true;
    }
    *dest = basic_string_view::<i8, CharTraitsI8>::with_s(str_, n);
    true
}

pub unsafe fn parse_i8(str_: *const i8, n: usize, dest: *mut i8) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = *str_.add(0);
    true
}

pub unsafe fn parse_i8_2(str_: *const i8, n: usize, dest: *mut i8) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest = *str_.add(0);
    true
}

pub unsafe fn parse_u8(str_: *const i8, n: usize, dest: *mut u8) -> bool {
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
pub const MAX_NUMBER_LENGTH: i32 = 32;

/// REQUIRES "buf" must have length at least nbuf.
/// Copies "str" into "buf" and null-terminates.
/// Overwrites *np with the new length.
pub unsafe fn terminate_number(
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
            n -= 1;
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
        n -= 1;
        str_ = str_.add(1);
    }
    if n >= 3 && *str_.add(0) as u8 == b'0' && *str_.add(1) as u8 == b'0' {
        while n >= 3 && *str_.add(2) as u8 == b'0' {
            n -= 1;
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

pub unsafe fn parse_f32(mut str_: *const i8, mut n: usize, dest: *mut f32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_LENGTH + 1) as usize]);
    str_ = terminate_number(buf as *mut i8, size_of::<[i8; (MAX_LENGTH + 1) as usize]>(), str_, &raw mut n, true);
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

pub const MAX_LENGTH: i32 = 200;

pub unsafe fn parse_f64(mut str_: *const i8, mut n: usize, dest: *mut f64) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (PARSE_MAX_LENGTH + 1) as usize]);
    str_ = terminate_number(buf as *mut i8, size_of::<[i8; (PARSE_MAX_LENGTH + 1) as usize]>(), str_, &raw mut n, true);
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

pub const PARSE_MAX_LENGTH: i32 = 200;

pub unsafe fn parse_isize(mut str_: *const i8, mut n: usize, dest: *mut isize, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ =
        terminate_number(buf as *mut i8, size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, &raw mut n, false);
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

pub unsafe fn parse_usize(mut str_: *const i8, mut n: usize, dest: *mut usize, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ =
        terminate_number(buf as *mut i8, size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, &raw mut n, false);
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

pub unsafe fn parse_i16(str_: *const i8, n: usize, dest: *mut i16, radix: i32) -> bool {
    let mut r: isize = 0;
    if !parse_isize(str_, n, &raw mut r, radix) {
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

pub unsafe fn parse_u16(str_: *const i8, n: usize, dest: *mut u16, radix: i32) -> bool {
    let mut r: usize = 0;
    if !parse_usize(str_, n, &raw mut r, radix) {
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

pub unsafe fn parse_i32(str_: *const i8, n: usize, dest: *mut i32, radix: i32) -> bool {
    let mut r: isize = 0;
    if !parse_isize(str_, n, &raw mut r, radix) {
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

pub unsafe fn parse_u32(str_: *const i8, n: usize, dest: *mut u32, radix: i32) -> bool {
    let mut r: usize = 0;
    if !parse_usize(str_, n, &raw mut r, radix) {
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

pub unsafe fn parse_i64(mut str_: *const i8, mut n: usize, dest: *mut i64, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ =
        terminate_number(buf as *mut i8, size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, &raw mut n, false);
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

pub unsafe fn parse_u64(mut str_: *const i8, mut n: usize, dest: *mut u64, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ =
        terminate_number(buf as *mut i8, size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, &raw mut n, false);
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

rt::thread_local! { pub static CONTEXT: *const RE2; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hook<T> {
    pub cb: AtomicPtr<Option<unsafe fn(*const T)>>,
}

impl<T: Copy> Hook<T> {
    #[inline]
    pub unsafe fn store(this: *mut Self, cb: Option<unsafe fn(*const T)>) {
        __atomic_base::<Option<unsafe fn(*const T)>, __cxx_atomic_base_impl<Option<unsafe fn(*const T)>>>::store(
            &raw mut (*this).cb.base,
            cb,
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn load(this: *const Self) -> Option<unsafe fn(*const T)> {
        __atomic_base::<Option<unsafe fn(*const T)>, __cxx_atomic_base_impl<Option<unsafe fn(*const T)>>>::load(
            &raw const (*this).cb.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }
}

pub unsafe fn do_nothing_plain(p0: *const DFASearchFailure) { do_nothing_dfa_search_failure(*p0) }

pub unsafe fn do_nothing_dfa_search_failure(p1: DFASearchFailure) {}

pub unsafe fn do_nothing_dfa_state_cache_reset(p1: *const DFAStateCacheReset) {}

pub unsafe fn get_dfa_state_cache_reset_hook() -> Option<unsafe fn(*const DFAStateCacheReset)> {
    Hook::<DFAStateCacheReset>::load(DFA_STATE_CACHE_RESET_HOOK.p())
}

pub unsafe fn set_dfa_state_cache_reset_hook(cb: Option<unsafe fn(*const DFAStateCacheReset)>) {
    Hook::<DFAStateCacheReset>::store(DFA_STATE_CACHE_RESET_HOOK.p(), cb);
}

pub static DFA_STATE_CACHE_RESET_HOOK: rt::Global<Hook<DFAStateCacheReset>> =
    rt::Global::new(Hook::<DFAStateCacheReset> {
        cb: AtomicPtr::<Option<unsafe fn(*const DFAStateCacheReset)>> {
            base: AtomicBaseFn_7 {
                __a: CxxAtomicImplFn_7 {
                    base: __cxx_atomic_base_impl::<Option<unsafe fn(*const DFAStateCacheReset)>> {
                        __a_value: Some(do_nothing_dfa_state_cache_reset),
                    },
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
        },
    });

pub unsafe fn get_dfa_search_failure_hook() -> Option<unsafe fn(*const DFASearchFailure)> {
    Hook::<DFASearchFailure>::load(DFA_SEARCH_FAILURE_HOOK.p())
}

pub unsafe fn set_dfa_search_failure_hook(cb: Option<unsafe fn(*const DFASearchFailure)>) {
    Hook::<DFASearchFailure>::store(DFA_SEARCH_FAILURE_HOOK.p(), cb);
}

pub static DFA_SEARCH_FAILURE_HOOK: rt::Global<Hook<DFASearchFailure>> = rt::Global::new(Hook::<DFASearchFailure> {
    cb: AtomicPtr::<Option<unsafe fn(*const DFASearchFailure)>> {
        base: AtomicBaseFn_6 {
            __a: CxxAtomicImplFn_6 {
                base: __cxx_atomic_base_impl::<Option<unsafe fn(*const DFASearchFailure)>> {
                    __a_value: Some(do_nothing_plain),
                },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
});

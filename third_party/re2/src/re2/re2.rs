// Copyright 2003-2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/re2.cc, third_party/re2/src/re2/re2.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{
    __errno_location, construct_with_file_and_error_tag, shl, shl_string_view, strtod, strtof, strtol, strtoll,
    strtoul, strtoull,
};
use crate::lib::absl::base::call_once::{call_once, once_flag};
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::ascii::{ascii_isdigit, ascii_isspace};
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
use crate::lib::absl::strings::str_format::str_format_with_2_args;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl, __cxx_atomic_impl,
};
use crate::lib::map::{MapI32String, MapStringBasicStringI32};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_string, string, swap};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::base::call_once::{call_once_once_flag, call_once_re2, call_once_re2_2};
use crate::third_party::abseil_cpp::absl::container::fixed_array::FixedArray;
use crate::third_party::re2::src::re2::prog::{Prog, ProgAnchor, ProgMatchKind, begin_ptr, end_ptr};
use crate::third_party::re2::src::re2::regexp::{ParseFlags, Regexp, RegexpStatus, RegexpStatusCode};
use crate::third_party::re2::src::re2::sparse_array::SparseArray;
use crate::third_party::re2::src::util::rune::{chartorune, fullrune};
use crate::third_party::re2::src::util::strutil::prefix_successor;
use crate::third_party::re2::src::util::utf::{RUNEERROR, RUNEMAX};
use rt::{Place as _, Ptr, Text as _};

/// Interface for regular expression matching.  Also corresponds to a
/// pre-compiled regular expression.  An "RE2" object is safe for
/// concurrent use by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2 {
    /// First cache line is relatively cold fields.
    /// string regular expression
    pub pattern: Ptr<string>,
    /// option flags
    pub options: RE2Options,
    /// parsed regular expression
    pub entire_regexp: Ptr<Regexp>,
    /// parsed regular expression, prefix removed
    pub suffix_regexp: Ptr<Regexp>,
    /// error indicator (or points to empty string)
    pub error: Ptr<string>,
    /// fragment of regexp showing error (or ditto)
    pub error_arg: Ptr<string>,
    /// Second cache line is relatively hot fields.
    /// These are ordered oddly to pack everything.
    /// number of capturing groups
    pub num_captures: i32,
    pub bits: u32,
    /// required prefix (before suffix_regexp)
    pub prefix: string,
    /// compiled program for regexp
    pub prog: Ptr<Prog>,
    /// Reverse Prog for DFA execution only
    pub rprog: Ptr<Prog>,
    /// Map from capture names to indices
    pub named_groups: Ptr<MapI32String>,
    /// Map from capture indices to names
    pub group_names: Ptr<MapStringBasicStringI32>,
    pub rprog_once: once_flag,
    pub named_groups_once: once_flag,
    pub group_names_once: once_flag,
}

impl RE2 {
    /// error code (29 bits is more than enough)
    #[inline(always)]
    pub unsafe fn error_code_bits(&self) -> ErrorCode {
        ErrorCode::from_raw(rt::bits_get(&raw const self.bits, 0, 29) as u32)
    }

    #[inline(always)]
    pub unsafe fn set_error_code(&self, value: ErrorCode) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 29, value as u32)
    }

    /// cached copy of options.longest_match()
    #[inline(always)]
    pub unsafe fn longest_match(&self) -> bool { rt::bits_get(&raw const self.bits, 29, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_longest_match(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 29, 1, value as u32)
    }

    /// can use prog->search_one_pass?
    #[inline(always)]
    pub unsafe fn is_one_pass(&self) -> bool { rt::bits_get(&raw const self.bits, 30, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_one_pass(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 30, 1, value as u32)
    }

    /// prefix is ASCII case-insensitive
    #[inline(always)]
    pub unsafe fn prefix_foldcase(&self) -> bool { rt::bits_get(&raw const self.bits, 31, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_prefix_foldcase(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 31, 1, value as u32)
    }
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
    pub unsafe fn max_mem(&self) -> isize { self.max_mem }

    #[inline]
    pub unsafe fn encoding(&self) -> OptionsEncoding { self.encoding }

    #[inline]
    pub unsafe fn posix_syntax(&self) -> bool { self.posix_syntax }

    #[inline]
    pub unsafe fn longest_match(&self) -> bool { self.longest_match }

    #[inline]
    pub unsafe fn log_errors(&self) -> bool { self.log_errors }

    #[inline]
    pub unsafe fn literal(&self) -> bool { self.literal }

    #[inline]
    pub unsafe fn never_nl(&self) -> bool { self.never_nl }

    #[inline]
    pub unsafe fn dot_nl(&self) -> bool { self.dot_nl }

    #[inline]
    pub unsafe fn never_capture(&self) -> bool { self.never_capture }

    #[inline]
    pub unsafe fn set_never_capture(&self, b: bool) { self.m().never_capture = b; }

    #[inline]
    pub unsafe fn case_sensitive(&self) -> bool { self.case_sensitive }

    #[inline]
    pub unsafe fn perl_classes(&self) -> bool { self.perl_classes }

    #[inline]
    pub unsafe fn word_boundary(&self) -> bool { self.word_boundary }

    #[inline]
    pub unsafe fn one_line(&self) -> bool { self.one_line }

    #[inline]
    pub unsafe fn copy(&self, src: Ptr<Self>) { self.assign(src); }
}

impl ErrorCode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ErrorPatternTooLarge as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RE2 {
    /// Returns whether RE2 was created properly.
    #[inline]
    pub unsafe fn ok(&self) -> bool { matches!(self.error_code(), ErrorCode::NoError) }

    /// If RE2 could not be created properly, returns an error string.
    /// Else returns the empty string.
    #[inline]
    pub unsafe fn error(&self) -> Ptr<string> { self.error }

    /// If RE2 could not be created properly, returns an error code.
    /// Else returns RE2::NoError (== 0).
    #[inline]
    pub unsafe fn error_code(&self) -> ErrorCode { self.error_code_bits() }

    /// Returns the underlying Regexp; not for general use.
    /// Returns entire_regexp so that callers don't need
    /// to know about prefix and prefix_foldcase.
    #[inline]
    pub unsafe fn regexp(&self) -> Ptr<Regexp> { self.entire_regexp }

    pub unsafe fn partial_match_n_plain(p0: string_view, p1: *const Self, p2: *const Ptr<RE2Arg>, p3: i32) -> bool {
        Self::partial_match_n(p0, Ptr::new(p1), Ptr::new(p2), p3)
    }

    #[inline]
    pub unsafe fn apply(
        f: Option<unsafe fn(string_view, *const Self, *const Ptr<RE2Arg>, i32) -> bool>,
        sp: string_view,
        re: Ptr<Self>,
    ) -> bool {
        rt::known(f)(sp, re.raw(), ptr::null(), 0)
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
    pub unsafe fn partial_match(text: string_view, re: Ptr<Self>) -> bool {
        Self::apply(Some(Self::partial_match_n_plain), text, re)
    }

    /// Return the number of capturing sub-patterns, or -1 if the
    /// regexp wasn't valid on construction.  The overall match ($0)
    /// does not count: if the regexp is "(a)(b)", returns 2.
    #[inline]
    pub unsafe fn number_of_capturing_groups(&self) -> i32 { self.num_captures }
}

impl RE2Options {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().max_mem = other.max_mem;
        self.m().encoding = other.encoding;
        self.m().posix_syntax = other.posix_syntax;
        self.m().longest_match = other.longest_match;
        self.m().log_errors = other.log_errors;
        self.m().literal = other.literal;
        self.m().never_nl = other.never_nl;
        self.m().dot_nl = other.dot_nl;
        self.m().never_capture = other.never_capture;
        self.m().case_sensitive = other.case_sensitive;
        self.m().perl_classes = other.perl_classes;
        self.m().word_boundary = other.word_boundary;
        self.m().one_line = other.one_line;
        self.p()
    }
}

impl RE2 {
    /// Returns the options set in the constructor.
    #[inline]
    pub unsafe fn options(&self) -> Ptr<RE2Options> { self.options.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2Arg {
    pub arg: Ptr<rt::c_void>,
    pub parser: Option<unsafe fn(*const i8, usize, *mut rt::c_void) -> bool>,
}

impl RE2Arg {
    #[inline]
    pub unsafe fn parse(self, str_: Ptr<i8>, n: usize) -> bool { rt::known(self.parser)(str_.raw(), n, self.arg.raw()) }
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
    pub unsafe fn fuzzing_only_set_maximum_global_replace_count(i: i32) { *MAXIMUM_GLOBAL_REPLACE_COUNT.p().m() = i; }
}

/// Maximum number of args we can set
pub const MAX_ARGS: i32 = 16;

pub const VEC_SIZE: i32 = 1 + MAX_ARGS;

impl RE2Options {
    /// implicit
    pub unsafe fn construct(&self, opt: CannedOptions) {
        self.m().max_mem = Self::DEFAULT_MAX_MEM as isize;
        self.m().encoding =
            if matches!(opt, CannedOptions::Latin1) { Self::ENCODING_LATIN1 } else { Self::ENCODING_UTF8 };
        self.m().posix_syntax = matches!(opt, CannedOptions::POSIX);
        self.m().longest_match = matches!(opt, CannedOptions::POSIX);
        self.m().log_errors = !matches!(opt, CannedOptions::Quiet);
        self.m().literal = false;
        self.m().never_nl = false;
        self.m().dot_nl = false;
        self.m().never_capture = false;
        self.m().case_sensitive = true;
        self.m().perl_classes = false;
        self.m().word_boundary = false;
        self.m().one_line = false;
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
    pub empty_string: string,
    pub empty_named_groups: MapI32String,
    pub empty_group_names: MapStringBasicStringI32,
}

impl EmptyStorage {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().empty_string = string::new();
        self.empty_named_groups.construct();
        self.empty_group_names.construct();
    }
}

pub static EMPTY_STORAGE: rt::Aligned<rt::Align8<()>, rt::Global<[i8; size_of::<EmptyStorage>()]>> =
    rt::Aligned::new(rt::Global::zeroed());

#[inline]
pub unsafe fn empty_string() -> Ptr<string> { EMPTY_STORAGE.p().cast::<EmptyStorage>().empty_string.p() }

#[inline]
pub unsafe fn empty_named_groups() -> Ptr<MapI32String> {
    EMPTY_STORAGE.p().cast::<EmptyStorage>().empty_named_groups.p()
}

#[inline]
pub unsafe fn empty_group_names() -> Ptr<MapStringBasicStringI32> {
    EMPTY_STORAGE.p().cast::<EmptyStorage>().empty_group_names.p()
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

pub unsafe fn trunc(ret: Ptr<string>, pattern: string_view) {
    if pattern.size() < 100 {
        *ret.m() = string::with_string_view(pattern, rt::zeroed!(allocator<i8>));
        return;
    }
    add_string(
        ret,
        Ptr::to(&mut rt::scoped(string::with_string_view(pattern.substr_i8(0, 100), rt::zeroed!(allocator<i8>))).0),
        c"...".p(),
    );
}

impl RE2 {
    /// Need to have the const char* and const std::string& forms for implicit
    /// conversions when passing string literals to full_match and partial_match.
    /// Otherwise the absl::string_view form would be sufficient.
    pub unsafe fn construct(&self, mut pattern: Ptr<i8>) {
        self.m().options = RE2Options::new();
        self.m().prefix = string::new();
        self.m().rprog_once = once_flag::new();
        self.m().named_groups_once = once_flag::new();
        self.m().group_names_once = once_flag::new();
        // If absl::string_view becomes an alias for std::string_view,
        // it will stop allowing NULL to be converted.
        // Handle NULL explicitly to keep callers working no matter what.
        if pattern.is_null() {
            pattern = Ptr::new(rt::EMPTY.as_ptr());
        }
        rt::local!(t, RE2Options);
        self.init(string_view::from_value(pattern), {
            t.construct(CannedOptions::DefaultOptions);
            t
        });
    }

    pub unsafe fn construct_from_string(&self, pattern: Ptr<string>) {
        self.m().options = RE2Options::new();
        self.m().prefix = string::new();
        self.m().rprog_once = once_flag::new();
        self.m().named_groups_once = once_flag::new();
        self.m().group_names_once = once_flag::new();
        rt::local!(t, RE2Options);
        self.init(pattern.to_basic_string_view(), {
            t.construct(CannedOptions::DefaultOptions);
            t
        });
    }

    pub unsafe fn construct_from_string_view(&self, pattern: string_view) {
        self.m().options = RE2Options::new();
        self.m().prefix = string::new();
        self.m().rprog_once = once_flag::new();
        self.m().named_groups_once = once_flag::new();
        self.m().group_names_once = once_flag::new();
        rt::local!(t, RE2Options);
        self.init(pattern, {
            t.construct(CannedOptions::DefaultOptions);
            t
        });
    }

    pub unsafe fn construct_string_view(&self, pattern: string_view, options: Ptr<RE2Options>) {
        self.m().options = RE2Options::new();
        self.m().prefix = string::new();
        self.m().rprog_once = once_flag::new();
        self.m().named_groups_once = once_flag::new();
        self.m().group_names_once = once_flag::new();
        self.init(pattern, options);
    }
}

impl RE2Options {
    pub unsafe fn parse_flags(&self) -> i32 {
        let mut flags = Regexp::CLASS_NL as i32;
        match self.encoding() {
            Self::ENCODING_UTF8 => {}
            Self::ENCODING_LATIN1 => {
                flags |= Regexp::LATIN1 as i32;
            }
            _ => {
                if self.log_errors() {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                        171,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<18>(Ptr::new(rt::literal(b"Unknown encoding \0")))
                            .shl_value_2(Ptr::to(&mut self.encoding())),
                    );
                }
            }
        }
        if !self.posix_syntax() {
            flags |= Regexp::LIKE_PERL as i32;
        }
        if self.literal() {
            flags |= Regexp::LITERAL as i32;
        }
        if self.never_nl() {
            flags |= Regexp::NEVER_NL as i32;
        }
        if self.dot_nl() {
            flags |= Regexp::DOT_NL as i32;
        }
        if self.never_capture() {
            flags |= Regexp::NEVER_CAPTURE as i32;
        }
        if !self.case_sensitive() {
            flags |= Regexp::FOLD_CASE as i32;
        }
        if self.perl_classes() {
            flags |= Regexp::PERL_CLASSES as i32;
        }
        if self.word_boundary() {
            flags |= Regexp::PERL_B as i32;
        }
        if self.one_line() {
            flags |= Regexp::ONE_LINE as i32;
        }
        flags
    }
}

impl RE2 {
    pub unsafe fn init(&self, pattern: string_view, options: Ptr<RE2Options>) {
        call_once_once_flag(EMPTY_ONCE.p(), || {
            EMPTY_STORAGE.p().cast::<EmptyStorage>().construct();
        });
        self.m().pattern = rt::new_at(
            rt::operator_new(size_of::<string>()).cast::<string>(),
            string::with_string_view(pattern, rt::zeroed!(allocator<i8>)),
        );
        self.options.copy(options);
        self.m().entire_regexp = Ptr::null();
        self.m().suffix_regexp = Ptr::null();
        self.m().error = empty_string();
        self.m().error_arg = empty_string();
        self.m().num_captures = -1;
        self.set_error_code(ErrorCode::NoError);
        self.set_longest_match(self.options.longest_match());
        self.set_is_one_pass(false);
        self.set_prefix_foldcase(false);
        self.prefix.clear();
        self.m().prog = Ptr::null();
        self.m().rprog = Ptr::null();
        self.m().named_groups = Ptr::null();
        self.m().group_names = Ptr::null();
        rt::scoped!(RegexpStatus, status = RegexpStatus::new());
        self.m().entire_regexp =
            Regexp::parse(self.pattern.to_basic_string_view(), self.options.parse_flags() as ParseFlags, status.p());
        if self.entire_regexp.is_null() {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 242);
                let a = t.live().internal_stream().shl_i8::<16>(Ptr::new(rt::literal(b"Error parsing '\0"))).raw();
                rt::object!(string, t_2 = trunc(self.pattern.to_basic_string_view()));
                let a_2 = (*shl(a, t_2.raw())).shl_i8::<4>(Ptr::new(rt::literal(b"': \0"))).raw();
                rt::object!(string, t_3 = status.text());
                rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_3.raw())));
            }
            let p = rt::operator_new(size_of::<string>()).cast::<string>();
            status.text(p);
            self.m().error = p;
            self.set_error_code(regexp_error_to_re2(status.code()));
            self.m().error_arg = rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_string_view(status.error_arg(), rt::zeroed!(allocator<i8>)),
            );
            return;
        }
        let mut foldcase = false;
        let mut suffix = Ptr::<Regexp>::null();
        if self.entire_regexp.required_prefix(self.prefix.p(), foldcase.p(), suffix.p()) {
            self.set_prefix_foldcase(foldcase);
            self.m().suffix_regexp = suffix;
        } else {
            self.m().suffix_regexp = self.entire_regexp.incref();
        }
        // Two thirds of the memory goes to the forward Prog,
        // one third to the reverse prog, because the forward
        // Prog has two DFAs but the reverse prog has one.
        self.m().prog = self.suffix_regexp.compile_to_prog(self.options.max_mem().wrapping_mul(2) / 3);
        if self.prog.is_null() {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 267);
                let a = t.live().internal_stream().shl_i8::<18>(Ptr::new(rt::literal(b"Error compiling '\0"))).raw();
                rt::object!(string, t_2 = trunc(self.pattern.to_basic_string_view()));
                rt::zeroed!(Voidify).and((*shl(a, t_2.raw())).shl_i8::<2>(Ptr::new(rt::literal(b"'\0"))));
            }
            self.m().error = rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_value(c"pattern too large - compile failed".p(), rt::zeroed!(allocator<i8>)),
            );
            self.set_error_code(ErrorCode::ErrorPatternTooLarge);
            return;
        }
        // We used to compute this lazily, but it's used during the
        // typical control flow for a match call, so we now compute
        // it eagerly, which avoids the overhead of absl::once_flag.
        self.m().num_captures = self.suffix_regexp.num_captures();
        // Could delay this until the first match call that
        // cares about submatch information, but the one-pass
        // machine's memory gets cut from the DFA memory budget,
        // and that is harder to do if the DFA has already
        // been built.
        self.set_is_one_pass(self.prog.is_one_pass());
    }
}

pub static EMPTY_ONCE: rt::Global<once_flag> = rt::Global::zeroed();

impl RE2 {
    /// Returns rprog, computing it if needed.
    pub unsafe fn reverse_prog(&self) -> Ptr<Prog> {
        call_once::<Self>(
            self.rprog_once.p(),
            |re: Ptr<Self>| {
                re.m().rprog = re.suffix_regexp.compile_to_reverse_prog(re.options.max_mem() / 3);
                if re.rprog.is_null() {
                    if re.options.log_errors() {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                            293,
                        );
                        let a = t
                            .live()
                            .internal_stream()
                            .shl_i8::<26>(Ptr::new(rt::literal(b"Error reverse compiling '\0")))
                            .raw();
                        rt::object!(string, t_2 = trunc(re.pattern.to_basic_string_view()));
                        rt::zeroed!(Voidify).and((*shl(a, t_2.raw())).shl_i8::<2>(Ptr::new(rt::literal(b"'\0"))));
                    }
                    // We no longer touch error and error_code because failing to compile
                    // the reverse Prog is not a showstopper: falling back to NFA execution
                    // is fine. More importantly, an RE2 object is supposed to be logically
                    // immutable: whatever ok() would have returned after Init() completed,
                    // it should continue to return that no matter what reverse_prog() does.
                }
            },
            Ptr::to(&mut { self.p() }),
        );
        self.rprog
    }

    pub unsafe fn destroy(&self) {
        if self.group_names != empty_group_names() {
            if !self.group_names.is_null() {
                self.group_names.destroy();
                rt::operator_delete(self.group_names.cast::<rt::c_void>());
            }
        }
        if self.named_groups != empty_named_groups() {
            if !self.named_groups.is_null() {
                self.named_groups.destroy();
                rt::operator_delete(self.named_groups.cast::<rt::c_void>());
            }
        }
        if !self.rprog.is_null() {
            self.rprog.destroy();
            rt::operator_delete(self.rprog.cast::<rt::c_void>());
        }
        if !self.prog.is_null() {
            self.prog.destroy();
            rt::operator_delete(self.prog.cast::<rt::c_void>());
        }
        if self.error_arg != empty_string() {
            if !self.error_arg.is_null() {
                self.error_arg.destroy();
                rt::operator_delete(self.error_arg.cast::<rt::c_void>());
            }
        }
        if self.error != empty_string() {
            if !self.error.is_null() {
                self.error.destroy();
                rt::operator_delete(self.error.cast::<rt::c_void>());
            }
        }
        if !self.suffix_regexp.is_null() {
            self.suffix_regexp.decref();
        }
        if !self.entire_regexp.is_null() {
            self.entire_regexp.decref();
        }
        if !self.pattern.is_null() {
            self.pattern.destroy();
            rt::operator_delete(self.pattern.cast::<rt::c_void>());
        }
        self.prefix.destroy();
    }

    /// Returns the program size, a very approximate measure of a regexp's "cost".
    /// Larger numbers are more expensive than smaller numbers.
    pub unsafe fn program_size(&self) -> i32 {
        if self.prog.is_null() {
            return -1;
        }
        self.prog.size()
    }

    pub unsafe fn reverse_program_size(&self) -> i32 {
        if self.prog.is_null() {
            return -1;
        }
        let prog = self.reverse_prog();
        if prog.is_null() {
            return -1;
        }
        prog.size()
    }
}

/// Finds the most significant non-zero bit in n.
pub unsafe fn find_msb_set(n: u32) -> i32 { 31 ^ rt::clz(n) }

pub unsafe fn fanout(prog: Ptr<Prog>, histogram: Ptr<vector<i32, allocator<i32>>>) -> i32 {
    rt::scoped!(SparseArray<i32>, fanout = SparseArray::<i32>::with_max_size(prog.size()));
    prog.fanout(fanout.p());
    let mut data: [i32; 32] = [0; 32];
    let mut size: i32 = 0;
    let mut i = fanout.begin();
    while i != fanout.end() {
        'next: {
            if *i.value_mut() == 0 {
                break 'next;
            }
            let value = *i.value_mut() as u32;
            let mut bucket = find_msb_set(value);
            bucket = bucket.wrapping_add(if (value & value.wrapping_sub(1)) != 0 { 1 } else { 0 });
            let p = data.p().cast::<i32>().offset(bucket as isize);
            *p.m() = (*p).wrapping_add(1);
            size = size.max(bucket.wrapping_add(1));
        }
        i = i.add(1);
    }
    if !histogram.is_null() {
        histogram.assign_first::<Ptr<i32>, ()>(data.p().cast(), data.p().cast::<i32>().offset(size as isize));
    }
    size.wrapping_sub(1)
}

impl RE2 {
    /// If histogram is not null, outputs the program fanout
    /// as a histogram bucketed by powers of 2.
    /// Returns the number of the largest non-empty bucket.
    pub unsafe fn program_fanout(&self, histogram: Ptr<vector<i32, allocator<i32>>>) -> i32 {
        if self.prog.is_null() {
            return -1;
        }
        fanout(self.prog, histogram)
    }

    pub unsafe fn reverse_program_fanout(&self, histogram: Ptr<vector<i32, allocator<i32>>>) -> i32 {
        if self.prog.is_null() {
            return -1;
        }
        let prog = self.reverse_prog();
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
    pub unsafe fn named_capturing_groups(&self) -> Ptr<MapI32String> {
        call_once_re2(
            self.named_groups_once.p(),
            |re: Ptr<Self>| {
                if !re.suffix_regexp.is_null() {
                    re.m().named_groups = re.suffix_regexp.named_captures();
                }
                if re.named_groups.is_null() {
                    re.m().named_groups = empty_named_groups();
                }
            },
            Ptr::to(&mut { self.p() }),
        );
        self.named_groups
    }

    /// Return a map from capturing indices to names.
    /// The map has no entries for unnamed groups.
    /// Only valid until the re is deleted.
    /// Returns group_names, computing it if needed.
    pub unsafe fn capturing_group_names(&self) -> Ptr<MapStringBasicStringI32> {
        call_once_re2_2(
            self.group_names_once.p(),
            |re: Ptr<Self>| {
                if !re.suffix_regexp.is_null() {
                    re.m().group_names = re.suffix_regexp.capture_names();
                }
                if re.group_names.is_null() {
                    re.m().group_names = empty_group_names();
                }
            },
            Ptr::to(&mut { self.p() }),
        );
        self.group_names
    }

    // The array-based matching interface

    // Convenience interfaces

    /// The functions here have names ending in 'N' and are used to implement
    /// the functions whose names are the prefix before the 'N'. It is sometimes
    /// useful to invoke them directly, but the syntax is awkward, so the 'N'-less
    /// versions should be preferred.
    pub unsafe fn full_match_n(text: string_view, re: Ptr<Self>, args: Ptr<Ptr<RE2Arg>>, n: i32) -> bool {
        re.do_match(text, RE2Anchor::ANCHOR_BOTH, Ptr::null(), args, n)
    }

    pub unsafe fn partial_match_n(text: string_view, re: Ptr<Self>, args: Ptr<Ptr<RE2Arg>>, n: i32) -> bool {
        re.do_match(text, RE2Anchor::UNANCHORED, Ptr::null(), args, n)
    }

    pub unsafe fn consume_n(input: Ptr<string_view>, re: Ptr<Self>, args: Ptr<Ptr<RE2Arg>>, n: i32) -> bool {
        let mut consumed: usize = 0;
        if re.do_match(*input, RE2Anchor::ANCHOR_START, consumed.p(), args, n) {
            input.remove_prefix(consumed);
            true
        } else {
            false
        }
    }

    pub unsafe fn find_and_consume_n(input: Ptr<string_view>, re: Ptr<Self>, args: Ptr<Ptr<RE2Arg>>, n: i32) -> bool {
        let mut consumed: usize = 0;
        if re.do_match(*input, RE2Anchor::UNANCHORED, consumed.p(), args, n) {
            input.remove_prefix(consumed);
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
    pub unsafe fn replace(str_: Ptr<string>, re: Ptr<Self>, rewrite: string_view) -> bool {
        rt::local!(vec, [string_view; VEC_SIZE as usize]);
        rt::construct_array(vec.cast::<string_view>(), rt::len(vec), |e_1| *e_1.m() = string_view::new());
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(re.number_of_capturing_groups()) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !re.match_(str_.to_basic_string_view(), 0, str_.size(), RE2Anchor::UNANCHORED, vec.cast(), nvec) {
            return false;
        }
        rt::scoped!(string, s = string::new());
        if !re.rewrite(s.p(), rewrite, vec.cast(), nvec) {
            return false;
        }
        str_.replace(rt::ptr_diff(vec[0].data(), str_.data_mut()) as usize, vec[0].size(), s.p());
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
    pub unsafe fn global_replace(str_: Ptr<string>, re: Ptr<Self>, rewrite: string_view) -> i32 {
        rt::local!(vec, [string_view; VEC_SIZE as usize]);
        rt::construct_array(vec.cast::<string_view>(), rt::len(vec), |e_1| *e_1.m() = string_view::new());
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(re.number_of_capturing_groups()) {
            return false as i32;
        }
        if nvec > rt::len(vec) as i32 {
            return false as i32;
        }
        let mut p = str_.data_mut();
        let ep = p.add(str_.size());
        let mut lastend: Ptr<i8> = Ptr::null();
        rt::scoped!(string, out = string::new());
        let mut count: i32 = 0;
        while p <= ep {
            if *MAXIMUM_GLOBAL_REPLACE_COUNT.p() != -1 && count >= *MAXIMUM_GLOBAL_REPLACE_COUNT.p() {
                break;
            }
            if !re.match_(
                str_.to_basic_string_view(),
                rt::ptr_diff(p, str_.data_mut()) as usize,
                str_.size(),
                RE2Anchor::UNANCHORED,
                vec.cast(),
                nvec,
            ) {
                break;
            }
            if p < vec[0].data() {
                out.append_with_n(p, rt::ptr_diff(vec[0].data(), p) as usize);
            }
            if vec[0].data() == lastend && vec[0].empty() {
                // Disallow empty match at end of last match: skip ahead.
                //
                // fullrune() takes int, not ptrdiff_t. However, it just looks
                // at the leading byte and treats any length >= 4 the same.
                if re.options().encoding() == RE2Options::ENCODING_UTF8
                    && fullrune(p, rt::ptr_diff(ep, p).min(4) as i32) != 0
                {
                    // re is in UTF-8 mode and there is enough left of str
                    // to allow us to advance by up to UTFmax bytes.
                    let mut r: i32 = 0;
                    let mut n = chartorune(r.p(), p);
                    // Some copies of chartorune have a bug that accepts
                    // encodings of values in (10FFFF, 1FFFFF] as valid.
                    if r > RUNEMAX as i32 {
                        n = 1;
                        r = RUNEERROR as i32;
                    }
                    if !(n == 1 && r == RUNEERROR as i32) {
                        // no decoding error
                        out.append_with_n(p, n as usize);
                        p = p.offset(n as isize);
                        continue;
                    }
                }
                // Most likely, re is in Latin-1 mode. If it is in UTF-8 mode,
                // we fell through from above and the GIGO principle applies.
                if p < ep {
                    out.append_with_n(p, 1);
                }
                p = p.add(1);
                continue;
            }
            re.rewrite(out.p(), rewrite, vec.cast(), nvec);
            p = vec[0].data().add(vec[0].size());
            lastend = p;
            count = count.wrapping_add(1);
        }
        if count == 0 {
            return 0;
        }
        if p < ep {
            out.append_with_n(p, rt::ptr_diff(ep, p) as usize);
        }
        swap(out.p(), str_);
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
    pub unsafe fn extract(text: string_view, re: Ptr<Self>, rewrite: string_view, out: Ptr<string>) -> bool {
        rt::local!(vec, [string_view; VEC_SIZE as usize]);
        rt::construct_array(vec.cast::<string_view>(), rt::len(vec), |e_1| *e_1.m() = string_view::new());
        let nvec: i32 = 1i32.wrapping_add(Self::max_submatch(rewrite));
        if nvec > 1i32.wrapping_add(re.number_of_capturing_groups()) {
            return false;
        }
        if nvec > rt::len(vec) as i32 {
            return false;
        }
        if !re.match_(text, 0, text.size(), RE2Anchor::UNANCHORED, vec.cast(), nvec) {
            return false;
        }
        out.clear();
        re.rewrite(out, rewrite, vec.cast(), nvec)
    }

    /// Escapes all potentially meaningful regexp characters in
    /// 'unquoted'.  The returned string, used as a regular expression,
    /// will match exactly the original string.  For example,
    ///           1.5-2.0?
    /// may become:
    ///           1\.5\-2\.0\?
    pub unsafe fn quote_meta(ret: Ptr<string>, unquoted: string_view) {
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        ret.reserve(unquoted.size() << 1);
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
                    ret.add_assign_2(c"\\x00".p());
                    continue;
                }
                ret.add_assign_i8(92);
            }
            ret.add_assign_i8(*unquoted.index(ii));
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
    pub unsafe fn possible_match_range(&self, min: Ptr<string>, max: Ptr<string>, mut maxlen: i32) -> bool {
        if self.prog.is_null() {
            return false;
        }
        let mut n = self.prefix.size() as i32;
        if n > maxlen {
            n = maxlen;
        }
        // Determine initial min max from prefix literal.
        {
            rt::object!(string, t = self.prefix.substr(0, n as usize));
            min.assign_move(t);
        }
        {
            rt::object!(string, t = self.prefix.substr(0, n as usize));
            max.assign_move(t);
        }
        if self.prefix_foldcase() {
            // prefix is ASCII lowercase; change *min to uppercase.
            for i in 0..n {
                let c = min.index_mut(i as usize);
                if b'a' as i8 <= *c && *c <= b'z' as i8 {
                    *c.m() = (*c).wrapping_add((b'A' as i8).wrapping_sub(b'a' as i8));
                }
            }
        }
        // Add to prefix min max using possible_match_range on regexp.
        rt::scoped!(string, dmin = string::new());
        rt::scoped!(string, dmax = string::new());
        maxlen = maxlen.wrapping_sub(n);
        if maxlen > 0 && self.prog.possible_match_range(dmin.p(), dmax.p(), maxlen) {
            min.append(dmin.p());
            max.append(dmax.p());
        } else if !max.empty() {
            // prog->possible_match_range has failed us,
            // but we still have useful information from prefix.
            // Round up *max to allow any possible suffix.
            prefix_successor(max);
        } else {
            // Nothing useful.
            min.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
            max.assign_str_2(Ptr::new(rt::EMPTY.as_ptr()));
            return false;
        }
        true
    }
}

/// Avoid possible locale nonsense in standard strcasecmp.
/// The string a is known to be all lowercase.
pub unsafe fn ascii_strcasecmp(mut a: Ptr<i8>, mut b: Ptr<i8>, len: usize) -> i32 {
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
    // Actual matching and rewriting code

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
        &self,
        text: string_view,
        startpos: usize,
        endpos: usize,
        mut re_anchor: RE2Anchor,
        submatch: Ptr<string_view>,
        nsubmatch: i32,
    ) -> bool {
        if !self.ok() {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 666);
                rt::zeroed!(Voidify).and(Ptr::new(shl(
                    t.live().internal_stream().shl_i8::<14>(Ptr::new(rt::literal(b"Invalid RE2: \0"))).raw(),
                    self.error.raw(),
                )));
            }
            return false;
        }
        if startpos > endpos || endpos > text.size() {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 672);
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<38>(Ptr::new(rt::literal(b"RE2: invalid startpos, endpos pair. [\0")))
                        .shl_i8::<11>(Ptr::new(rt::literal(b"startpos: \0")))
                        .shl_usize(startpos)
                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                        .shl_i8::<9>(Ptr::new(rt::literal(b"endpos: \0")))
                        .shl_usize(endpos)
                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                        .shl_i8::<12>(Ptr::new(rt::literal(b"text size: \0")))
                        .shl_usize(text.size())
                        .shl_i8::<2>(Ptr::new(rt::literal(b"]\0"))),
                );
            }
            return false;
        }
        let subtext = text;
        subtext.remove_prefix(startpos);
        subtext.remove_suffix(text.size().wrapping_sub(endpos));
        // Use DFAs to find exact location of match, filter out non-matches.

        // Don't ask for the location if we won't use it.
        // search_dfa can do extra optimizations in that case.
        let mut match_ = string_view::new();
        let mut matchp = match_.p();
        if nsubmatch == 0 {
            matchp = Ptr::null();
        }
        let mut ncap: i32 = 1i32.wrapping_add(self.number_of_capturing_groups());
        if ncap > nsubmatch {
            ncap = nsubmatch;
        }
        // If the regexp is anchored explicitly, must not be in middle of text.
        if self.prog.anchor_start() && startpos != 0 {
            return false;
        }
        if self.prog.anchor_end() && endpos != text.size() {
            return false;
        }
        // If the regexp is anchored explicitly, update re_anchor
        // so that we can potentially fall into a faster case below.
        if self.prog.anchor_start() && self.prog.anchor_end() {
            re_anchor = RE2Anchor::ANCHOR_BOTH;
        } else if self.prog.anchor_start() && !matches!(re_anchor, RE2Anchor::ANCHOR_BOTH) {
            re_anchor = RE2Anchor::ANCHOR_START;
        }
        // Check for the required prefix, if any.
        let mut prefixlen: usize = 0;
        if !self.prefix.empty() {
            if startpos != 0 {
                return false;
            }
            prefixlen = self.prefix.size();
            if prefixlen > subtext.size() {
                return false;
            }
            if self.prefix_foldcase() {
                if ascii_strcasecmp(self.prefix.index(0), subtext.data(), prefixlen) != 0 {
                    return false;
                }
            } else if rt::memcmp(
                self.prefix.index(0).cast::<rt::c_void>(),
                subtext.data().cast::<rt::c_void>(),
                prefixlen,
            ) != 0
            {
                return false;
            }
            subtext.remove_prefix(prefixlen);
            // If there is a required prefix, the anchor must be at least ANCHOR_START.
            if !matches!(re_anchor, RE2Anchor::ANCHOR_BOTH) {
                re_anchor = RE2Anchor::ANCHOR_START;
            }
        }
        let mut anchor = ProgAnchor::Unanchored;
        let mut kind: ProgMatchKind =
            if self.longest_match() { ProgMatchKind::LongestMatch } else { ProgMatchKind::FirstMatch };
        let can_one_pass = self.is_one_pass() && ncap <= Prog::MAX_ONE_PASS_CAPTURE;
        let can_bit_state = self.prog.can_bit_state();
        let bit_state_text_max_size = self.prog.bit_state_text_max_size();
        *CONTEXT.p().m() = self.p();
        let mut dfa_failed = false;
        let mut skipped_test = false;
        match re_anchor {
            RE2Anchor::UNANCHORED => 'switch: {
                if self.prog.anchor_end() {
                    // This is a very special case: we don't need the forward DFA because
                    // we already know where the match must end! Instead, the reverse DFA
                    // can say whether there is a match and (optionally) where it starts.
                    let prog = self.reverse_prog();
                    if prog.is_null() {
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if !prog.search_dfa(
                        subtext,
                        text,
                        ProgAnchor::Anchored,
                        ProgMatchKind::LongestMatch,
                        matchp,
                        dfa_failed.p(),
                        Ptr::null(),
                    ) {
                        if dfa_failed {
                            if self.options.log_errors() {
                                rt::temp!(t, LogMessage);
                                construct_with_file_and_error_tag(
                                    t.p().raw(),
                                    c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                    763,
                                );
                                rt::zeroed!(Voidify).and(
                                    t.live()
                                        .internal_stream()
                                        .shl_i8::<20>(Ptr::new(rt::literal(b"DFA out of memory: \0")))
                                        .shl_i8::<16>(Ptr::new(rt::literal(b"pattern length \0")))
                                        .shl_usize(self.pattern.size())
                                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                        .shl_i8::<14>(Ptr::new(rt::literal(b"program size \0")))
                                        .shl_i32(prog.size())
                                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                        .shl_i8::<12>(Ptr::new(rt::literal(b"list count \0")))
                                        .shl_i32(prog.list_count())
                                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                        .shl_i8::<15>(Ptr::new(rt::literal(b"bytemap range \0")))
                                        .shl_i32(prog.bytemap_range()),
                                );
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
                if !self.prog.search_dfa(subtext, text, anchor, kind, matchp, dfa_failed.p(), Ptr::null()) {
                    if dfa_failed {
                        if self.options.log_errors() {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                783,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<20>(Ptr::new(rt::literal(b"DFA out of memory: \0")))
                                    .shl_i8::<16>(Ptr::new(rt::literal(b"pattern length \0")))
                                    .shl_usize(self.pattern.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<14>(Ptr::new(rt::literal(b"program size \0")))
                                    .shl_i32(self.prog.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<12>(Ptr::new(rt::literal(b"list count \0")))
                                    .shl_i32(self.prog.list_count())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<15>(Ptr::new(rt::literal(b"bytemap range \0")))
                                    .shl_i32(self.prog.bytemap_range()),
                            );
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
                let prog = self.reverse_prog();
                if prog.is_null() {
                    // Fall back to NFA below.
                    skipped_test = true;
                    break 'switch;
                }
                if !prog.search_dfa(
                    match_,
                    text,
                    ProgAnchor::Anchored,
                    ProgMatchKind::LongestMatch,
                    match_.p(),
                    dfa_failed.p(),
                    Ptr::null(),
                ) {
                    if dfa_failed {
                        if self.options.log_errors() {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                809,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<20>(Ptr::new(rt::literal(b"DFA out of memory: \0")))
                                    .shl_i8::<16>(Ptr::new(rt::literal(b"pattern length \0")))
                                    .shl_usize(self.pattern.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<14>(Ptr::new(rt::literal(b"program size \0")))
                                    .shl_i32(prog.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<12>(Ptr::new(rt::literal(b"list count \0")))
                                    .shl_i32(prog.list_count())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<15>(Ptr::new(rt::literal(b"bytemap range \0")))
                                    .shl_i32(prog.bytemap_range()),
                            );
                        }
                        // Fall back to NFA below.
                        skipped_test = true;
                        break 'switch;
                    }
                    if self.options.log_errors() {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                            819,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<24>(Ptr::new(rt::literal(b"SearchDFA inconsistency\0"))),
                        );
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
                if !self.prog.search_dfa(subtext, text, anchor, kind, match_.p(), dfa_failed.p(), Ptr::null()) {
                    if dfa_failed {
                        if self.options.log_errors() {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                852,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<20>(Ptr::new(rt::literal(b"DFA out of memory: \0")))
                                    .shl_i8::<16>(Ptr::new(rt::literal(b"pattern length \0")))
                                    .shl_usize(self.pattern.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<14>(Ptr::new(rt::literal(b"program size \0")))
                                    .shl_i32(self.prog.size())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<12>(Ptr::new(rt::literal(b"list count \0")))
                                    .shl_i32(self.prog.list_count())
                                    .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                                    .shl_i8::<15>(Ptr::new(rt::literal(b"bytemap range \0")))
                                    .shl_i32(self.prog.bytemap_range()),
                            );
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
                *submatch.add(0).m() = match_;
            }
        } else {
            let subtext1: string_view;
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
                if !self.prog.search_one_pass(subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && self.options.log_errors() {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                            888,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<28>(Ptr::new(rt::literal(b"SearchOnePass inconsistency\0"))),
                        );
                    }
                    return false;
                }
            } else if can_bit_state && subtext1.size() <= bit_state_text_max_size {
                if !self.prog.search_bit_state(subtext1, text, anchor, kind, submatch, ncap) {
                    if !skipped_test && self.options.log_errors() {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                            895,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<29>(Ptr::new(rt::literal(b"SearchBitState inconsistency\0"))),
                        );
                    }
                    return false;
                }
            } else if !self.prog.search_nfa(subtext1, text, anchor, kind, submatch, ncap) {
                if !skipped_test && self.options.log_errors() {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                        901,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live().internal_stream().shl_i8::<24>(Ptr::new(rt::literal(b"SearchNFA inconsistency\0"))),
                    );
                }
                return false;
            }
        }
        // Adjust overall match for required prefix that we stripped off.
        if prefixlen > 0 && nsubmatch > 0 {
            *submatch.add(0).m() = string_view::with_value(
                submatch.add(0).data().offset((prefixlen as isize).wrapping_neg()),
                submatch.add(0).size().wrapping_add(prefixlen),
            );
        }
        // Zero submatches that don't exist in the regexp.
        for i in ncap..nsubmatch {
            *submatch.offset(i as isize).m() = string_view::new();
        }
        true
    }

    /// Internal matcher - like Match() but takes Args not string_views.
    pub unsafe fn do_match(
        &self,
        text: string_view,
        re_anchor: RE2Anchor,
        consumed: Ptr<usize>,
        args: Ptr<Ptr<RE2Arg>>,
        n: i32,
    ) -> bool {
        if !self.ok() {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/re2.cc".as_ptr(), 926);
                rt::zeroed!(Voidify).and(Ptr::new(shl(
                    t.live().internal_stream().shl_i8::<14>(Ptr::new(rt::literal(b"Invalid RE2: \0"))).raw(),
                    self.error.raw(),
                )));
            }
            return false;
        }
        if self.number_of_capturing_groups() < n {
            // RE has fewer capturing groups than number of Arg pointers passed in.
            return false;
        }
        // Count number of capture groups needed.
        let nvec: i32 = if n == 0 && consumed.is_null() { 0 } else { n.wrapping_add(1) };
        rt::object!(FixedArray<string_view, 17>, vec_storage = FixedArray::<string_view, 17>::construct::<{ FixedArray::<string_view, 17>::INLINE_ELEMENTS }, true>(nvec as usize, rt::zeroed!(allocator<string_view>)));
        let vec = vec_storage.data();
        if !self.match_(text, 0, text.size(), re_anchor, vec, nvec) {
            return false;
        }
        if !consumed.is_null() {
            *consumed.m() = rt::ptr_diff(end_ptr(*vec.add(0)), begin_ptr(text)) as usize;
        }
        if n == 0 || args.is_null() {
            // We are not interested in results
            return true;
        }
        // If we got here, we must have matched the whole pattern.
        for i in 0..n {
            let s = *vec.offset((i + 1) as isize);
            if !(*args.offset(i as isize)).parse(s.data(), s.size()) {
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
    pub unsafe fn check_rewrite_string(&self, rewrite: string_view, error: Ptr<string>) -> bool {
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
                    error.assign_str_2(c"Rewrite schema error: '\\' not allowed at end.".p());
                    return false;
                }
                c = *s as i32;
                if c == 92 {
                    break 'next;
                }
                if !ascii_isdigit(c as u8) {
                    error.assign_str_2(c"Rewrite schema error: '\\' must be followed by a digit or '\\'.".p());
                    return false;
                }
                let n = c.wrapping_sub(b'0' as i32);
                if max_token < n {
                    max_token = n;
                }
            }
            s = s.add(1);
        }
        if max_token > self.number_of_capturing_groups() {
            {
                let mut t = FormatSpecTemplate2::<655355, 655355>::new(
                    c"Rewrite schema requests %d matches, but the regexp only has %d parenthesized subexpressions.".p(),
                );
                let mut t_2 = self.number_of_capturing_groups();
                rt::object!(
                    string,
                    t_3 = str_format_with_2_args::<i32, i32, 655355, 655355>(t.p(), max_token.p(), t_2.p())
                );
                error.assign_move(t_3);
            }
            return false;
        }
        true
    }

    /// Returns the maximum submatch needed for the rewrite to be done by
    /// replace(). E.g. if rewrite == "foo \\2,\\1", returns 2.
    /// Returns the maximum submatch needed for the rewrite to be done by replace().
    /// E.g. if rewrite == "foo \\2,\\1", returns 2.
    pub unsafe fn max_submatch(rewrite: string_view) -> i32 {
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
    pub unsafe fn rewrite(&self, out: Ptr<string>, rewrite: string_view, vec: Ptr<string_view>, veclen: i32) -> bool {
        let mut s = rewrite.data();
        let end = s.add(rewrite.size());
        while s < end {
            'next: {
                if *s != 92 {
                    out.push_back(*s);
                    break 'next;
                }
                s = s.add(1);
                let c: i32 = if s < end { *s as i32 } else { -1 };
                if ascii_isdigit(c as u8) {
                    let n = c - b'0' as i32;
                    if n >= veclen {
                        if self.options.log_errors() {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_error_tag(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                                1046,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<23>(Ptr::new(rt::literal(b"invalid substitution \\\0")))
                                    .shl_i32(n)
                                    .shl_i8::<7>(Ptr::new(rt::literal(b" from \0")))
                                    .shl_i32(veclen)
                                    .shl_i8::<8>(Ptr::new(rt::literal(b" groups\0"))),
                            );
                        }
                        return false;
                    }
                    let snip = *vec.offset(n as isize);
                    if !snip.empty() {
                        out.append_with_n(snip.data(), snip.size());
                    }
                } else if c == 92 {
                    out.push_back(92);
                } else {
                    if self.options.log_errors() {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_error_tag(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/re2.cc".as_ptr(),
                            1058,
                        );
                        rt::zeroed!(Voidify).and(Ptr::new(shl_string_view(
                            t.live()
                                .internal_stream()
                                .shl_i8::<26>(Ptr::new(rt::literal(b"invalid rewrite pattern: \0")))
                                .raw(),
                            rt::same_bytes(rewrite),
                        )));
                    }
                    return false;
                }
            }
            s = s.add(1);
        }
        true
    }
}

// Parsers for various types

pub unsafe fn parse(str_: Ptr<i8>, n: usize, dest: Ptr<rt::c_void>) -> bool {
    // We fail if somebody asked us to store into a non-NULL void* pointer
    dest.is_null()
}

pub unsafe fn parse_string(str_: Ptr<i8>, n: usize, dest: Ptr<string>) -> bool {
    if dest.is_null() {
        return true;
    }
    dest.assign_value::<{ string::MIN_CAP }, CharTraitsI8>(str_, n);
    true
}

pub unsafe fn parse_string_view(str_: Ptr<i8>, n: usize, dest: Ptr<string_view>) -> bool {
    if dest.is_null() {
        return true;
    }
    *dest.m() = string_view::with_value(str_, n);
    true
}

pub unsafe fn parse_i8(str_: Ptr<i8>, n: usize, dest: Ptr<i8>) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = *str_.add(0);
    true
}

pub unsafe fn parse_i8_2(str_: Ptr<i8>, n: usize, dest: Ptr<i8>) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = *str_.add(0);
    true
}

pub unsafe fn parse_u8(str_: Ptr<i8>, n: usize, dest: Ptr<u8>) -> bool {
    if n != 1 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = *str_.add(0) as u8;
    true
}

/// Largest number spec that we are willing to parse
pub const MAX_NUMBER_LENGTH: i32 = 32;

/// REQUIRES "buf" must have length at least nbuf.
/// Copies "str" into "buf" and null-terminates.
/// Overwrites *np with the new length.
pub unsafe fn terminate_number(
    buf: Ptr<i8>,
    nbuf: usize,
    mut str_: Ptr<i8>,
    np: Ptr<usize>,
    accept_spaces: bool,
) -> Ptr<i8> {
    let mut n = *np;
    if n == 0 {
        return Ptr::new(rt::EMPTY.as_ptr());
    }
    if n > 0 && ascii_isspace(*str_ as u8) {
        // We are less forgiving than the strtoxxx() routines and do not
        // allow leading spaces. We do allow leading spaces for floats.
        if !accept_spaces {
            return Ptr::new(rt::EMPTY.as_ptr());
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
        return Ptr::new(rt::EMPTY.as_ptr());
    }
    rt::memmove(buf.cast::<rt::c_void>(), str_.cast::<rt::c_void>(), n);
    if neg {
        *buf.add(0).m() = b'-' as i8;
    }
    *buf.add(n).m() = 0;
    *np.m() = n;
    buf
}

pub unsafe fn parse_f32(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<f32>) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (MAX_LENGTH + 1) as usize]>(), str_, n.p(), true);
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtof(str_.raw(), end.p().raw());
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

pub const MAX_LENGTH: i32 = 200;

pub unsafe fn parse_f64(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<f64>) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (PARSE_MAX_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (PARSE_MAX_LENGTH + 1) as usize]>(), str_, n.p(), true);
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtod(str_.raw(), end.p().raw());
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

pub const PARSE_MAX_LENGTH: i32 = 200;

pub unsafe fn parse_isize(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<isize>, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, n.p(), false);
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtol(str_.raw(), end.p().raw(), radix);
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

pub unsafe fn parse_usize(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<usize>, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, n.p(), false);
    if *str_.add(0) as u8 == b'-' {
        // strtoul() will silently accept negative numbers and parse
        // them.  This module is more strict and treats them as errors.
        return false;
    }
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtoul(str_.raw(), end.p().raw(), radix);
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

pub unsafe fn parse_i16(str_: Ptr<i8>, n: usize, dest: Ptr<i16>, radix: i32) -> bool {
    let mut r: isize = 0;
    if !parse_isize(str_, n, r.p(), radix) {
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
    *dest.m() = r as i16;
    true
}

pub unsafe fn parse_u16(str_: Ptr<i8>, n: usize, dest: Ptr<u16>, radix: i32) -> bool {
    let mut r: usize = 0;
    if !parse_usize(str_, n, r.p(), radix) {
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
    *dest.m() = r as u16;
    true
}

pub unsafe fn parse_i32(str_: Ptr<i8>, n: usize, dest: Ptr<i32>, radix: i32) -> bool {
    let mut r: isize = 0;
    if !parse_isize(str_, n, r.p(), radix) {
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
    *dest.m() = r as i32;
    true
}

pub unsafe fn parse_u32(str_: Ptr<i8>, n: usize, dest: Ptr<u32>, radix: i32) -> bool {
    let mut r: usize = 0;
    if !parse_usize(str_, n, r.p(), radix) {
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
    *dest.m() = r as u32;
    true
}

pub unsafe fn parse_i64(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<i64>, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, n.p(), false);
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtoll(str_.raw(), end.p().raw(), radix);
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

pub unsafe fn parse_u64(mut str_: Ptr<i8>, mut n: usize, dest: Ptr<u64>, radix: i32) -> bool {
    if n == 0 {
        return false;
    }
    rt::local!(buf, [i8; (MAX_NUMBER_LENGTH + 1) as usize]);
    str_ = terminate_number(buf.cast(), size_of::<[i8; (MAX_NUMBER_LENGTH + 1) as usize]>(), str_, n.p(), false);
    if *str_.add(0) as u8 == b'-' {
        // strtoull() will silently accept negative numbers and parse
        // them.  This module is more strict and treats them as errors.
        return false;
    }
    let mut end = Ptr::<i8>::null();
    *__errno_location() = 0;
    let r = strtoull(str_.raw(), end.p().raw(), radix);
    if end != str_.add(n) {
        // Leftover junk
        return false;
    }
    if *__errno_location() != 0 {
        return false;
    }
    if dest.is_null() {
        return true;
    }
    *dest.m() = r;
    true
}

rt::thread_local! { pub static CONTEXT: Ptr<RE2>; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hook<T> {
    pub cb: AtomicPtr<Option<unsafe fn(*const T)>>,
}

impl<T: Copy> Hook<T> {
    #[inline]
    pub unsafe fn store(&self, cb: Option<unsafe fn(*const T)>) { self.cb.store(cb, MEMORY_ORDER_RELEASE); }

    #[inline]
    pub unsafe fn load(&self) -> Option<unsafe fn(*const T)> { self.cb.load(MEMORY_ORDER_ACQUIRE) }
}

pub unsafe fn do_nothing_plain_dfa_search_failure(p0: *const DFASearchFailure) { do_nothing(*p0) }

pub unsafe fn do_nothing<T: Copy>(p1: T) {}

pub unsafe fn do_nothing_plain_dfa_state_cache_reset(p0: *const DFAStateCacheReset) {
    do_nothing::<Ptr<DFAStateCacheReset>>(Ptr::new(p0))
}

pub unsafe fn get_dfa_state_cache_reset_hook() -> Option<unsafe fn(*const DFAStateCacheReset)> {
    DFA_STATE_CACHE_RESET_HOOK.p().load()
}

pub unsafe fn set_dfa_state_cache_reset_hook(cb: Option<unsafe fn(*const DFAStateCacheReset)>) {
    DFA_STATE_CACHE_RESET_HOOK.p().store(cb);
}

pub static DFA_STATE_CACHE_RESET_HOOK: rt::Global<Hook<DFAStateCacheReset>> =
    rt::Global::new(Hook::<DFAStateCacheReset> {
        cb: AtomicPtr::<Option<unsafe fn(*const DFAStateCacheReset)>> {
            base: AtomicBaseFalse::<
                Option<unsafe fn(*const DFAStateCacheReset)>,
                __cxx_atomic_base_impl<Option<unsafe fn(*const DFAStateCacheReset)>>,
            > {
                __a: __cxx_atomic_impl::<
                    Option<unsafe fn(*const DFAStateCacheReset)>,
                    __cxx_atomic_base_impl<Option<unsafe fn(*const DFAStateCacheReset)>>,
                > {
                    base: __cxx_atomic_base_impl::<Option<unsafe fn(*const DFAStateCacheReset)>> {
                        __a_value: Some(do_nothing_plain_dfa_state_cache_reset),
                    },
                    _of: PhantomData,
                },
                _of: PhantomData,
            },
        },
    });

pub unsafe fn get_dfa_search_failure_hook() -> Option<unsafe fn(*const DFASearchFailure)> {
    DFA_SEARCH_FAILURE_HOOK.p().load()
}

pub unsafe fn set_dfa_search_failure_hook(cb: Option<unsafe fn(*const DFASearchFailure)>) {
    DFA_SEARCH_FAILURE_HOOK.p().store(cb);
}

pub static DFA_SEARCH_FAILURE_HOOK: rt::Global<Hook<DFASearchFailure>> = rt::Global::new(Hook::<DFASearchFailure> {
    cb: AtomicPtr::<Option<unsafe fn(*const DFASearchFailure)>> {
        base: AtomicBaseFalse::<
            Option<unsafe fn(*const DFASearchFailure)>,
            __cxx_atomic_base_impl<Option<unsafe fn(*const DFASearchFailure)>>,
        > {
            __a: __cxx_atomic_impl::<
                Option<unsafe fn(*const DFASearchFailure)>,
                __cxx_atomic_base_impl<Option<unsafe fn(*const DFASearchFailure)>>,
            > {
                base: __cxx_atomic_base_impl::<Option<unsafe fn(*const DFASearchFailure)>> {
                    __a_value: Some(do_nothing_plain_dfa_search_failure),
                },
                _of: PhantomData,
            },
            _of: PhantomData,
        },
    },
});

// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/regexp.cc, third_party/re2/src/re2/regexp.h

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::call_once::once_flag;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::map::{MapI32String, MapStringBasicStringI32};
use crate::lib::memory::allocator;
use crate::lib::set::RuneRangeSet;
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeNodeStringBasicStringI32, __tree_const_iterator, __tree_node_2, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::base::call_once::call_once_once_flag_2;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapI32Regexp, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetIteratorRegexp, raw_hash_set_2};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{RUNEMAX, UT_FMAX};

// --- SPONSORED LINK --------------------------------------------------
// If you want to use this library for regular expression matching,
// you should use re2/re2.h, which provides a class RE2 that
// mimics the PCRE interface provided by PCRE's C++ wrappers.
// This header describes the low-level interface used to implement RE2
// and may change in backwards-incompatible ways from time to time.
// In contrast, RE2's interface will not.
// ---------------------------------------------------------------------

// Regular expression library: parsing, execution, and manipulation
// of regular expressions.
//
// Any operation that traverses the Regexp structures should be written
// using Regexp::Walker (see walker-inl.h), not recursively, because deeply nested
// regular expressions such as x++++++++++++++++++++... might cause recursive
// traversals to overflow the stack.
//
// It is the caller's responsibility to provide appropriate mutual exclusion
// around manipulation of the regexps.  RE2 does this.
//
// PARSING
//
// Regexp::Parse parses regular expressions encoded in UTF-8.
// The default syntax is POSIX extended regular expressions,
// with the following changes:
//
//   1.  Backreferences (optional in POSIX EREs) are not supported.
//         (Supporting them precludes the use of DFA-based
//          matching engines.)
//
//   2.  Collating elements and collation classes are not supported.
//         (No one has needed or wanted them.)
//
// The exact syntax accepted can be modified by passing flags to
// Regexp::Parse.  In particular, many of the basic Perl additions
// are available.  The flags are documented below (search for LikePerl).
//
// If parsed with the flag Regexp::Latin1, both the regular expression
// and the input to the matching routines are assumed to be encoded in
// Latin-1, not UTF-8.
//
// EXECUTION
//
// Once Regexp has parsed a regular expression, it provides methods
// to search text using that regular expression.  These methods are
// implemented via calling out to other regular expression libraries.
// (Let's call them the sublibraries.)
//
// To call a sublibrary, Regexp does not simply prepare a
// string version of the regular expression and hand it to the
// sublibrary.  Instead, Regexp prepares, from its own parsed form, the
// corresponding internal representation used by the sublibrary.
// This has the drawback of needing to know the internal representation
// used by the sublibrary, but it has two important benefits:
//
//   1. The syntax and meaning of regular expressions is guaranteed
//      to be that used by Regexp's parser, not the syntax expected
//      by the sublibrary.  Regexp might accept a restricted or
//      expanded syntax for regular expressions as compared with
//      the sublibrary.  As long as Regexp can translate from its
//      internal form into the sublibrary's, clients need not know
//      exactly which sublibrary they are using.
//
//   2. The sublibrary parsers are bypassed.  For whatever reason,
//      sublibrary regular expression parsers often have security
//      problems.  For example, plan9grep's regular expression parser
//      has a buffer overflow in its handling of large character
//      classes, and PCRE's parser has had buffer overflow problems
//      in the past.  Security-team requires sandboxing of sublibrary
//      regular expression parsers.  Avoiding the sublibrary parsers
//      avoids the sandbox.
//
// The execution methods we use now are provided by the compiled form,
// Prog, described in prog.h
//
// MANIPULATION
//
// Unlike other regular expression libraries, Regexp makes its parsed
// form accessible to clients, so that client code can analyze the
// parsed regular expressions.

/// Keep in sync with string list kOpcodeNames[] in testing/dump.cc
pub type RegexpOp = u32;
/// Matches no strings.
pub const REGEXP_NO_MATCH: RegexpOp = 1;
/// Matches empty string.
pub const REGEXP_EMPTY_MATCH: RegexpOp = 2;
/// Matches rune.
pub const REGEXP_LITERAL: RegexpOp = 3;
/// Matches runes.
pub const REGEXP_LITERAL_STRING: RegexpOp = 4;
/// Matches concatenation of sub[0..nsub-1].
pub const REGEXP_CONCAT: RegexpOp = 5;
/// Matches union of sub[0..nsub-1].
pub const REGEXP_ALTERNATE: RegexpOp = 6;
/// Matches sub[0] zero or more times.
pub const REGEXP_STAR: RegexpOp = 7;
/// Matches sub[0] one or more times.
pub const REGEXP_PLUS: RegexpOp = 8;
/// Matches sub[0] zero or one times.
pub const REGEXP_QUEST: RegexpOp = 9;
/// Matches sub[0] at least min times, at most max times.
/// max == -1 means no upper limit.
pub const REGEXP_REPEAT: RegexpOp = 10;
/// Parenthesized (capturing) subexpression.  Index is cap.
/// Optionally, capturing name is name.
pub const REGEXP_CAPTURE: RegexpOp = 11;
/// Matches any character.
pub const REGEXP_ANY_CHAR: RegexpOp = 12;
/// Matches any byte [sic].
pub const REGEXP_ANY_BYTE: RegexpOp = 13;
/// Matches empty string at beginning of line.
pub const REGEXP_BEGIN_LINE: RegexpOp = 14;
/// Matches empty string at end of line.
pub const REGEXP_END_LINE: RegexpOp = 15;
/// Matches word boundary "\b".
pub const REGEXP_WORD_BOUNDARY: RegexpOp = 16;
/// Matches not-a-word boundary "\B".
pub const REGEXP_NO_WORD_BOUNDARY: RegexpOp = 17;
/// Matches empty string at beginning of text.
pub const REGEXP_BEGIN_TEXT: RegexpOp = 18;
/// Matches empty string at end of text.
pub const REGEXP_END_TEXT: RegexpOp = 19;
/// Matches character class given by cc.
pub const REGEXP_CHAR_CLASS: RegexpOp = 20;
/// Forces match of entire expression right now,
/// with match ID match_id (used by RE2::Set).
pub const REGEXP_HAVE_MATCH: RegexpOp = 21;
pub const MAX_REGEXP_OP: RegexpOp = REGEXP_HAVE_MATCH;

/// Keep in sync with string list in regexp.cc
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegexpStatusCode {
    /// No error
    RegexpSuccess = 0,
    /// Unexpected error
    RegexpInternalError,
    /// Parse errors
    /// bad escape sequence
    RegexpBadEscape,
    /// bad character class
    RegexpBadCharClass,
    /// bad character class range
    RegexpBadCharRange,
    /// missing closing ]
    RegexpMissingBracket,
    /// missing closing )
    RegexpMissingParen,
    /// unexpected closing )
    RegexpUnexpectedParen,
    /// at end of regexp
    RegexpTrailingBackslash,
    /// repeat argument missing, e.g. "*"
    RegexpRepeatArgument,
    /// bad repetition argument
    RegexpRepeatSize,
    /// bad repetition operator
    RegexpRepeatOp,
    /// bad perl operator
    RegexpBadPerlOp,
    /// invalid UTF-8 in regexp
    RegexpBadUTF8,
    /// bad named capture
    RegexpBadNamedCapture,
}

/// Error status for certain operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpStatus {
    /// Kind of error.
    pub code: RegexpStatusCode,
    /// Piece of regexp containing syntax error.
    pub error_arg: string_view,
    /// Temporary storage, possibly for error_arg.
    pub tmp: *mut string,
}

impl RegexpStatus {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code: RegexpStatusCode::RegexpSuccess,
            error_arg: string_view::new(),
            tmp: std::ptr::null_mut::<string>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).tmp.is_null() {
            string::destroy((*this).tmp);
            rt::operator_delete((*this).tmp as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, code: RegexpStatusCode) { (*this).code = code; }

    #[inline]
    pub unsafe fn set_error_arg(this: *mut Self, error_arg: string_view) { (*this).error_arg = error_arg; }

    #[inline]
    pub unsafe fn set_tmp(this: *mut Self, tmp: *mut string) {
        if !(*this).tmp.is_null() {
            string::destroy((*this).tmp);
            rt::operator_delete((*this).tmp as *mut rt::c_void);
        }
        (*this).tmp = tmp;
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> RegexpStatusCode { (*this).code }

    #[inline]
    pub unsafe fn error_arg(this: *const Self) -> string_view { (*this).error_arg }
}

impl rt::Destroy for RegexpStatus {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpStatus) { RegexpStatus::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuneRange {
    pub lo: i32,
    pub hi: i32,
}

impl RuneRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { lo: 0, hi: 0 } }

    #[inline]
    pub unsafe fn with_l(l: i32, h: i32) -> Self { Self { lo: l, hi: h } }
}

/// Less-than on RuneRanges treats a == b if they overlap at all.
/// This lets us look in a set to find the range covering a particular Rune.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuneRangeLess {
    pub _empty: u8,
}

impl RuneRangeLess {
    #[inline]
    pub unsafe fn call(self, a: RuneRange, b: RuneRange) -> bool { a.hi < b.lo }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharClass {
    pub folds_ascii: bool,
    pub nrunes: i32,
    pub ranges: *mut RuneRange,
    pub nranges: i32,
}

impl CharClass {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut RuneRange { (*this).ranges }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut RuneRange { (*this).ranges.offset((*this).nranges as isize) }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).nrunes }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> bool { (*this).nrunes == 0 }

    #[inline]
    pub unsafe fn full(this: *mut Self) -> bool { (*this).nrunes == RUNEMAX as i32 + 1 }

    #[inline]
    pub unsafe fn folds_ascii(this: *mut Self) -> bool { (*this).folds_ascii }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp {
    /// Operator.  See description of operators above.
    /// uint8_t instead of RegexpOp to control space usage.
    pub op: u8,
    /// Is this regexp structure already simple
    /// (has it been returned by Simplify)?
    /// uint8_t instead of bool to control space usage.
    pub simple: u8,
    /// Flags saved from parsing and used during execution.
    /// (Only FoldCase is used.)
    /// uint16_t instead of ParseFlags to control space usage.
    pub parse_flags: u16,
    /// Reference count.  Exists so that simplify_regexp can build
    /// regexp structures that are dags rather than trees to avoid
    /// exponential blowup in space requirements.
    /// uint16_t to control space usage.
    /// The standard regexp routines will never generate a
    /// ref greater than the maximum repeat count (kMaxRepeat),
    /// but even so, Incref and Decref consult an overflow map
    /// when ref_ reaches MAX_REF.
    pub ref_: u16,
    /// Subexpressions.
    /// uint16_t to control space usage.
    /// Concat and Alternate handle larger numbers of subexpressions
    /// by building concatenation or alternation trees.
    /// Other routines should call Concat or Alternate instead of
    /// filling in sub() by hand.
    pub nsub: u16,
    /// if nsub > 1
    pub submany: *mut *mut Regexp,
    /// Extra space for parse and teardown stacks.
    pub down: *mut Regexp,
    /// These two could be in separate union members,
    /// but it wouldn't save any space (there are other two-word structs)
    /// and keeping them separate avoids confusion during parsing.
    pub cc: *mut CharClass,
    pub ccb: *mut CharClassBuilder,
}

impl Regexp {
    /// if nsub == 1
    #[inline(always)]
    pub unsafe fn subone(&self) -> *mut *mut Regexp { &raw const self.submany as *mut *mut Regexp }

    #[inline(always)]
    pub unsafe fn max_value(&self) -> *mut i32 { &raw const self.cc as *mut i32 }

    #[inline(always)]
    pub unsafe fn min_value(&self) -> *mut i32 { (&raw const self.cc as *mut u8).add(4) as *mut i32 }

    #[inline(always)]
    pub unsafe fn cap_value(&self) -> *mut i32 { &raw const self.cc as *mut i32 }

    #[inline(always)]
    pub unsafe fn name_value(&self) -> *mut *mut string { &raw const self.ccb as *mut *mut string }

    #[inline(always)]
    pub unsafe fn nrunes_value(&self) -> *mut i32 { &raw const self.cc as *mut i32 }

    #[inline(always)]
    pub unsafe fn runes_value(&self) -> *mut *mut i32 { &raw const self.ccb as *mut *mut i32 }

    /// Literal
    #[inline(always)]
    pub unsafe fn rune_value(&self) -> *mut i32 { &raw const self.cc as *mut i32 }

    /// have_match
    #[inline(always)]
    pub unsafe fn match_id_value(&self) -> *mut i32 { &raw const self.cc as *mut i32 }

    /// as big as any other element, for memset
    #[inline(always)]
    pub unsafe fn the_union(&self) -> *mut [*mut rt::c_void; 2] { &raw const self.cc as *mut [*mut rt::c_void; 2] }
}

/// Flags for parsing.  Can be ORed together.
pub type ParseFlags = u32;
impl Regexp {
    pub const NO_PARSE_FLAGS: ParseFlags = 0;
    /// Fold case during matching (case-insensitive).
    pub const FOLD_CASE: ParseFlags = 1 << 0;
    /// Treat s as literal string instead of a regexp.
    pub const LITERAL: ParseFlags = 1 << 1;
    /// Allow char classes like [^a-z] and \D and \s
    /// and [[:space:]] to match newline.
    pub const CLASS_NL: ParseFlags = 1 << 2;
    /// Allow . to match newline.
    pub const DOT_NL: ParseFlags = 1 << 3;
    pub const MATCH_NL: ParseFlags = Self::CLASS_NL | Self::DOT_NL;
    /// Treat ^ and $ as only matching at beginning and
    /// end of text, not around embedded newlines.
    /// (Perl's default)
    pub const ONE_LINE: ParseFlags = 1 << 4;
    /// Regexp and text are in Latin1, not UTF-8.
    pub const LATIN1: ParseFlags = 1 << 5;
    /// Repetition operators are non-greedy by default.
    pub const NON_GREEDY: ParseFlags = 1 << 6;
    /// Allow Perl character classes like \d.
    pub const PERL_CLASSES: ParseFlags = 1 << 7;
    /// Allow Perl's \b and \B.
    pub const PERL_B: ParseFlags = 1 << 8;
    /// Perl extensions:
    ///   non-capturing parens - (?: )
    ///   non-greedy operators - *? +? ?? {}?
    ///   flag edits - (?i) (?-i) (?i: )
    ///     i - FoldCase
    ///     m - !OneLine
    ///     s - DotNL
    ///     U - NonGreedy
    ///   line ends: \A \z
    ///   \Q and \E to disable/enable metacharacters
    ///   (?P<name>expr) for named captures
    ///   \C to match any single byte
    pub const PERL_X: ParseFlags = 1 << 9;
    /// Allow \p{Han} for Unicode Han group
    ///   and \P{Han} for its negation.
    pub const UNICODE_GROUPS: ParseFlags = 1 << 10;
    /// Never match NL, even if the regexp mentions
    ///   it explicitly.
    pub const NEVER_NL: ParseFlags = 1 << 11;
    /// Parse all parens as non-capturing.
    pub const NEVER_CAPTURE: ParseFlags = 1 << 12;
    /// As close to Perl as we can get.
    pub const LIKE_PERL: ParseFlags =
        Self::CLASS_NL | Self::ONE_LINE | Self::PERL_CLASSES | Self::PERL_B | Self::PERL_X | Self::UNICODE_GROUPS;
    /// Internal use only.
    /// on REGEXP_END_TEXT: was $ in regexp text
    pub const WAS_DOLLAR: ParseFlags = 1 << 13;
    pub const ALL_PARSE_FLAGS: ParseFlags = (1 << 14) - 1;

    /// Get.  No set, Regexps are logically immutable once created.
    #[inline]
    pub unsafe fn op(this: *mut Self) -> RegexpOp { (*this).op as RegexpOp }

    #[inline]
    pub unsafe fn nsub(this: *mut Self) -> i32 { (*this).nsub as i32 }

    #[inline]
    pub unsafe fn simple(this: *mut Self) -> bool { (*this).simple != 0 }

    #[inline]
    pub unsafe fn parse_flags(this: *mut Self) -> ParseFlags { (*this).parse_flags as ParseFlags }

    #[inline]
    pub unsafe fn sub(this: *mut Self) -> *mut *mut Self {
        if (*this).nsub <= 1 { (*this).subone() } else { (*this).submany }
    }

    #[inline]
    pub unsafe fn min(this: *mut Self) -> i32 { *(*this).min_value() }

    #[inline]
    pub unsafe fn max(this: *mut Self) -> i32 { *(*this).max_value() }

    #[inline]
    pub unsafe fn rune(this: *mut Self) -> i32 { *(*this).rune_value() }

    #[inline]
    pub unsafe fn cc(this: *mut Self) -> *mut CharClass { (*this).cc }

    #[inline]
    pub unsafe fn cap(this: *mut Self) -> i32 { *(*this).cap_value() }

    #[inline]
    pub unsafe fn name(this: *mut Self) -> *const string { *(*this).name_value() }

    #[inline]
    pub unsafe fn runes(this: *mut Self) -> *mut i32 { *(*this).runes_value() }

    #[inline]
    pub unsafe fn nrunes(this: *mut Self) -> i32 { *(*this).nrunes_value() }

    #[inline]
    pub unsafe fn match_id(this: *mut Self) -> i32 { *(*this).match_id_value() }

    /// Allocate space for n sub-regexps.
    #[inline]
    pub unsafe fn alloc_sub(this: *mut Self, n: i32) {
        if n > 1 {
            (*this).submany = rt::operator_new_array(rt::array_size::<*mut Self>(n as usize, 0)) as *mut *mut Self;
        }
        (*this).nsub = n as u16;
    }

    pub const MAX_REF: u16 = 0xffff;

    pub const MAX_NSUB: u16 = 0xffff;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharClassBuilder {
    /// bitmap of A-Z
    pub upper: u32,
    /// bitmap of a-z
    pub lower: u32,
    pub nrunes: i32,
    pub ranges: RuneRangeSet,
}

impl CharClassBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RuneRangeSet::destroy_2(&raw mut (*this).ranges); }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator<RuneRange, *mut __tree_node_2<RuneRange>> {
        RuneRangeSet::begin_mut_2(&raw mut (*this).ranges)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator<RuneRange, *mut __tree_node_2<RuneRange>> {
        RuneRangeSet::end_mut_2(&raw mut (*this).ranges)
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).nrunes }

    #[inline]
    pub unsafe fn empty(this: *mut Self) -> bool { (*this).nrunes == 0 }

    #[inline]
    pub unsafe fn full(this: *mut Self) -> bool { (*this).nrunes == RUNEMAX as i32 + 1 }

    pub const ALPHA_MASK: u32 = (1 << 26) - 1;
}

impl rt::Destroy for CharClassBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharClassBuilder) { CharClassBuilder::destroy(this) }
}

/// Bitwise ops on ParseFlags produce ParseFlags.
#[inline]
pub unsafe fn bitor(a: ParseFlags, b: ParseFlags) -> ParseFlags { a | b }

#[inline]
pub unsafe fn bitxor(a: ParseFlags, b: ParseFlags) -> ParseFlags { a ^ b }

#[inline]
pub unsafe fn bitand(a: ParseFlags, b: ParseFlags) -> ParseFlags { a & b }

#[inline]
pub unsafe fn bitnot(a: ParseFlags) -> ParseFlags {
    // Attempting to produce a value out of enum's range has undefined behaviour.
    !a & Regexp::ALL_PARSE_FLAGS
}

impl Regexp {
    // Regular expression representation.
    // Tested by parse_test.cc

    /// Constructor allocates vectors as appropriate for operator.
    /// Constructor.  Allocates vectors as appropriate for operator.
    pub unsafe fn construct(this: *mut Self, op: RegexpOp, parse_flags: ParseFlags) {
        (*this).op = op as u8;
        (*this).simple = false as u8;
        (*this).parse_flags = parse_flags as u16;
        (*this).ref_ = 1;
        (*this).nsub = 0;
        (*this).down = std::ptr::null_mut::<Self>();
        *(*this).subone() = std::ptr::null_mut::<Self>();
        rt::memset_inline(
            (*this).the_union() as *mut rt::c_void,
            0i32,
            rt::len((*this).the_union()) * size_of::<*mut rt::c_void>(),
        );
    }

    /// Use decref() instead of delete to release Regexps.
    /// This is private to catch deletes at compile time.
    /// Destructor.  Assumes already cleaned up children.
    /// Private: use decref() instead of delete to destroy Regexps.
    /// Can't call Decref on the sub-Regexps here because
    /// that could cause arbitrarily deep recursion, so
    /// required decref() to have handled them for us.
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).nsub > 0 {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                    50,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<22>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Regexp not destroyed.\0"),
                ));
            }
        }
        match (*this).op as RegexpOp {
            REGEXP_CAPTURE => {
                let p = *(*this).name_value();
                if !p.is_null() {
                    string::destroy(p);
                    rt::operator_delete(p as *mut rt::c_void);
                }
            }
            REGEXP_LITERAL_STRING => {
                let p = *(*this).runes_value();
                if !p.is_null() {
                    rt::operator_delete_array(p as *mut rt::c_void);
                }
            }
            REGEXP_CHAR_CLASS => {
                if !(*this).cc.is_null() {
                    CharClass::delete((*this).cc);
                }
                if !(*this).ccb.is_null() {
                    CharClassBuilder::destroy((*this).ccb);
                    rt::operator_delete((*this).ccb as *mut rt::c_void);
                }
            }
            _ => {}
        }
    }

    /// If it's possible to destroy this regexp without recurring,
    /// do so and return true.  Else return false.
    pub unsafe fn quick_destroy(this: *mut Self) -> bool {
        if (*this).nsub == 0 {
            if !this.is_null() {
                Self::destroy(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
            return true;
        }
        false
    }
}

/// Similar to EmptyStorage in re2.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefStorage {
    pub ref_mutex: Mutex,
    pub ref_map: FlatHashMapI32Regexp,
}

impl RefStorage {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_mutex: Mutex::new(), ref_map: FlatHashMapI32Regexp::new() } }
}

pub static REF_STORAGE: rt::Aligned<rt::Align8<()>, rt::Global<[i8; size_of::<RefStorage>()]>> =
    rt::Aligned::new(rt::Global::zeroed());

#[inline]
pub unsafe fn ref_mutex() -> *mut Mutex { &raw mut (*(REF_STORAGE.p() as *mut RefStorage)).ref_mutex }

#[inline]
pub unsafe fn ref_map() -> *mut FlatHashMapI32Regexp { &raw mut (*(REF_STORAGE.p() as *mut RefStorage)).ref_map }

impl Regexp {
    /// For testing.
    pub unsafe fn ref_(this: *mut Self) -> i32 {
        if (*this).ref_ < Self::MAX_REF {
            return (*this).ref_ as i32;
        }
        rt::object!(l = MutexLock::construct(ref_mutex()));
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>::index::<
            *mut Self,
            i32,
            *mut Self,
            RawHashSetIteratorRegexp,
            *mut Self,
        >(ref_map() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>, &mut { this })
    }

    /// Increments reference count, returns object as convenience.
    pub unsafe fn incref(this: *mut Self) -> *mut Self {
        if (*this).ref_ as i32 >= Self::MAX_REF as i32 - 1 {
            call_once_once_flag_2(REF_ONCE.p(), || {
                rt::new_at(REF_STORAGE.p() as *mut RefStorage, RefStorage::new());
            });
            // Store ref count in overflow map.
            rt::object!(l = MutexLock::construct(ref_mutex()));
            if (*this).ref_ == Self::MAX_REF {
                // already overflowed
                {
                    let mut t = rt::room!(*mut Self);
                    let p = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>::index::<
                        *mut Self,
                        i32,
                        *mut Self,
                        RawHashSetIteratorRegexp,
                        *mut Self,
                    >(
                        ref_map() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>,
                        {
                            t = { this };
                            &raw mut t
                        },
                    );
                    *p = (*p).wrapping_add(1);
                }
            } else {
                // overflowing now
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>::index::<
                    *mut Self,
                    i32,
                    *mut Self,
                    RawHashSetIteratorRegexp,
                    *mut Self,
                >(
                    ref_map() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>, &mut { this }
                ) = Self::MAX_REF as i32;
                (*this).ref_ = Self::MAX_REF;
            }
            return this;
        }
        (*this).ref_ = (*this).ref_.wrapping_add(1);
        this
    }
}

pub static REF_ONCE: rt::Global<once_flag> = rt::Global::zeroed();

impl Regexp {
    /// Decrements reference count and deletes this object if count reaches 0.
    pub unsafe fn decref(this: *mut Self) {
        if (*this).ref_ == Self::MAX_REF {
            // Ref count is stored in overflow map.
            rt::object!(l = MutexLock::construct(ref_mutex()));
            let r = (*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>::index::<
                *mut Self,
                i32,
                *mut Self,
                RawHashSetIteratorRegexp,
                *mut Self,
            >(
                ref_map() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>,
                &mut { this },
            ))
            .wrapping_sub(1);
            if r < Self::MAX_REF as i32 {
                (*this).ref_ = r as u16;
                raw_hash_set_2::<FlatHashMapPolicy<*mut Self, i32>>::erase::<
                    *mut Self,
                    map_slot_type<*mut Self, i32>,
                    (),
                    (),
                    HashEqHash<*mut Self>,
                >(&raw mut (*ref_map()).base.base, &{ this });
            } else {
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>::index::<
                    *mut Self,
                    i32,
                    *mut Self,
                    RawHashSetIteratorRegexp,
                    *mut Self,
                >(
                    ref_map() as *mut raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Self, i32>>>, &mut { this }
                ) = r;
            }
            return;
        }
        (*this).ref_ = (*this).ref_.wrapping_sub(1);
        if (*this).ref_ == 0 {
            Self::dispose(this);
        }
    }

    /// Deletes this object; ref count has count reached 0.
    pub unsafe fn dispose(this: *mut Self) {
        if Self::quick_destroy(this) {
            return;
        }
        // Handle recursive Destroy with explicit stack
        // to avoid arbitrarily deep recursion on process stack [sigh].
        (*this).down = std::ptr::null_mut::<Self>();
        let mut stack = this;
        while !stack.is_null() {
            let re = stack;
            stack = (*re).down;
            if (*re).ref_ != 0 {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                        159,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_u16(
                        LogMessage::shl_i8::<21>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"Bad reference count \0"),
                        ),
                        (*re).ref_,
                    ));
                }
            }
            if (*re).nsub > 0 {
                let subs = Self::sub(re);
                let mut i: i32 = 0;
                while i < (*re).nsub as i32 {
                    'next: {
                        let sub = *subs.offset(i as isize);
                        if sub.is_null() {
                            break 'next;
                        }
                        if (*sub).ref_ == Self::MAX_REF {
                            Self::decref(sub);
                        } else {
                            (*sub).ref_ = (*sub).ref_.wrapping_sub(1);
                        }
                        if (*sub).ref_ == 0 && !Self::quick_destroy(sub) {
                            (*sub).down = stack;
                            stack = sub;
                        }
                    }
                    i += 1;
                }
                if (*re).nsub > 1 {
                    if !subs.is_null() {
                        rt::operator_delete_array(subs as *mut rt::c_void);
                    }
                }
                (*re).nsub = 0;
            }
            if !re.is_null() {
                Self::destroy(re);
                rt::operator_delete(re as *mut rt::c_void);
            }
        }
    }

    /// Add Rune to literal_string
    pub unsafe fn add_rune_to_string(this: *mut Self, r: i32) {
        if *(*this).nrunes_value() == 0 {
            // start with 8
            *(*this).runes_value() = rt::operator_new_array(size_of::<[i32; 8]>()) as *mut i32;
        } else if *(*this).nrunes_value() >= 8
            && (*(*this).nrunes_value() & (*(*this).nrunes_value()).wrapping_sub(1)) == 0
        {
            // double on powers of two
            let old = *(*this).runes_value();
            *(*this).runes_value() =
                rt::operator_new_array(rt::array_size::<i32>((*(*this).nrunes_value()).wrapping_mul(2) as usize, 0))
                    as *mut i32;
            let mut i: i32 = 0;
            while i < *(*this).nrunes_value() {
                *(*(*this).runes_value()).offset(i as isize) = *old.offset(i as isize);
                i += 1;
            }
            if !old.is_null() {
                rt::operator_delete_array(old as *mut rt::c_void);
            }
        }
        *(*(*this).runes_value()).offset({
            let p = (*this).nrunes_value();
            let v = *p;
            *p = v.wrapping_add(1);
            v
        } as isize) = r;
    }

    pub unsafe fn have_match(match_id: i32, flags: ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_HAVE_MATCH, flags);
        *(*re).match_id_value() = match_id;
        re
    }

    /// Constructor that generates a Star, Plus or Quest,
    /// squashing the pair if sub is also a Star, Plus or Quest.
    pub unsafe fn star_plus_or_quest(op: RegexpOp, sub: *mut Self, flags: ParseFlags) -> *mut Self {
        // Squash **, ++ and ??.
        if op == Self::op(sub) && flags == Self::parse_flags(sub) {
            return sub;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is Star/Plus/Quest, we just have to check that sub->op() is too.
        if (Self::op(sub) == REGEXP_STAR || Self::op(sub) == REGEXP_PLUS || Self::op(sub) == REGEXP_QUEST)
            && flags == Self::parse_flags(sub)
        {
            // If sub is Star, no need to rewrite it.
            if Self::op(sub) == REGEXP_STAR {
                return sub;
            }
            // Rewrite sub to Star.
            let re = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(re, REGEXP_STAR, flags);
            Self::alloc_sub(re, 1);
            *Self::sub(re).add(0) = Self::incref(*Self::sub(sub).add(0));
            Self::decref(sub); // We didn't consume the reference after all.
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, op, flags);
        Self::alloc_sub(re, 1);
        *Self::sub(re).add(0) = sub;
        re
    }

    /// Convenience functions.  They consume the passed reference,
    /// so in many cases you should use, e.g., plus(re->incref(), flags).
    /// They do not consume allocated arrays like subs or runes.
    pub unsafe fn plus(sub: *mut Self, flags: ParseFlags) -> *mut Self {
        Self::star_plus_or_quest(REGEXP_PLUS, sub, flags)
    }

    pub unsafe fn star(sub: *mut Self, flags: ParseFlags) -> *mut Self {
        Self::star_plus_or_quest(REGEXP_STAR, sub, flags)
    }

    pub unsafe fn quest(sub: *mut Self, flags: ParseFlags) -> *mut Self {
        Self::star_plus_or_quest(REGEXP_QUEST, sub, flags)
    }

    /// Constructor that generates a concatenation or alternation,
    /// enforcing the limit on the number of subexpressions for
    /// a particular Regexp.
    pub unsafe fn concat_or_alternate(
        op: RegexpOp,
        mut sub: *mut *mut Self,
        mut nsub: i32,
        flags: ParseFlags,
        can_factor: bool,
    ) -> *mut Self {
        if nsub == 1 {
            return *sub.add(0);
        }
        if nsub == 0 {
            if op == REGEXP_ALTERNATE {
                let p = rt::operator_new(size_of::<Self>()) as *mut Self;
                Self::construct(p, REGEXP_NO_MATCH, flags);
                return p;
            } else {
                let p = rt::operator_new(size_of::<Self>()) as *mut Self;
                Self::construct(p, REGEXP_EMPTY_MATCH, flags);
                return p;
            }
        }
        rt::scoped!(PODArray<*mut Self>, subcopy = PODArray::<*mut Self>::new());
        if op == REGEXP_ALTERNATE && can_factor {
            // Going to edit sub; make a copy so we don't step on caller.
            PODArray::<*mut Self>::assign_move(
                &raw mut subcopy,
                &mut rt::scoped(PODArray::<*mut Self>::with_len(nsub)).0,
            );
            rt::memmove(
                subcopy.data() as *mut rt::c_void,
                sub as *const rt::c_void,
                (nsub as usize).wrapping_mul(size_of::<*mut Self>()),
            );
            sub = subcopy.data();
            nsub = Self::factor_alternation(sub, nsub, flags);
            if nsub == 1 {
                let re = *sub.add(0);
                return re;
            }
        }
        if nsub > Self::MAX_NSUB as i32 {
            // Too many subexpressions to fit in a single Regexp.
            // Make a two-level tree.  Two levels gets us to 65535^2.
            let nbigsub = nsub.wrapping_add(Self::MAX_NSUB as i32).wrapping_sub(1) / Self::MAX_NSUB as i32;
            let re = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(re, op, flags);
            Self::alloc_sub(re, nbigsub);
            let subs = Self::sub(re);
            for i in 0..nbigsub - 1 {
                *subs.offset(i as isize) = Self::concat_or_alternate(
                    op,
                    sub.offset((i * Self::MAX_NSUB as i32) as isize),
                    Self::MAX_NSUB as i32,
                    flags,
                    false,
                );
            }
            *subs.offset((nbigsub - 1) as isize) = Self::concat_or_alternate(
                op,
                sub.offset((nbigsub - 1).wrapping_mul(Self::MAX_NSUB as i32) as isize),
                nsub.wrapping_sub((nbigsub - 1).wrapping_mul(Self::MAX_NSUB as i32)),
                flags,
                false,
            );
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, op, flags);
        Self::alloc_sub(re, nsub);
        let subs = Self::sub(re);
        for i in 0..nsub {
            *subs.offset(i as isize) = *sub.offset(i as isize);
        }
        re
    }

    pub unsafe fn concat(sub: *mut *mut Self, nsub: i32, flags: ParseFlags) -> *mut Self {
        Self::concat_or_alternate(REGEXP_CONCAT, sub, nsub, flags, false)
    }

    pub unsafe fn alternate(sub: *mut *mut Self, nsub: i32, flags: ParseFlags) -> *mut Self {
        Self::concat_or_alternate(REGEXP_ALTERNATE, sub, nsub, flags, true)
    }

    /// Like Alternate but does not factor out common prefixes.
    pub unsafe fn alternate_no_factor(sub: *mut *mut Self, nsub: i32, flags: ParseFlags) -> *mut Self {
        Self::concat_or_alternate(REGEXP_ALTERNATE, sub, nsub, flags, false)
    }

    pub unsafe fn capture(sub: *mut Self, flags: ParseFlags, cap: i32) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_CAPTURE, flags);
        Self::alloc_sub(re, 1);
        *Self::sub(re).add(0) = sub;
        *(*re).cap_value() = cap;
        re
    }

    pub unsafe fn repeat(sub: *mut Self, flags: ParseFlags, min: i32, max: i32) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_REPEAT, flags);
        Self::alloc_sub(re, 1);
        *Self::sub(re).add(0) = sub;
        *(*re).min_value() = min;
        *(*re).max_value() = max;
        re
    }

    pub unsafe fn new_literal(rune: i32, flags: ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_LITERAL, flags);
        *(*re).rune_value() = rune;
        re
    }

    pub unsafe fn literal_string(runes: *mut i32, nrunes: i32, flags: ParseFlags) -> *mut Self {
        if nrunes <= 0 {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p, REGEXP_EMPTY_MATCH, flags);
            return p;
        }
        if nrunes == 1 {
            return Self::new_literal(*runes.add(0), flags);
        }
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_LITERAL_STRING, flags);
        for i in 0..nrunes {
            Self::add_rune_to_string(re, *runes.offset(i as isize));
        }
        re
    }

    pub unsafe fn new_char_class(cc: *mut CharClass, flags: ParseFlags) -> *mut Self {
        let re = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(re, REGEXP_CHAR_CLASS, flags);
        (*re).cc = cc;
        re
    }

    /// Swaps this with that, in place.
    pub unsafe fn swap(this: *mut Self, that: *mut Self) {
        // Regexp is not trivially copyable, so we cannot freely copy it with
        // memmove(3), but swapping objects like so is safe for our purposes.
        rt::local!(tmp, [i8; size_of::<Self>()]);
        let vthis = this as *mut rt::c_void;
        let vthat = that as *mut rt::c_void;
        rt::memmove_inline(tmp as *mut rt::c_void, vthis, size_of::<Self>());
        rt::memmove_inline(vthis, vthat, size_of::<Self>());
        rt::memmove_inline(vthat, tmp as *const rt::c_void, size_of::<Self>());
    }
}

/// Tests equality of all top-level structure but not subregexps.
pub unsafe fn top_equal(a: *mut Regexp, b: *mut Regexp) -> bool {
    if Regexp::op(a) != Regexp::op(b) {
        return false;
    }
    match Regexp::op(a) {
        REGEXP_NO_MATCH
        | REGEXP_EMPTY_MATCH
        | REGEXP_ANY_CHAR
        | REGEXP_ANY_BYTE
        | REGEXP_BEGIN_LINE
        | REGEXP_END_LINE
        | REGEXP_WORD_BOUNDARY
        | REGEXP_NO_WORD_BOUNDARY
        | REGEXP_BEGIN_TEXT => return true,
        REGEXP_END_TEXT => {
            // The parse flags remember whether it's \z or (?-m:$),
            // which matters when testing against PCRE.
            return bitand(bitxor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::WAS_DOLLAR) == 0;
        }
        REGEXP_LITERAL => {
            return Regexp::rune(a) == Regexp::rune(b)
                && bitand(bitxor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::FOLD_CASE) == 0;
        }
        REGEXP_LITERAL_STRING => {
            return Regexp::nrunes(a) == Regexp::nrunes(b)
                && bitand(bitxor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::FOLD_CASE) == 0
                && rt::memcmp(
                    Regexp::runes(a) as *const rt::c_void,
                    Regexp::runes(b) as *const rt::c_void,
                    (Regexp::nrunes(a) as usize).wrapping_mul(size_of::<i32>()),
                ) == 0;
        }
        REGEXP_ALTERNATE | REGEXP_CONCAT => return Regexp::nsub(a) == Regexp::nsub(b),
        REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
            return bitand(bitxor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::NON_GREEDY) == 0;
        }
        REGEXP_REPEAT => {
            return bitand(bitxor(Regexp::parse_flags(a), Regexp::parse_flags(b)), Regexp::NON_GREEDY) == 0
                && Regexp::min(a) == Regexp::min(b)
                && Regexp::max(a) == Regexp::max(b);
        }
        REGEXP_CAPTURE => {
            if Regexp::name(a).is_null() || Regexp::name(b).is_null() {
                // One pointer is null, so the other pointer should also be null.
                return Regexp::cap(a) == Regexp::cap(b) && Regexp::name(a) == Regexp::name(b);
            } else {
                // Neither pointer is null, so compare the pointees for equality.
                return Regexp::cap(a) == Regexp::cap(b) && eq(Regexp::name(a), Regexp::name(b));
            }
        }
        REGEXP_HAVE_MATCH => return Regexp::match_id(a) == Regexp::match_id(b),
        REGEXP_CHAR_CLASS => {
            let acc = Regexp::cc(a);
            let bcc = Regexp::cc(b);
            return CharClass::size(acc) == CharClass::size(bcc)
                && rt::ptr_diff(CharClass::end(acc), CharClass::begin(acc))
                    == rt::ptr_diff(CharClass::end(bcc), CharClass::begin(bcc))
                && rt::memcmp(
                    CharClass::begin(acc) as *const rt::c_void,
                    CharClass::begin(bcc) as *const rt::c_void,
                    (rt::ptr_diff(CharClass::end(acc), CharClass::begin(acc)) as usize)
                        .wrapping_mul(size_of::<RuneRange>()),
                ) == 0;
        }
        _ => {}
    }
    {
        rt::temp!(t, LogMessage);
        construct_with_file_and_severity(
            t.p(),
            c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
            426,
            LOG_DEBUG_FATAL,
        );
        rt::zeroed!(Voidify).and(LogMessage::shl_v(
            LogMessage::shl_i8::<33>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"Unexpected op in Regexp::Equal: \0"),
            ),
            &Regexp::op(a),
        ));
    }
    false
}

impl Regexp {
    /// Is a == b?  Only efficient on regexps that have not been through
    /// Simplify yet - the expansion of a REGEXP_REPEAT will make this
    /// take a long time.  Do not call on such regexps, hence private.
    pub unsafe fn equal(mut a: *mut Self, mut b: *mut Self) -> bool {
        if a.is_null() || b.is_null() {
            return a == b;
        }
        if !top_equal(a, b) {
            return false;
        }
        // Fast path:
        // return without allocating vector if there are no subregexps.
        match Self::op(a) {
            REGEXP_ALTERNATE | REGEXP_CONCAT | REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT
            | REGEXP_CAPTURE => {}
            _ => return true,
        }
        // Committed to doing real work.
        // The stack (vector) has pairs of regexps waiting to
        // be compared.  The regexps are only equal if
        // all the pairs end up being equal.
        rt::scoped!(vector<*mut Self, allocator<*mut Self>>, stk = vector::<*mut Self, allocator<*mut Self>>::new());
        loop {
            // Invariant: top_equal(a, b) == true.
            let mut a2 = std::ptr::null_mut::<Self>();
            let mut b2 = std::ptr::null_mut::<Self>();
            match Self::op(a) {
                REGEXP_ALTERNATE | REGEXP_CONCAT => {
                    let mut i: i32 = 0;
                    while i < Self::nsub(a) {
                        a2 = *Self::sub(a).offset(i as isize);
                        b2 = *Self::sub(b).offset(i as isize);
                        if !top_equal(a2, b2) {
                            return false;
                        }
                        vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut stk, a2);
                        vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut stk, b2);
                        i += 1;
                    }
                }
                REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT | REGEXP_CAPTURE => {
                    a2 = *Self::sub(a).add(0);
                    b2 = *Self::sub(b).add(0);
                    if !top_equal(a2, b2) {
                        return false;
                    }
                    // Really:
                    //   stk.push_back(a2);
                    //   stk.push_back(b2);
                    //   break;
                    // but faster to assign directly and loop.
                    a = a2;
                    b = b2;
                    continue;
                }
                _ => {}
            }
            let n = vector::<*mut Self, allocator<*mut Self>>::size(&raw const stk);
            if n == 0 {
                break;
            }
            a = *vector::<*mut Self, allocator<*mut Self>>::index_mut(&raw mut stk, n.wrapping_sub(2));
            b = *vector::<*mut Self, allocator<*mut Self>>::index_mut(&raw mut stk, n - 1);
            vector::<*mut Self, allocator<*mut Self>>::resize(&raw mut stk, n.wrapping_sub(2));
        }
        true
    }
}

/// Keep in sync with enum RegexpStatusCode in regexp.h
pub static ERROR_STRINGS: rt::Global<[*const i8; 15]> = rt::Global::new([
    c"no error".as_ptr(),
    c"unexpected error".as_ptr(),
    c"invalid escape sequence".as_ptr(),
    c"invalid character class".as_ptr(),
    c"invalid character class range".as_ptr(),
    c"missing ]".as_ptr(),
    c"missing )".as_ptr(),
    c"unexpected )".as_ptr(),
    c"trailing \\".as_ptr(),
    c"no argument for repetition operator".as_ptr(),
    c"invalid repetition size".as_ptr(),
    c"bad repetition operator".as_ptr(),
    c"invalid perl operator".as_ptr(),
    c"invalid UTF-8".as_ptr(),
    c"invalid named capture group".as_ptr(),
]);

impl RegexpStatus {
    /// Returns text equivalent of code, e.g.:
    ///   "Bad character class"
    pub unsafe fn code_text(ret: *mut string, mut code: RegexpStatusCode) {
        if (code as i32) < 0 || code as usize >= rt::len(ERROR_STRINGS.p()) {
            code = RegexpStatusCode::RegexpInternalError;
        }
        *ret = string::with_s(*(ERROR_STRINGS.p() as *mut *const i8).offset(code as isize), rt::zeroed!(allocator<i8>));
    }

    /// Returns text describing error, e.g.:
    ///   "Bad character class: [z-a]"
    pub unsafe fn text(ret: *mut string, this: *const Self) {
        if (*this).error_arg.empty() {
            Self::code_text(ret, (*this).code);
            return;
        }
        *ret = string::new();
        let _s = rt::guard(ret);
        {
            rt::temp!(t, string);
            Self::code_text(t.p(), (*this).code);
            string::append(ret, t.live());
        }
        string::append_i8(ret, c": ".as_ptr());
        string::append_with_n(ret, (*this).error_arg.data(), (*this).error_arg.size());
        core::mem::forget(_s);
    }

    /// Copies state from status.
    pub unsafe fn copy(this: *mut Self, status: *const Self) {
        (*this).code = (*status).code;
        (*this).error_arg = (*status).error_arg;
    }
}

/// Walker subclass to count capturing parens in regexp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumCapturesWalker {
    pub base: RegexpWalker<i32>,
    pub ncapture: i32,
}

impl NumCapturesWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegexpWalker::<i32>::destroy(this as *mut RegexpWalker<i32>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), ncapture: 0 };
        RegexpWalker::<i32>::construct(&raw mut this as *mut RegexpWalker<i32>);
        this.base.vptr = rt::table!(NUM_CAPTURES_WALKER_VTABLE);
        this.ncapture = 0;
        this
    }

    #[inline]
    pub unsafe fn ncapture(this: *mut Self) -> i32 { (*this).ncapture }

    #[inline]
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == REGEXP_CAPTURE {
            (*this).ncapture = (*this).ncapture.wrapping_add(1);
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                567,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"NumCapturesWalker::ShortVisit called\0"),
            ));
        }
        ignored
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumCapturesWalkerVtable {
    pub destroy: unsafe fn(*mut NumCapturesWalker),
    pub delete: unsafe fn(*mut NumCapturesWalker),
    pub pre_visit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub post_visit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub copy: unsafe fn(*mut NumCapturesWalker, i32) -> i32,
    pub short_visit: unsafe fn(*mut NumCapturesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for NumCapturesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut NumCapturesWalker) { NumCapturesWalker::destroy(this) }
}

pub static NUM_CAPTURES_WALKER_VTABLE: rt::Const<(rt::VTable<NumCapturesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NumCapturesWalkerVtable {
            destroy: NumCapturesWalker::destroy,
            delete: |p0| unsafe {
                NumCapturesWalker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            pre_visit: NumCapturesWalker::pre_visit,
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                RegexpWalker::<i32>::post_visit(p0 as *mut RegexpWalker<i32>, p1, p2, p3, p4, p5)
            },
            copy: |p0, p1| unsafe { RegexpWalker::<i32>::copy(p0 as *mut RegexpWalker<i32>, p1) },
            short_visit: NumCapturesWalker::short_visit,
        },
    },));

impl Regexp {
    /// Returns the number of capturing groups in the regexp.
    pub unsafe fn num_captures(this: *mut Self) -> i32 {
        rt::scoped!(NumCapturesWalker, w = NumCapturesWalker::new());
        RegexpWalker::<i32>::walk(&raw mut w.base, this, 0);
        NumCapturesWalker::ncapture(&raw mut w)
    }
}

/// Walker class to build map of named capture groups and their indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturesWalker {
    pub base: RegexpWalker<i32>,
    pub map: *mut MapI32String,
}

impl NamedCapturesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), map: std::ptr::null_mut::<MapI32String>() };
        RegexpWalker::<i32>::construct(&raw mut this as *mut RegexpWalker<i32>);
        this.base.vptr = rt::table!(NAMED_CAPTURES_WALKER_VTABLE);
        this.map = std::ptr::null_mut::<MapI32String>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(NAMED_CAPTURES_WALKER_VTABLE);
        if !(*this).map.is_null() {
            MapI32String::destroy_3((*this).map);
            rt::operator_delete((*this).map as *mut rt::c_void);
        }
        RegexpWalker::<i32>::destroy(this as *mut RegexpWalker<i32>);
    }

    #[inline]
    pub unsafe fn take_map(this: *mut Self) -> *mut MapI32String {
        let m = (*this).map;
        (*this).map = std::ptr::null_mut::<MapI32String>();
        m
    }

    #[inline]
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == REGEXP_CAPTURE && !Regexp::name(re).is_null() {
            // Allocate map once we find a name.
            if (*this).map.is_null() {
                let p = rt::operator_new(size_of::<MapI32String>()) as *mut MapI32String;
                MapI32String::construct(p);
                (*this).map = p;
            }
            // Record first occurrence of each name.
            // (The rule is that if you have the same name
            // multiple times, only the leftmost one counts.)
            MapI32String::insert_i32(
                (*this).map,
                &mut rt::scoped(pair::<string, i32>::with_u1_5::<*const string>(
                    Regexp::name(re),
                    &mut Regexp::cap(re),
                ))
                .0,
            );
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                614,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"NamedCapturesWalker::ShortVisit called\0"),
            ));
        }
        ignored
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturesWalkerVtable {
    pub destroy: unsafe fn(*mut NamedCapturesWalker),
    pub delete: unsafe fn(*mut NamedCapturesWalker),
    pub pre_visit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub post_visit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub copy: unsafe fn(*mut NamedCapturesWalker, i32) -> i32,
    pub short_visit: unsafe fn(*mut NamedCapturesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for NamedCapturesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamedCapturesWalker) { NamedCapturesWalker::destroy(this) }
}

pub static NAMED_CAPTURES_WALKER_VTABLE: rt::Const<(rt::VTable<NamedCapturesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NamedCapturesWalkerVtable {
            destroy: NamedCapturesWalker::destroy,
            delete: |p0| unsafe {
                NamedCapturesWalker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            pre_visit: NamedCapturesWalker::pre_visit,
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                RegexpWalker::<i32>::post_visit(p0 as *mut RegexpWalker<i32>, p1, p2, p3, p4, p5)
            },
            copy: |p0, p1| unsafe { RegexpWalker::<i32>::copy(p0 as *mut RegexpWalker<i32>, p1) },
            short_visit: NamedCapturesWalker::short_visit,
        },
    },));

impl Regexp {
    /// Returns a map from names to capturing group indices,
    /// or NULL if the regexp contains no named capture groups.
    /// The caller is responsible for deleting the map.
    pub unsafe fn named_captures(this: *mut Self) -> *mut MapI32String {
        rt::scoped!(NamedCapturesWalker, w = NamedCapturesWalker::new());
        RegexpWalker::<i32>::walk(&raw mut w.base, this, 0);
        NamedCapturesWalker::take_map(&raw mut w)
    }
}

/// Walker class to build map from capture group indices to their names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNamesWalker {
    pub base: RegexpWalker<i32>,
    pub map: *mut MapStringBasicStringI32,
}

impl CaptureNamesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: rt::room!(RegexpWalker<i32>), map: std::ptr::null_mut::<MapStringBasicStringI32>() };
        RegexpWalker::<i32>::construct(&raw mut this as *mut RegexpWalker<i32>);
        this.base.vptr = rt::table!(CAPTURE_NAMES_WALKER_VTABLE);
        this.map = std::ptr::null_mut::<MapStringBasicStringI32>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CAPTURE_NAMES_WALKER_VTABLE);
        if !(*this).map.is_null() {
            MapStringBasicStringI32::destroy::<TreeNodeStringBasicStringI32, ()>((*this).map);
            rt::operator_delete((*this).map as *mut rt::c_void);
        }
        RegexpWalker::<i32>::destroy(this as *mut RegexpWalker<i32>);
    }

    #[inline]
    pub unsafe fn take_map(this: *mut Self) -> *mut MapStringBasicStringI32 {
        let m = (*this).map;
        (*this).map = std::ptr::null_mut::<MapStringBasicStringI32>();
        m
    }

    #[inline]
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, ignored: i32, stop: *mut bool) -> i32 {
        if Regexp::op(re) == REGEXP_CAPTURE && !Regexp::name(re).is_null() {
            // Allocate map once we find a name.
            if (*this).map.is_null() {
                let p = rt::operator_new(size_of::<MapStringBasicStringI32>()) as *mut MapStringBasicStringI32;
                MapStringBasicStringI32::construct(p);
                (*this).map = p;
            }
            let a = Regexp::name(re);
            string::assign_str_str_2(MapStringBasicStringI32::index_string((*this).map, &mut Regexp::cap(re)), a);
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                658,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<38>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"CaptureNamesWalker::ShortVisit called\0"),
            ));
        }
        ignored
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNamesWalkerVtable {
    pub destroy: unsafe fn(*mut CaptureNamesWalker),
    pub delete: unsafe fn(*mut CaptureNamesWalker),
    pub pre_visit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub post_visit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub copy: unsafe fn(*mut CaptureNamesWalker, i32) -> i32,
    pub short_visit: unsafe fn(*mut CaptureNamesWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for CaptureNamesWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CaptureNamesWalker) { CaptureNamesWalker::destroy(this) }
}

pub static CAPTURE_NAMES_WALKER_VTABLE: rt::Const<(rt::VTable<CaptureNamesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CaptureNamesWalkerVtable {
            destroy: CaptureNamesWalker::destroy,
            delete: |p0| unsafe {
                CaptureNamesWalker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            pre_visit: CaptureNamesWalker::pre_visit,
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                RegexpWalker::<i32>::post_visit(p0 as *mut RegexpWalker<i32>, p1, p2, p3, p4, p5)
            },
            copy: |p0, p1| unsafe { RegexpWalker::<i32>::copy(p0 as *mut RegexpWalker<i32>, p1) },
            short_visit: CaptureNamesWalker::short_visit,
        },
    },));

impl Regexp {
    /// Returns a map from capturing group indices to capturing group
    /// names or NULL if the regexp contains no named capture groups. The
    /// caller is responsible for deleting the map.
    pub unsafe fn capture_names(this: *mut Self) -> *mut MapStringBasicStringI32 {
        rt::scoped!(CaptureNamesWalker, w = CaptureNamesWalker::new());
        RegexpWalker::<i32>::walk(&raw mut w.base, this, 0);
        CaptureNamesWalker::take_map(&raw mut w)
    }
}

pub unsafe fn convert_runes_to_bytes(latin1: bool, runes: *mut i32, nrunes: i32, bytes: *mut string) {
    if latin1 {
        string::resize(bytes, nrunes as usize);
        for i in 0..nrunes {
            *string::index_mut(bytes, i as usize) = *runes.offset(i as isize) as i8;
        }
    } else {
        string::resize(bytes, nrunes.wrapping_mul(UT_FMAX as i32) as usize); // worst case
        let mut p = string::index_mut(bytes, 0);
        for i in 0..nrunes {
            p = p.offset(runetochar(p, runes.offset(i as isize)) as isize);
        }
        string::resize(bytes, rt::ptr_diff(p, string::index_mut(bytes, 0)) as usize);
        string::shrink_to_fit(bytes);
    }
}

impl Regexp {
    /// Whether every match of this regexp must be anchored and
    /// begin with a non-empty fixed string (perhaps after ASCII
    /// case-folding).  If so, returns the prefix and the sub-regexp that
    /// follows it.
    /// Callers should expect *prefix, *foldcase and *suffix to be "zeroed"
    /// regardless of the return value.
    /// Determines whether regexp matches must be anchored
    /// with a fixed string prefix.  If so, returns the prefix and
    /// the regexp that remains after the prefix.  The prefix might
    /// be ASCII case-insensitive.
    pub unsafe fn required_prefix(
        this: *mut Self,
        prefix: *mut string,
        foldcase: *mut bool,
        suffix: *mut *mut Self,
    ) -> bool {
        string::clear(prefix);
        *foldcase = false;
        *suffix = std::ptr::null_mut::<Self>();
        // No need for a walker: the regexp must be of the form
        // 1. some number of ^ anchors
        // 2. a literal char or string
        // 3. the rest
        if (*this).op as i32 != REGEXP_CONCAT as i32 {
            return false;
        }
        let mut i: i32 = 0;
        while i < (*this).nsub as i32 && (**Self::sub(this).offset(i as isize)).op as i32 == REGEXP_BEGIN_TEXT as i32 {
            i += 1;
        }
        if i == 0 || i >= (*this).nsub as i32 {
            return false;
        }
        let re = *Self::sub(this).offset(i as isize);
        if (*re).op as i32 != REGEXP_LITERAL as i32 && (*re).op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        i += 1;
        if i < (*this).nsub as i32 {
            let mut j = i;
            while j < (*this).nsub as i32 {
                Self::incref(*Self::sub(this).offset(j as isize));
                j += 1;
            }
            *suffix = Self::concat(
                Self::sub(this).offset(i as isize),
                ((*this).nsub as i32).wrapping_sub(i),
                Self::parse_flags(this),
            );
        } else {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p, REGEXP_EMPTY_MATCH, Self::parse_flags(this));
            *suffix = p;
        }
        let latin1 = bitand(Self::parse_flags(re), Self::LATIN1) != 0;
        let runes: *mut i32 =
            if (*re).op as i32 == REGEXP_LITERAL as i32 { (*re).rune_value() } else { *(*re).runes_value() };
        let nrunes: i32 = if (*re).op as i32 == REGEXP_LITERAL as i32 { 1 } else { *(*re).nrunes_value() };
        convert_runes_to_bytes(latin1, runes, nrunes, prefix);
        *foldcase = bitand(Self::parse_flags(re), Self::FOLD_CASE) != 0;
        true
    }

    /// Whether every match of this regexp must be unanchored and
    /// begin with a non-empty fixed string (perhaps after ASCII
    /// case-folding).  If so, returns the prefix.
    /// Callers should expect *prefix and *foldcase to be "zeroed"
    /// regardless of the return value.
    /// Determines whether regexp matches must be unanchored
    /// with a fixed string prefix.  If so, returns the prefix.
    /// The prefix might be ASCII case-insensitive.
    pub unsafe fn required_prefix_for_accel(this: *mut Self, prefix: *mut string, foldcase: *mut bool) -> bool {
        string::clear(prefix);
        *foldcase = false;
        // No need for a walker: the regexp must either begin with or be
        // a literal char or string. We "see through" capturing groups,
        // but make no effort to glue multiple prefix fragments together.
        let mut re: *mut Self =
            if (*this).op as i32 == REGEXP_CONCAT as i32 && (*this).nsub > 0 { *Self::sub(this).add(0) } else { this };
        while (*re).op as i32 == REGEXP_CAPTURE as i32 {
            re = *Self::sub(re).add(0);
            if (*re).op as i32 == REGEXP_CONCAT as i32 && (*re).nsub > 0 {
                re = *Self::sub(re).add(0);
            }
        }
        if (*re).op as i32 != REGEXP_LITERAL as i32 && (*re).op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        let latin1 = bitand(Self::parse_flags(re), Self::LATIN1) != 0;
        let runes: *mut i32 =
            if (*re).op as i32 == REGEXP_LITERAL as i32 { (*re).rune_value() } else { *(*re).runes_value() };
        let nrunes: i32 = if (*re).op as i32 == REGEXP_LITERAL as i32 { 1 } else { *(*re).nrunes_value() };
        convert_runes_to_bytes(latin1, runes, nrunes, prefix);
        *foldcase = bitand(Self::parse_flags(re), Self::FOLD_CASE) != 0;
        true
    }
}

impl CharClassBuilder {
    // Character class builder is a balanced binary tree (STL set)
    // containing non-overlapping, non-abutting RuneRanges.
    // The less-than operator used in the tree treats two
    // ranges as equal if they overlap at all, so that
    // lookups for a particular Rune are possible.

    pub unsafe fn construct(this: *mut Self) {
        RuneRangeSet::construct(&raw mut (*this).ranges);
        (*this).nrunes = 0;
        (*this).upper = 0;
        (*this).lower = 0;
    }

    /// returns whether class changed
    /// Add lo-hi to the class; return whether class got bigger.
    pub unsafe fn add_range(this: *mut Self, mut lo: i32, mut hi: i32) -> bool {
        if hi < lo {
            return false;
        }
        if lo <= b'z' as i32 && hi >= b'A' as i32 {
            // Overlaps some alpha, maybe not all.
            // Update bitmaps telling which ASCII letters are in the set.
            let mut lo1 = lo.max(b'A' as i32);
            let mut hi1 = hi.min(b'Z' as i32);
            if lo1 <= hi1 {
                (*this).upper |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'A' as i32) as u32) as u32;
            }
            lo1 = lo.max(b'a' as i32);
            hi1 = hi.min(b'z' as i32);
            if lo1 <= hi1 {
                (*this).lower |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'a' as i32) as u32) as u32;
            }
        }
        // Check whether lo, hi is already in the class.
        let it = RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
            &raw mut (*this).ranges,
            &RuneRange::with_l(lo, lo),
        );
        if ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this))
            && (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo <= lo
            && hi <= (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi
        {
            return false;
        }
        // Look for a range abutting lo on the left.
        // If it exists, take it out and increase our range.
        if lo > 0 {
            let it = RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
                &raw mut (*this).ranges,
                &RuneRange::with_l(lo.wrapping_sub(1), lo.wrapping_sub(1)),
            );
            if ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
                lo = (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo;
                if (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi > hi {
                    hi = (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi;
                }
                (*this).nrunes = (*this).nrunes.wrapping_sub(
                    (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                        .hi
                        .wrapping_sub(
                            (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                                .lo,
                        )
                        .wrapping_add(1),
                );
                RuneRangeSet::erase::<__tree_node_2<RuneRange>, allocator<__tree_node_2<RuneRange>>>(
                    &raw mut (*this).ranges,
                    it,
                );
            }
        }
        // Look for a range abutting hi on the right.
        // If it exists, take it out and increase our range.
        if hi < RUNEMAX as i32 {
            let it = RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
                &raw mut (*this).ranges,
                &RuneRange::with_l(hi.wrapping_add(1), hi.wrapping_add(1)),
            );
            if ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
                hi = (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi;
                (*this).nrunes = (*this).nrunes.wrapping_sub(
                    (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                        .hi
                        .wrapping_sub(
                            (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                                .lo,
                        )
                        .wrapping_add(1),
                );
                RuneRangeSet::erase::<__tree_node_2<RuneRange>, allocator<__tree_node_2<RuneRange>>>(
                    &raw mut (*this).ranges,
                    it,
                );
            }
        }
        // Look for ranges between lo and hi.  Take them out.
        // This is only safe because the set has no overlapping ranges.
        // We've already removed any ranges abutting lo and hi, so
        // any that overlap [lo, hi] must be contained within it.
        loop {
            let it = RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
                &raw mut (*this).ranges,
                &RuneRange::with_l(lo, hi),
            );
            if eq_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
                break;
            }
            (*this).nrunes = (*this).nrunes.wrapping_sub(
                (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                    .hi
                    .wrapping_sub(
                        (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo,
                    )
                    .wrapping_add(1),
            );
            RuneRangeSet::erase::<__tree_node_2<RuneRange>, allocator<__tree_node_2<RuneRange>>>(
                &raw mut (*this).ranges,
                it,
            );
        }
        // Finally, add [lo, hi].
        (*this).nrunes = (*this).nrunes.wrapping_add(hi.wrapping_sub(lo).wrapping_add(1));
        RuneRangeSet::insert_rune_range_less(&raw mut (*this).ranges, &mut RuneRange::with_l(lo, hi));
        true
    }

    pub unsafe fn add_char_class(this: *mut Self, cc: *mut Self) {
        let mut it = Self::begin(cc);
        while ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(cc)) {
            Self::add_range(
                this,
                (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo,
                (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi,
            );
            __tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::inc(&raw mut it);
        }
    }

    pub unsafe fn contains(this: *mut Self, r: i32) -> bool {
        ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(
            RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
                &raw mut (*this).ranges,
                &RuneRange::with_l(r, r),
            ),
            Self::end(this),
        )
    }

    /// Does the character class behave the same on A-Z as on a-z?
    pub unsafe fn folds_ascii(this: *mut Self) -> bool { (((*this).upper ^ (*this).lower) & Self::ALPHA_MASK) == 0 }

    pub unsafe fn copy(this: *mut Self) -> *mut Self {
        let cc = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(cc);
        let mut it = Self::begin(this);
        while ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
            RuneRangeSet::insert_rune_range_less(
                &raw mut (*cc).ranges,
                &mut RuneRange::with_l(
                    (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo,
                    (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).hi,
                ),
            );
            __tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::inc(&raw mut it);
        }
        (*cc).upper = (*this).upper;
        (*cc).lower = (*this).lower;
        (*cc).nrunes = (*this).nrunes;
        cc
    }

    pub unsafe fn remove_above(this: *mut Self, r: i32) {
        if r >= RUNEMAX as i32 {
            return;
        }
        if r < b'z' as i32 {
            if r < b'a' as i32 {
                (*this).lower = 0;
            } else {
                (*this).lower &= Self::ALPHA_MASK >> (b'z' as i32 - r);
            }
        }
        if r < b'Z' as i32 {
            if r < b'A' as i32 {
                (*this).upper = 0;
            } else {
                (*this).upper &= Self::ALPHA_MASK >> (b'Z' as i32 - r);
            }
        }
        loop {
            let it = RuneRangeSet::find_mut::<__tree_node_2<RuneRange>, (), (), ()>(
                &raw mut (*this).ranges,
                &RuneRange::with_l(r + 1, RUNEMAX as i32),
            );
            if eq_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
                break;
            }
            let mut rr =
                *__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::deref::<RuneRange>(&raw const it);
            RuneRangeSet::erase::<__tree_node_2<RuneRange>, allocator<__tree_node_2<RuneRange>>>(
                &raw mut (*this).ranges,
                it,
            );
            (*this).nrunes = (*this).nrunes.wrapping_sub(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            if rr.lo <= r {
                rr.hi = r;
                RuneRangeSet::insert_copy_rune_range(&raw mut (*this).ranges, &raw const rr);
                (*this).nrunes = (*this).nrunes.wrapping_add(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            }
        }
    }

    pub unsafe fn negate(this: *mut Self) {
        // Build up negation and then copy in.
        // Could edit ranges in place, but C++ won't let me.
        rt::scoped!(vector<RuneRange, allocator<RuneRange>>, v = vector::<RuneRange, allocator<RuneRange>>::new());
        vector::<RuneRange, allocator<RuneRange>>::reserve(
            &raw mut v,
            RuneRangeSet::size(&raw const (*this).ranges).wrapping_add(1),
        );
        // In negation, first range begins at 0, unless
        // the current class begins at 0.
        let mut it = Self::begin(this);
        if eq_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
            vector::<RuneRange, allocator<RuneRange>>::push_back_move(&raw mut v, RuneRange::with_l(0, RUNEMAX as i32));
        } else {
            let mut nextlo: i32 = 0;
            if (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it)).lo == 0 {
                nextlo = (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                    .hi
                    .wrapping_add(1);
                __tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::inc(&raw mut it);
            }
            while ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
                vector::<RuneRange, allocator<RuneRange>>::push_back_move(
                    &raw mut v,
                    RuneRange::with_l(
                        nextlo,
                        (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                            .lo
                            .wrapping_sub(1),
                    ),
                );
                nextlo = (*__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::arrow(&raw const it))
                    .hi
                    .wrapping_add(1);
                __tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::inc(&raw mut it);
            }
            if nextlo <= RUNEMAX as i32 {
                vector::<RuneRange, allocator<RuneRange>>::push_back_move(
                    &raw mut v,
                    RuneRange::with_l(nextlo, RUNEMAX as i32),
                );
            }
        }
        RuneRangeSet::clear::<__tree_node_2<RuneRange>>(&raw mut (*this).ranges);
        let mut i: usize = 0;
        while i < vector::<RuneRange, allocator<RuneRange>>::size(&raw const v) {
            RuneRangeSet::insert_copy_rune_range(
                &raw mut (*this).ranges,
                vector::<RuneRange, allocator<RuneRange>>::index_mut(&raw mut v, i),
            );
            i += 1;
        }
        (*this).upper = Self::ALPHA_MASK & !(*this).upper;
        (*this).lower = Self::ALPHA_MASK & !(*this).lower;
        (*this).nrunes = (RUNEMAX as i32 + 1).wrapping_sub((*this).nrunes);
    }
}

impl CharClass {
    // Character class is a sorted list of ranges.
    // The ranges are allocated in the same block as the header,
    // necessitating a special allocator and Delete method.

    pub unsafe fn make(maxranges: usize) -> *mut Self {
        let data = rt::operator_new_array(rt::array_size::<u8>(
            size_of::<Self>().wrapping_add(maxranges.wrapping_mul(size_of::<RuneRange>())),
            0,
        )) as *mut u8;
        let cc = data as *mut Self;
        (*cc).ranges = data.add(size_of::<Self>()) as *mut RuneRange;
        (*cc).nranges = 0;
        (*cc).folds_ascii = false;
        (*cc).nrunes = 0;
        cc
    }

    pub unsafe fn delete(this: *mut Self) {
        let data = this as *mut u8;
        if !data.is_null() {
            rt::operator_delete_array(data as *mut rt::c_void);
        }
    }

    pub unsafe fn negate(this: *mut Self) -> *mut Self {
        let cc = Self::make((*this).nranges.wrapping_add(1) as usize);
        (*cc).folds_ascii = (*this).folds_ascii;
        (*cc).nrunes = (RUNEMAX as i32 + 1).wrapping_sub((*this).nrunes);
        let mut n: i32 = 0;
        let mut nextlo: i32 = 0;
        let mut it = Self::begin(this);
        while it != Self::end(this) {
            if (*it).lo == nextlo {
                nextlo = (*it).hi.wrapping_add(1);
            } else {
                *(*cc).ranges.offset(n as isize) = RuneRange::with_l(nextlo, (*it).lo.wrapping_sub(1));
                n = n.wrapping_add(1);
                nextlo = (*it).hi.wrapping_add(1);
            }
            it = it.add(1);
        }
        if nextlo <= RUNEMAX as i32 {
            *(*cc).ranges.offset(n as isize) = RuneRange::with_l(nextlo, RUNEMAX as i32);
            n = n.wrapping_add(1);
        }
        (*cc).nranges = n;
        cc
    }

    pub unsafe fn contains(this: *const Self, r: i32) -> bool {
        let mut rr = (*this).ranges;
        let mut n = (*this).nranges;
        while n > 0 {
            let m = n / 2;
            if (*rr.offset(m as isize)).hi < r {
                rr = rr.offset((m + 1) as isize);
                n = n.wrapping_sub(m + 1);
            } else if r < (*rr.offset(m as isize)).lo {
                n = m;
            } else {
                // rr[m].lo <= r && r <= rr[m].hi
                return true;
            }
        }
        false
    }
}

impl CharClassBuilder {
    pub unsafe fn get_char_class(this: *mut Self) -> *mut CharClass {
        let cc = CharClass::make(RuneRangeSet::size(&raw const (*this).ranges));
        let mut n: i32 = 0;
        let mut it = Self::begin(this);
        while ne_tree_const_iterator::<RuneRange, __tree_node_2<RuneRange>>(it, Self::end(this)) {
            *(*cc).ranges.offset(n as isize) =
                *__tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::deref::<RuneRange>(&raw const it);
            n = n.wrapping_add(1);
            __tree_const_iterator::<RuneRange, *mut __tree_node_2<RuneRange>>::inc(&raw mut it);
        }
        (*cc).nranges = n;
        (*cc).nrunes = (*this).nrunes;
        (*cc).folds_ascii = Self::folds_ascii(this);
        cc
    }
}

// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/regexp.cc, third_party/re2/src/re2/regexp.h

use std::ptr;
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
use crate::lib::tree::{__tree_const_iterator, __tree_node_2, eq_tree_const_iterator, ne_tree_const_iterator};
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
use rt::{Place as _, Ptr, Text as _};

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
    pub tmp: Ptr<string>,
}

impl RegexpStatus {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { code: RegexpStatusCode::RegexpSuccess, error_arg: string_view::new(), tmp: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.tmp.is_null() {
            self.tmp.destroy();
            rt::operator_delete(self.tmp.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn set_code(&self, code: RegexpStatusCode) { self.m().code = code; }

    #[inline]
    pub unsafe fn set_error_arg(&self, error_arg: string_view) { self.m().error_arg = error_arg; }

    #[inline]
    pub unsafe fn set_tmp(&self, tmp: Ptr<string>) {
        if !self.tmp.is_null() {
            self.tmp.destroy();
            rt::operator_delete(self.tmp.cast::<rt::c_void>());
        }
        self.m().tmp = tmp;
    }

    #[inline]
    pub unsafe fn code(&self) -> RegexpStatusCode { self.code }

    #[inline]
    pub unsafe fn error_arg(&self) -> string_view { self.error_arg }
}

impl rt::Destroy for RegexpStatus {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpStatus) { RegexpStatus::destroy(&*this) }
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
    pub unsafe fn with_lo(l: i32, h: i32) -> Self { Self { lo: l, hi: h } }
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
    pub ranges: Ptr<RuneRange>,
    pub nranges: i32,
}

impl CharClass {
    #[inline]
    pub unsafe fn begin(&self) -> Ptr<RuneRange> { self.ranges }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<RuneRange> { self.ranges.offset(self.nranges as isize) }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.nrunes }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.nrunes == 0 }

    #[inline]
    pub unsafe fn full(&self) -> bool { self.nrunes == RUNEMAX as i32 + 1 }

    #[inline]
    pub unsafe fn folds_ascii(&self) -> bool { self.folds_ascii }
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
    pub submany: Ptr<Ptr<Regexp>>,
    /// Extra space for parse and teardown stacks.
    pub down: Ptr<Regexp>,
    /// These two could be in separate union members,
    /// but it wouldn't save any space (there are other two-word structs)
    /// and keeping them separate avoids confusion during parsing.
    pub cc: Ptr<CharClass>,
    pub ccb: Ptr<CharClassBuilder>,
}

impl Regexp {
    /// if nsub == 1
    #[inline(always)]
    pub unsafe fn subone(&self) -> Ptr<Ptr<Regexp>> { Ptr::new(&raw const self.submany as *mut Ptr<Regexp>) }

    #[inline(always)]
    pub unsafe fn max_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut i32) }

    #[inline(always)]
    pub unsafe fn min_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut u8).add(4).cast::<i32>() }

    #[inline(always)]
    pub unsafe fn cap_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut i32) }

    #[inline(always)]
    pub unsafe fn name_value(&self) -> Ptr<Ptr<string>> { Ptr::new(&raw const self.ccb as *mut Ptr<string>) }

    #[inline(always)]
    pub unsafe fn nrunes_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut i32) }

    #[inline(always)]
    pub unsafe fn runes_value(&self) -> Ptr<Ptr<i32>> { Ptr::new(&raw const self.ccb as *mut Ptr<i32>) }

    /// Literal
    #[inline(always)]
    pub unsafe fn rune_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut i32) }

    /// have_match
    #[inline(always)]
    pub unsafe fn match_id_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.cc as *mut i32) }

    /// as big as any other element, for memset
    #[inline(always)]
    pub unsafe fn the_union(&self) -> Ptr<[Ptr<rt::c_void>; 2]> {
        Ptr::new(&raw const self.cc as *mut [Ptr<rt::c_void>; 2])
    }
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
    pub unsafe fn op(&self) -> RegexpOp { self.op as RegexpOp }

    #[inline]
    pub unsafe fn nsub(&self) -> i32 { self.nsub as i32 }

    #[inline]
    pub unsafe fn simple(&self) -> bool { self.simple != 0 }

    #[inline]
    pub unsafe fn parse_flags(&self) -> ParseFlags { self.parse_flags as ParseFlags }

    #[inline]
    pub unsafe fn sub(&self) -> Ptr<Ptr<Self>> { if self.nsub <= 1 { self.subone() } else { self.submany } }

    #[inline]
    pub unsafe fn min(&self) -> i32 { *self.min_value() }

    #[inline]
    pub unsafe fn max(&self) -> i32 { *self.max_value() }

    #[inline]
    pub unsafe fn rune(&self) -> i32 { *self.rune_value() }

    #[inline]
    pub unsafe fn cc(&self) -> Ptr<CharClass> { self.cc }

    #[inline]
    pub unsafe fn cap(&self) -> i32 { *self.cap_value() }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { *self.name_value() }

    #[inline]
    pub unsafe fn runes(&self) -> Ptr<i32> { *self.runes_value() }

    #[inline]
    pub unsafe fn nrunes(&self) -> i32 { *self.nrunes_value() }

    #[inline]
    pub unsafe fn match_id(&self) -> i32 { *self.match_id_value() }

    /// Allocate space for n sub-regexps.
    #[inline]
    pub unsafe fn alloc_sub(&self, n: i32) {
        if n > 1 {
            self.m().submany = rt::operator_new_array(rt::array_size::<Ptr<Self>>(n as usize, 0)).cast();
        }
        self.m().nsub = n as u16;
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
    pub unsafe fn destroy(&self) { self.ranges.destroy_2(); }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<RuneRange, Ptr<__tree_node_2<RuneRange>>> {
        self.ranges.begin_mut_2()
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<RuneRange, Ptr<__tree_node_2<RuneRange>>> {
        self.ranges.end_mut_2()
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.nrunes }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.nrunes == 0 }

    #[inline]
    pub unsafe fn full(&self) -> bool { self.nrunes == RUNEMAX as i32 + 1 }

    pub const ALPHA_MASK: u32 = (1 << 26) - 1;
}

impl rt::Destroy for CharClassBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharClassBuilder) { CharClassBuilder::destroy(&*this) }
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
    pub unsafe fn construct(&self, op: RegexpOp, parse_flags: ParseFlags) {
        self.m().op = op as u8;
        self.m().simple = false as u8;
        self.m().parse_flags = parse_flags as u16;
        self.m().ref_ = 1;
        self.m().nsub = 0;
        self.m().down = Ptr::null();
        *self.subone().m() = Ptr::null();
        rt::memset_inline(
            self.the_union().cast::<rt::c_void>(),
            0i32,
            rt::len(self.the_union()) * size_of::<Ptr<rt::c_void>>(),
        );
    }

    /// Use decref() instead of delete to release Regexps.
    /// This is private to catch deletes at compile time.
    /// Destructor.  Assumes already cleaned up children.
    /// Private: use decref() instead of delete to destroy Regexps.
    /// Can't call Decref on the sub-Regexps here because
    /// that could cause arbitrarily deep recursion, so
    /// required decref() to have handled them for us.
    pub unsafe fn destroy(&self) {
        if self.nsub > 0 {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                50,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<22>(Ptr::new(rt::literal(b"Regexp not destroyed.\0"))));
        }
        match self.op as RegexpOp {
            REGEXP_CAPTURE => {
                let p = *self.name_value();
                if !p.is_null() {
                    p.destroy();
                    rt::operator_delete(p.cast::<rt::c_void>());
                }
            }
            REGEXP_LITERAL_STRING => {
                let p = *self.runes_value();
                if !p.is_null() {
                    rt::operator_delete_array(p.cast::<rt::c_void>());
                }
            }
            REGEXP_CHAR_CLASS => {
                if !self.cc.is_null() {
                    self.cc.delete();
                }
                if !self.ccb.is_null() {
                    self.ccb.destroy();
                    rt::operator_delete(self.ccb.cast::<rt::c_void>());
                }
            }
            _ => {}
        }
    }

    /// If it's possible to destroy this regexp without recurring,
    /// do so and return true.  Else return false.
    pub unsafe fn quick_destroy(&self) -> bool {
        if self.nsub == 0 {
            if !self.p().is_null() {
                self.destroy();
                rt::operator_delete(self.p().cast::<rt::c_void>());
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
pub unsafe fn ref_mutex() -> Ptr<Mutex> { REF_STORAGE.p().cast::<RefStorage>().ref_mutex.p() }

#[inline]
pub unsafe fn ref_map() -> Ptr<FlatHashMapI32Regexp> { REF_STORAGE.p().cast::<RefStorage>().ref_map.p() }

impl Regexp {
    /// For testing.
    pub unsafe fn ref_(&self) -> i32 {
        if self.ref_ < Self::MAX_REF {
            return self.ref_ as i32;
        }
        rt::object!(l = MutexLock::construct(ref_mutex()));
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Self>, i32>>>::index::<
            Ptr<Self>,
            i32,
            Ptr<Self>,
            RawHashSetIteratorRegexp,
            Ptr<Self>,
        >(&*ref_map(), Ptr::to(&mut { self.p() }))
    }

    /// Increments reference count, returns object as convenience.
    pub unsafe fn incref(&self) -> Ptr<Self> {
        if self.ref_ as i32 >= Self::MAX_REF as i32 - 1 {
            call_once_once_flag_2(REF_ONCE.p(), || {
                rt::new_at(REF_STORAGE.p().cast::<RefStorage>(), RefStorage::new());
            });
            // Store ref count in overflow map.
            rt::object!(l = MutexLock::construct(ref_mutex()));
            if self.ref_ == Self::MAX_REF {
                // already overflowed
                let mut t = rt::room!(Ptr<Self>);
                let p = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Self>, i32>>>::index::<
                    Ptr<Self>,
                    i32,
                    Ptr<Self>,
                    RawHashSetIteratorRegexp,
                    Ptr<Self>,
                >(&*ref_map(), {
                    t = { self.p() };
                    t.p()
                });
                *p.m() = (*p).wrapping_add(1);
            } else {
                // overflowing now
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Self>, i32>>>::index::<
                    Ptr<Self>,
                    i32,
                    Ptr<Self>,
                    RawHashSetIteratorRegexp,
                    Ptr<Self>,
                >(&*ref_map(), Ptr::to(&mut { self.p() }))
                .m() = Self::MAX_REF as i32;
                self.m().ref_ = Self::MAX_REF;
            }
            return self.p();
        }
        self.m().ref_ = self.ref_.wrapping_add(1);
        self.p()
    }
}

pub static REF_ONCE: rt::Global<once_flag> = rt::Global::zeroed();

impl Regexp {
    /// Decrements reference count and deletes this object if count reaches 0.
    pub unsafe fn decref(&self) {
        if self.ref_ == Self::MAX_REF {
            // Ref count is stored in overflow map.
            rt::object!(l = MutexLock::construct(ref_mutex()));
            let r = (*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Self>, i32>>>::index::<
                Ptr<Self>,
                i32,
                Ptr<Self>,
                RawHashSetIteratorRegexp,
                Ptr<Self>,
            >(&*ref_map(), Ptr::to(&mut { self.p() })))
            .wrapping_sub(1);
            if r < Self::MAX_REF as i32 {
                self.m().ref_ = r as u16;
                raw_hash_set_2::<FlatHashMapPolicy<Ptr<Self>, i32>>::erase::<
                    Ptr<Self>,
                    map_slot_type<Ptr<Self>, i32>,
                    HashEqHash<Ptr<Self>>,
                >(&*ref_map(), Ptr::to(&mut { self.p() }));
            } else {
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Self>, i32>>>::index::<
                    Ptr<Self>,
                    i32,
                    Ptr<Self>,
                    RawHashSetIteratorRegexp,
                    Ptr<Self>,
                >(&*ref_map(), Ptr::to(&mut { self.p() }))
                .m() = r;
            }
            return;
        }
        self.m().ref_ = self.ref_.wrapping_sub(1);
        if self.ref_ == 0 {
            self.dispose();
        }
    }

    /// Deletes this object; ref count has count reached 0.
    pub unsafe fn dispose(&self) {
        if self.quick_destroy() {
            return;
        }
        // Handle recursive Destroy with explicit stack
        // to avoid arbitrarily deep recursion on process stack [sigh].
        self.m().down = Ptr::null();
        let mut stack = self.p();
        while !stack.is_null() {
            let re = stack;
            stack = re.down;
            if re.ref_ != 0 {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                    159,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<21>(Ptr::new(rt::literal(b"Bad reference count \0")))
                        .shl_u16(re.ref_),
                );
            }
            if re.nsub > 0 {
                let subs = (*re).sub();
                let mut i: i32 = 0;
                while i < re.nsub as i32 {
                    'next: {
                        let sub = *subs.offset(i as isize);
                        if sub.is_null() {
                            break 'next;
                        }
                        if sub.ref_ == Self::MAX_REF {
                            sub.decref();
                        } else {
                            sub.m().ref_ = sub.ref_.wrapping_sub(1);
                        }
                        if sub.ref_ == 0 && !sub.quick_destroy() {
                            sub.m().down = stack;
                            stack = sub;
                        }
                    }
                    i += 1;
                }
                if re.nsub > 1 {
                    if !subs.is_null() {
                        rt::operator_delete_array(subs.cast::<rt::c_void>());
                    }
                }
                re.m().nsub = 0;
            }
            if !re.is_null() {
                re.destroy();
                rt::operator_delete(re.cast::<rt::c_void>());
            }
        }
    }

    /// Add Rune to literal_string
    pub unsafe fn add_rune_to_string(&self, r: i32) {
        if *self.nrunes_value() == 0 {
            // start with 8
            *self.runes_value().m() = rt::operator_new_array(size_of::<[i32; 8]>()).cast();
        } else if *self.nrunes_value() >= 8 && (*self.nrunes_value() & (*self.nrunes_value()).wrapping_sub(1)) == 0 {
            // double on powers of two
            let old = *self.runes_value();
            *self.runes_value().m() =
                rt::operator_new_array(rt::array_size::<i32>((*self.nrunes_value()).wrapping_mul(2) as usize, 0))
                    .cast();
            let mut i: i32 = 0;
            while i < *self.nrunes_value() {
                *(*self.runes_value()).offset(i as isize).m() = *old.offset(i as isize);
                i += 1;
            }
            if !old.is_null() {
                rt::operator_delete_array(old.cast::<rt::c_void>());
            }
        }
        *(*self.runes_value())
            .offset({
                let p = self.nrunes_value();
                let v = *p;
                *p.m() = v.wrapping_add(1);
                v
            } as isize)
            .m() = r;
    }

    pub unsafe fn have_match(match_id: i32, flags: ParseFlags) -> Ptr<Self> {
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_HAVE_MATCH, flags);
        *re.match_id_value().m() = match_id;
        re
    }

    /// Constructor that generates a Star, Plus or Quest,
    /// squashing the pair if sub is also a Star, Plus or Quest.
    pub unsafe fn star_plus_or_quest(op: RegexpOp, sub: Ptr<Self>, flags: ParseFlags) -> Ptr<Self> {
        // Squash **, ++ and ??.
        if op == sub.op() && flags == sub.parse_flags() {
            return sub;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is Star/Plus/Quest, we just have to check that sub->op() is too.
        if (sub.op() == REGEXP_STAR || sub.op() == REGEXP_PLUS || sub.op() == REGEXP_QUEST)
            && flags == sub.parse_flags()
        {
            // If sub is Star, no need to rewrite it.
            if sub.op() == REGEXP_STAR {
                return sub;
            }
            // Rewrite sub to Star.
            let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
            re.construct(REGEXP_STAR, flags);
            re.alloc_sub(1);
            *(*re).sub().add(0).m() = (*(*sub).sub().add(0)).incref();
            sub.decref(); // We didn't consume the reference after all.
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(op, flags);
        re.alloc_sub(1);
        *(*re).sub().add(0).m() = sub;
        re
    }

    /// Convenience functions.  They consume the passed reference,
    /// so in many cases you should use, e.g., plus(re->incref(), flags).
    /// They do not consume allocated arrays like subs or runes.
    pub unsafe fn plus(sub: Ptr<Self>, flags: ParseFlags) -> Ptr<Self> {
        Self::star_plus_or_quest(REGEXP_PLUS, sub, flags)
    }

    pub unsafe fn star(sub: Ptr<Self>, flags: ParseFlags) -> Ptr<Self> {
        Self::star_plus_or_quest(REGEXP_STAR, sub, flags)
    }

    pub unsafe fn quest(sub: Ptr<Self>, flags: ParseFlags) -> Ptr<Self> {
        Self::star_plus_or_quest(REGEXP_QUEST, sub, flags)
    }

    /// Constructor that generates a concatenation or alternation,
    /// enforcing the limit on the number of subexpressions for
    /// a particular Regexp.
    pub unsafe fn concat_or_alternate(
        op: RegexpOp,
        mut sub: Ptr<Ptr<Self>>,
        mut nsub: i32,
        flags: ParseFlags,
        can_factor: bool,
    ) -> Ptr<Self> {
        if nsub == 1 {
            return *sub.add(0);
        }
        if nsub == 0 {
            if op == REGEXP_ALTERNATE {
                let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
                p.construct(REGEXP_NO_MATCH, flags);
                return p;
            } else {
                let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
                p.construct(REGEXP_EMPTY_MATCH, flags);
                return p;
            }
        }
        rt::scoped!(PODArray<Ptr<Self>>, subcopy = PODArray::<Ptr<Self>>::new());
        if op == REGEXP_ALTERNATE && can_factor {
            // Going to edit sub; make a copy so we don't step on caller.
            subcopy.assign_move(Ptr::to(&mut rt::scoped(PODArray::<Ptr<Self>>::with_len(nsub)).0));
            rt::memmove(
                subcopy.data().cast::<rt::c_void>(),
                sub.cast::<rt::c_void>(),
                (nsub as usize).wrapping_mul(size_of::<Ptr<Self>>()),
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
            let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
            re.construct(op, flags);
            re.alloc_sub(nbigsub);
            let subs = (*re).sub();
            for i in 0..nbigsub - 1 {
                *subs.offset(i as isize).m() = Self::concat_or_alternate(
                    op,
                    sub.offset((i * Self::MAX_NSUB as i32) as isize),
                    Self::MAX_NSUB as i32,
                    flags,
                    false,
                );
            }
            *subs.offset((nbigsub - 1) as isize).m() = Self::concat_or_alternate(
                op,
                sub.offset((nbigsub - 1).wrapping_mul(Self::MAX_NSUB as i32) as isize),
                nsub.wrapping_sub((nbigsub - 1).wrapping_mul(Self::MAX_NSUB as i32)),
                flags,
                false,
            );
            return re;
        }
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(op, flags);
        re.alloc_sub(nsub);
        let subs = (*re).sub();
        for i in 0..nsub {
            *subs.offset(i as isize).m() = *sub.offset(i as isize);
        }
        re
    }

    pub unsafe fn concat(sub: Ptr<Ptr<Self>>, nsub: i32, flags: ParseFlags) -> Ptr<Self> {
        Self::concat_or_alternate(REGEXP_CONCAT, sub, nsub, flags, false)
    }

    pub unsafe fn alternate(sub: Ptr<Ptr<Self>>, nsub: i32, flags: ParseFlags) -> Ptr<Self> {
        Self::concat_or_alternate(REGEXP_ALTERNATE, sub, nsub, flags, true)
    }

    /// Like Alternate but does not factor out common prefixes.
    pub unsafe fn alternate_no_factor(sub: Ptr<Ptr<Self>>, nsub: i32, flags: ParseFlags) -> Ptr<Self> {
        Self::concat_or_alternate(REGEXP_ALTERNATE, sub, nsub, flags, false)
    }

    pub unsafe fn capture(sub: Ptr<Self>, flags: ParseFlags, cap: i32) -> Ptr<Self> {
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_CAPTURE, flags);
        re.alloc_sub(1);
        *(*re).sub().add(0).m() = sub;
        *re.cap_value().m() = cap;
        re
    }

    pub unsafe fn repeat(sub: Ptr<Self>, flags: ParseFlags, min: i32, max: i32) -> Ptr<Self> {
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_REPEAT, flags);
        re.alloc_sub(1);
        *(*re).sub().add(0).m() = sub;
        *re.min_value().m() = min;
        *re.max_value().m() = max;
        re
    }

    pub unsafe fn new_literal(rune: i32, flags: ParseFlags) -> Ptr<Self> {
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_LITERAL, flags);
        *re.rune_value().m() = rune;
        re
    }

    pub unsafe fn literal_string(runes: Ptr<i32>, nrunes: i32, flags: ParseFlags) -> Ptr<Self> {
        if nrunes <= 0 {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct(REGEXP_EMPTY_MATCH, flags);
            return p;
        }
        if nrunes == 1 {
            return Self::new_literal(*runes.add(0), flags);
        }
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_LITERAL_STRING, flags);
        for i in 0..nrunes {
            re.add_rune_to_string(*runes.offset(i as isize));
        }
        re
    }

    pub unsafe fn new_char_class(cc: Ptr<CharClass>, flags: ParseFlags) -> Ptr<Self> {
        let re = rt::operator_new(size_of::<Self>()).cast::<Self>();
        re.construct(REGEXP_CHAR_CLASS, flags);
        re.m().cc = cc;
        re
    }

    /// Swaps this with that, in place.
    pub unsafe fn swap(&self, that: Ptr<Self>) {
        // Regexp is not trivially copyable, so we cannot freely copy it with
        // memmove(3), but swapping objects like so is safe for our purposes.
        rt::local!(tmp, [i8; size_of::<Self>()]);
        let vthis = self.p().cast::<rt::c_void>();
        let vthat = that.cast::<rt::c_void>();
        rt::memmove_inline(tmp.cast::<rt::c_void>(), vthis, size_of::<Self>());
        rt::memmove_inline(vthis, vthat, size_of::<Self>());
        rt::memmove_inline(vthat, tmp.cast::<rt::c_void>(), size_of::<Self>());
    }
}

/// Tests equality of all top-level structure but not subregexps.
pub unsafe fn top_equal(a: Ptr<Regexp>, b: Ptr<Regexp>) -> bool {
    if a.op() != b.op() {
        return false;
    }
    match a.op() {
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
            return bitand(bitxor(a.parse_flags(), b.parse_flags()), Regexp::WAS_DOLLAR) == 0;
        }
        REGEXP_LITERAL => {
            return a.rune() == b.rune() && bitand(bitxor(a.parse_flags(), b.parse_flags()), Regexp::FOLD_CASE) == 0;
        }
        REGEXP_LITERAL_STRING => {
            return a.nrunes() == b.nrunes()
                && bitand(bitxor(a.parse_flags(), b.parse_flags()), Regexp::FOLD_CASE) == 0
                && rt::memcmp(
                    a.runes().cast::<rt::c_void>(),
                    b.runes().cast::<rt::c_void>(),
                    (a.nrunes() as usize).wrapping_mul(size_of::<i32>()),
                ) == 0;
        }
        REGEXP_ALTERNATE | REGEXP_CONCAT => return a.nsub() == b.nsub(),
        REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
            return bitand(bitxor(a.parse_flags(), b.parse_flags()), Regexp::NON_GREEDY) == 0;
        }
        REGEXP_REPEAT => {
            return bitand(bitxor(a.parse_flags(), b.parse_flags()), Regexp::NON_GREEDY) == 0
                && a.min() == b.min()
                && a.max() == b.max();
        }
        REGEXP_CAPTURE => {
            if a.name().is_null() || b.name().is_null() {
                // One pointer is null, so the other pointer should also be null.
                return a.cap() == b.cap() && a.name() == b.name();
            } else {
                // Neither pointer is null, so compare the pointees for equality.
                return a.cap() == b.cap() && eq(a.name(), b.name());
            }
        }
        REGEXP_HAVE_MATCH => return a.match_id() == b.match_id(),
        REGEXP_CHAR_CLASS => {
            let acc = a.cc();
            let bcc = b.cc();
            return acc.size() == bcc.size()
                && rt::ptr_diff(acc.end(), acc.begin()) == rt::ptr_diff(bcc.end(), bcc.begin())
                && rt::memcmp(
                    acc.begin().cast::<rt::c_void>(),
                    bcc.begin().cast::<rt::c_void>(),
                    (rt::ptr_diff(acc.end(), acc.begin()) as usize).wrapping_mul(size_of::<RuneRange>()),
                ) == 0;
        }
        _ => {}
    }
    {
        rt::temp!(t, LogMessage);
        construct_with_file_and_severity(
            t.p().raw(),
            c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
            426,
            LOG_DEBUG_FATAL,
        );
        rt::zeroed!(Voidify).and(
            t.live()
                .internal_stream()
                .shl_i8::<33>(Ptr::new(rt::literal(b"Unexpected op in Regexp::Equal: \0")))
                .shl_value_2(Ptr::to(&mut a.op())),
        );
    }
    false
}

impl Regexp {
    /// Is a == b?  Only efficient on regexps that have not been through
    /// Simplify yet - the expansion of a REGEXP_REPEAT will make this
    /// take a long time.  Do not call on such regexps, hence private.
    pub unsafe fn equal(mut a: Ptr<Self>, mut b: Ptr<Self>) -> bool {
        if a.is_null() || b.is_null() {
            return a == b;
        }
        if !top_equal(a, b) {
            return false;
        }
        // Fast path:
        // return without allocating vector if there are no subregexps.
        match a.op() {
            REGEXP_ALTERNATE | REGEXP_CONCAT | REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT
            | REGEXP_CAPTURE => {}
            _ => return true,
        }
        // Committed to doing real work.
        // The stack (vector) has pairs of regexps waiting to
        // be compared.  The regexps are only equal if
        // all the pairs end up being equal.
        rt::scoped!(vector<Ptr<Self>, allocator<Ptr<Self>>>, stk = vector::<Ptr<Self>, allocator<Ptr<Self>>>::new());
        loop {
            // Invariant: top_equal(a, b) == true.
            let mut a2 = Ptr::<Self>::null();
            let mut b2 = Ptr::<Self>::null();
            match a.op() {
                REGEXP_ALTERNATE | REGEXP_CONCAT => {
                    let mut i: i32 = 0;
                    while i < a.nsub() {
                        a2 = *(*a).sub().offset(i as isize);
                        b2 = *(*b).sub().offset(i as isize);
                        if !top_equal(a2, b2) {
                            return false;
                        }
                        stk.push_back_copy(a2);
                        stk.push_back_copy(b2);
                        i += 1;
                    }
                }
                REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT | REGEXP_CAPTURE => {
                    a2 = *(*a).sub().add(0);
                    b2 = *(*b).sub().add(0);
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
            let n = stk.size();
            if n == 0 {
                break;
            }
            a = *stk.index_mut(n.wrapping_sub(2));
            b = *stk.index_mut(n - 1);
            stk.resize(n.wrapping_sub(2));
        }
        true
    }
}

/// Keep in sync with enum RegexpStatusCode in regexp.h
pub static ERROR_STRINGS: rt::Global<[Ptr<i8>; 15]> = rt::Global::new([
    Ptr::new(c"no error".as_ptr()),
    Ptr::new(c"unexpected error".as_ptr()),
    Ptr::new(c"invalid escape sequence".as_ptr()),
    Ptr::new(c"invalid character class".as_ptr()),
    Ptr::new(c"invalid character class range".as_ptr()),
    Ptr::new(c"missing ]".as_ptr()),
    Ptr::new(c"missing )".as_ptr()),
    Ptr::new(c"unexpected )".as_ptr()),
    Ptr::new(c"trailing \\".as_ptr()),
    Ptr::new(c"no argument for repetition operator".as_ptr()),
    Ptr::new(c"invalid repetition size".as_ptr()),
    Ptr::new(c"bad repetition operator".as_ptr()),
    Ptr::new(c"invalid perl operator".as_ptr()),
    Ptr::new(c"invalid UTF-8".as_ptr()),
    Ptr::new(c"invalid named capture group".as_ptr()),
]);

impl RegexpStatus {
    /// Returns text equivalent of code, e.g.:
    ///   "Bad character class"
    pub unsafe fn code_text(ret: Ptr<string>, mut code: RegexpStatusCode) {
        if (code as i32) < 0 || code as usize >= rt::len(ERROR_STRINGS.p()) {
            code = RegexpStatusCode::RegexpInternalError;
        }
        *ret.m() =
            string::with_value(*ERROR_STRINGS.p().cast::<Ptr<i8>>().offset(code as isize), rt::zeroed!(allocator<i8>));
    }

    /// Returns text describing error, e.g.:
    ///   "Bad character class: [z-a]"
    pub unsafe fn text(&self, ret: Ptr<string>) {
        if self.error_arg.empty() {
            Self::code_text(ret, self.code);
            return;
        }
        *ret.m() = string::new();
        let _s = rt::guard(ret);
        {
            rt::object!(string, t = Self::code_text(self.code));
            ret.append(t);
        }
        ret.append_i8(c": ".p());
        ret.append_with_n(self.error_arg.data(), self.error_arg.size());
        core::mem::forget(_s);
    }

    /// Copies state from status.
    pub unsafe fn copy(&self, status: Ptr<Self>) {
        self.m().code = status.code;
        self.m().error_arg = status.error_arg;
    }
}

/// Walker subclass to count capturing parens in regexp.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumCapturesWalker {
    pub base: RegexpWalker<i32>,
    pub ncapture: i32,
}

rt::derives!(NumCapturesWalker, base: RegexpWalker<i32>);

impl NumCapturesWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), ncapture: 0 };
        RegexpWalker::<i32>::construct(&this);
        this.vptr = Ptr::new(rt::table!(NUM_CAPTURES_WALKER_VTABLE));
        this.ncapture = 0;
        this
    }

    #[inline]
    pub unsafe fn ncapture(&self) -> i32 { self.ncapture }

    #[inline]
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, ignored: i32, stop: Ptr<bool>) -> i32 {
        if re.op() == REGEXP_CAPTURE {
            self.m().ncapture = self.ncapture.wrapping_add(1);
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                567,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<37>(Ptr::new(rt::literal(b"NumCapturesWalker::ShortVisit called\0"))),
            );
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
    unsafe fn destroy(this: *mut NumCapturesWalker) { NumCapturesWalker::destroy(&*this) }
}

pub static NUM_CAPTURES_WALKER_VTABLE: rt::Const<(rt::VTable<NumCapturesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NumCapturesWalkerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RegexpWalker<i32>).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            copy: |p0, p1| unsafe { Ptr::new(p0 as *mut RegexpWalker<i32>).copy(p1) },
            short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
        },
    },));

impl Regexp {
    /// Returns the number of capturing groups in the regexp.
    pub unsafe fn num_captures(&self) -> i32 {
        rt::scoped!(NumCapturesWalker, w = NumCapturesWalker::new());
        w.walk(self.p(), 0);
        w.ncapture()
    }
}

/// Walker class to build map of named capture groups and their indices.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedCapturesWalker {
    pub base: RegexpWalker<i32>,
    pub map: Ptr<MapI32String>,
}

rt::derives!(NamedCapturesWalker, base: RegexpWalker<i32>);

impl NamedCapturesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), map: Ptr::null() };
        RegexpWalker::<i32>::construct(&this);
        this.vptr = Ptr::new(rt::table!(NAMED_CAPTURES_WALKER_VTABLE));
        this.map = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NAMED_CAPTURES_WALKER_VTABLE));
        if !self.map.is_null() {
            self.map.destroy();
            rt::operator_delete(self.map.cast::<rt::c_void>());
        }
        RegexpWalker::<i32>::destroy(self);
    }

    #[inline]
    pub unsafe fn take_map(&self) -> Ptr<MapI32String> {
        let m = self.map;
        self.m().map = Ptr::null();
        m
    }

    #[inline]
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, ignored: i32, stop: Ptr<bool>) -> i32 {
        if re.op() == REGEXP_CAPTURE && !re.name().is_null() {
            // Allocate map once we find a name.
            if self.map.is_null() {
                let p = rt::operator_new(size_of::<MapI32String>()).cast::<MapI32String>();
                p.construct();
                self.m().map = p;
            }
            // Record first occurrence of each name.
            // (The rule is that if you have the same name
            // multiple times, only the leftmost one counts.)
            self.map
                .insert(Ptr::to(&mut rt::scoped(pair::<string, i32>::with_u1_3(re.name(), Ptr::to(&mut re.cap()))).0));
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                614,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<39>(Ptr::new(rt::literal(b"NamedCapturesWalker::ShortVisit called\0"))),
            );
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
    unsafe fn destroy(this: *mut NamedCapturesWalker) { NamedCapturesWalker::destroy(&*this) }
}

pub static NAMED_CAPTURES_WALKER_VTABLE: rt::Const<(rt::VTable<NamedCapturesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NamedCapturesWalkerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RegexpWalker<i32>).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            copy: |p0, p1| unsafe { Ptr::new(p0 as *mut RegexpWalker<i32>).copy(p1) },
            short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
        },
    },));

impl Regexp {
    /// Returns a map from names to capturing group indices,
    /// or NULL if the regexp contains no named capture groups.
    /// The caller is responsible for deleting the map.
    pub unsafe fn named_captures(&self) -> Ptr<MapI32String> {
        rt::scoped!(NamedCapturesWalker, w = NamedCapturesWalker::new());
        w.walk(self.p(), 0);
        w.take_map()
    }
}

/// Walker class to build map from capture group indices to their names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNamesWalker {
    pub base: RegexpWalker<i32>,
    pub map: Ptr<MapStringBasicStringI32>,
}

rt::derives!(CaptureNamesWalker, base: RegexpWalker<i32>);

impl CaptureNamesWalker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), map: Ptr::null() };
        RegexpWalker::<i32>::construct(&this);
        this.vptr = Ptr::new(rt::table!(CAPTURE_NAMES_WALKER_VTABLE));
        this.map = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CAPTURE_NAMES_WALKER_VTABLE));
        if !self.map.is_null() {
            self.map.destroy();
            rt::operator_delete(self.map.cast::<rt::c_void>());
        }
        RegexpWalker::<i32>::destroy(self);
    }

    #[inline]
    pub unsafe fn take_map(&self) -> Ptr<MapStringBasicStringI32> {
        let m = self.map;
        self.m().map = Ptr::null();
        m
    }

    #[inline]
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, ignored: i32, stop: Ptr<bool>) -> i32 {
        if re.op() == REGEXP_CAPTURE && !re.name().is_null() {
            // Allocate map once we find a name.
            if self.map.is_null() {
                let p = rt::operator_new(size_of::<MapStringBasicStringI32>()).cast::<MapStringBasicStringI32>();
                p.construct();
                self.m().map = p;
            }
            let a = re.name();
            self.map.index_2(Ptr::to(&mut re.cap())).assign_str_str_2(a);
        }
        ignored
    }

    #[inline]
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, ignored: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/regexp.cc".as_ptr(),
                658,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<38>(Ptr::new(rt::literal(b"CaptureNamesWalker::ShortVisit called\0"))),
            );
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
    unsafe fn destroy(this: *mut CaptureNamesWalker) { CaptureNamesWalker::destroy(&*this) }
}

pub static CAPTURE_NAMES_WALKER_VTABLE: rt::Const<(rt::VTable<CaptureNamesWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CaptureNamesWalkerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
            post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut RegexpWalker<i32>).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            copy: |p0, p1| unsafe { Ptr::new(p0 as *mut RegexpWalker<i32>).copy(p1) },
            short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
        },
    },));

impl Regexp {
    /// Returns a map from capturing group indices to capturing group
    /// names or NULL if the regexp contains no named capture groups. The
    /// caller is responsible for deleting the map.
    pub unsafe fn capture_names(&self) -> Ptr<MapStringBasicStringI32> {
        rt::scoped!(CaptureNamesWalker, w = CaptureNamesWalker::new());
        w.walk(self.p(), 0);
        w.take_map()
    }
}

pub unsafe fn convert_runes_to_bytes(latin1: bool, runes: Ptr<i32>, nrunes: i32, bytes: Ptr<string>) {
    if latin1 {
        bytes.resize(nrunes as usize);
        for i in 0..nrunes {
            *bytes.index_mut(i as usize).m() = *runes.offset(i as isize) as i8;
        }
    } else {
        bytes.resize(nrunes.wrapping_mul(UT_FMAX as i32) as usize); // worst case
        let mut p = bytes.index_mut(0);
        for i in 0..nrunes {
            p = p.offset(runetochar(p, runes.offset(i as isize)) as isize);
        }
        bytes.resize(rt::ptr_diff(p, bytes.index_mut(0)) as usize);
        bytes.shrink_to_fit();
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
    pub unsafe fn required_prefix(&self, prefix: Ptr<string>, foldcase: Ptr<bool>, suffix: Ptr<Ptr<Self>>) -> bool {
        prefix.clear();
        *foldcase.m() = false;
        *suffix.m() = Ptr::null();
        // No need for a walker: the regexp must be of the form
        // 1. some number of ^ anchors
        // 2. a literal char or string
        // 3. the rest
        if self.op as i32 != REGEXP_CONCAT as i32 {
            return false;
        }
        let mut i: i32 = 0;
        while i < self.nsub as i32 && (*self.sub().offset(i as isize)).op as i32 == REGEXP_BEGIN_TEXT as i32 {
            i += 1;
        }
        if i == 0 || i >= self.nsub as i32 {
            return false;
        }
        let re = *self.sub().offset(i as isize);
        if re.op as i32 != REGEXP_LITERAL as i32 && re.op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        i += 1;
        if i < self.nsub as i32 {
            let mut j = i;
            while j < self.nsub as i32 {
                (*self.sub().offset(j as isize)).incref();
                j += 1;
            }
            *suffix.m() =
                Self::concat(self.sub().offset(i as isize), (self.nsub as i32).wrapping_sub(i), self.parse_flags());
        } else {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct(REGEXP_EMPTY_MATCH, self.parse_flags());
            *suffix.m() = p;
        }
        let latin1 = bitand(re.parse_flags(), Self::LATIN1) != 0;
        let runes: Ptr<i32> = if re.op as i32 == REGEXP_LITERAL as i32 { re.rune_value() } else { *re.runes_value() };
        let nrunes: i32 = if re.op as i32 == REGEXP_LITERAL as i32 { 1 } else { *re.nrunes_value() };
        convert_runes_to_bytes(latin1, runes, nrunes, prefix);
        *foldcase.m() = bitand(re.parse_flags(), Self::FOLD_CASE) != 0;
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
    pub unsafe fn required_prefix_for_accel(&self, prefix: Ptr<string>, foldcase: Ptr<bool>) -> bool {
        prefix.clear();
        *foldcase.m() = false;
        // No need for a walker: the regexp must either begin with or be
        // a literal char or string. We "see through" capturing groups,
        // but make no effort to glue multiple prefix fragments together.
        let mut re: Ptr<Self> =
            if self.op as i32 == REGEXP_CONCAT as i32 && self.nsub > 0 { *self.sub().add(0) } else { self.p() };
        while re.op as i32 == REGEXP_CAPTURE as i32 {
            re = *(*re).sub().add(0);
            if re.op as i32 == REGEXP_CONCAT as i32 && re.nsub > 0 {
                re = *(*re).sub().add(0);
            }
        }
        if re.op as i32 != REGEXP_LITERAL as i32 && re.op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        let latin1 = bitand(re.parse_flags(), Self::LATIN1) != 0;
        let runes: Ptr<i32> = if re.op as i32 == REGEXP_LITERAL as i32 { re.rune_value() } else { *re.runes_value() };
        let nrunes: i32 = if re.op as i32 == REGEXP_LITERAL as i32 { 1 } else { *re.nrunes_value() };
        convert_runes_to_bytes(latin1, runes, nrunes, prefix);
        *foldcase.m() = bitand(re.parse_flags(), Self::FOLD_CASE) != 0;
        true
    }
}

impl CharClassBuilder {
    // Character class builder is a balanced binary tree (STL set)
    // containing non-overlapping, non-abutting RuneRanges.
    // The less-than operator used in the tree treats two
    // ranges as equal if they overlap at all, so that
    // lookups for a particular Rune are possible.

    pub unsafe fn construct(&self) {
        self.ranges.construct();
        self.m().nrunes = 0;
        self.m().upper = 0;
        self.m().lower = 0;
    }

    /// returns whether class changed
    /// Add lo-hi to the class; return whether class got bigger.
    pub unsafe fn add_range(&self, mut lo: i32, mut hi: i32) -> bool {
        if hi < lo {
            return false;
        }
        if lo <= b'z' as i32 && hi >= b'A' as i32 {
            // Overlaps some alpha, maybe not all.
            // Update bitmaps telling which ASCII letters are in the set.
            let mut lo1 = lo.max(b'A' as i32);
            let mut hi1 = hi.min(b'Z' as i32);
            if lo1 <= hi1 {
                self.m().upper |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'A' as i32) as u32) as u32;
            }
            lo1 = lo.max(b'a' as i32);
            hi1 = hi.min(b'z' as i32);
            if lo1 <= hi1 {
                self.m().lower |= 1i32
                    .wrapping_shl(hi1.wrapping_sub(lo1).wrapping_add(1) as u32)
                    .wrapping_sub(1)
                    .wrapping_shl(lo1.wrapping_sub(b'a' as i32) as u32) as u32;
            }
        }
        // Check whether lo, hi is already in the class.
        let it = self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(lo, lo)));
        if ne_tree_const_iterator(it, self.end()) && it.lo <= lo && hi <= it.hi {
            return false;
        }
        // Look for a range abutting lo on the left.
        // If it exists, take it out and increase our range.
        if lo > 0 {
            let it = self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(lo.wrapping_sub(1), lo.wrapping_sub(1))));
            if ne_tree_const_iterator(it, self.end()) {
                lo = it.lo;
                if it.hi > hi {
                    hi = it.hi;
                }
                self.m().nrunes = self.nrunes.wrapping_sub(it.hi.wrapping_sub(it.lo).wrapping_add(1));
                self.ranges.erase(it);
            }
        }
        // Look for a range abutting hi on the right.
        // If it exists, take it out and increase our range.
        if hi < RUNEMAX as i32 {
            let it = self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(hi.wrapping_add(1), hi.wrapping_add(1))));
            if ne_tree_const_iterator(it, self.end()) {
                hi = it.hi;
                self.m().nrunes = self.nrunes.wrapping_sub(it.hi.wrapping_sub(it.lo).wrapping_add(1));
                self.ranges.erase(it);
            }
        }
        // Look for ranges between lo and hi.  Take them out.
        // This is only safe because the set has no overlapping ranges.
        // We've already removed any ranges abutting lo and hi, so
        // any that overlap [lo, hi] must be contained within it.
        loop {
            let it = self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(lo, hi)));
            if eq_tree_const_iterator(it, self.end()) {
                break;
            }
            self.m().nrunes = self.nrunes.wrapping_sub(it.hi.wrapping_sub(it.lo).wrapping_add(1));
            self.ranges.erase(it);
        }
        // Finally, add [lo, hi].
        self.m().nrunes = self.nrunes.wrapping_add(hi.wrapping_sub(lo).wrapping_add(1));
        self.ranges.insert(Ptr::to(&mut RuneRange::with_lo(lo, hi)));
        true
    }

    pub unsafe fn add_char_class(&self, cc: Ptr<Self>) {
        let it = cc.begin();
        while ne_tree_const_iterator(it, cc.end()) {
            self.add_range(it.lo, it.hi);
            it.inc();
        }
    }

    pub unsafe fn contains(&self, r: i32) -> bool {
        ne_tree_const_iterator(self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(r, r))), self.end())
    }

    /// Does the character class behave the same on A-Z as on a-z?
    pub unsafe fn folds_ascii(&self) -> bool { ((self.upper ^ self.lower) & Self::ALPHA_MASK) == 0 }

    pub unsafe fn copy(&self) -> Ptr<Self> {
        let cc = rt::operator_new(size_of::<Self>()).cast::<Self>();
        cc.construct();
        let it = self.begin();
        while ne_tree_const_iterator(it, self.end()) {
            cc.ranges.insert(Ptr::to(&mut RuneRange::with_lo(it.lo, it.hi)));
            it.inc();
        }
        cc.m().upper = self.upper;
        cc.m().lower = self.lower;
        cc.m().nrunes = self.nrunes;
        cc
    }

    pub unsafe fn remove_above(&self, r: i32) {
        if r >= RUNEMAX as i32 {
            return;
        }
        if r < b'z' as i32 {
            if r < b'a' as i32 {
                self.m().lower = 0;
            } else {
                self.m().lower &= Self::ALPHA_MASK >> (b'z' as i32 - r);
            }
        }
        if r < b'Z' as i32 {
            if r < b'A' as i32 {
                self.m().upper = 0;
            } else {
                self.m().upper &= Self::ALPHA_MASK >> (b'Z' as i32 - r);
            }
        }
        loop {
            let it = self.ranges.find_mut_2(Ptr::to(&mut RuneRange::with_lo(r + 1, RUNEMAX as i32)));
            if eq_tree_const_iterator(it, self.end()) {
                break;
            }
            let mut rr = *it.deref();
            self.ranges.erase(it);
            self.m().nrunes = self.nrunes.wrapping_sub(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            if rr.lo <= r {
                rr.hi = r;
                self.ranges.insert_copy(rr.p());
                self.m().nrunes = self.nrunes.wrapping_add(rr.hi.wrapping_sub(rr.lo).wrapping_add(1));
            }
        }
    }

    pub unsafe fn negate(&self) {
        // Build up negation and then copy in.
        // Could edit ranges in place, but C++ won't let me.
        rt::scoped!(vector<RuneRange, allocator<RuneRange>>, v = vector::<RuneRange, allocator<RuneRange>>::new());
        v.reserve(self.ranges.size().wrapping_add(1));
        // In negation, first range begins at 0, unless
        // the current class begins at 0.
        let it = self.begin();
        if eq_tree_const_iterator(it, self.end()) {
            v.push_back_move(RuneRange::with_lo(0, RUNEMAX as i32));
        } else {
            let mut nextlo: i32 = 0;
            if it.lo == 0 {
                nextlo = it.hi.wrapping_add(1);
                it.inc();
            }
            while ne_tree_const_iterator(it, self.end()) {
                v.push_back_move(RuneRange::with_lo(nextlo, it.lo.wrapping_sub(1)));
                nextlo = it.hi.wrapping_add(1);
                it.inc();
            }
            if nextlo <= RUNEMAX as i32 {
                v.push_back_move(RuneRange::with_lo(nextlo, RUNEMAX as i32));
            }
        }
        self.ranges.clear::<__tree_node_2<RuneRange>>();
        let mut i: usize = 0;
        while i < v.size() {
            self.ranges.insert_copy(v.index_mut(i));
            i += 1;
        }
        self.m().upper = Self::ALPHA_MASK & !self.upper;
        self.m().lower = Self::ALPHA_MASK & !self.lower;
        self.m().nrunes = (RUNEMAX as i32 + 1).wrapping_sub(self.nrunes);
    }
}

impl CharClass {
    // Character class is a sorted list of ranges.
    // The ranges are allocated in the same block as the header,
    // necessitating a special allocator and Delete method.

    pub unsafe fn make(maxranges: usize) -> Ptr<Self> {
        let data = rt::operator_new_array(rt::array_size::<u8>(
            size_of::<Self>().wrapping_add(maxranges.wrapping_mul(size_of::<RuneRange>())),
            0,
        ))
        .cast::<u8>();
        let cc = data.cast::<Self>();
        cc.m().ranges = data.add(size_of::<Self>()).cast();
        cc.m().nranges = 0;
        cc.m().folds_ascii = false;
        cc.m().nrunes = 0;
        cc
    }

    pub unsafe fn delete(&self) {
        let data = self.p().cast::<u8>();
        if !data.is_null() {
            rt::operator_delete_array(data.cast::<rt::c_void>());
        }
    }

    pub unsafe fn negate(&self) -> Ptr<Self> {
        let cc = Self::make(self.nranges.wrapping_add(1) as usize);
        cc.m().folds_ascii = self.folds_ascii;
        cc.m().nrunes = (RUNEMAX as i32 + 1).wrapping_sub(self.nrunes);
        let mut n: i32 = 0;
        let mut nextlo: i32 = 0;
        let mut it = self.begin();
        while it != self.end() {
            if it.lo == nextlo {
                nextlo = it.hi.wrapping_add(1);
            } else {
                *cc.ranges.offset(n as isize).m() = RuneRange::with_lo(nextlo, it.lo.wrapping_sub(1));
                n = n.wrapping_add(1);
                nextlo = it.hi.wrapping_add(1);
            }
            it = it.add(1);
        }
        if nextlo <= RUNEMAX as i32 {
            *cc.ranges.offset(n as isize).m() = RuneRange::with_lo(nextlo, RUNEMAX as i32);
            n = n.wrapping_add(1);
        }
        cc.m().nranges = n;
        cc
    }

    pub unsafe fn contains(&self, r: i32) -> bool {
        let mut rr = self.ranges;
        let mut n = self.nranges;
        while n > 0 {
            let m = n / 2;
            if rr.offset(m as isize).hi < r {
                rr = rr.offset((m + 1) as isize);
                n = n.wrapping_sub(m + 1);
            } else if r < rr.offset(m as isize).lo {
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
    pub unsafe fn get_char_class(&self) -> Ptr<CharClass> {
        let cc = CharClass::make(self.ranges.size());
        let mut n: i32 = 0;
        let it = self.begin();
        while ne_tree_const_iterator(it, self.end()) {
            *cc.ranges.offset(n as isize).m() = *it.deref();
            n = n.wrapping_add(1);
            it.inc();
        }
        cc.m().nranges = n;
        cc.m().nrunes = self.nrunes;
        cc.m().folds_ascii = self.folds_ascii();
        cc
    }
}

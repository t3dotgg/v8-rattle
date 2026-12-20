// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/parse.cc

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{construct_with_file_and_severity, shl};
use crate::include::v8_profiler::New;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::ascii::{ascii_isalnum, ascii_isdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::TreeConstIteratorRuneRange;
use crate::lib::vector::{VectorFrame, VectorSplice};
use crate::src::base::address_region;
use crate::third_party::re2::src::re2::perl_groups::{NUM_PERL_GROUPS, NUM_POSIX_GROUPS, PERL_GROUPS, POSIX_GROUPS};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, CharClassBuilder, MAX_REGEXP_OP, ParseFlags, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR,
    REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT, REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH,
    REGEXP_END_LINE, REGEXP_END_TEXT, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY,
    REGEXP_PLUS, REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, RegexpOp, RegexpStatus,
    RegexpStatusCode, RuneRange, bitand, bitnot, bitor, bitxor,
};
use crate::third_party::re2::src::re2::unicode_casefold::{
    CaseFold, EVEN_ODD, EVEN_ODD_SKIP, NUM_UNICODE_CASEFOLD, ODD_EVEN, ODD_EVEN_SKIP, UNICODE_CASEFOLD,
};
use crate::third_party::re2::src::re2::unicode_groups::{NUM_UNICODE_GROUPS, UGroup, UNICODE_GROUPS, URange16, URange32};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::{chartorune, fullrune, runetochar};
use crate::third_party::re2::src::util::utf::{RUNEERROR, RUNEMAX, RUNESELF, UT_FMAX};

// Regular expression parser.

// The parser is a simple precedence-based parser with a
// manual stack.  The parsing work is done by the methods
// of the ParseState class.  The Regexp::Parse function is
// essentially just a lexer that calls the ParseState method
// for each token.

// The parser recognizes POSIX extended regular expressions
// excluding backreferences, collating elements, and collating
// classes.  It also allows the empty string as a regular expression
// and recognizes the Perl escape sequences \d, \s, \w, \D, \S, and \W.
// See regexp.h for rationale.

/// Controls the maximum repeat count permitted by the parser.
pub static MAXIMUM_REPEAT_COUNT: rt::Global<i32> = rt::Global::new(1000);

impl Regexp {
    /// Controls the maximum repeat count permitted by the parser.
    /// FOR FUZZING ONLY.
    pub unsafe fn fuzzing_only_set_maximum_repeat_count(i: i32) { *MAXIMUM_REPEAT_COUNT.p() = i; }
}

// Regular expression parse state.
// The list of parsed regexps so far is maintained as a vector of
// Regexp pointers called the stack.  Left parenthesis and vertical
// bar markers are also placed on the stack, as Regexps with
// non-standard opcodes.
// Scanning a left parenthesis causes the parser to push a left parenthesis
// marker on the stack.
// Scanning a vertical bar causes the parser to pop the stack until it finds a
// vertical bar or left parenthesis marker (not popping the marker),
// concatenate all the popped results, and push them back on
// the stack (do_concatenation).
// Scanning a right parenthesis causes the parser to act as though it
// has seen a vertical bar, which then leaves the top of the stack in the
// form LeftParen regexp VerticalBar regexp VerticalBar ... regexp VerticalBar.
// The parser pops all this off the stack and creates an alternation of the
// regexps (do_alternation).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseState {
    pub flags: ParseFlags,
    pub whole_regexp: basic_string_view<i8, CharTraitsI8>,
    pub status: *mut RegexpStatus,
    pub stacktop: *mut Regexp,
    /// number of capturing parens seen
    pub ncap: i32,
    /// maximum char value for this encoding
    pub rune_max: i32,
}

impl ParseState {
    #[inline]
    pub unsafe fn flags(this: *mut Self) -> ParseFlags { (*this).flags }

    #[inline]
    pub unsafe fn rune_max(this: *mut Self) -> i32 { (*this).rune_max }
}

impl rt::Destroy for ParseState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseState) { ParseState::destroy(this) }
}

/// Pseudo-operators - only on parse stack.
pub const LEFT_PAREN: RegexpOp = MAX_REGEXP_OP.wrapping_add(1);

pub const VERTICAL_BAR: RegexpOp = MAX_REGEXP_OP.wrapping_add(2);

impl ParseState {
    pub unsafe fn construct(
        this: *mut Self,
        flags: ParseFlags,
        whole_regexp: basic_string_view<i8, CharTraitsI8>,
        status: *mut RegexpStatus,
    ) {
        (*this).flags = flags;
        (*this).whole_regexp = whole_regexp;
        (*this).status = status;
        (*this).stacktop = std::ptr::null_mut::<Regexp>();
        (*this).ncap = 0;
        if bitand((*this).flags, Regexp::LATIN1) != 0 {
            (*this).rune_max = 0xFF;
        } else {
            (*this).rune_max = RUNEMAX as i32;
        }
    }

    /// Cleans up by freeing all the regexps on the stack.
    pub unsafe fn destroy(this: *mut Self) {
        let mut next = std::ptr::null_mut::<Regexp>();
        let mut re = (*this).stacktop;
        while !re.is_null() {
            next = (*re).down;
            (*re).down = std::ptr::null_mut::<Regexp>();
            if Regexp::op(re) == LEFT_PAREN {
                let p = *(*re).name_value();
                if !p.is_null() {
                    <basic_string<i8>>::destroy(p);
                    rt::operator_delete(p as *mut rt::c_void);
                }
            }
            Regexp::decref(re);
            re = next;
        }
    }

    /// Finishes the regexp if necessary, preparing it for use
    /// in a more complicated expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    /// Finishes the regexp if necessary, preparing it for use in
    /// a more complex expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    pub unsafe fn finish_regexp(this: *mut Self, re: *mut Regexp) -> *mut Regexp {
        if re.is_null() {
            return std::ptr::null_mut::<Regexp>();
        }
        (*re).down = std::ptr::null_mut::<Regexp>();
        if (*re).op as i32 == REGEXP_CHAR_CLASS as i32 && !(*re).ccb.is_null() {
            let ccb = (*re).ccb;
            (*re).ccb = std::ptr::null_mut::<CharClassBuilder>();
            (*re).cc = CharClassBuilder::get_char_class(ccb);
            if !ccb.is_null() {
                CharClassBuilder::destroy(ccb);
                rt::operator_delete(ccb as *mut rt::c_void);
            }
        }
        re
    }

    // Parse methods.  All public methods return a bool saying
    // whether parsing should continue.  If a method returns
    // false, it has set fields in *status, and the parser
    // should return NULL.

    /// Pushes the given regular expression onto the stack.
    /// Could check for too much memory used here.
    pub unsafe fn push_regexp(this: *mut Self, mut re: *mut Regexp) -> bool {
        Self::maybe_concat_string(this, -1, Regexp::NO_PARSE_FLAGS);
        // Special case: a character class of one character is just
        // a literal.  This is a common idiom for escaping
        // single characters (e.g., [.] instead of \.), and some
        // analysis does better with fewer character classes.
        // Similarly, [Aa] can be rewritten as a literal A with ASCII case folding.
        if (*re).op as i32 == REGEXP_CHAR_CLASS as i32 && !(*re).ccb.is_null() {
            CharClassBuilder::remove_above((*re).ccb, (*this).rune_max);
            if CharClassBuilder::size((*re).ccb) == 1 {
                let r = (*TreeConstIteratorRuneRange::arrow(&CharClassBuilder::begin((*re).ccb))).lo;
                Regexp::decref(re);
                let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(p, REGEXP_LITERAL, (*this).flags);
                re = p;
                *(*re).rune_value() = r;
            } else if CharClassBuilder::size((*re).ccb) == 2 {
                let r = (*TreeConstIteratorRuneRange::arrow(&CharClassBuilder::begin((*re).ccb))).lo;
                if b'A' as i32 <= r
                    && r <= b'Z' as i32
                    && CharClassBuilder::contains((*re).ccb, r + b'a' as i32 - b'A' as i32)
                {
                    Regexp::decref(re);
                    let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                    Regexp::construct(p, REGEXP_LITERAL, bitor((*this).flags, Regexp::FOLD_CASE));
                    re = p;
                    *(*re).rune_value() = r + b'a' as i32 - b'A' as i32;
                }
            }
        }
        if !Self::is_marker(this, Regexp::op(re)) {
            (*re).simple = Regexp::compute_simple(re) as u8;
        }
        (*re).down = (*this).stacktop;
        (*this).stacktop = re;
        true
    }
}

/// Returns the CaseFold* in the tables that contains rune.
/// If rune is not in the tables, returns the first CaseFold* after rune.
/// If rune is larger than any value in the tables, returns NULL.
/// Searches the case folding tables and returns the CaseFold* that contains r.
/// If there isn't one, returns the CaseFold* with smallest f->lo bigger than r.
/// If there isn't one, returns NULL.
pub unsafe fn lookup_case_fold(mut f: *const CaseFold, mut n: i32, r: i32) -> *const CaseFold {
    let ef = f.offset(n as isize);
    // Binary search for entry containing r.
    while n > 0 {
        let m = n / 2;
        if (*f.offset(m as isize)).lo <= r && r <= (*f.offset(m as isize)).hi {
            return f.offset(m as isize);
        }
        if r < (*f.offset(m as isize)).lo {
            n = m;
        } else {
            f = f.offset((m + 1) as isize);
            n = n.wrapping_sub(m + 1);
        }
    }
    // There is no entry that contains r, but f points
    // where it would have been.  Unless f points at
    // the end of the array, it points at the next entry
    // after r.
    if f < ef {
        return f;
    }
    // No entry contains r; no entry contains runes > r.
    std::ptr::null::<CaseFold>()
}

/// Returns the result of applying the fold f to the rune r.
pub unsafe fn apply_fold(f: *const CaseFold, r: i32) -> i32 {
    match (*f).delta {
        // even <-> odd but only applies to every other
        // even <-> odd
        EVEN_ODD_SKIP | EVEN_ODD => {
            if (*f).delta == EVEN_ODD_SKIP {
                if r.wrapping_sub((*f).lo) % 2 != 0 {
                    return r;
                }
            }
            if r % 2 == 0 {
                return r.wrapping_add(1);
            }
            r.wrapping_sub(1)
        }
        // odd <-> even but only applies to every other
        // odd <-> even
        ODD_EVEN_SKIP | ODD_EVEN => {
            if (*f).delta == ODD_EVEN_SKIP {
                if r.wrapping_sub((*f).lo) % 2 != 0 {
                    return r;
                }
            }
            if r % 2 == 1 {
                return r.wrapping_add(1);
            }
            r.wrapping_sub(1)
        }
        _ => r.wrapping_add((*f).delta),
    }
}

/// Returns the next Rune in r's folding cycle (see unicode_casefold.h).
/// Examples:
///   cycle_fold_rune('A') = 'a'
///   cycle_fold_rune('a') = 'A'
///
///   cycle_fold_rune('K') = 'k'
///   cycle_fold_rune('k') = 0x212A (Kelvin)
///   cycle_fold_rune(0x212A) = 'K'
///
///   cycle_fold_rune('?') = '?'
pub unsafe fn cycle_fold_rune(r: i32) -> i32 {
    let f = lookup_case_fold(UNICODE_CASEFOLD.p() as *const CaseFold, *NUM_UNICODE_CASEFOLD.p(), r);
    if f.is_null() || r < (*f).lo {
        return r;
    }
    apply_fold(f, r)
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
pub unsafe fn add_folded_range_latin1(cc: *mut CharClassBuilder, mut lo: i32, hi: i32) {
    while lo <= hi {
        CharClassBuilder::add_range(cc, lo, lo);
        if b'A' as i32 <= lo && lo <= b'Z' as i32 {
            CharClassBuilder::add_range(cc, lo - b'A' as i32 + b'a' as i32, lo - b'A' as i32 + b'a' as i32);
        }
        if b'a' as i32 <= lo && lo <= b'z' as i32 {
            CharClassBuilder::add_range(cc, lo - b'a' as i32 + b'A' as i32, lo - b'a' as i32 + b'A' as i32);
        }
        lo = lo.wrapping_add(1);
    }
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
/// If lo-hi is already in the class, assume that the fold-equivalent
/// chars are there too, so there's no work to do.
pub unsafe fn add_folded_range(cc: *mut CharClassBuilder, mut lo: i32, hi: i32, depth: i32) {
    // add_folded_range calls itself recursively for each rune in the fold cycle.
    // Most folding cycles are small: there aren't any bigger than four in the
    // current Unicode tables.  make_unicode_casefold.py checks that
    // the cycles are not too long, and we double-check here using depth.
    if depth > 10 {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                363,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<34>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"AddFoldedRange recurses too much.\0"),
            ));
        }
        return;
    }
    // lo-hi was already there? we're done
    if !CharClassBuilder::add_range(cc, lo, hi) {
        return;
    }
    while lo <= hi {
        let f = lookup_case_fold(UNICODE_CASEFOLD.p() as *const CaseFold, *NUM_UNICODE_CASEFOLD.p(), lo);
        // lo has no fold, nor does anything above lo
        if f.is_null() {
            break;
        }
        if lo < (*f).lo {
            // lo has no fold; next rune with a fold is f->lo
            lo = (*f).lo;
            continue;
        }
        // Add in the result of folding the range lo - f->hi
        // and that range's fold, recursively.
        let mut lo1 = lo;
        let mut hi1 = hi.min((*f).hi);
        match (*f).delta {
            EVEN_ODD => {
                if lo1 % 2 == 1 {
                    lo1 = lo1.wrapping_sub(1);
                }
                if hi1 % 2 == 0 {
                    hi1 = hi1.wrapping_add(1);
                }
            }
            ODD_EVEN => {
                if lo1 % 2 == 0 {
                    lo1 = lo1.wrapping_sub(1);
                }
                if hi1 % 2 == 1 {
                    hi1 = hi1.wrapping_add(1);
                }
            }
            _ => {
                lo1 = lo1.wrapping_add((*f).delta);
                hi1 = hi1.wrapping_add((*f).delta);
            }
        }
        add_folded_range(cc, lo1, hi1, depth + 1);
        // Pick up where this fold left off.
        lo = (*f).hi.wrapping_add(1);
    }
}

impl ParseState {
    /// Pushes the literal rune r onto the stack.
    pub unsafe fn push_literal(this: *mut Self, mut r: i32) -> bool {
        // Do case folding if needed.
        if bitand((*this).flags, Regexp::FOLD_CASE) != 0 {
            if bitand((*this).flags, Regexp::LATIN1) != 0
                && ((b'A' as i32 <= r && r <= b'Z' as i32) || (b'a' as i32 <= r && r <= b'z' as i32))
            {
                let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(re, REGEXP_CHAR_CLASS, bitand((*this).flags, bitnot(Regexp::FOLD_CASE)));
                let p = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                CharClassBuilder::construct(p);
                (*re).ccb = p;
                add_folded_range_latin1((*re).ccb, r, r);
                return Self::push_regexp(this, re);
            }
            if bitand((*this).flags, Regexp::LATIN1) == 0 && cycle_fold_rune(r) != r {
                let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(re, REGEXP_CHAR_CLASS, bitand((*this).flags, bitnot(Regexp::FOLD_CASE)));
                let p = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                CharClassBuilder::construct(p);
                (*re).ccb = p;
                let r1 = r;
                loop {
                    if bitand((*this).flags, Regexp::NEVER_NL) == 0 || r != b'\n' as i32 {
                        CharClassBuilder::add_range((*re).ccb, r, r);
                    }
                    r = cycle_fold_rune(r);
                    if r == r1 {
                        break;
                    }
                }
                return Self::push_regexp(this, re);
            }
        }
        // Exclude newline if applicable.
        if bitand((*this).flags, Regexp::NEVER_NL) != 0 && r == b'\n' as i32 {
            let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(p, REGEXP_NO_MATCH, (*this).flags);
            return Self::push_regexp(this, p);
        }
        // No fancy stuff worked.  Ordinary literal.
        if Self::maybe_concat_string(this, r, (*this).flags) {
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, REGEXP_LITERAL, (*this).flags);
        *(*re).rune_value() = r;
        Self::push_regexp(this, re)
    }

    /// Pushes a ^ onto the stack.
    pub unsafe fn push_caret(this: *mut Self) -> bool {
        if bitand((*this).flags, Regexp::ONE_LINE) != 0 {
            return Self::push_simple_op(this, REGEXP_BEGIN_TEXT);
        }
        Self::push_simple_op(this, REGEXP_BEGIN_LINE)
    }

    /// Pushes a \b (word == true) or \B (word == false) onto the stack.
    /// Pushes a \b or \B onto the stack.
    pub unsafe fn push_word_boundary(this: *mut Self, word: bool) -> bool {
        if word {
            return Self::push_simple_op(this, REGEXP_WORD_BOUNDARY);
        }
        Self::push_simple_op(this, REGEXP_NO_WORD_BOUNDARY)
    }

    /// Pushes a $ onto the stack.
    pub unsafe fn push_dollar(this: *mut Self) -> bool {
        if bitand((*this).flags, Regexp::ONE_LINE) != 0 {
            // Clumsy marker so that mimics_pcre() can tell whether
            // this REGEXP_END_TEXT was a $ and not a \z.
            let oflags = (*this).flags;
            (*this).flags = bitor((*this).flags, Regexp::WAS_DOLLAR);
            let ret_ = Self::push_simple_op(this, REGEXP_END_TEXT);
            (*this).flags = oflags;
            return ret_;
        }
        Self::push_simple_op(this, REGEXP_END_LINE)
    }

    /// Pushes a . onto the stack
    /// Pushes a . onto the stack.
    pub unsafe fn push_dot(this: *mut Self) -> bool {
        if bitand((*this).flags, Regexp::DOT_NL) != 0 && bitand((*this).flags, Regexp::NEVER_NL) == 0 {
            return Self::push_simple_op(this, REGEXP_ANY_CHAR);
        }
        // Rewrite . into [^\n]
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, REGEXP_CHAR_CLASS, bitand((*this).flags, bitnot(Regexp::FOLD_CASE)));
        let p = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
        CharClassBuilder::construct(p);
        (*re).ccb = p;
        CharClassBuilder::add_range((*re).ccb, 0, b'\n' as i32 - 1);
        CharClassBuilder::add_range((*re).ccb, b'\n' as i32 + 1, (*this).rune_max);
        Self::push_regexp(this, re)
    }

    /// Pushes a regexp with the given op (and no args) onto the stack.
    pub unsafe fn push_simple_op(this: *mut Self, op: RegexpOp) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, op, (*this).flags);
        Self::push_regexp(this, re)
    }

    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// s is the name of the operator, for use in error messages.
    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// The char c is the name of the operator, for use in error messages.
    pub unsafe fn push_repeat_op(
        this: *mut Self,
        op: RegexpOp,
        s: basic_string_view<i8, CharTraitsI8>,
        nongreedy: bool,
    ) -> bool {
        if (*this).stacktop.is_null() || Self::is_marker(this, Regexp::op((*this).stacktop)) {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpRepeatArgument);
            RegexpStatus::set_error_arg((*this).status, s);
            return false;
        }
        let mut fl = (*this).flags;
        if nongreedy {
            fl = bitxor(fl, Regexp::NON_GREEDY);
        }
        // Squash **, ++ and ??. Regexp::star() et al. handle this too, but
        // they're mostly for use during simplification, not during parsing.
        if op == Regexp::op((*this).stacktop) && fl == Regexp::parse_flags((*this).stacktop) {
            return true;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is a repeat, we just have to check that stacktop->op() is too,
        // then adjust stacktop.
        if (Regexp::op((*this).stacktop) == REGEXP_STAR
            || Regexp::op((*this).stacktop) == REGEXP_PLUS
            || Regexp::op((*this).stacktop) == REGEXP_QUEST)
            && fl == Regexp::parse_flags((*this).stacktop)
        {
            (*(*this).stacktop).op = REGEXP_STAR as u8;
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, op, fl);
        Regexp::alloc_sub(re, 1);
        (*re).down = (*(*this).stacktop).down;
        *Regexp::sub(re).add(0) = Self::finish_regexp(this, (*this).stacktop);
        (*re).simple = Regexp::compute_simple(re) as u8;
        (*this).stacktop = re;
        true
    }
}

/// RepetitionWalker reports whether the repetition regexp is valid.
/// Valid means that the combination of the top-level repetition
/// and any inner repetitions does not exceed n copies of the
/// innermost thing.
/// This rewalks the regexp tree and is called for every repetition,
/// so we have to worry about inducing quadratic behavior in the parser.
/// We avoid this by only using RepetitionWalker when min or max >= 2.
/// In that case the depth of any >= 2 nesting can only get to 9 without
/// triggering a parse error, so each subtree can only be rewalked 9 times.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepetitionWalker {
    pub base: RegexpWalker<i32>,
}

impl RepetitionWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegexpWalker::<i32>::destroy(this as *mut RegexpWalker<i32>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>) };
        RegexpWalker::<i32>::construct(&raw mut this as *mut RegexpWalker<i32>);
        this.base.vptr = &raw const REPETITION_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepetitionWalkerVtable {
    pub destroy: unsafe fn(*mut RepetitionWalker),
    pub delete: unsafe fn(*mut RepetitionWalker),
    pub pre_visit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub post_visit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub copy: unsafe fn(*mut RepetitionWalker, i32) -> i32,
    pub short_visit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for RepetitionWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepetitionWalker) { RepetitionWalker::destroy(this) }
}

pub static REPETITION_WALKER_VTABLE: rt::Const<(rt::VTable<RepetitionWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepetitionWalkerVtable {
        destroy: RepetitionWalker::destroy,
        delete: |p0| unsafe {
            RepetitionWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: RepetitionWalker::pre_visit,
        post_visit: RepetitionWalker::post_visit,
        copy: |p0, p1| unsafe { RegexpWalker::<i32>::copy(p0 as *mut RegexpWalker<i32>, p1) },
        short_visit: RepetitionWalker::short_visit,
    },
},));

impl RepetitionWalker {
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 {
        let mut arg = parent_arg;
        if Regexp::op(re) == REGEXP_REPEAT {
            let mut m = Regexp::max(re);
            if m < 0 {
                m = Regexp::min(re);
            }
            if m > 0 {
                arg /= m;
            }
        }
        arg
    }

    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: i32,
        pre_arg: i32,
        child_args: *mut i32,
        nchild_args: i32,
    ) -> i32 {
        let mut arg = pre_arg;
        for i in 0..nchild_args {
            if *child_args.offset(i as isize) < arg {
                arg = *child_args.offset(i as isize);
            }
        }
        arg
    }

    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, parent_arg: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                582,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<36>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"RepetitionWalker::ShortVisit called\0"),
            ));
        }
        0
    }
}

impl ParseState {
    /// Pushes a repetition regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    pub unsafe fn push_repetition(
        this: *mut Self,
        min: i32,
        max: i32,
        s: basic_string_view<i8, CharTraitsI8>,
        nongreedy: bool,
    ) -> bool {
        if (max != -1 && max < min) || min > *MAXIMUM_REPEAT_COUNT.p() || max > *MAXIMUM_REPEAT_COUNT.p() {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpRepeatSize);
            RegexpStatus::set_error_arg((*this).status, s);
            return false;
        }
        if (*this).stacktop.is_null() || Self::is_marker(this, Regexp::op((*this).stacktop)) {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpRepeatArgument);
            RegexpStatus::set_error_arg((*this).status, s);
            return false;
        }
        let mut fl = (*this).flags;
        if nongreedy {
            fl = bitxor(fl, Regexp::NON_GREEDY);
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, REGEXP_REPEAT, fl);
        *(*re).min_value() = min;
        *(*re).max_value() = max;
        Regexp::alloc_sub(re, 1);
        (*re).down = (*(*this).stacktop).down;
        *Regexp::sub(re).add(0) = Self::finish_regexp(this, (*this).stacktop);
        (*re).simple = Regexp::compute_simple(re) as u8;
        (*this).stacktop = re;
        if min >= 2 || max >= 2 {
            rt::scoped!(RepetitionWalker, w = RepetitionWalker::new());
            if RegexpWalker::<i32>::walk(&raw mut w.base, (*this).stacktop, *MAXIMUM_REPEAT_COUNT.p()) == 0 {
                RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpRepeatSize);
                RegexpStatus::set_error_arg((*this).status, s);
                return false;
            }
        }
        true
    }

    /// Checks whether a particular regexp op is a marker.
    pub unsafe fn is_marker(this: *mut Self, op: RegexpOp) -> bool { op as i32 >= LEFT_PAREN as i32 }

    /// Processes a left parenthesis in the input.
    /// Pushes a marker onto the stack.
    pub unsafe fn do_left_paren(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, LEFT_PAREN, (*this).flags);
        (*this).ncap = (*this).ncap.wrapping_add(1);
        *(*re).cap_value() = (*this).ncap;
        if !name.data().is_null() {
            let p = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_t(p, name, rt::zeroed!(allocator<i8>));
            *(*re).name_value() = p;
        }
        Self::push_regexp(this, re)
    }

    /// Pushes a non-capturing marker onto the stack.
    pub unsafe fn do_left_paren_no_capture(this: *mut Self) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, LEFT_PAREN, (*this).flags);
        *(*re).cap_value() = -1;
        Self::push_regexp(this, re)
    }

    /// Processes a vertical bar in the input.
    pub unsafe fn do_vertical_bar(this: *mut Self) -> bool {
        Self::maybe_concat_string(this, -1, Regexp::NO_PARSE_FLAGS);
        Self::do_concatenation(this);
        // Below the vertical bar is a list to alternate.
        // Above the vertical bar is a list to concatenate.
        // We just did the concatenation, so either swap
        // the result below the vertical bar or push a new
        // vertical bar on the stack.
        let mut r2 = std::ptr::null_mut::<Regexp>();
        let r1 = (*this).stacktop;
        if !r1.is_null()
            && !({
                r2 = (*r1).down;
                r2
            })
            .is_null()
            && Regexp::op(r2) == VERTICAL_BAR
        {
            let r3 = (*r2).down;
            if !r3.is_null() && (Regexp::op(r1) == REGEXP_ANY_CHAR || Regexp::op(r3) == REGEXP_ANY_CHAR) {
                // AnyChar is above or below the vertical bar. Let it subsume
                // the other when the other is Literal, CharClass or AnyChar.
                if Regexp::op(r3) == REGEXP_ANY_CHAR
                    && (Regexp::op(r1) == REGEXP_LITERAL
                        || Regexp::op(r1) == REGEXP_CHAR_CLASS
                        || Regexp::op(r1) == REGEXP_ANY_CHAR)
                {
                    // Discard r1.
                    (*this).stacktop = r2;
                    Regexp::decref(r1);
                    return true;
                }
                if Regexp::op(r1) == REGEXP_ANY_CHAR
                    && (Regexp::op(r3) == REGEXP_LITERAL
                        || Regexp::op(r3) == REGEXP_CHAR_CLASS
                        || Regexp::op(r3) == REGEXP_ANY_CHAR)
                {
                    // Rearrange the stack and discard r3.
                    (*r1).down = (*r3).down;
                    (*r2).down = r1;
                    (*this).stacktop = r2;
                    Regexp::decref(r3);
                    return true;
                }
            }
            // Swap r1 below vertical bar (r2).
            (*r1).down = (*r2).down;
            (*r2).down = r1;
            (*this).stacktop = r2;
            return true;
        }
        Self::push_simple_op(this, VERTICAL_BAR)
    }

    /// Processes a right parenthesis in the input.
    pub unsafe fn do_right_paren(this: *mut Self) -> bool {
        // Finish the current concatenation and alternation.
        Self::do_alternation(this);
        // The stack should be: LeftParen regexp
        // Remove the LeftParen, leaving the regexp,
        // parenthesized.
        let mut r2 = std::ptr::null_mut::<Regexp>();
        let r1 = (*this).stacktop;
        if r1.is_null()
            || ({
                r2 = (*r1).down;
                r2
            })
            .is_null()
            || Regexp::op(r2) != LEFT_PAREN
        {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpUnexpectedParen);
            RegexpStatus::set_error_arg((*this).status, (*this).whole_regexp);
            return false;
        }
        // Pop off r1, r2.  Will Decref or reuse below.
        (*this).stacktop = (*r2).down;
        // Restore flags from when paren opened.
        let mut re = r2;
        (*this).flags = Regexp::parse_flags(re);
        // Rewrite LeftParen as capture if needed.
        if *(*re).cap_value() > 0 {
            (*re).op = REGEXP_CAPTURE as u8;
            // re->cap is already set
            Regexp::alloc_sub(re, 1);
            *Regexp::sub(re).add(0) = Self::finish_regexp(this, r1);
            (*re).simple = Regexp::compute_simple(re) as u8;
        } else {
            Regexp::decref(re);
            re = r1;
        }
        Self::push_regexp(this, re)
    }

    /// Processes the end of input, returning the final regexp.
    pub unsafe fn do_finish(this: *mut Self) -> *mut Regexp {
        Self::do_alternation(this);
        let re = (*this).stacktop;
        if !re.is_null() && !(*re).down.is_null() {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpMissingParen);
            RegexpStatus::set_error_arg((*this).status, (*this).whole_regexp);
            return std::ptr::null_mut::<Regexp>();
        }
        (*this).stacktop = std::ptr::null_mut::<Regexp>();
        Self::finish_regexp(this, re)
    }
}

impl Regexp {
    /// Returns the leading regexp in re's top-level concatenation.
    /// The returned Regexp* points at re or a sub-expression of re,
    /// so it must not be used after the caller calls re->decref().
    /// Returns the leading regexp that re starts with.
    /// The returned Regexp* points into a piece of re,
    /// so it must not be used after the caller calls re->decref().
    pub unsafe fn leading_regexp(re: *mut Self) -> *mut Self {
        if Self::op(re) == REGEXP_EMPTY_MATCH {
            return std::ptr::null_mut::<Self>();
        }
        if Self::op(re) == REGEXP_CONCAT && Self::nsub(re) >= 2 {
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == REGEXP_EMPTY_MATCH {
                return std::ptr::null_mut::<Self>();
            }
            return *sub.add(0);
        }
        re
    }

    /// Removes leading_regexp(re) from re and returns the remainder.
    /// Might edit re in place.
    /// Removes leading_regexp(re) from re and returns what's left.
    /// Consumes the reference to re and may edit it in place.
    /// If caller wants to hold on to leading_regexp(re),
    /// must have already Incref'ed it.
    pub unsafe fn remove_leading_regexp(re: *mut Self) -> *mut Self {
        if Self::op(re) == REGEXP_EMPTY_MATCH {
            return re;
        }
        if Self::op(re) == REGEXP_CONCAT && Self::nsub(re) >= 2 {
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == REGEXP_EMPTY_MATCH {
                return re;
            }
            Self::decref(*sub.add(0));
            *sub.add(0) = std::ptr::null_mut::<Self>();
            if Self::nsub(re) == 2 {
                // Collapse concatenation to single regexp.
                let nre = *sub.add(1);
                *sub.add(1) = std::ptr::null_mut::<Self>();
                Self::decref(re);
                return nre;
            }
            // 3 or more -> 2 or more.
            (*re).nsub = (*re).nsub.wrapping_sub(1);
            rt::memmove(
                sub as *mut rt::c_void,
                sub.add(1) as *const rt::c_void,
                (*re).nsub as usize * size_of::<*mut Self>(),
            );
            return re;
        }
        let pf = Self::parse_flags(re);
        Self::decref(re);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, REGEXP_EMPTY_MATCH, pf);
        p
    }

    /// Returns the leading string that re starts with.
    /// The returned Rune* points into a piece of re,
    /// so it must not be used after the caller calls re->decref().
    pub unsafe fn leading_string(mut re: *mut Self, nrune: *mut i32, flags: *mut ParseFlags) -> *mut i32 {
        while Self::op(re) == REGEXP_CONCAT && Self::nsub(re) > 0 {
            re = *Self::sub(re).add(0);
        }
        *flags = (*re).parse_flags as ParseFlags & bitor(Self::FOLD_CASE, Self::LATIN1);
        if Self::op(re) == REGEXP_LITERAL {
            *nrune = 1;
            return (*re).rune_value();
        }
        if Self::op(re) == REGEXP_LITERAL_STRING {
            *nrune = *(*re).nrunes_value();
            return *(*re).runes_value();
        }
        *nrune = 0;
        std::ptr::null_mut::<i32>()
    }

    /// Removes the first n leading runes from the beginning of re.
    /// Edits re in place.
    pub unsafe fn remove_leading_string(mut re: *mut Self, n: i32) {
        // Chase down concats to find first string.
        // For regexps generated by parser, nested concats are
        // flattened except when doing so would overflow the 16-bit
        // limit on the size of a concatenation, so we should never
        // see more than two here.
        let mut stk = rt::room!([*mut Self; 4]);
        let mut d: usize = 0;
        while Self::op(re) == REGEXP_CONCAT {
            if d < rt::len(&raw const stk) {
                let v = d;
                d += 1;
                *(&raw mut stk as *mut *mut Self).add(v) = re;
            }
            re = *Self::sub(re).add(0);
        }
        // Remove leading string from re.
        if Self::op(re) == REGEXP_LITERAL {
            *(*re).rune_value() = 0;
            (*re).op = REGEXP_EMPTY_MATCH as u8;
        } else if Self::op(re) == REGEXP_LITERAL_STRING {
            if n >= *(*re).nrunes_value() {
                let p = *(*re).runes_value();
                if !p.is_null() {
                    rt::operator_delete(p as *mut rt::c_void);
                }
                *(*re).runes_value() = std::ptr::null_mut::<i32>();
                *(*re).nrunes_value() = 0;
                (*re).op = REGEXP_EMPTY_MATCH as u8;
            } else if n == (*(*re).nrunes_value()).wrapping_sub(1) {
                let rune = *(*(*re).runes_value()).offset((*(*re).nrunes_value()).wrapping_sub(1) as isize);
                let p = *(*re).runes_value();
                if !p.is_null() {
                    rt::operator_delete(p as *mut rt::c_void);
                }
                *(*re).runes_value() = std::ptr::null_mut::<i32>();
                *(*re).nrunes_value() = 0;
                *(*re).rune_value() = rune;
                (*re).op = REGEXP_LITERAL as u8;
            } else {
                let p = (*re).nrunes_value();
                *p = (*p).wrapping_sub(n);
                rt::memmove(
                    *(*re).runes_value() as *mut rt::c_void,
                    (*(*re).runes_value()).offset(n as isize) as *const rt::c_void,
                    (*(*re).nrunes_value() as usize).wrapping_mul(size_of::<i32>()),
                );
            }
        }
        // If re is now empty, concatenations might simplify too.
        while d > 0 {
            d -= 1;
            re = *(&raw mut stk as *mut *mut Self).add(d);
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == REGEXP_EMPTY_MATCH {
                Self::decref(*sub.add(0));
                *sub.add(0) = std::ptr::null_mut::<Self>();
                // Delete first element of concat.
                match Self::nsub(re) {
                    0 | 1 => {
                        // Impossible.
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                870,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                LogMessage::shl_i8::<11>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Concat of \0"),
                                ),
                                Self::nsub(re),
                            ));
                        }
                        (*re).submany = std::ptr::null_mut::<*mut Self>();
                        (*re).op = REGEXP_EMPTY_MATCH as u8;
                    }
                    2 => {
                        // Replace re with sub[1].
                        let old = *sub.add(1);
                        *sub.add(1) = std::ptr::null_mut::<Self>();
                        Self::swap(re, old);
                        Self::decref(old);
                    }
                    _ => {
                        // Slide down.
                        (*re).nsub = (*re).nsub.wrapping_sub(1);
                        rt::memmove(
                            sub as *mut rt::c_void,
                            sub.add(1) as *const rt::c_void,
                            (*re).nsub as usize * size_of::<*mut Self>(),
                        );
                    }
                }
            }
        }
    }
}

/// In the context of factoring alternations, a Splice is: a factored prefix or
/// merged character class computed by one iteration of one round of factoring;
/// the span of subexpressions of the alternation to be "spliced" (i.e. removed
/// and replaced); and, for a factored prefix, the number of suffixes after any
/// factoring that might have subsequently been performed on them. For a merged
/// character class, there are no suffixes, of course, so the field is ignored.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Splice {
    pub prefix: *mut Regexp,
    pub sub: *mut *mut Regexp,
    pub nsub: i32,
    pub nsuffix: i32,
}

impl Splice {
    #[inline]
    pub unsafe fn new(prefix: *mut Regexp, sub: *mut *mut Regexp, nsub: i32) -> Self {
        Self { prefix, sub, nsub, nsuffix: -1 }
    }
}

impl New<*mut Regexp, *mut *mut Regexp, i32> for Splice {
    #[inline(always)]
    unsafe fn new(prefix: *mut Regexp, sub: *mut *mut Regexp, nsub: i32) -> Self { Splice::new(prefix, sub, nsub) }
}

/// Named so because it is used to implement an explicit stack, a Frame is: the
/// span of subexpressions of the alternation to be factored; the current round
/// of factoring; any Splices computed; and, for a factored prefix, an iterator
/// to the next Splice to be factored (i.e. in another Frame) because suffixes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub sub: *mut *mut Regexp,
    pub nsub: i32,
    pub round: i32,
    pub splices: VectorSplice,
    pub spliceidx: i32,
}

impl Frame {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            sub: (*p1).sub,
            nsub: (*p1).nsub,
            round: (*p1).round,
            splices: VectorSplice::new_move(&raw mut (*p1).splices),
            spliceidx: (*p1).spliceidx,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorSplice::destroy(&raw mut (*this).splices); }
}

impl modules_fuzztest::New<*mut Frame, false, (), (), (), false> for Frame {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Frame::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Frame {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Frame::destroy(this) }
}

impl Frame {
    #[inline]
    pub unsafe fn new(sub: *mut *mut Regexp, nsub: i32) -> Self {
        Self { sub, nsub, round: 0, splices: VectorSplice::new(), spliceidx: 0 }
    }
}

impl address_region::New<*mut *mut Regexp, i32> for Frame {
    #[inline(always)]
    unsafe fn new(sub: *mut *mut Regexp, nsub: i32) -> Self { Frame::new(sub, nsub) }
}

/// Bundled into a class for friend access to Regexp without needing to declare
/// (or define) Splice in regexp.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactorAlternationImpl {
    pub _empty: u8,
}

impl Regexp {
    /// Simplifies an alternation of literal strings by factoring out
    /// common prefixes.
    /// Factors common prefixes from alternation.
    /// For example,
    ///     ABC|ABD|AEF|BCX|BCY
    /// simplifies to
    ///     A(B(C|D)|EF)|BC(X|Y)
    /// and thence to
    ///     A(B[CD]|EF)|BC[XY]
    ///
    /// Rewrites sub to contain simplified list to alternate and returns
    /// the new length of sub.  Adjusts reference counts accordingly
    /// (incoming sub[i] decremented, outgoing sub[i] incremented).
    pub unsafe fn factor_alternation(mut sub: *mut *mut Self, mut nsub: i32, flags: ParseFlags) -> i32 {
        rt::scoped!(VectorFrame, stk = VectorFrame::new());
        VectorFrame::emplace_back_23::<*mut *mut Self, i32, *mut *mut Self, *mut i32>(
            &raw mut stk,
            &raw mut sub,
            &raw mut nsub,
        );
        loop {
            let mut sub = &raw mut (*VectorFrame::back(&raw mut stk)).sub;
            let mut nsub = &raw mut (*VectorFrame::back(&raw mut stk)).nsub;
            let round = &raw mut (*VectorFrame::back(&raw mut stk)).round;
            let splices = &raw mut (*VectorFrame::back(&raw mut stk)).splices;
            let spliceidx = &raw mut (*VectorFrame::back(&raw mut stk)).spliceidx;
            if VectorSplice::empty(splices) {
                // Advance to the next round of factoring. Note that this covers
                // the initialised state: when splices is empty and round is 0.
                *round = (*round).wrapping_add(1);
            } else if *spliceidx < VectorSplice::size(splices) as i32 {
                // We have at least one more Splice to factor. Recurse logically.
                VectorFrame::emplace_back_23::<*mut *mut Self, i32, *mut *mut Self, *mut i32>(
                    &raw mut stk,
                    &raw mut (*VectorSplice::index(splices, *spliceidx as usize)).sub,
                    &raw mut (*VectorSplice::index(splices, *spliceidx as usize)).nsub,
                );
                continue;
            } else {
                // We have no more Splices to factor. Apply them.
                let mut iter = VectorSplice::begin(splices);
                let mut out: i32 = 0;
                let mut i: i32 = 0;
                while i < *nsub {
                    // Copy until we reach where the next Splice begins.
                    while (*sub).offset(i as isize) < (*iter.arrow()).sub {
                        *(*sub).offset({
                            let v = out;
                            out = v.wrapping_add(1);
                            v
                        } as isize) = *(*sub).offset(i as isize);
                        i = i.wrapping_add(1);
                    }
                    match *round {
                        1 | 2 => {
                            // Assemble the Splice prefix and the suffixes.
                            let mut re = rt::room!([*mut Self; 2]);
                            re[0] = (*iter.arrow()).prefix;
                            re[1] = Self::alternate_no_factor((*iter.arrow()).sub, (*iter.arrow()).nsuffix, flags);
                            *(*sub).offset({
                                let v = out;
                                out = v.wrapping_add(1);
                                v
                            } as isize) = Self::concat(&raw mut re as *mut *mut Self, 2, flags);
                            i = i.wrapping_add((*iter.arrow()).nsub);
                        }
                        3 => {
                            // Just use the Splice prefix.
                            *(*sub).offset({
                                let v = out;
                                out = v.wrapping_add(1);
                                v
                            } as isize) = (*iter.arrow()).prefix;
                            i = i.wrapping_add((*iter.arrow()).nsub);
                        }
                        _ => {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                1000,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                                LogMessage::shl_i8::<16>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"unknown round: \0"),
                                ),
                                *round,
                            ));
                        }
                    }
                    // If we are done, copy until the end of sub.
                    let p = __wrap_iter::<*mut Splice>::inc_2(&raw mut iter) as *const __wrap_iter<*mut Splice>;
                    let a = VectorSplice::end(splices);
                    if eq_wrap_iter::<Splice>(*p, a) {
                        while i < *nsub {
                            *(*sub).offset({
                                let v = out;
                                out = v.wrapping_add(1);
                                v
                            } as isize) = *(*sub).offset(i as isize);
                            i += 1;
                        }
                    }
                }
                VectorSplice::clear(splices);
                *nsub = out;
                // Advance to the next round of factoring.
                *round = (*round).wrapping_add(1);
            }
            match *round {
                1 => {
                    FactorAlternationImpl::round1(*sub, *nsub, flags, splices);
                }
                2 => {
                    FactorAlternationImpl::round2(*sub, *nsub, flags, splices);
                }
                3 => {
                    FactorAlternationImpl::round3(*sub, *nsub, flags, splices);
                }
                4 => {
                    if VectorFrame::size(&raw const stk) == 1 {
                        // We are at the top of the stack. Just return.
                        return *nsub;
                    } else {
                        // Pop the stack and set the number of suffixes.
                        // (Note that references will be invalidated!)
                        let nsuffix = *nsub;
                        VectorFrame::pop_back_2(&raw mut stk);
                        (*VectorSplice::index(
                            &raw mut (*VectorFrame::back(&raw mut stk)).splices,
                            (*VectorFrame::back(&raw mut stk)).spliceidx as usize,
                        ))
                        .nsuffix = nsuffix;
                        let p = &raw mut (*VectorFrame::back(&raw mut stk)).spliceidx;
                        *p = (*p).wrapping_add(1);
                        continue;
                    }
                }
                _ => {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                        1039,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                        LogMessage::shl_i8::<16>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"unknown round: \0"),
                        ),
                        *round,
                    ));
                }
            }
            // Set spliceidx depending on whether we have Splices to factor.
            if VectorSplice::empty(splices) || *round == 3 {
                *spliceidx = VectorSplice::size(splices) as i32;
            } else {
                *spliceidx = 0;
            }
        }
    }
}

impl FactorAlternationImpl {
    pub unsafe fn round1(sub: *mut *mut Regexp, nsub: i32, flags: ParseFlags, splices: *mut VectorSplice) {
        // Round 1: Factor out common literal prefixes.
        let mut start: i32 = 0;
        let mut rune: *mut i32 = std::ptr::null_mut::<i32>();
        let mut nrune: i32 = 0;
        let mut runeflags = Regexp::NO_PARSE_FLAGS;
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // begin with rune[0:nrune].
                let mut rune_i: *mut i32 = std::ptr::null_mut::<i32>();
                let mut nrune_i: i32 = 0;
                let mut runeflags_i = Regexp::NO_PARSE_FLAGS;
                if i < nsub {
                    rune_i = Regexp::leading_string(*sub.offset(i as isize), &raw mut nrune_i, &raw mut runeflags_i);
                    if runeflags_i == runeflags {
                        let mut same: i32 = 0;
                        while same < nrune
                            && same < nrune_i
                            && *rune.offset(same as isize) == *rune_i.offset(same as isize)
                        {
                            same += 1;
                        }
                        if same > 0 {
                            // Matches at least one rune in current range.  Keep going around.
                            nrune = same;
                            break 'next;
                        }
                    }
                }
                // Found end of a run with common leading literal string:
                // sub[start:i] all begin with rune[0:nrune],
                // but sub[i] does not even begin with rune[0].
                if i == start {
                    // Nothing to do - first iteration.
                } else if i == start.wrapping_add(1) {
                    // Just one: don't bother factoring.
                } else {
                    let prefix = Regexp::literal_string(rune, nrune, runeflags);
                    for j in start..i {
                        Regexp::remove_leading_string(*sub.offset(j as isize), nrune);
                    }
                    VectorSplice::emplace_back_21::<*mut Regexp, *mut *mut Regexp, i32>(
                        splices,
                        prefix,
                        sub.offset(start as isize),
                        i.wrapping_sub(start),
                    );
                }
                // Prepare for next iteration (if there is one).
                if i < nsub {
                    start = i;
                    rune = rune_i;
                    nrune = nrune_i;
                    runeflags = runeflags_i;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn round2(sub: *mut *mut Regexp, nsub: i32, flags: ParseFlags, splices: *mut VectorSplice) {
        // Round 2: Factor out common simple prefixes,
        // just the first piece of each concatenation.
        // This will be good enough a lot of the time.
        //
        // Complex subexpressions (e.g. involving quantifiers)
        // are not safe to factor because that collapses their
        // distinct paths through the automaton, which affects
        // correctness in some cases.
        let mut start: i32 = 0;
        let mut first: *mut Regexp = std::ptr::null_mut::<Regexp>();
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // begin with first.
                let mut first_i: *mut Regexp = std::ptr::null_mut::<Regexp>();
                if i < nsub {
                    first_i = Regexp::leading_regexp(*sub.offset(i as isize));
                    // first must be an empty-width op
                    // OR a char class, any char or any byte
                    // OR a fixed repeat of a literal, char class, any char or any byte.
                    if !first.is_null()
                        && (Regexp::op(first) == REGEXP_BEGIN_LINE
                            || Regexp::op(first) == REGEXP_END_LINE
                            || Regexp::op(first) == REGEXP_WORD_BOUNDARY
                            || Regexp::op(first) == REGEXP_NO_WORD_BOUNDARY
                            || Regexp::op(first) == REGEXP_BEGIN_TEXT
                            || Regexp::op(first) == REGEXP_END_TEXT
                            || Regexp::op(first) == REGEXP_CHAR_CLASS
                            || Regexp::op(first) == REGEXP_ANY_CHAR
                            || Regexp::op(first) == REGEXP_ANY_BYTE
                            || (Regexp::op(first) == REGEXP_REPEAT
                                && Regexp::min(first) == Regexp::max(first)
                                && (Regexp::op(*Regexp::sub(first).add(0)) == REGEXP_LITERAL
                                    || Regexp::op(*Regexp::sub(first).add(0)) == REGEXP_CHAR_CLASS
                                    || Regexp::op(*Regexp::sub(first).add(0)) == REGEXP_ANY_CHAR
                                    || Regexp::op(*Regexp::sub(first).add(0)) == REGEXP_ANY_BYTE)))
                        && Regexp::equal(first, first_i)
                    {
                        break 'next;
                    }
                }
                // Found end of a run with common leading regexp:
                // sub[start:i] all begin with first,
                // but sub[i] does not.
                if i == start {
                    // Nothing to do - first iteration.
                } else if i == start.wrapping_add(1) {
                    // Just one: don't bother factoring.
                } else {
                    let prefix = Regexp::incref(first);
                    for j in start..i {
                        *sub.offset(j as isize) = Regexp::remove_leading_regexp(*sub.offset(j as isize));
                    }
                    VectorSplice::emplace_back_21::<*mut Regexp, *mut *mut Regexp, i32>(
                        splices,
                        prefix,
                        sub.offset(start as isize),
                        i.wrapping_sub(start),
                    );
                }
                // Prepare for next iteration (if there is one).
                if i < nsub {
                    start = i;
                    first = first_i;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn round3(sub: *mut *mut Regexp, nsub: i32, flags: ParseFlags, splices: *mut VectorSplice) {
        // Round 3: Merge runs of literals and/or character classes.
        let mut start: i32 = 0;
        let mut first: *mut Regexp = std::ptr::null_mut::<Regexp>();
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // are either literals (i.e. runes) or character classes.
                let mut first_i: *mut Regexp = std::ptr::null_mut::<Regexp>();
                if i < nsub {
                    first_i = *sub.offset(i as isize);
                    if !first.is_null()
                        && (Regexp::op(first) == REGEXP_LITERAL || Regexp::op(first) == REGEXP_CHAR_CLASS)
                        && (Regexp::op(first_i) == REGEXP_LITERAL || Regexp::op(first_i) == REGEXP_CHAR_CLASS)
                    {
                        break 'next;
                    }
                }
                // Found end of a run of Literal/CharClass:
                // sub[start:i] all are either one or the other,
                // but sub[i] is not.
                if i == start {
                    // Nothing to do - first iteration.
                } else if i == start.wrapping_add(1) {
                    // Just one: don't bother factoring.
                } else {
                    rt::object!(ccb = CharClassBuilder::construct());
                    for j in start..i {
                        let re = *sub.offset(j as isize);
                        if Regexp::op(re) == REGEXP_CHAR_CLASS {
                            let cc = Regexp::cc(re);
                            let mut it = CharClass::begin(cc);
                            while it != CharClass::end(cc) {
                                CharClassBuilder::add_range_flags(ccb, (*it).lo, (*it).hi, Regexp::parse_flags(re));
                                it = it.add(1);
                            }
                        } else if Regexp::op(re) == REGEXP_LITERAL {
                            if bitand(Regexp::parse_flags(re), Regexp::FOLD_CASE) != 0 {
                                // add_folded_range() can terminate prematurely if the character class
                                // already contains the rune. For example, if it contains 'a' and we
                                // want to add folded 'a', it sees 'a' and stops without adding 'A'.
                                // To avoid that, we use an empty character class and then merge it.
                                rt::object!(tmp = CharClassBuilder::construct());
                                CharClassBuilder::add_range_flags(
                                    tmp,
                                    Regexp::rune(re),
                                    Regexp::rune(re),
                                    Regexp::parse_flags(re),
                                );
                                CharClassBuilder::add_char_class(ccb, tmp);
                            } else {
                                CharClassBuilder::add_range_flags(
                                    ccb,
                                    Regexp::rune(re),
                                    Regexp::rune(re),
                                    Regexp::parse_flags(re),
                                );
                            }
                        } else {
                            {
                                rt::temp!(t, LogMessage);
                                rt::temp!(t_2, basic_string<i8>);
                                construct_with_file_and_severity(
                                    t.p(),
                                    c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                    1216,
                                    LOG_DEBUG_FATAL,
                                );
                                rt::zeroed!(Voidify).and(shl(
                                    LogMessage::shl_i8::<2>(
                                        LogMessage::shl_v(
                                            LogMessage::shl_i8::<21>(
                                                LogMessage::internal_stream(t.live()),
                                                rt::literal(b"RE2: unexpected op: \0"),
                                            ),
                                            &Regexp::op(re),
                                        ),
                                        rt::literal(b" \0"),
                                    ),
                                    {
                                        Regexp::to_string(t_2.p(), re);
                                        t_2.live()
                                    },
                                ));
                            }
                        }
                        Regexp::decref(re);
                    }
                    let re = Regexp::new_char_class(
                        CharClassBuilder::get_char_class(ccb),
                        bitand(flags, bitnot(Regexp::FOLD_CASE)),
                    );
                    VectorSplice::emplace_back_21::<*mut Regexp, *mut *mut Regexp, i32>(
                        splices,
                        re,
                        sub.offset(start as isize),
                        i.wrapping_sub(start),
                    );
                }
                // Prepare for next iteration (if there is one).
                if i < nsub {
                    start = i;
                    first = first_i;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

impl ParseState {
    /// Generalized DoAlternation/DoConcatenation.
    /// Collapse the regexps on top of the stack, down to the
    /// first marker, into a new op node (op == REGEXP_ALTERNATE
    /// or op == REGEXP_CONCAT).
    pub unsafe fn do_collapse(this: *mut Self, op: RegexpOp) {
        // Scan backward to marker, counting children of composite.
        let mut n: i32 = 0;
        let mut next: *mut Regexp = std::ptr::null_mut::<Regexp>();
        let mut sub = (*this).stacktop;
        while !sub.is_null() && !Self::is_marker(this, Regexp::op(sub)) {
            next = (*sub).down;
            if (*sub).op as i32 == op as i32 {
                n = n.wrapping_add((*sub).nsub as i32);
            } else {
                n = n.wrapping_add(1);
            }
            sub = next;
        }
        // If there's just one child, leave it alone.
        // (Concat of one thing is that one thing; alternate of one thing is same.)
        if !(*this).stacktop.is_null() && (*(*this).stacktop).down == next {
            return;
        }
        // Construct op (alternation or concatenation), flattening op of op.
        rt::scoped!(PODArray<*mut Regexp>, subs = PODArray::<*mut Regexp>::with_len(n));
        next = std::ptr::null_mut::<Regexp>();
        let mut i = n;
        sub = (*this).stacktop;
        while !sub.is_null() && !Self::is_marker(this, Regexp::op(sub)) {
            next = (*sub).down;
            if (*sub).op as i32 == op as i32 {
                let sub_subs = Regexp::sub(sub);
                let mut k = (*sub).nsub as i32 - 1;
                while k >= 0 {
                    *subs.index({
                        i = i.wrapping_sub(1);
                        i
                    }) = Regexp::incref(*sub_subs.offset(k as isize));
                    k -= 1;
                }
                Regexp::decref(sub);
            } else {
                *subs.index({
                    i = i.wrapping_sub(1);
                    i
                }) = Self::finish_regexp(this, sub);
            }
            sub = next;
        }
        let re = Regexp::concat_or_alternate(op, subs.data(), n, (*this).flags, true);
        (*re).simple = Regexp::compute_simple(re) as u8;
        (*re).down = next;
        (*this).stacktop = re;
    }

    /// Finishes the current concatenation,
    /// collapsing it into a single regexp on the stack.
    pub unsafe fn do_concatenation(this: *mut Self) {
        let r1 = (*this).stacktop;
        if r1.is_null() || Self::is_marker(this, Regexp::op(r1)) {
            // empty concatenation is special case
            let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(re, REGEXP_EMPTY_MATCH, (*this).flags);
            Self::push_regexp(this, re);
        }
        Self::do_collapse(this, REGEXP_CONCAT);
    }

    /// Finishes the current alternation,
    /// collapsing it to a single regexp on the stack.
    pub unsafe fn do_alternation(this: *mut Self) {
        Self::do_vertical_bar(this);
        // Now stack top is VERTICAL_BAR.
        let r1 = (*this).stacktop;
        (*this).stacktop = (*r1).down;
        Regexp::decref(r1);
        Self::do_collapse(this, REGEXP_ALTERNATE);
    }

    /// Maybe concatenate Literals into literal_string.
    /// Incremental conversion of concatenated literals into strings.
    /// If top two elements on stack are both literal or string,
    /// collapse into single string.
    /// Don't walk down the stack -- the parser calls this frequently
    /// enough that below the bottom two is known to be collapsed.
    /// Only called when another regexp is about to be pushed
    /// on the stack, so that the topmost literal is not being considered.
    /// (Otherwise ab* would turn into (ab)*.)
    /// If r >= 0, consider pushing a literal r on the stack.
    /// Return whether that happened.
    pub unsafe fn maybe_concat_string(this: *mut Self, r: i32, flags: ParseFlags) -> bool {
        let mut re2 = std::ptr::null_mut::<Regexp>();
        let re1 = (*this).stacktop;
        if re1.is_null()
            || ({
                re2 = (*re1).down;
                re2
            })
            .is_null()
        {
            return false;
        }
        if (*re1).op as i32 != REGEXP_LITERAL as i32 && (*re1).op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        if (*re2).op as i32 != REGEXP_LITERAL as i32 && (*re2).op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        if ((*re1).parse_flags as i32 & Regexp::FOLD_CASE as i32)
            != ((*re2).parse_flags as i32 & Regexp::FOLD_CASE as i32)
        {
            return false;
        }
        if (*re2).op as i32 == REGEXP_LITERAL as i32 {
            // convert into string
            let rune = *(*re2).rune_value();
            (*re2).op = REGEXP_LITERAL_STRING as u8;
            *(*re2).nrunes_value() = 0;
            *(*re2).runes_value() = std::ptr::null_mut::<i32>();
            Regexp::add_rune_to_string(re2, rune);
        }
        // push re1 into re2.
        if (*re1).op as i32 == REGEXP_LITERAL as i32 {
            Regexp::add_rune_to_string(re2, *(*re1).rune_value());
        } else {
            let mut i: i32 = 0;
            while i < *(*re1).nrunes_value() {
                Regexp::add_rune_to_string(re2, *(*(*re1).runes_value()).offset(i as isize));
                i += 1;
            }
            *(*re1).nrunes_value() = 0;
            let p = *(*re1).runes_value();
            if !p.is_null() {
                rt::operator_delete(p as *mut rt::c_void);
            }
            *(*re1).runes_value() = std::ptr::null_mut::<i32>();
        }
        // reuse re1 if possible
        if r >= 0 {
            (*re1).op = REGEXP_LITERAL as u8;
            *(*re1).rune_value() = r;
            (*re1).parse_flags = flags as u16;
            return true;
        }
        (*this).stacktop = re2;
        Regexp::decref(re1);
        false
    }
}

// Lexing routines.

/// Parses a decimal integer, storing it in *np.
/// Sets *s to span the remainder of the string.
pub unsafe fn parse_integer(s: *mut basic_string_view<i8, CharTraitsI8>, np: *mut i32) -> bool {
    if (*s).empty() || !ascii_isdigit(*(*s).index(0) as u8 & 0xFF) {
        return false;
    }
    // Disallow leading zeros.
    if (*s).size() >= 2 && *(*s).index(0) as u8 == b'0' && ascii_isdigit(*(*s).index(1) as u8 & 0xFF) {
        return false;
    }
    let mut n: i32 = 0;
    let mut c: i32 = 0;
    while !(*s).empty()
        && ascii_isdigit({
            c = *(*s).index(0) as i32 & 0xFF;
            c
        } as u8)
    {
        // Avoid overflow.
        if n >= 100000000 {
            return false;
        }
        n = n.wrapping_mul(10).wrapping_add(c).wrapping_sub(b'0' as i32);
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // digit
    }
    *np = n;
    true
}

/// Parses a repetition suffix like {1,2} or {2} or {2,}.
/// Sets *s to span the remainder of the string on success.
/// Sets *lo and *hi to the given range.
/// In the case of {2,}, the high number is unbounded;
/// sets *hi to -1 to signify this.
/// {,2} is NOT a valid suffix.
/// The Maybe in the name signifies that the regexp parse
/// doesn't fail even if ParseRepetition does, so the string_view
/// s must NOT be edited unless maybe_parse_repetition returns true.
pub unsafe fn maybe_parse_repetition(sp: *mut basic_string_view<i8, CharTraitsI8>, lo: *mut i32, hi: *mut i32) -> bool {
    let mut s = *sp;
    if s.empty() || *s.index(0) as u8 != b'{' {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut s, 1); // '{'
    if !parse_integer(&raw mut s, lo) {
        return false;
    }
    if s.empty() {
        return false;
    }
    if *s.index(0) as u8 == b',' {
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut s, 1); // ','
        if s.empty() {
            return false;
        }
        if *s.index(0) as u8 == b'}' {
            // {2,} means at least 2
            *hi = -1;
        } else {
            // {2,4} means 2, 3, or 4.
            if !parse_integer(&raw mut s, hi) {
                return false;
            }
        }
    } else {
        // {2} means exactly two
        *hi = *lo;
    }
    if s.empty() || *s.index(0) as u8 != b'}' {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut s, 1); // '}'
    *sp = s;
    true
}

/// Removes the next Rune from the string_view and stores it in *r.
/// Returns number of bytes removed from sp.
/// Behaves as though there is a terminating NUL at the end of sp.
/// Argument order is backwards from usual Google style
/// but consistent with chartorune.
pub unsafe fn string_view_to_rune(
    r: *mut i32,
    sp: *mut basic_string_view<i8, CharTraitsI8>,
    status: *mut RegexpStatus,
) -> i32 {
    // fullrune() takes int, not size_t. However, it just looks
    // at the leading byte and treats any length >= 4 the same.
    if fullrune((*sp).data(), (*sp).size().min(4) as i32) != 0 {
        let mut n = chartorune(r, (*sp).data());
        // Some copies of chartorune have a bug that accepts
        // encodings of values in (10FFFF, 1FFFFF] as valid.
        // Those values break the character class algorithm,
        // which assumes Runemax is the largest rune.
        if *r > RUNEMAX as i32 {
            n = 1;
            *r = RUNEERROR as i32;
        }
        if !(n == 1 && *r == RUNEERROR as i32) {
            // no decoding error
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(sp, n as usize);
            return n;
        }
    }
    if !status.is_null() {
        RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadUTF8);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, CharTraitsI8>::new());
    }
    -1
}

/// Returns whether name is valid UTF-8.
/// If not, sets status to RegexpBadUTF8.
pub unsafe fn is_valid_utf8(s: basic_string_view<i8, CharTraitsI8>, status: *mut RegexpStatus) -> bool {
    let mut t = s;
    let mut r: i32 = 0;
    while !t.empty() {
        if string_view_to_rune(&raw mut r, &raw mut t, status) < 0 {
            return false;
        }
    }
    true
}

/// Is c a hex digit?
pub unsafe fn is_hex(c: i32) -> i32 {
    ((b'0' as i32 <= c && c <= b'9' as i32)
        || (b'A' as i32 <= c && c <= b'F' as i32)
        || (b'a' as i32 <= c && c <= b'f' as i32)) as i32
}

/// Convert hex digit to value.
pub unsafe fn un_hex(c: i32) -> i32 {
    if b'0' as i32 <= c && c <= b'9' as i32 {
        return c - b'0' as i32;
    }
    if b'A' as i32 <= c && c <= b'F' as i32 {
        return c - b'A' as i32 + 10;
    }
    if b'a' as i32 <= c && c <= b'f' as i32 {
        return c - b'a' as i32 + 10;
    }
    {
        rt::temp!(t, LogMessage);
        construct_with_file_and_severity(
            t.p(),
            c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
            1478,
            LOG_DEBUG_FATAL,
        );
        rt::zeroed!(Voidify).and(LogMessage::shl_i32(
            LogMessage::shl_i8::<15>(LogMessage::internal_stream(t.live()), rt::literal(b"Bad hex digit \0")),
            c,
        ));
    }
    0
}

/// Parse an escape sequence (e.g., \n, \{).
/// Sets *s to span the remainder of the string.
/// Sets *rp to the named character.
pub unsafe fn parse_escape(
    s: *mut basic_string_view<i8, CharTraitsI8>,
    rp: *mut i32,
    status: *mut RegexpStatus,
    rune_max: i32,
) -> bool {
    let begin = (*s).data();
    if (*s).empty() || *(*s).index(0) != 92 {
        // Should not happen - caller always checks.
        RegexpStatus::set_code(status, RegexpStatusCode::RegexpInternalError);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, CharTraitsI8>::new());
        return false;
    }
    if (*s).size() == 1 {
        RegexpStatus::set_code(status, RegexpStatusCode::RegexpTrailingBackslash);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, CharTraitsI8>::new());
        return false;
    }
    let mut c: i32 = 0;
    let mut c1: i32 = 0;
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // backslash
    if string_view_to_rune(&raw mut c, s, status) < 0 {
        return false;
    }
    let mut code: i32 = 0;
    'bad_escape: {
        let on = c;
        match on {
            // Octal escapes.
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 48 /* '0' */ => {
                if matches!(on, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */) {
                    // Single non-zero octal digit is a backreference; not supported.
                    if (*s).empty() || *(*s).index(0) < b'0' as i8 || *(*s).index(0) > b'7' as i8 {
                        break 'bad_escape;
                    }
                }
                // consume up to three octal digits; already have one.
                code = c.wrapping_sub(b'0' as i32);
                if !(*s).empty() && b'0' as i32 <= {
                    c = *(*s).index(0) as i32;
                    c
                } && c <= b'7' as i32 {
                    code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1);  // digit
                    if !(*s).empty() {
                        c = *(*s).index(0) as i32;
                        if b'0' as i32 <= c && c <= b'7' as i32 {
                            code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1);  // digit
                        }
                    }
                }
                if code > rune_max {
                    break 'bad_escape;
                }
                *rp = code;
                return true;
            }
            // Hexadecimal escapes
            120 /* 'x' */ => {
                if (*s).empty() {
                    break 'bad_escape;
                }
                if string_view_to_rune(&raw mut c, s, status) < 0 {
                    return false;
                }
                if c == b'{' as i32 {
                    // Any number of digits in braces.
                    // Update n as we consume the string, so that
                    // the whole thing gets shown in the error message.
                    // Perl accepts any text at all; it ignores all text
                    // after the first non-hex digit.  We require only hex digits,
                    // and at least one.
                    if string_view_to_rune(&raw mut c, s, status) < 0 {
                        return false;
                    }
                    let mut nhex: i32 = 0;
                    code = 0;
                    while is_hex(c) != 0 {
                        nhex = nhex.wrapping_add(1);
                        code = code.wrapping_mul(16).wrapping_add(un_hex(c));
                        if code > rune_max {
                            break 'bad_escape;
                        }
                        if (*s).empty() {
                            break 'bad_escape;
                        }
                        if string_view_to_rune(&raw mut c, s, status) < 0 {
                            return false;
                        }
                    }
                    if c != b'}' as i32 || nhex == 0 {
                        break 'bad_escape;
                    }
                    *rp = code;
                    return true;
                }
                // Easy case: two hex digits.
                if (*s).empty() {
                    break 'bad_escape;
                }
                if string_view_to_rune(&raw mut c1, s, status) < 0 {
                    return false;
                }
                if is_hex(c) == 0 || is_hex(c1) == 0 {
                    break 'bad_escape;
                }
                *rp = un_hex(c).wrapping_mul(16).wrapping_add(un_hex(c1));
                return true;
            }
            // C escapes.
            110 /* 'n' */ => {
                *rp = b'\n' as i32;
                return true;
            }
            114 /* 'r' */ => {
                *rp = 13;
                return true;
            }
            116 /* 't' */ => {
                *rp = 9;
                return true;
            }
            // Less common C escapes.
            97 /* 'a' */ => {
                *rp = 7;
                return true;
            }
            102 /* 'f' */ => {
                *rp = 12;
                return true;
            }
            118 /* 'v' */ => {
                *rp = 11;
                return true;
            }
            _ => {
                if c < RUNESELF as i32 && !ascii_isalnum(c as u8) {
                    // Escaped non-word characters are always themselves.
                    // PCRE is not quite so rigorous: it accepts things like
                    // \q, but we don't.  We once rejected \_, but too many
                    // programs and people insist on using it, so allow \_.
                    *rp = c;
                    return true;
                }
            }
        }
    }
    // Unrecognized escape sequence.
    RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadEscape);
    RegexpStatus::set_error_arg(
        status,
        basic_string_view::<i8, CharTraitsI8>::with_s(begin, rt::ptr_diff((*s).data(), begin) as usize),
    );
    false
}

impl CharClassBuilder {
    /// Add a range to the character class, but exclude newline if asked.
    /// Also handle case folding.
    pub unsafe fn add_range_flags(this: *mut Self, lo: i32, hi: i32, parse_flags: ParseFlags) {
        // Take out \n if the flags say so.
        let cutnl = bitand(parse_flags, Regexp::CLASS_NL) == 0 || bitand(parse_flags, Regexp::NEVER_NL) != 0;
        if cutnl && lo <= b'\n' as i32 && b'\n' as i32 <= hi {
            if lo < b'\n' as i32 {
                Self::add_range_flags(this, lo, b'\n' as i32 - 1, parse_flags);
            }
            if hi > b'\n' as i32 {
                Self::add_range_flags(this, b'\n' as i32 + 1, hi, parse_flags);
            }
            return;
        }
        // If folding case, add fold-equivalent characters too.
        if bitand(parse_flags, Regexp::FOLD_CASE) != 0 {
            if bitand(parse_flags, Regexp::LATIN1) != 0 {
                add_folded_range_latin1(this, lo, hi);
            } else {
                add_folded_range(this, lo, hi, 0);
            }
        } else {
            Self::add_range(this, lo, hi);
        }
    }
}

/// Look for a group with the given name.
pub unsafe fn lookup_group(
    name: basic_string_view<i8, CharTraitsI8>,
    groups: *const UGroup,
    ngroups: i32,
) -> *const UGroup {
    // Simple name lookup.
    for i in 0..ngroups {
        if eq(basic_string_view::<i8, CharTraitsI8>::from_s((*groups.offset(i as isize)).name), name) {
            return groups.offset(i as isize);
        }
    }
    std::ptr::null::<UGroup>()
}

/// Look for a POSIX group with the given name (e.g., "[:^alpha:]")
pub unsafe fn lookup_posix_group(name: basic_string_view<i8, CharTraitsI8>) -> *const UGroup {
    lookup_group(name, POSIX_GROUPS.p() as *const UGroup, *NUM_POSIX_GROUPS.p())
}

pub unsafe fn lookup_perl_group(name: basic_string_view<i8, CharTraitsI8>) -> *const UGroup {
    lookup_group(name, PERL_GROUPS.p() as *const UGroup, *NUM_PERL_GROUPS.p())
}

/// Fake UGroup containing all Runes
pub static ANY16: rt::Global<[URange16; 1]> = rt::Global::new([URange16 { lo: 0, hi: 65535 }]);

pub static ANY32: rt::Global<[URange32; 1]> = rt::Global::new([URange32 { lo: 65536, hi: RUNEMAX as i32 }]);

pub static ANYGROUP: rt::Global<UGroup> = rt::Global::new(UGroup {
    name: c"Any".as_ptr(),
    sign: 1,
    r16: ANY16.p() as *const URange16,
    nr16: 1,
    r32: ANY32.p() as *const URange32,
    nr32: 1,
});

/// Look for a Unicode group with the given name (e.g., "Han")
pub unsafe fn lookup_unicode_group(name: basic_string_view<i8, CharTraitsI8>) -> *const UGroup {
    // Special case: "Any" means any.
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"Any".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        return ANYGROUP.p();
    }
    lookup_group(name, UNICODE_GROUPS.p() as *const UGroup, *NUM_UNICODE_GROUPS.p())
}

/// Add a UGroup or its negation to the character class.
pub unsafe fn add_u_group(cc: *mut CharClassBuilder, g: *const UGroup, sign: i32, parse_flags: ParseFlags) {
    if sign == 1 {
        let mut i: i32 = 0;
        while i < (*g).nr16 {
            CharClassBuilder::add_range_flags(
                cc,
                (*(*g).r16.offset(i as isize)).lo as i32,
                (*(*g).r16.offset(i as isize)).hi as i32,
                parse_flags,
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < (*g).nr32 {
            CharClassBuilder::add_range_flags(
                cc,
                (*(*g).r32.offset(i as isize)).lo,
                (*(*g).r32.offset(i as isize)).hi,
                parse_flags,
            );
            i += 1;
        }
    } else {
        if bitand(parse_flags, Regexp::FOLD_CASE) != 0 {
            // Normally adding a case-folded group means
            // adding all the extra fold-equivalent runes too.
            // But if we're adding the negation of the group,
            // we have to exclude all the runes that are fold-equivalent
            // to what's already missing.  Too hard, so do in two steps.
            rt::object!(ccb1 = CharClassBuilder::construct());
            add_u_group(ccb1, g, 1, parse_flags);
            // If the flags say to take out \n, put it in, so that negating will take it out.
            // Normally add_range_flags does this, but we're bypassing add_range_flags.
            let cutnl = bitand(parse_flags, Regexp::CLASS_NL) == 0 || bitand(parse_flags, Regexp::NEVER_NL) != 0;
            if cutnl {
                CharClassBuilder::add_range(ccb1, b'\n' as i32, b'\n' as i32);
            }
            CharClassBuilder::negate(ccb1);
            CharClassBuilder::add_char_class(cc, ccb1);
            return;
        }
        let mut next: i32 = 0;
        let mut i: i32 = 0;
        while i < (*g).nr16 {
            if next < (*(*g).r16.offset(i as isize)).lo as i32 {
                CharClassBuilder::add_range_flags(cc, next, (*(*g).r16.offset(i as isize)).lo as i32 - 1, parse_flags);
            }
            next = (*(*g).r16.offset(i as isize)).hi as i32 + 1;
            i += 1;
        }
        let mut i: i32 = 0;
        while i < (*g).nr32 {
            if next < (*(*g).r32.offset(i as isize)).lo {
                CharClassBuilder::add_range_flags(
                    cc,
                    next,
                    (*(*g).r32.offset(i as isize)).lo.wrapping_sub(1),
                    parse_flags,
                );
            }
            next = (*(*g).r32.offset(i as isize)).hi.wrapping_add(1);
            i += 1;
        }
        if next <= RUNEMAX as i32 {
            CharClassBuilder::add_range_flags(cc, next, RUNEMAX as i32, parse_flags);
        }
    }
}

/// Maybe parse a Perl character class escape sequence.
/// Only recognizes the Perl character classes (\d \s \w \D \S \W),
/// not the Perl empty-string classes (\b \B \A \Z \z).
/// On success, sets *s to span the remainder of the string
/// and returns the corresponding UGroup.
/// The string_view must *NOT* be edited unless the call succeeds.
pub unsafe fn maybe_parse_perl_cc_escape(
    s: *mut basic_string_view<i8, CharTraitsI8>,
    parse_flags: ParseFlags,
) -> *const UGroup {
    if bitand(parse_flags, Regexp::PERL_CLASSES) == 0 {
        return std::ptr::null::<UGroup>();
    }
    if (*s).size() < 2 || *(*s).index(0) != 92 {
        return std::ptr::null::<UGroup>();
    }
    // Could use string_view_to_rune, but there aren't
    // any non-ASCII Perl group names.
    let name = basic_string_view::<i8, CharTraitsI8>::with_s((*s).data(), 2);
    let g = lookup_perl_group(name);
    if g.is_null() {
        return std::ptr::null::<UGroup>();
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, name.size());
    g
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseStatus {
    /// Did some parsing.
    ParseOk,
    /// Found an error.
    ParseError,
    /// Decided not to parse.
    ParseNothing,
}

/// Maybe parses a Unicode character group like \p{Han} or \P{Han}
/// (the latter is a negated group).
pub unsafe fn parse_unicode_group(
    s: *mut basic_string_view<i8, CharTraitsI8>,
    parse_flags: ParseFlags,
    cc: *mut CharClassBuilder,
    status: *mut RegexpStatus,
) -> ParseStatus {
    // Decide whether to parse.
    if bitand(parse_flags, Regexp::UNICODE_GROUPS) == 0 {
        return ParseStatus::ParseNothing;
    }
    if (*s).size() < 2 || *(*s).index(0) != 92 {
        return ParseStatus::ParseNothing;
    }
    let mut c = *(*s).index(1) as i32;
    if c != b'p' as i32 && c != b'P' as i32 {
        return ParseStatus::ParseNothing;
    }
    // Committed to parse.  Results:
    let mut sign: i32 = 1; // -1 = negated char class
    if c == b'P' as i32 {
        sign = sign.wrapping_neg();
    }
    let mut seq = *s; // \p{Han} or \pL
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 2); // '\\', 'p'
    if string_view_to_rune(&raw mut c, s, status) == 0 {
        return ParseStatus::ParseError;
    }
    let mut name: basic_string_view<i8, CharTraitsI8>; // Han or L
    if c != b'{' as i32 {
        // Name is the bit of string we just skipped over for c.
        let p = seq.data().add(2);
        name = basic_string_view::<i8, CharTraitsI8>::with_s(p, rt::ptr_diff((*s).data(), p) as usize);
    } else {
        // Name is in braces. Look for closing }
        let end = (*s).find_i8(b'}' as i8, 0);
        if end == usize::MAX {
            if !is_valid_utf8(seq, status) {
                return ParseStatus::ParseError;
            }
            RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadCharRange);
            RegexpStatus::set_error_arg(status, seq);
            return ParseStatus::ParseError;
        }
        name = basic_string_view::<i8, CharTraitsI8>::with_s((*s).data(), end);
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, end + 1); // with '}'
        if !is_valid_utf8(name, status) {
            return ParseStatus::ParseError;
        }
    }
    // Chop seq where s now begins.
    seq = basic_string_view::<i8, CharTraitsI8>::with_s(seq.data(), rt::ptr_diff((*s).data(), seq.data()) as usize);
    if !name.empty() && *name.index(0) as u8 == b'^' {
        sign = sign.wrapping_neg();
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut name, 1); // '^'
    }
    // Look up the group in the RE2 Unicode data.
    let g = lookup_unicode_group(name);
    if g.is_null() {
        RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadCharRange);
        RegexpStatus::set_error_arg(status, seq);
        return ParseStatus::ParseError;
    }
    add_u_group(cc, g, sign, parse_flags);
    ParseStatus::ParseOk
}

/// Parses a character class name like [:alnum:].
/// Sets *s to span the remainder of the string.
/// Adds the ranges corresponding to the class to ranges.
pub unsafe fn parse_cc_name(
    s: *mut basic_string_view<i8, CharTraitsI8>,
    parse_flags: ParseFlags,
    cc: *mut CharClassBuilder,
    status: *mut RegexpStatus,
) -> ParseStatus {
    // Check begins with [:
    let p = (*s).data();
    let ep = (*s).data().add((*s).size());
    if rt::ptr_diff(ep, p) < 2 || *p.add(0) as u8 != b'[' || *p.add(1) as u8 != b':' {
        return ParseStatus::ParseNothing;
    }
    // Look for closing :].
    let mut q = p.add(2);
    while q <= ep.sub(2) && (*q as u8 != b':' || *q.add(1) as u8 != b']') {
        q = q.add(1);
    }
    // If no closing :], then ignore.
    if q > ep.sub(2) {
        return ParseStatus::ParseNothing;
    }
    // Got it.  Check that it's valid.
    q = q.add(2);
    let name = basic_string_view::<i8, CharTraitsI8>::with_s(p, rt::ptr_diff(q, p) as usize);
    let g = lookup_posix_group(name);
    if g.is_null() {
        RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadCharRange);
        RegexpStatus::set_error_arg(status, name);
        return ParseStatus::ParseError;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, name.size());
    add_u_group(cc, g, (*g).sign, parse_flags);
    ParseStatus::ParseOk
}

impl ParseState {
    /// Parse a character class character into *rp.
    /// Removes parsed text from s.
    /// Parses a character inside a character class.
    /// There are fewer special characters here than in the rest of the regexp.
    /// Sets *s to span the remainder of the string.
    /// Sets *rp to the character.
    pub unsafe fn parse_cc_character(
        this: *mut Self,
        s: *mut basic_string_view<i8, CharTraitsI8>,
        rp: *mut i32,
        whole_class: basic_string_view<i8, CharTraitsI8>,
        status: *mut RegexpStatus,
    ) -> bool {
        if (*s).empty() {
            RegexpStatus::set_code(status, RegexpStatusCode::RegexpMissingBracket);
            RegexpStatus::set_error_arg(status, whole_class);
            return false;
        }
        // Allow regular escape sequences even though
        // many need not be escaped in this context.
        if *(*s).index(0) == 92 {
            return parse_escape(s, rp, status, (*this).rune_max);
        }
        // Otherwise take the next rune.
        string_view_to_rune(rp, s, status) >= 0
    }

    /// Parse a character class range into rr.
    /// Removes parsed text from s.
    /// Parses a character class character, or, if the character
    /// is followed by a hyphen, parses a character class range.
    /// For single characters, rr->lo == rr->hi.
    /// Sets *s to span the remainder of the string.
    /// Sets *rp to the character.
    pub unsafe fn parse_cc_range(
        this: *mut Self,
        s: *mut basic_string_view<i8, CharTraitsI8>,
        rr: *mut RuneRange,
        whole_class: basic_string_view<i8, CharTraitsI8>,
        status: *mut RegexpStatus,
    ) -> bool {
        let os = *s;
        if !Self::parse_cc_character(this, s, &raw mut (*rr).lo, whole_class, status) {
            return false;
        }
        // [a-] means (a|-), so check for final ].
        if (*s).size() >= 2 && *(*s).index(0) as u8 == b'-' && *(*s).index(1) as u8 != b']' {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // '-'
            if !Self::parse_cc_character(this, s, &raw mut (*rr).hi, whole_class, status) {
                return false;
            }
            if (*rr).hi < (*rr).lo {
                RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadCharRange);
                RegexpStatus::set_error_arg(
                    status,
                    basic_string_view::<i8, CharTraitsI8>::with_s(
                        os.data(),
                        rt::ptr_diff((*s).data(), os.data()) as usize,
                    ),
                );
                return false;
            }
        } else {
            (*rr).hi = (*rr).lo;
        }
        true
    }

    // These routines don't manipulate the parse stack
    // directly, but they do need to look at flags.
    // parse_char_class also manipulates the internals of Regexp
    // while creating *out_re.

    /// Parse a character class into *out_re.
    /// Removes parsed text from s.
    /// Parses a possibly-negated character class expression like [^abx-z[:digit:]].
    /// Sets *s to span the remainder of the string.
    /// Sets *out_re to the regexp for the class.
    pub unsafe fn parse_char_class(
        this: *mut Self,
        s: *mut basic_string_view<i8, CharTraitsI8>,
        out_re: *mut *mut Regexp,
        status: *mut RegexpStatus,
    ) -> bool {
        let whole_class = *s;
        if (*s).empty() || *(*s).index(0) as u8 != b'[' {
            // Caller checked this.
            RegexpStatus::set_code(status, RegexpStatusCode::RegexpInternalError);
            RegexpStatus::set_error_arg(status, basic_string_view::<i8, CharTraitsI8>::new());
            return false;
        }
        let mut negated = false;
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, REGEXP_CHAR_CLASS, bitand((*this).flags, bitnot(Regexp::FOLD_CASE)));
        let p_2 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
        CharClassBuilder::construct(p_2);
        (*re).ccb = p_2;
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // '['
        if !(*s).empty() && *(*s).index(0) as u8 == b'^' {
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // '^'
            negated = true;
            if bitand((*this).flags, Regexp::CLASS_NL) == 0 || bitand((*this).flags, Regexp::NEVER_NL) != 0 {
                // If NL can't match implicitly, then pretend
                // negated classes include a leading \n.
                CharClassBuilder::add_range((*re).ccb, b'\n' as i32, b'\n' as i32);
            }
        }
        let mut first = true; // ] is okay as first char in class
        while !(*s).empty() && (*(*s).index(0) as u8 != b']' || first) {
            // - is only okay unescaped as first or last in class.
            // Except that Perl allows - anywhere.
            if *(*s).index(0) as u8 == b'-'
                && !first
                && bitand((*this).flags, Regexp::PERL_X) == 0
                && ((*s).size() == 1 || *(*s).index(1) as u8 != b']')
            {
                let mut t = *s;
                basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '-'
                let mut r: i32 = 0;
                let n = string_view_to_rune(&raw mut r, &raw mut t, status);
                if n < 0 {
                    Regexp::decref(re);
                    return false;
                }
                RegexpStatus::set_code(status, RegexpStatusCode::RegexpBadCharRange);
                RegexpStatus::set_error_arg(
                    status,
                    basic_string_view::<i8, CharTraitsI8>::with_s((*s).data(), 1i32.wrapping_add(n) as usize),
                );
                Regexp::decref(re);
                return false;
            }
            first = false;
            // Look for [:alnum:] etc.
            if (*s).size() > 2 && *(*s).index(0) as u8 == b'[' && *(*s).index(1) as u8 == b':' {
                match parse_cc_name(s, (*this).flags, (*re).ccb, status) {
                    ParseStatus::ParseOk => continue,
                    ParseStatus::ParseError => {
                        Regexp::decref(re);
                        return false;
                    }
                    ParseStatus::ParseNothing => {}
                }
            }
            // Look for Unicode character group like \p{Han}
            if (*s).size() > 2 && *(*s).index(0) == 92 && (*(*s).index(1) as u8 == b'p' || *(*s).index(1) as u8 == b'P')
            {
                match parse_unicode_group(s, (*this).flags, (*re).ccb, status) {
                    ParseStatus::ParseOk => continue,
                    ParseStatus::ParseError => {
                        Regexp::decref(re);
                        return false;
                    }
                    ParseStatus::ParseNothing => {}
                }
            }
            // Look for Perl character class symbols (extension).
            let g = maybe_parse_perl_cc_escape(s, (*this).flags);
            if !g.is_null() {
                add_u_group((*re).ccb, g, (*g).sign, (*this).flags);
                continue;
            }
            // Otherwise assume single character or simple range.
            let mut rr = RuneRange::new();
            if !Self::parse_cc_range(this, s, &raw mut rr, whole_class, status) {
                Regexp::decref(re);
                return false;
            }
            // add_range_flags is usually called in response to a class like
            // \p{Foo} or [[:foo:]]; for those, it filters \n out unless
            // Regexp::CLASS_NL is set.  In an explicit range or singleton
            // like we just parsed, we do not filter \n out, so set CLASS_NL
            // in the flags.
            CharClassBuilder::add_range_flags((*re).ccb, rr.lo, rr.hi, bitor((*this).flags, Regexp::CLASS_NL));
        }
        if (*s).empty() {
            RegexpStatus::set_code(status, RegexpStatusCode::RegexpMissingBracket);
            RegexpStatus::set_error_arg(status, whole_class);
            Regexp::decref(re);
            return false;
        }
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, 1); // ']'
        if negated {
            CharClassBuilder::negate((*re).ccb);
        }
        *out_re = re;
        true
    }
}

/// Returns whether name is a valid capture name.
pub unsafe fn is_valid_capture_name(name: basic_string_view<i8, CharTraitsI8>) -> bool {
    if name.empty() {
        return false;
    }
    // Historically, we effectively used [0-9A-Za-z_]+ to validate; that
    // followed Python 2 except for not restricting the first character.
    // As of Python 3, Unicode characters beyond ASCII are also allowed;
    // accordingly, we permit the Lu, Ll, Lt, Lm, Lo, Nl, Mn, Mc, Nd and
    // Pc categories, but again without restricting the first character.
    // Also, Unicode normalization (e.g. NFKC) isn't performed: Python 3
    // performs it for identifiers, but seemingly not for capture names;
    // if they start doing that for capture names, we won't follow suit.
    if IS_VALID_CAPTURE_NAME_CC_GUARD.begin() {
        *IS_VALID_CAPTURE_NAME_CC.start() = IsValidCaptureNameClosure::call(&IsValidCaptureNameClosure { _empty: 0 });
        IS_VALID_CAPTURE_NAME_CC_GUARD.end();
    }
    let mut t = name;
    let mut r: i32 = 0;
    while !t.empty() {
        if string_view_to_rune(&raw mut r, &raw mut t, std::ptr::null_mut::<RegexpStatus>()) < 0 {
            return false;
        }
        if CharClass::contains(*IS_VALID_CAPTURE_NAME_CC.p(), r) {
            continue;
        }
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValidCaptureNameClosure {
    pub _empty: u8,
}

/// Historically, we effectively used [0-9A-Za-z_]+ to validate; that
/// followed Python 2 except for not restricting the first character.
/// As of Python 3, Unicode characters beyond ASCII are also allowed;
/// accordingly, we permit the Lu, Ll, Lt, Lm, Lo, Nl, Mn, Mc, Nd and
/// Pc categories, but again without restricting the first character.
/// Also, Unicode normalization (e.g. NFKC) isn't performed: Python 3
/// performs it for identifiers, but seemingly not for capture names;
/// if they start doing that for capture names, we won't follow suit.
pub static IS_VALID_CAPTURE_NAME_CC: rt::Late<*const CharClass> = rt::Late::zeroed();

pub static IS_VALID_CAPTURE_NAME_CC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl IsValidCaptureNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut CharClass {
        rt::object!(ccb = CharClassBuilder::construct());
        {
            rt::local!(t, [*const i8; 10]);
            *(t as *mut *const i8) = c"Lu".as_ptr();
            *(t as *mut *const i8).add(1) = c"Ll".as_ptr();
            *(t as *mut *const i8).add(2) = c"Lt".as_ptr();
            *(t as *mut *const i8).add(3) = c"Lm".as_ptr();
            *(t as *mut *const i8).add(4) = c"Lo".as_ptr();
            *(t as *mut *const i8).add(5) = c"Nl".as_ptr();
            *(t as *mut *const i8).add(6) = c"Mn".as_ptr();
            *(t as *mut *const i8).add(7) = c"Mc".as_ptr();
            *(t as *mut *const i8).add(8) = c"Nd".as_ptr();
            *(t as *mut *const i8).add(9) = c"Pc".as_ptr();
            let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 10 };
            for at_1 in rt::each(range.begin(), range.end()) {
                let group = basic_string_view::<i8, CharTraitsI8>::from_s(*at_1);
                add_u_group(
                    ccb,
                    lookup_group(group, UNICODE_GROUPS.p() as *const UGroup, *NUM_UNICODE_GROUPS.p()),
                    1,
                    Regexp::NO_PARSE_FLAGS,
                );
            }
        }
        CharClassBuilder::get_char_class(ccb)
    }
}

impl ParseState {
    /// Parse a Perl flag set or non-capturing group from s.
    /// Parses a Perl flag setting or non-capturing group or both,
    /// like (?i) or (?: or (?i:.  Removes from s, updates parse state.
    /// The caller must check that s begins with "(?".
    /// Returns true on success.  If the Perl flag is not
    /// well-formed or not supported, sets status and returns false.
    pub unsafe fn parse_perl_flags(this: *mut Self, s: *mut basic_string_view<i8, CharTraitsI8>) -> bool {
        let mut t = *s;
        // Caller is supposed to check this.
        if bitand((*this).flags, Regexp::PERL_X) == 0
            || t.size() < 2
            || *t.index(0) as u8 != b'('
            || *t.index(1) as u8 != b'?'
        {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpInternalError);
            {
                rt::temp!(t_2, LogMessage);
                construct_with_file_and_severity(
                    t_2.p(),
                    c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                    2098,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::internal_stream(t_2.live()),
                    rt::literal(b"Bad call to ParseState::ParsePerlFlags\0"),
                ));
            }
            return false;
        }
        // Check for look-around assertions. This is NOT because we support them! ;)
        // As per https://github.com/google/re2/issues/468, we really want to report
        // RegexpBadPerlOp (not RegexpBadNamedCapture) for look-behind assertions.
        // Additionally, it would be nice to report not "(?<", but "(?<=" or "(?<!".
        if (t.size() > 3 && (*t.index(2) as u8 == b'=' || *t.index(2) as u8 == b'!'))
            || (t.size() > 4 && *t.index(2) as u8 == b'<' && (*t.index(3) as u8 == b'=' || *t.index(3) as u8 == b'!'))
        {
            RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpBadPerlOp);
            RegexpStatus::set_error_arg(
                (*this).status,
                basic_string_view::<i8, CharTraitsI8>::with_s(
                    t.data(),
                    if *t.index(2) as u8 == b'<' { 4i32 } else { 3i32 } as usize,
                ),
            );
            return false;
        }
        // Check for named captures, first introduced in Python's regexp library.
        // As usual, there are three slightly different syntaxes:
        //
        //   (?P<name>expr)   the original, introduced by Python
        //   (?<name>expr)    the .NET alteration, adopted by Perl 5.10
        //   (?'name'expr)    another .NET alteration, adopted by Perl 5.10
        //
        // Perl 5.10 gave in and implemented the Python version too,
        // but they claim that the last two are the preferred forms.
        // PCRE and languages based on it (specifically, PHP and Ruby)
        // support all three as well.  EcmaScript 4 uses only the Python form.
        //
        // In both the open source world (via Code Search) and the
        // Google source tree, (?P<name>expr) and (?<name>expr) are the
        // dominant forms of named captures and both are supported.
        if (t.size() > 4 && *t.index(2) as u8 == b'P' && *t.index(3) as u8 == b'<')
            || (t.size() > 3 && *t.index(2) as u8 == b'<')
        {
            // Pull out name.
            let begin = if *t.index(2) as u8 == b'P' { 4i32 } else { 3i32 } as usize;
            let end = t.find_i8(b'>' as i8, begin);
            if end == usize::MAX {
                if !is_valid_utf8(t, (*this).status) {
                    return false;
                }
                RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpBadNamedCapture);
                RegexpStatus::set_error_arg((*this).status, t);
                return false;
            }
            let capture = basic_string_view::<i8, CharTraitsI8>::with_s(t.data(), end.wrapping_add(1));
            let name = basic_string_view::<i8, CharTraitsI8>::with_s(t.data().add(begin), end.wrapping_sub(begin));
            if !is_valid_utf8(name, (*this).status) {
                return false;
            }
            if !is_valid_capture_name(name) {
                RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpBadNamedCapture);
                RegexpStatus::set_error_arg((*this).status, capture);
                return false;
            }
            if !Self::do_left_paren(this, name) {
                // do_left_paren's failure set status.
                return false;
            }
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(s, capture.size());
            return true;
        }
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // "(?"
        let mut negated = false;
        let mut sawflags = false;
        let mut nflags = (*this).flags as i32;
        let mut c: i32 = 0;
        'bad_perl_op: {
            let mut done = false;
            while !done {
                if t.empty() {
                    break 'bad_perl_op;
                }
                if string_view_to_rune(&raw mut c, &raw mut t, (*this).status) < 0 {
                    return false;
                }
                match c {
                    // Parse flags.
                    105 /* 'i' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= bitnot(Regexp::FOLD_CASE) as i32;
                        } else {
                            nflags |= Regexp::FOLD_CASE as i32;
                        }
                    }
                    // opposite of our ONE_LINE
                    109 /* 'm' */ => {
                        sawflags = true;
                        if negated {
                            nflags |= Regexp::ONE_LINE as i32;
                        } else {
                            nflags &= bitnot(Regexp::ONE_LINE) as i32;
                        }
                    }
                    115 /* 's' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= bitnot(Regexp::DOT_NL) as i32;
                        } else {
                            nflags |= Regexp::DOT_NL as i32;
                        }
                    }
                    85 /* 'U' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= bitnot(Regexp::NON_GREEDY) as i32;
                        } else {
                            nflags |= Regexp::NON_GREEDY as i32;
                        }
                    }
                    // Negation
                    45 /* '-' */ => {
                        if negated {
                            break 'bad_perl_op;
                        }
                        negated = true;
                        sawflags = false;
                    }
                    // Open new group.
                    58 /* ':' */ => {
                        if !Self::do_left_paren_no_capture(this) {
                            // do_left_paren_no_capture's failure set status.
                            return false;
                        }
                        done = true;
                    }
                    // Finish flags.
                    41 /* ')' */ => {
                        done = true;
                    }
                    _ => break 'bad_perl_op,
                }
            }
            if negated && !sawflags {
                break 'bad_perl_op;
            }
            (*this).flags = nflags as ParseFlags;
            *s = t;
            return true;
        }
        RegexpStatus::set_code((*this).status, RegexpStatusCode::RegexpBadPerlOp);
        RegexpStatus::set_error_arg(
            (*this).status,
            basic_string_view::<i8, CharTraitsI8>::with_s((*s).data(), rt::ptr_diff(t.data(), (*s).data()) as usize),
        );
        false
    }
}

/// Converts latin1 (assumed to be encoded as Latin1 bytes)
/// into UTF8 encoding in string.
/// Can't use EncodingUtils::EncodeLatin1AsUTF8 because it is
/// deprecated and because it rejects code points 0x80-0x9F.
pub unsafe fn convert_latin1_to_utf8(latin1: basic_string_view<i8, CharTraitsI8>, utf: *mut basic_string<i8>) {
    let mut buf = rt::room!([i8; UT_FMAX as usize]);
    <basic_string<i8>>::clear(utf);
    for i in 0..latin1.size() {
        let r = *latin1.index(i) as i32 & 0xFF;
        let n = runetochar(&raw mut buf as *mut i8, &raw const r);
        <basic_string<i8>>::append_with_n(utf, &raw mut buf as *const i8, n as usize);
    }
}

impl Regexp {
    /// Parses string s to produce regular expression, returned.
    /// Caller must release return value with re->decref().
    /// On failure, sets *status (if status != NULL) and returns NULL.
    /// Parses the regular expression given by s,
    /// returning the corresponding Regexp tree.
    /// The caller must Decref the return value when done with it.
    /// Returns NULL on error.
    pub unsafe fn parse(
        s: basic_string_view<i8, CharTraitsI8>,
        global_flags: ParseFlags,
        mut status: *mut RegexpStatus,
    ) -> *mut Self {
        let mut jump: i32 = 0;
        // Make status non-NULL (easier on everyone else).
        rt::scoped!(RegexpStatus, xstatus = RegexpStatus::new());
        if status.is_null() {
            status = &raw mut xstatus;
        }
        rt::object!(ps = ParseState::construct(global_flags, s, status));
        let mut t = s;
        // Convert regexp to UTF-8 (easier on the rest of the parser).
        if bitand(global_flags, Self::LATIN1) != 0 {
            let tmp = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::construct(tmp);
            convert_latin1_to_utf8(t, tmp);
            RegexpStatus::set_tmp(status, tmp);
            t = <basic_string<i8>>::to_string_view(tmp);
        }
        if bitand(global_flags, Self::LITERAL) != 0 {
            // Special parse loop for literal string.
            while !t.empty() {
                let mut r: i32 = 0;
                if string_view_to_rune(&raw mut r, &raw mut t, status) < 0 {
                    return std::ptr::null_mut::<Self>();
                }
                if !ParseState::push_literal(ps, r) {
                    return std::ptr::null_mut::<Self>();
                }
            }
            return ParseState::do_finish(ps);
        }
        let mut lastunary = basic_string_view::<i8, CharTraitsI8>::new();
        while !t.empty() {
            let mut isunary = basic_string_view::<i8, CharTraitsI8>::new();
            'break2: {
                'switch: {
                    jump = match *t.index(0) as u8 {
                        b'(' => 2,
                        b'|' => 3,
                        b')' => 4,
                        b'^' => 5,
                        b'$' => 6,
                        b'.' => 7,
                        b'[' => 8,
                        b'*' => 9,
                        b'+' => 10,
                        b'?' => 11,
                        b'{' => 12,
                        b'\\' => 13,
                        _ => 1,
                    };
                    'case: {
                        'case2: {
                            'case3: {
                                'case4: {
                                    'case5: {
                                        'case6: {
                                            'case7: {
                                                'case8: {
                                                    'case9: {
                                                        'case10: {
                                                            match jump {
                                                                1 => {
                                                                    jump = 0;
                                                                }
                                                                2 => {
                                                                    jump = 0;
                                                                    break 'case10;
                                                                }
                                                                3 => {
                                                                    jump = 0;
                                                                    break 'case9;
                                                                }
                                                                4 => {
                                                                    jump = 0;
                                                                    break 'case8;
                                                                }
                                                                5 => {
                                                                    jump = 0;
                                                                    break 'case7;
                                                                }
                                                                6 => {
                                                                    jump = 0;
                                                                    break 'case6;
                                                                }
                                                                7 => {
                                                                    jump = 0;
                                                                    break 'case5;
                                                                }
                                                                8 => {
                                                                    jump = 0;
                                                                    break 'case4;
                                                                }
                                                                9 => {
                                                                    jump = 0;
                                                                    break 'case3;
                                                                }
                                                                10 => {
                                                                    jump = 10;
                                                                    break 'case3;
                                                                }
                                                                11 => {
                                                                    jump = 11;
                                                                    break 'case3;
                                                                }
                                                                12 => {
                                                                    jump = 0;
                                                                    break 'case2;
                                                                }
                                                                13 => {
                                                                    jump = 0;
                                                                    break 'case;
                                                                }
                                                                _ => {}
                                                            }
                                                            let mut r: i32 = 0;
                                                            if string_view_to_rune(&raw mut r, &raw mut t, status) < 0 {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            if !ParseState::push_literal(ps, r) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            break 'switch;
                                                        }
                                                        // "(?" introduces Perl escape.
                                                        if bitand(ParseState::flags(ps), Self::PERL_X) != 0
                                                            && (t.size() >= 2 && *t.index(1) as u8 == b'?')
                                                        {
                                                            // Flag changes and non-capturing groups.
                                                            if !ParseState::parse_perl_flags(ps, &raw mut t) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            break 'switch;
                                                        }
                                                        if bitand(ParseState::flags(ps), Self::NEVER_CAPTURE) != 0 {
                                                            if !ParseState::do_left_paren_no_capture(ps) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                        } else if !ParseState::do_left_paren(
                                                            ps,
                                                            basic_string_view::<i8, CharTraitsI8>::new(),
                                                        ) {
                                                            return std::ptr::null_mut::<Self>();
                                                        }
                                                        basic_string_view::<i8, CharTraitsI8>::remove_prefix(
                                                            &raw mut t, 1,
                                                        ); // '('
                                                        break 'switch;
                                                    }
                                                    if !ParseState::do_vertical_bar(ps) {
                                                        return std::ptr::null_mut::<Self>();
                                                    }
                                                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '|'
                                                    break 'switch;
                                                }
                                                if !ParseState::do_right_paren(ps) {
                                                    return std::ptr::null_mut::<Self>();
                                                }
                                                basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // ')'
                                                break 'switch;
                                            }
                                            if !ParseState::push_caret(ps) {
                                                return std::ptr::null_mut::<Self>();
                                            }
                                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '^'
                                            break 'switch;
                                        }
                                        if !ParseState::push_dollar(ps) {
                                            return std::ptr::null_mut::<Self>();
                                        }
                                        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '$'
                                        break 'switch;
                                    }
                                    if !ParseState::push_dot(ps) {
                                        return std::ptr::null_mut::<Self>();
                                    }
                                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '.'
                                    break 'switch;
                                }
                                // Character class.
                                let mut re = std::ptr::null_mut::<Self>();
                                if !ParseState::parse_char_class(ps, &raw mut t, &raw mut re, status) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                if !ParseState::push_regexp(ps, re) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                break 'switch;
                            }
                            // Zero or more.
                            let mut op: RegexpOp = 0;
                            'rep: {
                                'case3: {
                                    'case4: {
                                        match jump {
                                            10 => {
                                                jump = 0;
                                                break 'case4;
                                            }
                                            11 => {
                                                jump = 0;
                                                break 'case3;
                                            }
                                            _ => {}
                                        }
                                        op = REGEXP_STAR;
                                        break 'rep;
                                    }
                                    // One or more.
                                    op = REGEXP_PLUS;
                                    break 'rep;
                                }
                                // Zero or one.
                                op = REGEXP_QUEST;
                            }
                            let mut opstr = t;
                            let mut nongreedy = false;
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '*' or '+' or '?'
                            if bitand(ParseState::flags(ps), Self::PERL_X) != 0 {
                                if !t.empty() && *t.index(0) as u8 == b'?' {
                                    nongreedy = true;
                                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '?'
                                }
                                if !lastunary.empty() {
                                    // In Perl it is not allowed to stack repetition operators:
                                    //   a** is a syntax error, not a double-star.
                                    // (and a++ means something else entirely, which we don't support!)
                                    RegexpStatus::set_code(status, RegexpStatusCode::RegexpRepeatOp);
                                    RegexpStatus::set_error_arg(
                                        status,
                                        basic_string_view::<i8, CharTraitsI8>::with_s(
                                            lastunary.data(),
                                            rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                        ),
                                    );
                                    return std::ptr::null_mut::<Self>();
                                }
                            }
                            opstr = basic_string_view::<i8, CharTraitsI8>::with_s(
                                opstr.data(),
                                rt::ptr_diff(t.data(), opstr.data()) as usize,
                            );
                            if !ParseState::push_repeat_op(ps, op, opstr, nongreedy) {
                                return std::ptr::null_mut::<Self>();
                            }
                            isunary = opstr;
                            break 'switch;
                        }
                        // Counted repetition.
                        let mut lo: i32 = 0;
                        let mut hi: i32 = 0;
                        let mut opstr = t;
                        if !maybe_parse_repetition(&raw mut t, &raw mut lo, &raw mut hi) {
                            // Treat like a literal.
                            if !ParseState::push_literal(ps, b'{' as i32) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '{'
                            break 'switch;
                        }
                        let mut nongreedy = false;
                        if bitand(ParseState::flags(ps), Self::PERL_X) != 0 {
                            if !t.empty() && *t.index(0) as u8 == b'?' {
                                nongreedy = true;
                                basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 1); // '?'
                            }
                            if !lastunary.empty() {
                                // Not allowed to stack repetition operators.
                                RegexpStatus::set_code(status, RegexpStatusCode::RegexpRepeatOp);
                                RegexpStatus::set_error_arg(
                                    status,
                                    basic_string_view::<i8, CharTraitsI8>::with_s(
                                        lastunary.data(),
                                        rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                    ),
                                );
                                return std::ptr::null_mut::<Self>();
                            }
                        }
                        opstr = basic_string_view::<i8, CharTraitsI8>::with_s(
                            opstr.data(),
                            rt::ptr_diff(t.data(), opstr.data()) as usize,
                        );
                        if !ParseState::push_repetition(ps, lo, hi, opstr, nongreedy) {
                            return std::ptr::null_mut::<Self>();
                        }
                        isunary = opstr;
                        break 'switch;
                    }
                    // Escaped character or Perl sequence.
                    // \b and \B: word boundary or not
                    if bitand(ParseState::flags(ps), Self::PERL_B) != 0
                        && t.size() >= 2
                        && (*t.index(1) as u8 == b'b' || *t.index(1) as u8 == b'B')
                    {
                        if !ParseState::push_word_boundary(ps, *t.index(1) as u8 == b'b') {
                            return std::ptr::null_mut::<Self>();
                        }
                        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'b'
                        break 'switch;
                    }
                    if bitand(ParseState::flags(ps), Self::PERL_X) != 0 && t.size() >= 2 {
                        if *t.index(1) as u8 == b'A' {
                            if !ParseState::push_simple_op(ps, REGEXP_BEGIN_TEXT) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'A'
                            break 'switch;
                        }
                        if *t.index(1) as u8 == b'z' {
                            if !ParseState::push_simple_op(ps, REGEXP_END_TEXT) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'z'
                            break 'switch;
                        }
                        // Do not recognize \Z, because this library can't
                        // implement the exact Perl/PCRE semantics.
                        // (This library treats "(?-m)$" as \z, even though
                        // in Perl and PCRE it is equivalent to \Z.)

                        if *t.index(1) as u8 == b'C' {
                            // \C: any byte [sic]
                            if !ParseState::push_simple_op(ps, REGEXP_ANY_BYTE) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'C'
                            break 'switch;
                        }
                        if *t.index(1) as u8 == b'Q' {
                            // \Q ... \E: the ... is always literals
                            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'Q'
                            while !t.empty() {
                                if t.size() >= 2 && *t.index(0) == 92 && *t.index(1) as u8 == b'E' {
                                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut t, 2); // '\\', 'E'
                                    break;
                                }
                                let mut r: i32 = 0;
                                if string_view_to_rune(&raw mut r, &raw mut t, status) < 0 {
                                    return std::ptr::null_mut::<Self>();
                                }
                                if !ParseState::push_literal(ps, r) {
                                    return std::ptr::null_mut::<Self>();
                                }
                            }
                            break 'switch;
                        }
                    }
                    if t.size() >= 2 && (*t.index(1) as u8 == b'p' || *t.index(1) as u8 == b'P') {
                        let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
                        Self::construct(p_2, REGEXP_CHAR_CLASS, bitand(ParseState::flags(ps), bitnot(Self::FOLD_CASE)));
                        let mut re = p_2;
                        let p_3 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                        CharClassBuilder::construct(p_3);
                        (*re).ccb = p_3;
                        match parse_unicode_group(&raw mut t, ParseState::flags(ps), (*re).ccb, status) {
                            ParseStatus::ParseOk => {
                                if !ParseState::push_regexp(ps, re) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                break 'break2;
                            }
                            ParseStatus::ParseError => {
                                Self::decref(re);
                                return std::ptr::null_mut::<Self>();
                            }
                            ParseStatus::ParseNothing => {
                                Self::decref(re);
                            }
                        }
                    }
                    let g = maybe_parse_perl_cc_escape(&raw mut t, ParseState::flags(ps));
                    if !g.is_null() {
                        let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
                        Self::construct(p_2, REGEXP_CHAR_CLASS, bitand(ParseState::flags(ps), bitnot(Self::FOLD_CASE)));
                        let mut re = p_2;
                        let p_3 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                        CharClassBuilder::construct(p_3);
                        (*re).ccb = p_3;
                        add_u_group((*re).ccb, g, (*g).sign, ParseState::flags(ps));
                        if !ParseState::push_regexp(ps, re) {
                            return std::ptr::null_mut::<Self>();
                        }
                        break 'switch;
                    }
                    let mut r: i32 = 0;
                    if !parse_escape(&raw mut t, &raw mut r, status, ParseState::rune_max(ps)) {
                        return std::ptr::null_mut::<Self>();
                    }
                    if !ParseState::push_literal(ps, r) {
                        return std::ptr::null_mut::<Self>();
                    }
                }
            }
            lastunary = isunary;
        }
        ParseState::do_finish(ps)
    }
}

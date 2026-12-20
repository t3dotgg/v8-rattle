// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/parse.cc

use crate::imports::{ctor_i8_ptr_i32_LogSeverity, op_shl};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__tree_const_iterator_RuneRange_47c9;
use crate::lib::__vector::vector::{vector_Frame, vector_Splice};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::ascii::{ascii_isalnum, ascii_isdigit};
use crate::third_party::re2::src::re2::perl_groups::{num_perl_groups, num_posix_groups, perl_groups, posix_groups};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, CharClassBuilder, Regexp, RegexpOp, RegexpStatus, Regexp_ParseFlags, RuneRange, kMaxRegexpOp,
    kRegexpAlternate, kRegexpAnyByte, kRegexpAnyChar, kRegexpBadCharRange, kRegexpBadEscape, kRegexpBadNamedCapture,
    kRegexpBadPerlOp, kRegexpBadUTF8, kRegexpBeginLine, kRegexpBeginText, kRegexpCapture, kRegexpCharClass,
    kRegexpConcat, kRegexpEmptyMatch, kRegexpEndLine, kRegexpEndText, kRegexpInternalError, kRegexpLiteral,
    kRegexpLiteralString, kRegexpMissingBracket, kRegexpMissingParen, kRegexpNoMatch, kRegexpNoWordBoundary,
    kRegexpPlus, kRegexpQuest, kRegexpRepeat, kRegexpRepeatArgument, kRegexpRepeatOp, kRegexpRepeatSize, kRegexpStar,
    kRegexpTrailingBackslash, kRegexpUnexpectedParen, kRegexpWordBoundary, op_and, op_not, op_or, op_xor,
};
use crate::third_party::re2::src::re2::unicode_casefold::{
    CaseFold, EvenOdd, EvenOddSkip, OddEven, OddEvenSkip, num_unicode_casefold, unicode_casefold,
};
use crate::third_party::re2::src::re2::unicode_groups::{UGroup, URange16, URange32, num_unicode_groups, unicode_groups};
use crate::third_party::re2::src::re2::walker::Regexp_Walker;
use crate::third_party::re2::src::util::rune::{chartorune, fullrune, runetochar};
use crate::third_party::re2::src::util::utf::{Runeerror, Runemax, Runeself, UTFmax};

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
pub static maximum_repeat_count: rt::Global<i32> = rt::Global::new(1000);

impl Regexp {
    /// Controls the maximum repeat count permitted by the parser.
    /// FOR FUZZING ONLY.
    pub unsafe fn FUZZING_ONLY_set_maximum_repeat_count(i: i32) { *maximum_repeat_count.p() = i; }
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
// the stack (DoConcatenation).
// Scanning a right parenthesis causes the parser to act as though it
// has seen a vertical bar, which then leaves the top of the stack in the
// form LeftParen regexp VerticalBar regexp VerticalBar ... regexp VerticalBar.
// The parser pops all this off the stack and creates an alternation of the
// regexps (DoAlternation).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regexp_ParseState {
    pub flags_: Regexp_ParseFlags,
    pub whole_regexp_: basic_string_view<i8, char_traits_i8>,
    pub status_: *mut RegexpStatus,
    pub stacktop_: *mut Regexp,
    /// number of capturing parens seen
    pub ncap_: i32,
    /// maximum char value for this encoding
    pub rune_max_: i32,
}

impl rt::Destroy for Regexp_ParseState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regexp_ParseState) { Regexp_ParseState::dtor(this) }
}

impl Regexp_ParseState {
    #[inline]
    pub unsafe fn flags(this: *mut Self) -> Regexp_ParseFlags { (*this).flags_ }

    #[inline]
    pub unsafe fn rune_max(this: *mut Self) -> i32 { (*this).rune_max_ }
}

/// Pseudo-operators - only on parse stack.
pub const kLeftParen: RegexpOp = (kMaxRegexpOp as i32 + 1) as RegexpOp;

pub const kVerticalBar: RegexpOp = (kMaxRegexpOp as i32 + 2) as RegexpOp;

impl Regexp_ParseState {
    pub unsafe fn ctor(
        this: *mut Self,
        flags: Regexp_ParseFlags,
        whole_regexp: basic_string_view<i8, char_traits_i8>,
        status: *mut RegexpStatus,
    ) {
        (*this).flags_ = flags;
        (*this).whole_regexp_ = whole_regexp;
        (*this).status_ = status;
        (*this).stacktop_ = std::ptr::null_mut::<Regexp>();
        (*this).ncap_ = 0;
        if op_and((*this).flags_, Regexp::Latin1) != 0 {
            (*this).rune_max_ = 0xFF;
        } else {
            (*this).rune_max_ = Runemax as i32;
        }
    }

    /// Cleans up by freeing all the regexps on the stack.
    pub unsafe fn dtor(this: *mut Self) {
        let mut next = std::ptr::null_mut::<Regexp>();
        let mut re = (*this).stacktop_;
        while !re.is_null() {
            next = (*re).down_;
            (*re).down_ = std::ptr::null_mut::<Regexp>();
            if Regexp::op(re) == kLeftParen {
                let p_1 = *(*re).name_();
                if !p_1.is_null() {
                    <basic_string<i8>>::__Cr_dtor_8796b(p_1);
                    rt::operator_delete(p_1 as *mut rt::c_void);
                }
            }
            Regexp::Decref(re);
            re = next;
        }
    }

    /// Finishes the regexp if necessary, preparing it for use
    /// in a more complicated expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    /// Finishes the regexp if necessary, preparing it for use in
    /// a more complex expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    pub unsafe fn FinishRegexp(this: *mut Self, re: *mut Regexp) -> *mut Regexp {
        if re.is_null() {
            return std::ptr::null_mut::<Regexp>();
        }
        (*re).down_ = std::ptr::null_mut::<Regexp>();
        if (*re).op_ as i32 == kRegexpCharClass as i32 && !(*re).ccb_.is_null() {
            let ccb = (*re).ccb_;
            (*re).ccb_ = std::ptr::null_mut::<CharClassBuilder>();
            (*re).cc_ = CharClassBuilder::GetCharClass(ccb);
            if !ccb.is_null() {
                CharClassBuilder::dtor(ccb);
                rt::operator_delete(ccb as *mut rt::c_void);
            }
        }
        re
    }

    // Parse methods.  All public methods return a bool saying
    // whether parsing should continue.  If a method returns
    // false, it has set fields in *status_, and the parser
    // should return NULL.

    /// Pushes the given regular expression onto the stack.
    /// Could check for too much memory used here.
    pub unsafe fn PushRegexp(this: *mut Self, mut re: *mut Regexp) -> bool {
        Self::MaybeConcatString(this, -1, Regexp::NoParseFlags);
        // Special case: a character class of one character is just
        // a literal.  This is a common idiom for escaping
        // single characters (e.g., [.] instead of \.), and some
        // analysis does better with fewer character classes.
        // Similarly, [Aa] can be rewritten as a literal A with ASCII case folding.
        if (*re).op_ as i32 == kRegexpCharClass as i32 && !(*re).ccb_.is_null() {
            CharClassBuilder::RemoveAbove((*re).ccb_, (*this).rune_max_);
            if CharClassBuilder::size((*re).ccb_) == 1 {
                let r = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&CharClassBuilder::begin(
                    (*re).ccb_,
                )))
                .lo;
                Regexp::Decref(re);
                let p_1 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(p_1, kRegexpLiteral, (*this).flags_);
                re = p_1;
                *(*re).rune_() = r;
            } else if CharClassBuilder::size((*re).ccb_) == 2 {
                let r = (*__tree_const_iterator_RuneRange_47c9::__Cr_op_arrow_const_c1c25(&CharClassBuilder::begin(
                    (*re).ccb_,
                )))
                .lo;
                if b'A' as i32 <= r
                    && r <= b'Z' as i32
                    && CharClassBuilder::Contains((*re).ccb_, r.wrapping_add(b'a' as i32).wrapping_sub(b'A' as i32))
                {
                    Regexp::Decref(re);
                    let p_2 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                    Regexp::ctor(p_2, kRegexpLiteral, op_or((*this).flags_, Regexp::FoldCase));
                    re = p_2;
                    *(*re).rune_() = r.wrapping_add(b'a' as i32).wrapping_sub(b'A' as i32);
                }
            }
        }
        if !Self::IsMarker(this, Regexp::op(re)) {
            (*re).simple_ = Regexp::ComputeSimple(re) as u8;
        }
        (*re).down_ = (*this).stacktop_;
        (*this).stacktop_ = re;
        true
    }
}

/// Returns the CaseFold* in the tables that contains rune.
/// If rune is not in the tables, returns the first CaseFold* after rune.
/// If rune is larger than any value in the tables, returns NULL.
/// Searches the case folding tables and returns the CaseFold* that contains r.
/// If there isn't one, returns the CaseFold* with smallest f->lo bigger than r.
/// If there isn't one, returns NULL.
pub unsafe fn LookupCaseFold(mut f: *const CaseFold, mut n: i32, r: i32) -> *const CaseFold {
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
            f = f.offset(m.wrapping_add(1) as isize);
            n = n.wrapping_sub(m.wrapping_add(1));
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
pub unsafe fn ApplyFold(f: *const CaseFold, r: i32) -> i32 {
    match (*f).delta {
        // even <-> odd but only applies to every other
        // even <-> odd
        EvenOddSkip | EvenOdd => {
            if (*f).delta == EvenOddSkip {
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
        OddEvenSkip | OddEven => {
            if (*f).delta == OddEvenSkip {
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
///   CycleFoldRune('A') = 'a'
///   CycleFoldRune('a') = 'A'
///
///   CycleFoldRune('K') = 'k'
///   CycleFoldRune('k') = 0x212A (Kelvin)
///   CycleFoldRune(0x212A) = 'K'
///
///   CycleFoldRune('?') = '?'
pub unsafe fn CycleFoldRune(r: i32) -> i32 {
    let f = LookupCaseFold(unicode_casefold.p() as *const CaseFold, *num_unicode_casefold.p(), r);
    if f.is_null() || r < (*f).lo {
        return r;
    }
    ApplyFold(f, r)
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
pub unsafe fn AddFoldedRangeLatin1(cc: *mut CharClassBuilder, mut lo: i32, hi: i32) {
    while lo <= hi {
        CharClassBuilder::AddRange(cc, lo, lo);
        if b'A' as i32 <= lo && lo <= b'Z' as i32 {
            CharClassBuilder::AddRange(
                cc,
                lo.wrapping_sub(b'A' as i32).wrapping_add(b'a' as i32),
                lo.wrapping_sub(b'A' as i32).wrapping_add(b'a' as i32),
            );
        }
        if b'a' as i32 <= lo && lo <= b'z' as i32 {
            CharClassBuilder::AddRange(
                cc,
                lo.wrapping_sub(b'a' as i32).wrapping_add(b'A' as i32),
                lo.wrapping_sub(b'a' as i32).wrapping_add(b'A' as i32),
            );
        }
        lo = lo.wrapping_add(1);
    }
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
/// If lo-hi is already in the class, assume that the fold-equivalent
/// chars are there too, so there's no work to do.
pub unsafe fn AddFoldedRange(cc: *mut CharClassBuilder, mut lo: i32, hi: i32, depth: i32) {
    // AddFoldedRange calls itself recursively for each rune in the fold cycle.
    // Most folding cycles are small: there aren't any bigger than four in the
    // current Unicode tables.  make_unicode_casefold.py checks that
    // the cycles are not too long, and we double-check here using depth.
    if depth > 10 {
        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                363,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<34>(
                LogMessage::InternalStream(t_1.live()),
                c"AddFoldedRange recurses too much.".as_ptr() as *const [i8; 34],
            ));
        }
        return;
    }
    // lo-hi was already there? we're done
    if !CharClassBuilder::AddRange(cc, lo, hi) {
        return;
    }
    while lo <= hi {
        let f = LookupCaseFold(unicode_casefold.p() as *const CaseFold, *num_unicode_casefold.p(), lo);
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
            EvenOdd => {
                if lo1 % 2 == 1 {
                    lo1 = lo1.wrapping_sub(1);
                }
                if hi1 % 2 == 0 {
                    hi1 = hi1.wrapping_add(1);
                }
            }
            OddEven => {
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
        AddFoldedRange(cc, lo1, hi1, depth.wrapping_add(1));
        // Pick up where this fold left off.
        lo = (*f).hi.wrapping_add(1);
    }
}

impl Regexp_ParseState {
    /// Pushes the literal rune r onto the stack.
    pub unsafe fn PushLiteral(this: *mut Self, mut r: i32) -> bool {
        // Do case folding if needed.
        if op_and((*this).flags_, Regexp::FoldCase) != 0 {
            if op_and((*this).flags_, Regexp::Latin1) != 0
                && ((b'A' as i32 <= r && r <= b'Z' as i32) || (b'a' as i32 <= r && r <= b'z' as i32))
            {
                let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(re, kRegexpCharClass, op_and((*this).flags_, op_not(Regexp::FoldCase)));
                let p_2 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                CharClassBuilder::ctor(p_2);
                (*re).ccb_ = p_2;
                AddFoldedRangeLatin1((*re).ccb_, r, r);
                return Self::PushRegexp(this, re);
            }
            if op_and((*this).flags_, Regexp::Latin1) == 0 && CycleFoldRune(r) != r {
                let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(re, kRegexpCharClass, op_and((*this).flags_, op_not(Regexp::FoldCase)));
                let p_4 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                CharClassBuilder::ctor(p_4);
                (*re).ccb_ = p_4;
                let r1 = r;
                loop {
                    if op_and((*this).flags_, Regexp::NeverNL) == 0 || r != b'\n' as i32 {
                        CharClassBuilder::AddRange((*re).ccb_, r, r);
                    }
                    r = CycleFoldRune(r);
                    if r == r1 {
                        break;
                    }
                }
                return Self::PushRegexp(this, re);
            }
        }
        // Exclude newline if applicable.
        if op_and((*this).flags_, Regexp::NeverNL) != 0 && r == b'\n' as i32 {
            let p_5 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(p_5, kRegexpNoMatch, (*this).flags_);
            return Self::PushRegexp(this, p_5);
        }
        // No fancy stuff worked.  Ordinary literal.
        if Self::MaybeConcatString(this, r, (*this).flags_) {
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kRegexpLiteral, (*this).flags_);
        *(*re).rune_() = r;
        Self::PushRegexp(this, re)
    }

    /// Pushes a ^ onto the stack.
    pub unsafe fn PushCaret(this: *mut Self) -> bool {
        if op_and((*this).flags_, Regexp::OneLine) != 0 {
            return Self::PushSimpleOp(this, kRegexpBeginText);
        }
        Self::PushSimpleOp(this, kRegexpBeginLine)
    }

    /// Pushes a \b (word == true) or \B (word == false) onto the stack.
    /// Pushes a \b or \B onto the stack.
    pub unsafe fn PushWordBoundary(this: *mut Self, word: bool) -> bool {
        if word {
            return Self::PushSimpleOp(this, kRegexpWordBoundary);
        }
        Self::PushSimpleOp(this, kRegexpNoWordBoundary)
    }

    /// Pushes a $ onto the stack.
    pub unsafe fn PushDollar(this: *mut Self) -> bool {
        if op_and((*this).flags_, Regexp::OneLine) != 0 {
            // Clumsy marker so that MimicsPCRE() can tell whether
            // this kRegexpEndText was a $ and not a \z.
            let oflags = (*this).flags_;
            (*this).flags_ = op_or((*this).flags_, Regexp::WasDollar);
            let ret_ = Self::PushSimpleOp(this, kRegexpEndText);
            (*this).flags_ = oflags;
            return ret_;
        }
        Self::PushSimpleOp(this, kRegexpEndLine)
    }

    /// Pushes a . onto the stack
    /// Pushes a . onto the stack.
    pub unsafe fn PushDot(this: *mut Self) -> bool {
        if op_and((*this).flags_, Regexp::DotNL) != 0 && op_and((*this).flags_, Regexp::NeverNL) == 0 {
            return Self::PushSimpleOp(this, kRegexpAnyChar);
        }
        // Rewrite . into [^\n]
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kRegexpCharClass, op_and((*this).flags_, op_not(Regexp::FoldCase)));
        let p_2 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
        CharClassBuilder::ctor(p_2);
        (*re).ccb_ = p_2;
        CharClassBuilder::AddRange((*re).ccb_, 0, b'\n' as i32 - 1);
        CharClassBuilder::AddRange((*re).ccb_, b'\n' as i32 + 1, (*this).rune_max_);
        Self::PushRegexp(this, re)
    }

    /// Pushes a regexp with the given op (and no args) onto the stack.
    pub unsafe fn PushSimpleOp(this: *mut Self, op: RegexpOp) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, op, (*this).flags_);
        Self::PushRegexp(this, re)
    }

    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// s is the name of the operator, for use in error messages.
    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// The char c is the name of the operator, for use in error messages.
    pub unsafe fn PushRepeatOp(
        this: *mut Self,
        op: RegexpOp,
        s: basic_string_view<i8, char_traits_i8>,
        nongreedy: bool,
    ) -> bool {
        if (*this).stacktop_.is_null() || Self::IsMarker(this, Regexp::op((*this).stacktop_)) {
            RegexpStatus::set_code((*this).status_, kRegexpRepeatArgument);
            RegexpStatus::set_error_arg((*this).status_, s);
            return false;
        }
        let mut fl = (*this).flags_;
        if nongreedy {
            fl = op_xor(fl, Regexp::NonGreedy);
        }
        // Squash **, ++ and ??. Regexp::Star() et al. handle this too, but
        // they're mostly for use during simplification, not during parsing.
        if op == Regexp::op((*this).stacktop_) && fl == Regexp::parse_flags((*this).stacktop_) {
            return true;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is a repeat, we just have to check that stacktop_->op() is too,
        // then adjust stacktop_.
        if (Regexp::op((*this).stacktop_) == kRegexpStar
            || Regexp::op((*this).stacktop_) == kRegexpPlus
            || Regexp::op((*this).stacktop_) == kRegexpQuest)
            && fl == Regexp::parse_flags((*this).stacktop_)
        {
            (*(*this).stacktop_).op_ = kRegexpStar as u8;
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, op, fl);
        Regexp::AllocSub(re, 1);
        (*re).down_ = (*(*this).stacktop_).down_;
        *Regexp::sub(re).add(0) = Self::FinishRegexp(this, (*this).stacktop_);
        (*re).simple_ = Regexp::ComputeSimple(re) as u8;
        (*this).stacktop_ = re;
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
    pub base: Regexp_Walker<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepetitionWalker_vtable {
    pub destroy: unsafe fn(*mut RepetitionWalker),
    pub delete: unsafe fn(*mut RepetitionWalker),
    pub PreVisit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut RepetitionWalker, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut RepetitionWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for RepetitionWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepetitionWalker) { RepetitionWalker::dtor(this) }
}

pub static RepetitionWalker_VTABLE: rt::Const<(rt::VTable<RepetitionWalker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RepetitionWalker_vtable {
        destroy: RepetitionWalker::dtor,
        delete: |p0| unsafe {
            RepetitionWalker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: RepetitionWalker::PreVisit,
        PostVisit: RepetitionWalker::PostVisit,
        Copy_: |p0, p1| unsafe { Regexp_Walker::<i32>::Copy_(p0 as *mut Regexp_Walker<i32>, p1) },
        ShortVisit: RepetitionWalker::ShortVisit,
    },
},));

impl RepetitionWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Regexp_Walker::<i32>::re2_dtor_bd4dd(this as *mut Regexp_Walker<i32>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<i32>) };
        Regexp_Walker::<i32>::re2_ctor_af455(&raw mut this as *mut Regexp_Walker<i32>);
        this.base.vptr = &raw const RepetitionWalker_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 {
        let mut arg = parent_arg;
        if Regexp::op(re) == kRegexpRepeat {
            let mut m = Regexp::max(re);
            if m < 0 {
                m = Regexp::min(re);
            }
            if m > 0 {
                arg = rt::div(arg, m);
            }
        }
        arg
    }

    pub unsafe fn PostVisit(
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

    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32) -> i32 {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                582,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<36>(
                LogMessage::InternalStream(t_1.live()),
                c"RepetitionWalker::ShortVisit called".as_ptr() as *const [i8; 36],
            ));
        }
        0
    }
}

impl Regexp_ParseState {
    /// Pushes a repetition regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    pub unsafe fn PushRepetition(
        this: *mut Self,
        min: i32,
        max: i32,
        s: basic_string_view<i8, char_traits_i8>,
        nongreedy: bool,
    ) -> bool {
        if (max != -1 && max < min) || min > *maximum_repeat_count.p() || max > *maximum_repeat_count.p() {
            RegexpStatus::set_code((*this).status_, kRegexpRepeatSize);
            RegexpStatus::set_error_arg((*this).status_, s);
            return false;
        }
        if (*this).stacktop_.is_null() || Self::IsMarker(this, Regexp::op((*this).stacktop_)) {
            RegexpStatus::set_code((*this).status_, kRegexpRepeatArgument);
            RegexpStatus::set_error_arg((*this).status_, s);
            return false;
        }
        let mut fl = (*this).flags_;
        if nongreedy {
            fl = op_xor(fl, Regexp::NonGreedy);
        }
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kRegexpRepeat, fl);
        *(*re).min_() = min;
        *(*re).max_() = max;
        Regexp::AllocSub(re, 1);
        (*re).down_ = (*(*this).stacktop_).down_;
        *Regexp::sub(re).add(0) = Self::FinishRegexp(this, (*this).stacktop_);
        (*re).simple_ = Regexp::ComputeSimple(re) as u8;
        (*this).stacktop_ = re;
        if min >= 2 || max >= 2 {
            let mut w = RepetitionWalker::new();
            let _w = rt::guard(&raw mut w);
            if Regexp_Walker::<i32>::Walk(&raw mut w.base, (*this).stacktop_, *maximum_repeat_count.p()) == 0 {
                RegexpStatus::set_code((*this).status_, kRegexpRepeatSize);
                RegexpStatus::set_error_arg((*this).status_, s);
                return false;
            }
        }
        true
    }

    /// Checks whether a particular regexp op is a marker.
    pub unsafe fn IsMarker(this: *mut Self, op: RegexpOp) -> bool { op as i32 >= kLeftParen as i32 }

    /// Processes a left parenthesis in the input.
    /// Pushes a marker onto the stack.
    pub unsafe fn DoLeftParen(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kLeftParen, (*this).flags_);
        (*this).ncap_ = (*this).ncap_.wrapping_add(1);
        *(*re).cap_() = (*this).ncap_;
        if !name.data().is_null() {
            let p_2 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_string_view_0(p_2, name, rt::zeroed!(allocator<i8>));
            *(*re).name_() = p_2;
        }
        Self::PushRegexp(this, re)
    }

    /// Pushes a non-capturing marker onto the stack.
    pub unsafe fn DoLeftParenNoCapture(this: *mut Self) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kLeftParen, (*this).flags_);
        *(*re).cap_() = -1;
        Self::PushRegexp(this, re)
    }

    /// Processes a vertical bar in the input.
    pub unsafe fn DoVerticalBar(this: *mut Self) -> bool {
        Self::MaybeConcatString(this, -1, Regexp::NoParseFlags);
        Self::DoConcatenation(this);
        // Below the vertical bar is a list to alternate.
        // Above the vertical bar is a list to concatenate.
        // We just did the concatenation, so either swap
        // the result below the vertical bar or push a new
        // vertical bar on the stack.
        let mut r2 = std::ptr::null_mut::<Regexp>();
        let r1 = (*this).stacktop_;
        if !r1.is_null()
            && !({
                r2 = (*r1).down_;
                r2
            })
            .is_null()
            && Regexp::op(r2) == kVerticalBar
        {
            let r3 = (*r2).down_;
            if !r3.is_null() && (Regexp::op(r1) == kRegexpAnyChar || Regexp::op(r3) == kRegexpAnyChar) {
                // AnyChar is above or below the vertical bar. Let it subsume
                // the other when the other is Literal, CharClass or AnyChar.
                if Regexp::op(r3) == kRegexpAnyChar
                    && (Regexp::op(r1) == kRegexpLiteral
                        || Regexp::op(r1) == kRegexpCharClass
                        || Regexp::op(r1) == kRegexpAnyChar)
                {
                    // Discard r1.
                    (*this).stacktop_ = r2;
                    Regexp::Decref(r1);
                    return true;
                }
                if Regexp::op(r1) == kRegexpAnyChar
                    && (Regexp::op(r3) == kRegexpLiteral
                        || Regexp::op(r3) == kRegexpCharClass
                        || Regexp::op(r3) == kRegexpAnyChar)
                {
                    // Rearrange the stack and discard r3.
                    (*r1).down_ = (*r3).down_;
                    (*r2).down_ = r1;
                    (*this).stacktop_ = r2;
                    Regexp::Decref(r3);
                    return true;
                }
            }
            // Swap r1 below vertical bar (r2).
            (*r1).down_ = (*r2).down_;
            (*r2).down_ = r1;
            (*this).stacktop_ = r2;
            return true;
        }
        Self::PushSimpleOp(this, kVerticalBar)
    }

    /// Processes a right parenthesis in the input.
    pub unsafe fn DoRightParen(this: *mut Self) -> bool {
        // Finish the current concatenation and alternation.
        Self::DoAlternation(this);
        // The stack should be: LeftParen regexp
        // Remove the LeftParen, leaving the regexp,
        // parenthesized.
        let mut r2 = std::ptr::null_mut::<Regexp>();
        let r1 = (*this).stacktop_;
        if r1.is_null()
            || ({
                r2 = (*r1).down_;
                r2
            })
            .is_null()
            || Regexp::op(r2) != kLeftParen
        {
            RegexpStatus::set_code((*this).status_, kRegexpUnexpectedParen);
            RegexpStatus::set_error_arg((*this).status_, (*this).whole_regexp_);
            return false;
        }
        // Pop off r1, r2.  Will Decref or reuse below.
        (*this).stacktop_ = (*r2).down_;
        // Restore flags from when paren opened.
        let mut re = r2;
        (*this).flags_ = Regexp::parse_flags(re);
        // Rewrite LeftParen as capture if needed.
        if *(*re).cap_() > 0 {
            (*re).op_ = kRegexpCapture as u8;
            // re->cap_ is already set
            Regexp::AllocSub(re, 1);
            *Regexp::sub(re).add(0) = Self::FinishRegexp(this, r1);
            (*re).simple_ = Regexp::ComputeSimple(re) as u8;
        } else {
            Regexp::Decref(re);
            re = r1;
        }
        Self::PushRegexp(this, re)
    }

    /// Processes the end of input, returning the final regexp.
    pub unsafe fn DoFinish(this: *mut Self) -> *mut Regexp {
        Self::DoAlternation(this);
        let re = (*this).stacktop_;
        if !re.is_null() && !(*re).down_.is_null() {
            RegexpStatus::set_code((*this).status_, kRegexpMissingParen);
            RegexpStatus::set_error_arg((*this).status_, (*this).whole_regexp_);
            return std::ptr::null_mut::<Regexp>();
        }
        (*this).stacktop_ = std::ptr::null_mut::<Regexp>();
        Self::FinishRegexp(this, re)
    }
}

impl Regexp {
    /// Returns the leading regexp in re's top-level concatenation.
    /// The returned Regexp* points at re or a sub-expression of re,
    /// so it must not be used after the caller calls re->Decref().
    /// Returns the leading regexp that re starts with.
    /// The returned Regexp* points into a piece of re,
    /// so it must not be used after the caller calls re->Decref().
    pub unsafe fn LeadingRegexp(re: *mut Self) -> *mut Self {
        if Self::op(re) == kRegexpEmptyMatch {
            return std::ptr::null_mut::<Self>();
        }
        if Self::op(re) == kRegexpConcat && Self::nsub(re) >= 2 {
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == kRegexpEmptyMatch {
                return std::ptr::null_mut::<Self>();
            }
            return *sub.add(0);
        }
        re
    }

    /// Removes LeadingRegexp(re) from re and returns the remainder.
    /// Might edit re in place.
    /// Removes LeadingRegexp(re) from re and returns what's left.
    /// Consumes the reference to re and may edit it in place.
    /// If caller wants to hold on to LeadingRegexp(re),
    /// must have already Incref'ed it.
    pub unsafe fn RemoveLeadingRegexp(re: *mut Self) -> *mut Self {
        if Self::op(re) == kRegexpEmptyMatch {
            return re;
        }
        if Self::op(re) == kRegexpConcat && Self::nsub(re) >= 2 {
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == kRegexpEmptyMatch {
                return re;
            }
            Self::Decref(*sub.add(0));
            *sub.add(0) = std::ptr::null_mut::<Self>();
            if Self::nsub(re) == 2 {
                // Collapse concatenation to single regexp.
                let nre = *sub.add(1);
                *sub.add(1) = std::ptr::null_mut::<Self>();
                Self::Decref(re);
                return nre;
            }
            // 3 or more -> 2 or more.
            (*re).nsub_ = (*re).nsub_.wrapping_sub(1);
            rt::memmove(
                sub as *mut rt::c_void,
                sub.add(1) as *const rt::c_void,
                ((*re).nsub_ as usize).wrapping_mul(size_of::<*mut Self>()),
            );
            return re;
        }
        let pf = Self::parse_flags(re);
        Self::Decref(re);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, kRegexpEmptyMatch, pf);
        p_1
    }

    /// Returns the leading string that re starts with.
    /// The returned Rune* points into a piece of re,
    /// so it must not be used after the caller calls re->Decref().
    pub unsafe fn LeadingString(mut re: *mut Self, nrune: *mut i32, flags: *mut Regexp_ParseFlags) -> *mut i32 {
        while Self::op(re) == kRegexpConcat && Self::nsub(re) > 0 {
            re = *Self::sub(re).add(0);
        }
        *flags = (*re).parse_flags_ as Regexp_ParseFlags & op_or(Self::FoldCase, Self::Latin1);
        if Self::op(re) == kRegexpLiteral {
            *nrune = 1;
            return (*re).rune_();
        }
        if Self::op(re) == kRegexpLiteralString {
            *nrune = *(*re).nrunes_();
            return *(*re).runes_();
        }
        *nrune = 0;
        std::ptr::null_mut::<i32>()
    }

    /// Removes the first n leading runes from the beginning of re.
    /// Edits re in place.
    pub unsafe fn RemoveLeadingString(mut re: *mut Self, n: i32) {
        // Chase down concats to find first string.
        // For regexps generated by parser, nested concats are
        // flattened except when doing so would overflow the 16-bit
        // limit on the size of a concatenation, so we should never
        // see more than two here.
        let mut stk = rt::room!([*mut Self; 4]);
        let mut d: usize = 0;
        while Self::op(re) == kRegexpConcat {
            if d < rt::len(&raw const stk) {
                let v_1 = d;
                d = v_1.wrapping_add(1);
                *(&raw mut stk as *mut *mut Self).add(v_1) = re;
            }
            re = *Self::sub(re).add(0);
        }
        // Remove leading string from re.
        if Self::op(re) == kRegexpLiteral {
            *(*re).rune_() = 0;
            (*re).op_ = kRegexpEmptyMatch as u8;
        } else if Self::op(re) == kRegexpLiteralString {
            if n >= *(*re).nrunes_() {
                let p_2 = *(*re).runes_();
                if !p_2.is_null() {
                    rt::operator_delete(p_2 as *mut rt::c_void);
                }
                *(*re).runes_() = std::ptr::null_mut::<i32>();
                *(*re).nrunes_() = 0;
                (*re).op_ = kRegexpEmptyMatch as u8;
            } else if n == (*(*re).nrunes_()).wrapping_sub(1) {
                let rune = *(*(*re).runes_()).offset((*(*re).nrunes_()).wrapping_sub(1) as isize);
                let p_3 = *(*re).runes_();
                if !p_3.is_null() {
                    rt::operator_delete(p_3 as *mut rt::c_void);
                }
                *(*re).runes_() = std::ptr::null_mut::<i32>();
                *(*re).nrunes_() = 0;
                *(*re).rune_() = rune;
                (*re).op_ = kRegexpLiteral as u8;
            } else {
                let p_4 = (*re).nrunes_();
                *p_4 = (*p_4).wrapping_sub(n);
                rt::memmove(
                    *(*re).runes_() as *mut rt::c_void,
                    (*(*re).runes_()).offset(n as isize) as *const rt::c_void,
                    (*(*re).nrunes_() as usize).wrapping_mul(size_of::<i32>()),
                );
            }
        }
        // If re is now empty, concatenations might simplify too.
        while d > 0 {
            d = d.wrapping_sub(1);
            re = *(&raw mut stk as *mut *mut Self).add(d);
            let sub = Self::sub(re);
            if Self::op(*sub.add(0)) == kRegexpEmptyMatch {
                Self::Decref(*sub.add(0));
                *sub.add(0) = std::ptr::null_mut::<Self>();
                // Delete first element of concat.
                match Self::nsub(re) {
                    0 | 1 => {
                        // Impossible.
                        {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                870,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                LogMessage::op_shl_i8_array_ref::<11>(
                                    LogMessage::InternalStream(t_5.live()),
                                    c"Concat of ".as_ptr() as *const [i8; 11],
                                ),
                                Self::nsub(re),
                            ));
                        }
                        (*re).submany_ = std::ptr::null_mut::<*mut Self>();
                        (*re).op_ = kRegexpEmptyMatch as u8;
                    }
                    2 => {
                        // Replace re with sub[1].
                        let old = *sub.add(1);
                        *sub.add(1) = std::ptr::null_mut::<Self>();
                        Self::Swap(re, old);
                        Self::Decref(old);
                    }
                    _ => {
                        // Slide down.
                        (*re).nsub_ = (*re).nsub_.wrapping_sub(1);
                        rt::memmove(
                            sub as *mut rt::c_void,
                            sub.add(1) as *const rt::c_void,
                            ((*re).nsub_ as usize).wrapping_mul(size_of::<*mut Self>()),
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
    pub splices: vector_Splice,
    pub spliceidx: i32,
}

impl Frame {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            sub: (*p1).sub,
            nsub: (*p1).nsub,
            round: (*p1).round,
            splices: vector_Splice::__Cr_new_T_8c437(&raw mut (*p1).splices),
            spliceidx: (*p1).spliceidx,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Splice::__Cr_dtor_6810b(&raw mut (*this).splices); }

    #[inline]
    pub unsafe fn new_Regexp_ptr_ptr(sub: *mut *mut Regexp, nsub: i32) -> Self {
        Self { sub, nsub, round: 0, splices: vector_Splice::new(), spliceidx: 0 }
    }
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
    pub unsafe fn FactorAlternation(mut sub: *mut *mut Self, mut nsub: i32, flags: Regexp_ParseFlags) -> i32 {
        let mut stk = vector_Frame::new();
        let _stk = rt::guard(&raw mut stk);
        vector_Frame::emplace_back_Regexp_ptr_ptr_ref_i32_ref(&raw mut stk, &raw mut sub, &raw mut nsub);
        loop {
            let mut sub = &raw mut (*vector_Frame::back(&raw mut stk)).sub;
            let mut nsub = &raw mut (*vector_Frame::back(&raw mut stk)).nsub;
            let round = &raw mut (*vector_Frame::back(&raw mut stk)).round;
            let splices = &raw mut (*vector_Frame::back(&raw mut stk)).splices;
            let spliceidx = &raw mut (*vector_Frame::back(&raw mut stk)).spliceidx;
            if vector_Splice::empty(splices) {
                // Advance to the next round of factoring. Note that this covers
                // the initialised state: when splices is empty and round is 0.
                *round = (*round).wrapping_add(1);
            } else if *spliceidx < vector_Splice::size(splices) as i32 {
                // We have at least one more Splice to factor. Recurse logically.
                vector_Frame::emplace_back_Regexp_ptr_ptr_ref_i32_ref(
                    &raw mut stk,
                    &raw mut (*vector_Splice::op_index(splices, *spliceidx as usize)).sub,
                    &raw mut (*vector_Splice::op_index(splices, *spliceidx as usize)).nsub,
                );
                continue;
            } else {
                // We have no more Splices to factor. Apply them.
                let mut iter = vector_Splice::begin(splices);
                let mut out: i32 = 0;
                let mut i: i32 = 0;
                while i < *nsub {
                    // Copy until we reach where the next Splice begins.
                    while (*sub).offset(i as isize) < (*iter.op_arrow()).sub {
                        *(*sub).offset({
                            let v_1 = out;
                            out = v_1.wrapping_add(1);
                            v_1
                        } as isize) = *(*sub).offset(i as isize);
                        i = i.wrapping_add(1);
                    }
                    match *round {
                        1 | 2 => {
                            // Assemble the Splice prefix and the suffixes.
                            let mut re = rt::room!([*mut Self; 2]);
                            re[0] = (*iter.op_arrow()).prefix;
                            re[1] = Self::AlternateNoFactor((*iter.op_arrow()).sub, (*iter.op_arrow()).nsuffix, flags);
                            *(*sub).offset({
                                let v_2 = out;
                                out = v_2.wrapping_add(1);
                                v_2
                            } as isize) = Self::Concat(&raw mut re as *mut *mut Self, 2, flags);
                            i = i.wrapping_add((*iter.op_arrow()).nsub);
                        }
                        3 => {
                            // Just use the Splice prefix.
                            *(*sub).offset({
                                let v_3 = out;
                                out = v_3.wrapping_add(1);
                                v_3
                            } as isize) = (*iter.op_arrow()).prefix;
                            i = i.wrapping_add((*iter.op_arrow()).nsub);
                        }
                        _ => {
                            rt::temp!(t_4, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_4.p(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                1000,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                                LogMessage::op_shl_i8_array_ref::<16>(
                                    LogMessage::InternalStream(t_4.live()),
                                    c"unknown round: ".as_ptr() as *const [i8; 16],
                                ),
                                *round,
                            ));
                        }
                    }
                    // If we are done, copy until the end of sub.
                    let p_5 =
                        __wrap_iter::<*mut Splice>::__Cr_op_inc_0be8d(&raw mut iter) as *const __wrap_iter<*mut Splice>;
                    let a_6 = vector_Splice::end(splices);
                    if __Cr_op_eq_T_T_bc68b::<Splice>(*p_5, a_6) {
                        while i < *nsub {
                            *(*sub).offset({
                                let v_7 = out;
                                out = v_7.wrapping_add(1);
                                v_7
                            } as isize) = *(*sub).offset(i as isize);
                            i = i.wrapping_add(1);
                        }
                    }
                }
                vector_Splice::__Cr_clear_b473f(splices);
                *nsub = out;
                // Advance to the next round of factoring.
                *round = (*round).wrapping_add(1);
            }
            match *round {
                1 => {
                    FactorAlternationImpl::Round1(*sub, *nsub, flags, splices);
                }
                2 => {
                    FactorAlternationImpl::Round2(*sub, *nsub, flags, splices);
                }
                3 => {
                    FactorAlternationImpl::Round3(*sub, *nsub, flags, splices);
                }
                4 => {
                    if vector_Frame::size(&raw const stk) == 1 {
                        // We are at the top of the stack. Just return.
                        return *nsub;
                    } else {
                        // Pop the stack and set the number of suffixes.
                        // (Note that references will be invalidated!)
                        let nsuffix = *nsub;
                        vector_Frame::__Cr_pop_back_b8944(&raw mut stk);
                        (*vector_Splice::op_index(
                            &raw mut (*vector_Frame::back(&raw mut stk)).splices,
                            (*vector_Frame::back(&raw mut stk)).spliceidx as usize,
                        ))
                        .nsuffix = nsuffix;
                        let p_8 = &raw mut (*vector_Frame::back(&raw mut stk)).spliceidx;
                        *p_8 = (*p_8).wrapping_add(1);
                        continue;
                    }
                }
                _ => {
                    rt::temp!(t_9, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_9.p(),
                        c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                        1039,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                        LogMessage::op_shl_i8_array_ref::<16>(
                            LogMessage::InternalStream(t_9.live()),
                            c"unknown round: ".as_ptr() as *const [i8; 16],
                        ),
                        *round,
                    ));
                }
            }
            // Set spliceidx depending on whether we have Splices to factor.
            if vector_Splice::empty(splices) || *round == 3 {
                *spliceidx = vector_Splice::size(splices) as i32;
            } else {
                *spliceidx = 0;
            }
        }
    }
}

impl FactorAlternationImpl {
    pub unsafe fn Round1(sub: *mut *mut Regexp, nsub: i32, flags: Regexp_ParseFlags, splices: *mut vector_Splice) {
        // Round 1: Factor out common literal prefixes.
        let mut start: i32 = 0;
        let mut rune: *mut i32 = std::ptr::null_mut::<i32>();
        let mut nrune: i32 = 0;
        let mut runeflags = Regexp::NoParseFlags;
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // begin with rune[0:nrune].
                let mut rune_i: *mut i32 = std::ptr::null_mut::<i32>();
                let mut nrune_i: i32 = 0;
                let mut runeflags_i = Regexp::NoParseFlags;
                if i < nsub {
                    rune_i = Regexp::LeadingString(*sub.offset(i as isize), &raw mut nrune_i, &raw mut runeflags_i);
                    if runeflags_i == runeflags {
                        let mut same: i32 = 0;
                        while same < nrune
                            && same < nrune_i
                            && *rune.offset(same as isize) == *rune_i.offset(same as isize)
                        {
                            same = same.wrapping_add(1);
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
                    let prefix = Regexp::LiteralString(rune, nrune, runeflags);
                    for j in start..i {
                        Regexp::RemoveLeadingString(*sub.offset(j as isize), nrune);
                    }
                    vector_Splice::emplace_back_Regexp_ptr_ref_f786(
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

    pub unsafe fn Round2(sub: *mut *mut Regexp, nsub: i32, flags: Regexp_ParseFlags, splices: *mut vector_Splice) {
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
                    first_i = Regexp::LeadingRegexp(*sub.offset(i as isize));
                    // first must be an empty-width op
                    // OR a char class, any char or any byte
                    // OR a fixed repeat of a literal, char class, any char or any byte.
                    if !first.is_null()
                        && (Regexp::op(first) == kRegexpBeginLine
                            || Regexp::op(first) == kRegexpEndLine
                            || Regexp::op(first) == kRegexpWordBoundary
                            || Regexp::op(first) == kRegexpNoWordBoundary
                            || Regexp::op(first) == kRegexpBeginText
                            || Regexp::op(first) == kRegexpEndText
                            || Regexp::op(first) == kRegexpCharClass
                            || Regexp::op(first) == kRegexpAnyChar
                            || Regexp::op(first) == kRegexpAnyByte
                            || (Regexp::op(first) == kRegexpRepeat
                                && Regexp::min(first) == Regexp::max(first)
                                && (Regexp::op(*Regexp::sub(first).add(0)) == kRegexpLiteral
                                    || Regexp::op(*Regexp::sub(first).add(0)) == kRegexpCharClass
                                    || Regexp::op(*Regexp::sub(first).add(0)) == kRegexpAnyChar
                                    || Regexp::op(*Regexp::sub(first).add(0)) == kRegexpAnyByte)))
                        && Regexp::Equal(first, first_i)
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
                    let prefix = Regexp::Incref(first);
                    for j in start..i {
                        *sub.offset(j as isize) = Regexp::RemoveLeadingRegexp(*sub.offset(j as isize));
                    }
                    vector_Splice::emplace_back_Regexp_ptr_ref_f786(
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

    pub unsafe fn Round3(sub: *mut *mut Regexp, nsub: i32, flags: Regexp_ParseFlags, splices: *mut vector_Splice) {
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
                        && (Regexp::op(first) == kRegexpLiteral || Regexp::op(first) == kRegexpCharClass)
                        && (Regexp::op(first_i) == kRegexpLiteral || Regexp::op(first_i) == kRegexpCharClass)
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
                    rt::local!(ccb, CharClassBuilder);
                    CharClassBuilder::ctor(ccb);
                    let _ccb = rt::guard(ccb);
                    for j in start..i {
                        let re = *sub.offset(j as isize);
                        if Regexp::op(re) == kRegexpCharClass {
                            let cc = Regexp::cc(re);
                            let mut it = CharClass::begin(cc);
                            while it != CharClass::end(cc) {
                                CharClassBuilder::AddRangeFlags(ccb, (*it).lo, (*it).hi, Regexp::parse_flags(re));
                                it = it.add(1);
                            }
                        } else if Regexp::op(re) == kRegexpLiteral {
                            if op_and(Regexp::parse_flags(re), Regexp::FoldCase) != 0 {
                                // AddFoldedRange() can terminate prematurely if the character class
                                // already contains the rune. For example, if it contains 'a' and we
                                // want to add folded 'a', it sees 'a' and stops without adding 'A'.
                                // To avoid that, we use an empty character class and then merge it.
                                rt::local!(tmp, CharClassBuilder);
                                CharClassBuilder::ctor(tmp);
                                let _tmp = rt::guard(tmp);
                                CharClassBuilder::AddRangeFlags(
                                    tmp,
                                    Regexp::rune(re),
                                    Regexp::rune(re),
                                    Regexp::parse_flags(re),
                                );
                                CharClassBuilder::AddCharClass(ccb, tmp);
                            } else {
                                CharClassBuilder::AddRangeFlags(
                                    ccb,
                                    Regexp::rune(re),
                                    Regexp::rune(re),
                                    Regexp::parse_flags(re),
                                );
                            }
                        } else {
                            {
                                rt::temp!(t_1, LogMessage);
                                rt::temp!(t_2, basic_string<i8>);
                                ctor_i8_ptr_i32_LogSeverity(
                                    t_1.p(),
                                    c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                    1216,
                                    kLogDebugFatal,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                                    LogMessage::op_shl_i8_array_ref::<2>(
                                        LogMessage::op_shl_T(
                                            LogMessage::op_shl_i8_array_ref::<21>(
                                                LogMessage::InternalStream(t_1.live()),
                                                c"RE2: unexpected op: ".as_ptr() as *const [i8; 21],
                                            ),
                                            &Regexp::op(re),
                                        ),
                                        c" ".as_ptr() as *const [i8; 2],
                                    ),
                                    {
                                        Regexp::ToString(t_2.p(), re);
                                        t_2.live()
                                    },
                                ));
                            }
                        }
                        Regexp::Decref(re);
                    }
                    let re = Regexp::NewCharClass(
                        CharClassBuilder::GetCharClass(ccb),
                        op_and(flags, op_not(Regexp::FoldCase)),
                    );
                    vector_Splice::emplace_back_Regexp_ptr_ref_f786(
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

impl Regexp_ParseState {
    /// Generalized DoAlternation/DoConcatenation.
    /// Collapse the regexps on top of the stack, down to the
    /// first marker, into a new op node (op == kRegexpAlternate
    /// or op == kRegexpConcat).
    pub unsafe fn DoCollapse(this: *mut Self, op: RegexpOp) {
        // Scan backward to marker, counting children of composite.
        let mut n: i32 = 0;
        let mut next: *mut Regexp = std::ptr::null_mut::<Regexp>();
        let mut sub = (*this).stacktop_;
        while !sub.is_null() && !Self::IsMarker(this, Regexp::op(sub)) {
            next = (*sub).down_;
            if (*sub).op_ as i32 == op as i32 {
                n = n.wrapping_add((*sub).nsub_ as i32);
            } else {
                n = n.wrapping_add(1);
            }
            sub = next;
        }
        // If there's just one child, leave it alone.
        // (Concat of one thing is that one thing; alternate of one thing is same.)
        if !(*this).stacktop_.is_null() && (*(*this).stacktop_).down_ == next {
            return;
        }
        // Construct op (alternation or concatenation), flattening op of op.
        let mut subs = PODArray::<*mut Regexp>::new_i32(n);
        let _subs = rt::guard(&raw mut subs);
        next = std::ptr::null_mut::<Regexp>();
        let mut i = n;
        sub = (*this).stacktop_;
        while !sub.is_null() && !Self::IsMarker(this, Regexp::op(sub)) {
            next = (*sub).down_;
            if (*sub).op_ as i32 == op as i32 {
                let sub_subs = Regexp::sub(sub);
                let mut k = ((*sub).nsub_ as i32).wrapping_sub(1);
                while k >= 0 {
                    *subs.op_index({
                        i = i.wrapping_sub(1);
                        i
                    }) = Regexp::Incref(*sub_subs.offset(k as isize));
                    k = k.wrapping_sub(1);
                }
                Regexp::Decref(sub);
            } else {
                *subs.op_index({
                    i = i.wrapping_sub(1);
                    i
                }) = Self::FinishRegexp(this, sub);
            }
            sub = next;
        }
        let re = Regexp::ConcatOrAlternate(op, subs.data(), n, (*this).flags_, true);
        (*re).simple_ = Regexp::ComputeSimple(re) as u8;
        (*re).down_ = next;
        (*this).stacktop_ = re;
    }

    /// Finishes the current concatenation,
    /// collapsing it into a single regexp on the stack.
    pub unsafe fn DoConcatenation(this: *mut Self) {
        let r1 = (*this).stacktop_;
        if r1.is_null() || Self::IsMarker(this, Regexp::op(r1)) {
            // empty concatenation is special case
            let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(re, kRegexpEmptyMatch, (*this).flags_);
            Self::PushRegexp(this, re);
        }
        Self::DoCollapse(this, kRegexpConcat);
    }

    /// Finishes the current alternation,
    /// collapsing it to a single regexp on the stack.
    pub unsafe fn DoAlternation(this: *mut Self) {
        Self::DoVerticalBar(this);
        // Now stack top is kVerticalBar.
        let r1 = (*this).stacktop_;
        (*this).stacktop_ = (*r1).down_;
        Regexp::Decref(r1);
        Self::DoCollapse(this, kRegexpAlternate);
    }

    /// Maybe concatenate Literals into LiteralString.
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
    pub unsafe fn MaybeConcatString(this: *mut Self, r: i32, flags: Regexp_ParseFlags) -> bool {
        let mut re2 = std::ptr::null_mut::<Regexp>();
        let re1 = (*this).stacktop_;
        if re1.is_null()
            || ({
                re2 = (*re1).down_;
                re2
            })
            .is_null()
        {
            return false;
        }
        if (*re1).op_ as i32 != kRegexpLiteral as i32 && (*re1).op_ as i32 != kRegexpLiteralString as i32 {
            return false;
        }
        if (*re2).op_ as i32 != kRegexpLiteral as i32 && (*re2).op_ as i32 != kRegexpLiteralString as i32 {
            return false;
        }
        if ((*re1).parse_flags_ as i32 & Regexp::FoldCase as i32)
            != ((*re2).parse_flags_ as i32 & Regexp::FoldCase as i32)
        {
            return false;
        }
        if (*re2).op_ as i32 == kRegexpLiteral as i32 {
            // convert into string
            let rune = *(*re2).rune_();
            (*re2).op_ = kRegexpLiteralString as u8;
            *(*re2).nrunes_() = 0;
            *(*re2).runes_() = std::ptr::null_mut::<i32>();
            Regexp::AddRuneToString(re2, rune);
        }
        // push re1 into re2.
        if (*re1).op_ as i32 == kRegexpLiteral as i32 {
            Regexp::AddRuneToString(re2, *(*re1).rune_());
        } else {
            let mut i: i32 = 0;
            while i < *(*re1).nrunes_() {
                Regexp::AddRuneToString(re2, *(*(*re1).runes_()).offset(i as isize));
                i = i.wrapping_add(1);
            }
            *(*re1).nrunes_() = 0;
            let p_1 = *(*re1).runes_();
            if !p_1.is_null() {
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            *(*re1).runes_() = std::ptr::null_mut::<i32>();
        }
        // reuse re1 if possible
        if r >= 0 {
            (*re1).op_ = kRegexpLiteral as u8;
            *(*re1).rune_() = r;
            (*re1).parse_flags_ = flags as u16;
            return true;
        }
        (*this).stacktop_ = re2;
        Regexp::Decref(re1);
        false
    }
}

// Lexing routines.

/// Parses a decimal integer, storing it in *np.
/// Sets *s to span the remainder of the string.
pub unsafe fn ParseInteger(s: *mut basic_string_view<i8, char_traits_i8>, np: *mut i32) -> bool {
    if (*s).empty() || !ascii_isdigit(*(*s).op_index(0) as u8 & 0xFF) {
        return false;
    }
    // Disallow leading zeros.
    if (*s).size() >= 2 && *(*s).op_index(0) as u8 == b'0' && ascii_isdigit(*(*s).op_index(1) as u8 & 0xFF) {
        return false;
    }
    let mut n: i32 = 0;
    let mut c: i32 = 0;
    while !(*s).empty()
        && ascii_isdigit({
            c = *(*s).op_index(0) as i32 & 0xFF;
            c
        } as u8)
    {
        // Avoid overflow.
        if n >= 100000000 {
            return false;
        }
        n = n.wrapping_mul(10).wrapping_add(c).wrapping_sub(b'0' as i32);
        basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // digit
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
/// s must NOT be edited unless MaybeParseRepetition returns true.
pub unsafe fn MaybeParseRepetition(sp: *mut basic_string_view<i8, char_traits_i8>, lo: *mut i32, hi: *mut i32) -> bool {
    let mut s = *sp;
    if s.empty() || *s.op_index(0) as u8 != b'{' {
        return false;
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut s, 1); // '{'
    if !ParseInteger(&raw mut s, lo) {
        return false;
    }
    if s.empty() {
        return false;
    }
    if *s.op_index(0) as u8 == b',' {
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut s, 1); // ','
        if s.empty() {
            return false;
        }
        if *s.op_index(0) as u8 == b'}' {
            // {2,} means at least 2
            *hi = -1;
        } else {
            // {2,4} means 2, 3, or 4.
            if !ParseInteger(&raw mut s, hi) {
                return false;
            }
        }
    } else {
        // {2} means exactly two
        *hi = *lo;
    }
    if s.empty() || *s.op_index(0) as u8 != b'}' {
        return false;
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut s, 1); // '}'
    *sp = s;
    true
}

/// Removes the next Rune from the string_view and stores it in *r.
/// Returns number of bytes removed from sp.
/// Behaves as though there is a terminating NUL at the end of sp.
/// Argument order is backwards from usual Google style
/// but consistent with chartorune.
pub unsafe fn StringViewToRune(
    r: *mut i32,
    sp: *mut basic_string_view<i8, char_traits_i8>,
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
        if *r > Runemax as i32 {
            n = 1;
            *r = Runeerror as i32;
        }
        if !(n == 1 && *r == Runeerror as i32) {
            // no decoding error
            basic_string_view::<i8, char_traits_i8>::remove_prefix(sp, n as usize);
            return n;
        }
    }
    if !status.is_null() {
        RegexpStatus::set_code(status, kRegexpBadUTF8);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, char_traits_i8>::new());
    }
    -1
}

/// Returns whether name is valid UTF-8.
/// If not, sets status to kRegexpBadUTF8.
pub unsafe fn IsValidUTF8(s: basic_string_view<i8, char_traits_i8>, status: *mut RegexpStatus) -> bool {
    let mut t = s;
    let mut r: i32 = 0;
    while !t.empty() {
        if StringViewToRune(&raw mut r, &raw mut t, status) < 0 {
            return false;
        }
    }
    true
}

/// Is c a hex digit?
pub unsafe fn IsHex(c: i32) -> i32 {
    ((b'0' as i32 <= c && c <= b'9' as i32)
        || (b'A' as i32 <= c && c <= b'F' as i32)
        || (b'a' as i32 <= c && c <= b'f' as i32)) as i32
}

/// Convert hex digit to value.
pub unsafe fn UnHex(c: i32) -> i32 {
    if b'0' as i32 <= c && c <= b'9' as i32 {
        return c.wrapping_sub(b'0' as i32);
    }
    if b'A' as i32 <= c && c <= b'F' as i32 {
        return c.wrapping_sub(b'A' as i32).wrapping_add(10);
    }
    if b'a' as i32 <= c && c <= b'f' as i32 {
        return c.wrapping_sub(b'a' as i32).wrapping_add(10);
    }
    {
        rt::temp!(t_1, LogMessage);
        ctor_i8_ptr_i32_LogSeverity(t_1.p(), c"../../third_party/re2/src/re2/parse.cc".as_ptr(), 1478, kLogDebugFatal);
        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
            LogMessage::op_shl_i8_array_ref::<15>(
                LogMessage::InternalStream(t_1.live()),
                c"Bad hex digit ".as_ptr() as *const [i8; 15],
            ),
            c,
        ));
    }
    0
}

/// Parse an escape sequence (e.g., \n, \{).
/// Sets *s to span the remainder of the string.
/// Sets *rp to the named character.
pub unsafe fn ParseEscape(
    s: *mut basic_string_view<i8, char_traits_i8>,
    rp: *mut i32,
    status: *mut RegexpStatus,
    rune_max: i32,
) -> bool {
    let begin = (*s).data();
    if (*s).empty() || *(*s).op_index(0) != 92 {
        // Should not happen - caller always checks.
        RegexpStatus::set_code(status, kRegexpInternalError);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, char_traits_i8>::new());
        return false;
    }
    if (*s).size() == 1 {
        RegexpStatus::set_code(status, kRegexpTrailingBackslash);
        RegexpStatus::set_error_arg(status, basic_string_view::<i8, char_traits_i8>::new());
        return false;
    }
    let mut c: i32 = 0;
    let mut c1: i32 = 0;
    basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // backslash
    if StringViewToRune(&raw mut c, s, status) < 0 {
        return false;
    }
    let mut code: i32 = 0;
    'BadEscape: {
        let on_1 = c;
        match on_1 {
            // Octal escapes.
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 48 /* '0' */ => {
                if matches!(on_1, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */) {
                    // Single non-zero octal digit is a backreference; not supported.
                    if (*s).empty() || *(*s).op_index(0) < b'0' as i8 || *(*s).op_index(0) > b'7' as i8 {
                        break 'BadEscape;
                    }
                }
                // consume up to three octal digits; already have one.
                code = c.wrapping_sub(b'0' as i32);
                if !(*s).empty() && b'0' as i32 <= {
                    c = *(*s).op_index(0) as i32;
                    c
                } && c <= b'7' as i32 {
                    code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                    basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1);  // digit
                    if !(*s).empty() {
                        c = *(*s).op_index(0) as i32;
                        if b'0' as i32 <= c && c <= b'7' as i32 {
                            code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1);  // digit
                        }
                    }
                }
                if code > rune_max {
                    break 'BadEscape;
                }
                *rp = code;
                return true;
            }
            // Hexadecimal escapes
            120 /* 'x' */ => {
                if (*s).empty() {
                    break 'BadEscape;
                }
                if StringViewToRune(&raw mut c, s, status) < 0 {
                    return false;
                }
                if c == b'{' as i32 {
                    // Any number of digits in braces.
                    // Update n as we consume the string, so that
                    // the whole thing gets shown in the error message.
                    // Perl accepts any text at all; it ignores all text
                    // after the first non-hex digit.  We require only hex digits,
                    // and at least one.
                    if StringViewToRune(&raw mut c, s, status) < 0 {
                        return false;
                    }
                    let mut nhex: i32 = 0;
                    code = 0;
                    while IsHex(c) != 0 {
                        nhex = nhex.wrapping_add(1);
                        code = code.wrapping_mul(16).wrapping_add(UnHex(c));
                        if code > rune_max {
                            break 'BadEscape;
                        }
                        if (*s).empty() {
                            break 'BadEscape;
                        }
                        if StringViewToRune(&raw mut c, s, status) < 0 {
                            return false;
                        }
                    }
                    if c != b'}' as i32 || nhex == 0 {
                        break 'BadEscape;
                    }
                    *rp = code;
                    return true;
                }
                // Easy case: two hex digits.
                if (*s).empty() {
                    break 'BadEscape;
                }
                if StringViewToRune(&raw mut c1, s, status) < 0 {
                    return false;
                }
                if IsHex(c) == 0 || IsHex(c1) == 0 {
                    break 'BadEscape;
                }
                *rp = UnHex(c).wrapping_mul(16).wrapping_add(UnHex(c1));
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
                if c < Runeself as i32 && !ascii_isalnum(c as u8) {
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
    RegexpStatus::set_code(status, kRegexpBadEscape);
    RegexpStatus::set_error_arg(
        status,
        basic_string_view::<i8, char_traits_i8>::new_T(begin, rt::ptr_diff((*s).data(), begin) as usize),
    );
    false
}

impl CharClassBuilder {
    /// Add a range to the character class, but exclude newline if asked.
    /// Also handle case folding.
    pub unsafe fn AddRangeFlags(this: *mut Self, lo: i32, hi: i32, parse_flags: Regexp_ParseFlags) {
        // Take out \n if the flags say so.
        let cutnl = op_and(parse_flags, Regexp::ClassNL) == 0 || op_and(parse_flags, Regexp::NeverNL) != 0;
        if cutnl && lo <= b'\n' as i32 && b'\n' as i32 <= hi {
            if lo < b'\n' as i32 {
                Self::AddRangeFlags(this, lo, b'\n' as i32 - 1, parse_flags);
            }
            if hi > b'\n' as i32 {
                Self::AddRangeFlags(this, b'\n' as i32 + 1, hi, parse_flags);
            }
            return;
        }
        // If folding case, add fold-equivalent characters too.
        if op_and(parse_flags, Regexp::FoldCase) != 0 {
            if op_and(parse_flags, Regexp::Latin1) != 0 {
                AddFoldedRangeLatin1(this, lo, hi);
            } else {
                AddFoldedRange(this, lo, hi, 0);
            }
        } else {
            Self::AddRange(this, lo, hi);
        }
    }
}

/// Look for a group with the given name.
pub unsafe fn LookupGroup(
    name: basic_string_view<i8, char_traits_i8>,
    groups: *const UGroup,
    ngroups: i32,
) -> *const UGroup {
    // Simple name lookup.
    for i in 0..ngroups {
        if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*groups.offset(i as isize)).name),
            name,
        ) {
            return groups.offset(i as isize);
        }
    }
    std::ptr::null::<UGroup>()
}

/// Look for a POSIX group with the given name (e.g., "[:^alpha:]")
pub unsafe fn LookupPosixGroup(name: basic_string_view<i8, char_traits_i8>) -> *const UGroup {
    LookupGroup(name, posix_groups.p() as *const UGroup, *num_posix_groups.p())
}

pub unsafe fn LookupPerlGroup(name: basic_string_view<i8, char_traits_i8>) -> *const UGroup {
    LookupGroup(name, perl_groups.p() as *const UGroup, *num_perl_groups.p())
}

/// Fake UGroup containing all Runes
pub static any16: rt::Global<[URange16; 1]> = rt::Global::new([URange16 { lo: 0, hi: 65535 }]);

pub static any32: rt::Global<[URange32; 1]> = rt::Global::new([URange32 { lo: 65536, hi: Runemax as i32 }]);

pub static anygroup: rt::Global<UGroup> = rt::Global::new(UGroup {
    name: c"Any".as_ptr(),
    sign: 1,
    r16: any16.p() as *const URange16,
    nr16: 1,
    r32: any32.p() as *const URange32,
    nr32: 1,
});

/// Look for a Unicode group with the given name (e.g., "Han")
pub unsafe fn LookupUnicodeGroup(name: basic_string_view<i8, char_traits_i8>) -> *const UGroup {
    // Special case: "Any" means any.
    if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> { __data_: c"Any".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        return anygroup.p();
    }
    LookupGroup(name, unicode_groups.p() as *const UGroup, *num_unicode_groups.p())
}

/// Add a UGroup or its negation to the character class.
pub unsafe fn AddUGroup(cc: *mut CharClassBuilder, g: *const UGroup, sign: i32, parse_flags: Regexp_ParseFlags) {
    if sign == 1 {
        let mut i: i32 = 0;
        while i < (*g).nr16 {
            CharClassBuilder::AddRangeFlags(
                cc,
                (*(*g).r16.offset(i as isize)).lo as i32,
                (*(*g).r16.offset(i as isize)).hi as i32,
                parse_flags,
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < (*g).nr32 {
            CharClassBuilder::AddRangeFlags(
                cc,
                (*(*g).r32.offset(i as isize)).lo,
                (*(*g).r32.offset(i as isize)).hi,
                parse_flags,
            );
            i = i.wrapping_add(1);
        }
    } else {
        if op_and(parse_flags, Regexp::FoldCase) != 0 {
            // Normally adding a case-folded group means
            // adding all the extra fold-equivalent runes too.
            // But if we're adding the negation of the group,
            // we have to exclude all the runes that are fold-equivalent
            // to what's already missing.  Too hard, so do in two steps.
            rt::local!(ccb1, CharClassBuilder);
            CharClassBuilder::ctor(ccb1);
            let _ccb1 = rt::guard(ccb1);
            AddUGroup(ccb1, g, 1, parse_flags);
            // If the flags say to take out \n, put it in, so that negating will take it out.
            // Normally AddRangeFlags does this, but we're bypassing AddRangeFlags.
            let cutnl = op_and(parse_flags, Regexp::ClassNL) == 0 || op_and(parse_flags, Regexp::NeverNL) != 0;
            if cutnl {
                CharClassBuilder::AddRange(ccb1, b'\n' as i32, b'\n' as i32);
            }
            CharClassBuilder::Negate(ccb1);
            CharClassBuilder::AddCharClass(cc, ccb1);
            return;
        }
        let mut next: i32 = 0;
        let mut i: i32 = 0;
        while i < (*g).nr16 {
            if next < (*(*g).r16.offset(i as isize)).lo as i32 {
                CharClassBuilder::AddRangeFlags(
                    cc,
                    next,
                    ((*(*g).r16.offset(i as isize)).lo as i32).wrapping_sub(1),
                    parse_flags,
                );
            }
            next = ((*(*g).r16.offset(i as isize)).hi as i32).wrapping_add(1);
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < (*g).nr32 {
            if next < (*(*g).r32.offset(i as isize)).lo {
                CharClassBuilder::AddRangeFlags(
                    cc,
                    next,
                    (*(*g).r32.offset(i as isize)).lo.wrapping_sub(1),
                    parse_flags,
                );
            }
            next = (*(*g).r32.offset(i as isize)).hi.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        if next <= Runemax as i32 {
            CharClassBuilder::AddRangeFlags(cc, next, Runemax as i32, parse_flags);
        }
    }
}

/// Maybe parse a Perl character class escape sequence.
/// Only recognizes the Perl character classes (\d \s \w \D \S \W),
/// not the Perl empty-string classes (\b \B \A \Z \z).
/// On success, sets *s to span the remainder of the string
/// and returns the corresponding UGroup.
/// The string_view must *NOT* be edited unless the call succeeds.
pub unsafe fn MaybeParsePerlCCEscape(
    s: *mut basic_string_view<i8, char_traits_i8>,
    parse_flags: Regexp_ParseFlags,
) -> *const UGroup {
    if op_and(parse_flags, Regexp::PerlClasses) == 0 {
        return std::ptr::null::<UGroup>();
    }
    if (*s).size() < 2 || *(*s).op_index(0) != 92 {
        return std::ptr::null::<UGroup>();
    }
    // Could use StringViewToRune, but there aren't
    // any non-ASCII Perl group names.
    let name = basic_string_view::<i8, char_traits_i8>::new_T((*s).data(), 2);
    let g = LookupPerlGroup(name);
    if g.is_null() {
        return std::ptr::null::<UGroup>();
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(s, name.size());
    g
}

pub type ParseStatus = u32;
/// Did some parsing.
pub const kParseOk: ParseStatus = 0;
/// Found an error.
pub const kParseError: ParseStatus = 1;
/// Decided not to parse.
pub const kParseNothing: ParseStatus = 2;

/// Maybe parses a Unicode character group like \p{Han} or \P{Han}
/// (the latter is a negated group).
pub unsafe fn ParseUnicodeGroup(
    s: *mut basic_string_view<i8, char_traits_i8>,
    parse_flags: Regexp_ParseFlags,
    cc: *mut CharClassBuilder,
    status: *mut RegexpStatus,
) -> ParseStatus {
    // Decide whether to parse.
    if op_and(parse_flags, Regexp::UnicodeGroups) == 0 {
        return kParseNothing;
    }
    if (*s).size() < 2 || *(*s).op_index(0) != 92 {
        return kParseNothing;
    }
    let mut c = *(*s).op_index(1) as i32;
    if c != b'p' as i32 && c != b'P' as i32 {
        return kParseNothing;
    }
    // Committed to parse.  Results:
    let mut sign: i32 = 1; // -1 = negated char class
    if c == b'P' as i32 {
        sign = sign.wrapping_neg();
    }
    let mut seq = *s; // \p{Han} or \pL
    basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 2); // '\\', 'p'
    if StringViewToRune(&raw mut c, s, status) == 0 {
        return kParseError;
    }
    let mut name: basic_string_view<i8, char_traits_i8>; // Han or L
    if c != b'{' as i32 {
        // Name is the bit of string we just skipped over for c.
        let p = seq.data().add(2);
        name = basic_string_view::<i8, char_traits_i8>::new_T(p, rt::ptr_diff((*s).data(), p) as usize);
    } else {
        // Name is in braces. Look for closing }
        let end = (*s).find(b'}' as i8, 0);
        if end == usize::MAX {
            if !IsValidUTF8(seq, status) {
                return kParseError;
            }
            RegexpStatus::set_code(status, kRegexpBadCharRange);
            RegexpStatus::set_error_arg(status, seq);
            return kParseError;
        }
        name = basic_string_view::<i8, char_traits_i8>::new_T((*s).data(), end);
        basic_string_view::<i8, char_traits_i8>::remove_prefix(s, end.wrapping_add(1)); // with '}'
        if !IsValidUTF8(name, status) {
            return kParseError;
        }
    }
    // Chop seq where s now begins.
    seq = basic_string_view::<i8, char_traits_i8>::new_T(seq.data(), rt::ptr_diff((*s).data(), seq.data()) as usize);
    if !name.empty() && *name.op_index(0) as u8 == b'^' {
        sign = sign.wrapping_neg();
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut name, 1); // '^'
    }
    // Look up the group in the RE2 Unicode data.
    let g = LookupUnicodeGroup(name);
    if g.is_null() {
        RegexpStatus::set_code(status, kRegexpBadCharRange);
        RegexpStatus::set_error_arg(status, seq);
        return kParseError;
    }
    AddUGroup(cc, g, sign, parse_flags);
    kParseOk
}

/// Parses a character class name like [:alnum:].
/// Sets *s to span the remainder of the string.
/// Adds the ranges corresponding to the class to ranges.
pub unsafe fn ParseCCName(
    s: *mut basic_string_view<i8, char_traits_i8>,
    parse_flags: Regexp_ParseFlags,
    cc: *mut CharClassBuilder,
    status: *mut RegexpStatus,
) -> ParseStatus {
    // Check begins with [:
    let p = (*s).data();
    let ep = (*s).data().add((*s).size());
    if rt::ptr_diff(ep, p) < 2 || *p.add(0) as u8 != b'[' || *p.add(1) as u8 != b':' {
        return kParseNothing;
    }
    // Look for closing :].
    let mut q = p.add(2);
    while q <= ep.sub(2) && (*q as u8 != b':' || *q.add(1) as u8 != b']') {
        q = q.add(1);
    }
    // If no closing :], then ignore.
    if q > ep.sub(2) {
        return kParseNothing;
    }
    // Got it.  Check that it's valid.
    q = q.add(2);
    let name = basic_string_view::<i8, char_traits_i8>::new_T(p, rt::ptr_diff(q, p) as usize);
    let g = LookupPosixGroup(name);
    if g.is_null() {
        RegexpStatus::set_code(status, kRegexpBadCharRange);
        RegexpStatus::set_error_arg(status, name);
        return kParseError;
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(s, name.size());
    AddUGroup(cc, g, (*g).sign, parse_flags);
    kParseOk
}

impl Regexp_ParseState {
    /// Parse a character class character into *rp.
    /// Removes parsed text from s.
    /// Parses a character inside a character class.
    /// There are fewer special characters here than in the rest of the regexp.
    /// Sets *s to span the remainder of the string.
    /// Sets *rp to the character.
    pub unsafe fn ParseCCCharacter(
        this: *mut Self,
        s: *mut basic_string_view<i8, char_traits_i8>,
        rp: *mut i32,
        whole_class: basic_string_view<i8, char_traits_i8>,
        status: *mut RegexpStatus,
    ) -> bool {
        if (*s).empty() {
            RegexpStatus::set_code(status, kRegexpMissingBracket);
            RegexpStatus::set_error_arg(status, whole_class);
            return false;
        }
        // Allow regular escape sequences even though
        // many need not be escaped in this context.
        if *(*s).op_index(0) == 92 {
            return ParseEscape(s, rp, status, (*this).rune_max_);
        }
        // Otherwise take the next rune.
        StringViewToRune(rp, s, status) >= 0
    }

    /// Parse a character class range into rr.
    /// Removes parsed text from s.
    /// Parses a character class character, or, if the character
    /// is followed by a hyphen, parses a character class range.
    /// For single characters, rr->lo == rr->hi.
    /// Sets *s to span the remainder of the string.
    /// Sets *rp to the character.
    pub unsafe fn ParseCCRange(
        this: *mut Self,
        s: *mut basic_string_view<i8, char_traits_i8>,
        rr: *mut RuneRange,
        whole_class: basic_string_view<i8, char_traits_i8>,
        status: *mut RegexpStatus,
    ) -> bool {
        let os = *s;
        if !Self::ParseCCCharacter(this, s, &raw mut (*rr).lo, whole_class, status) {
            return false;
        }
        // [a-] means (a|-), so check for final ].
        if (*s).size() >= 2 && *(*s).op_index(0) as u8 == b'-' && *(*s).op_index(1) as u8 != b']' {
            basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // '-'
            if !Self::ParseCCCharacter(this, s, &raw mut (*rr).hi, whole_class, status) {
                return false;
            }
            if (*rr).hi < (*rr).lo {
                RegexpStatus::set_code(status, kRegexpBadCharRange);
                RegexpStatus::set_error_arg(
                    status,
                    basic_string_view::<i8, char_traits_i8>::new_T(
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
    // directly, but they do need to look at flags_.
    // ParseCharClass also manipulates the internals of Regexp
    // while creating *out_re.

    /// Parse a character class into *out_re.
    /// Removes parsed text from s.
    /// Parses a possibly-negated character class expression like [^abx-z[:digit:]].
    /// Sets *s to span the remainder of the string.
    /// Sets *out_re to the regexp for the class.
    pub unsafe fn ParseCharClass(
        this: *mut Self,
        s: *mut basic_string_view<i8, char_traits_i8>,
        out_re: *mut *mut Regexp,
        status: *mut RegexpStatus,
    ) -> bool {
        let whole_class = *s;
        if (*s).empty() || *(*s).op_index(0) as u8 != b'[' {
            // Caller checked this.
            RegexpStatus::set_code(status, kRegexpInternalError);
            RegexpStatus::set_error_arg(status, basic_string_view::<i8, char_traits_i8>::new());
            return false;
        }
        let mut negated = false;
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kRegexpCharClass, op_and((*this).flags_, op_not(Regexp::FoldCase)));
        let p_2 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
        CharClassBuilder::ctor(p_2);
        (*re).ccb_ = p_2;
        basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // '['
        if !(*s).empty() && *(*s).op_index(0) as u8 == b'^' {
            basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // '^'
            negated = true;
            if op_and((*this).flags_, Regexp::ClassNL) == 0 || op_and((*this).flags_, Regexp::NeverNL) != 0 {
                // If NL can't match implicitly, then pretend
                // negated classes include a leading \n.
                CharClassBuilder::AddRange((*re).ccb_, b'\n' as i32, b'\n' as i32);
            }
        }
        let mut first = true; // ] is okay as first char in class
        while !(*s).empty() && (*(*s).op_index(0) as u8 != b']' || first) {
            // - is only okay unescaped as first or last in class.
            // Except that Perl allows - anywhere.
            if *(*s).op_index(0) as u8 == b'-'
                && !first
                && op_and((*this).flags_, Regexp::PerlX) == 0
                && ((*s).size() == 1 || *(*s).op_index(1) as u8 != b']')
            {
                let mut t = *s;
                basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '-'
                let mut r: i32 = 0;
                let n = StringViewToRune(&raw mut r, &raw mut t, status);
                if n < 0 {
                    Regexp::Decref(re);
                    return false;
                }
                RegexpStatus::set_code(status, kRegexpBadCharRange);
                RegexpStatus::set_error_arg(
                    status,
                    basic_string_view::<i8, char_traits_i8>::new_T((*s).data(), 1i32.wrapping_add(n) as usize),
                );
                Regexp::Decref(re);
                return false;
            }
            first = false;
            // Look for [:alnum:] etc.
            if (*s).size() > 2 && *(*s).op_index(0) as u8 == b'[' && *(*s).op_index(1) as u8 == b':' {
                match ParseCCName(s, (*this).flags_, (*re).ccb_, status) {
                    kParseOk => continue,
                    kParseError => {
                        Regexp::Decref(re);
                        return false;
                    }
                    kParseNothing => {}
                    _ => {}
                }
            }
            // Look for Unicode character group like \p{Han}
            if (*s).size() > 2
                && *(*s).op_index(0) == 92
                && (*(*s).op_index(1) as u8 == b'p' || *(*s).op_index(1) as u8 == b'P')
            {
                match ParseUnicodeGroup(s, (*this).flags_, (*re).ccb_, status) {
                    kParseOk => continue,
                    kParseError => {
                        Regexp::Decref(re);
                        return false;
                    }
                    kParseNothing => {}
                    _ => {}
                }
            }
            // Look for Perl character class symbols (extension).
            let g = MaybeParsePerlCCEscape(s, (*this).flags_);
            if !g.is_null() {
                AddUGroup((*re).ccb_, g, (*g).sign, (*this).flags_);
                continue;
            }
            // Otherwise assume single character or simple range.
            let mut rr = RuneRange::new();
            if !Self::ParseCCRange(this, s, &raw mut rr, whole_class, status) {
                Regexp::Decref(re);
                return false;
            }
            // AddRangeFlags is usually called in response to a class like
            // \p{Foo} or [[:foo:]]; for those, it filters \n out unless
            // Regexp::ClassNL is set.  In an explicit range or singleton
            // like we just parsed, we do not filter \n out, so set ClassNL
            // in the flags.
            CharClassBuilder::AddRangeFlags((*re).ccb_, rr.lo, rr.hi, op_or((*this).flags_, Regexp::ClassNL));
        }
        if (*s).empty() {
            RegexpStatus::set_code(status, kRegexpMissingBracket);
            RegexpStatus::set_error_arg(status, whole_class);
            Regexp::Decref(re);
            return false;
        }
        basic_string_view::<i8, char_traits_i8>::remove_prefix(s, 1); // ']'
        if negated {
            CharClassBuilder::Negate((*re).ccb_);
        }
        *out_re = re;
        true
    }
}

/// Returns whether name is a valid capture name.
pub unsafe fn IsValidCaptureName(name: basic_string_view<i8, char_traits_i8>) -> bool {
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
    if IsValidCaptureName_cc_guard.begin() {
        *IsValidCaptureName_cc.start() = IsValidCaptureName_Lambda::call(&IsValidCaptureName_Lambda { _empty: 0 });
        IsValidCaptureName_cc_guard.end();
    }
    let mut t = name;
    let mut r: i32 = 0;
    while !t.empty() {
        if StringViewToRune(&raw mut r, &raw mut t, std::ptr::null_mut::<RegexpStatus>()) < 0 {
            return false;
        }
        if CharClass::Contains(*IsValidCaptureName_cc.p(), r) {
            continue;
        }
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValidCaptureName_Lambda {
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
pub static IsValidCaptureName_cc: rt::Late<*const CharClass> = rt::Late::zeroed();

pub static IsValidCaptureName_cc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl IsValidCaptureName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut CharClass {
        rt::local!(ccb, CharClassBuilder);
        CharClassBuilder::ctor(ccb);
        let _ccb = rt::guard(ccb);
        {
            rt::local!(t_1, [*const i8; 10]);
            *(t_1 as *mut *const i8) = c"Lu".as_ptr();
            *(t_1 as *mut *const i8).add(1) = c"Ll".as_ptr();
            *(t_1 as *mut *const i8).add(2) = c"Lt".as_ptr();
            *(t_1 as *mut *const i8).add(3) = c"Lm".as_ptr();
            *(t_1 as *mut *const i8).add(4) = c"Lo".as_ptr();
            *(t_1 as *mut *const i8).add(5) = c"Nl".as_ptr();
            *(t_1 as *mut *const i8).add(6) = c"Mn".as_ptr();
            *(t_1 as *mut *const i8).add(7) = c"Mc".as_ptr();
            *(t_1 as *mut *const i8).add(8) = c"Nd".as_ptr();
            *(t_1 as *mut *const i8).add(9) = c"Pc".as_ptr();
            let range_1 = initializer_list::<*const i8> { __begin_: t_1 as *const *const i8, __size_: 10 };
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let group = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*at_1);
                AddUGroup(
                    ccb,
                    LookupGroup(group, unicode_groups.p() as *const UGroup, *num_unicode_groups.p()),
                    1,
                    Regexp::NoParseFlags,
                );
            }
        }
        CharClassBuilder::GetCharClass(ccb)
    }
}

impl Regexp_ParseState {
    /// Parse a Perl flag set or non-capturing group from s.
    /// Parses a Perl flag setting or non-capturing group or both,
    /// like (?i) or (?: or (?i:.  Removes from s, updates parse state.
    /// The caller must check that s begins with "(?".
    /// Returns true on success.  If the Perl flag is not
    /// well-formed or not supported, sets status_ and returns false.
    pub unsafe fn ParsePerlFlags(this: *mut Self, s: *mut basic_string_view<i8, char_traits_i8>) -> bool {
        let mut t = *s;
        // Caller is supposed to check this.
        if op_and((*this).flags_, Regexp::PerlX) == 0
            || t.size() < 2
            || *t.op_index(0) as u8 != b'('
            || *t.op_index(1) as u8 != b'?'
        {
            RegexpStatus::set_code((*this).status_, kRegexpInternalError);
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                    2098,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Bad call to ParseState::ParsePerlFlags".as_ptr() as *const [i8; 39],
                ));
            }
            return false;
        }
        // Check for look-around assertions. This is NOT because we support them! ;)
        // As per https://github.com/google/re2/issues/468, we really want to report
        // kRegexpBadPerlOp (not kRegexpBadNamedCapture) for look-behind assertions.
        // Additionally, it would be nice to report not "(?<", but "(?<=" or "(?<!".
        if (t.size() > 3 && (*t.op_index(2) as u8 == b'=' || *t.op_index(2) as u8 == b'!'))
            || (t.size() > 4
                && *t.op_index(2) as u8 == b'<'
                && (*t.op_index(3) as u8 == b'=' || *t.op_index(3) as u8 == b'!'))
        {
            RegexpStatus::set_code((*this).status_, kRegexpBadPerlOp);
            RegexpStatus::set_error_arg(
                (*this).status_,
                basic_string_view::<i8, char_traits_i8>::new_T(
                    t.data(),
                    if *t.op_index(2) as u8 == b'<' { 4i32 } else { 3i32 } as usize,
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
        if (t.size() > 4 && *t.op_index(2) as u8 == b'P' && *t.op_index(3) as u8 == b'<')
            || (t.size() > 3 && *t.op_index(2) as u8 == b'<')
        {
            // Pull out name.
            let begin = if *t.op_index(2) as u8 == b'P' { 4i32 } else { 3i32 } as usize;
            let end = t.find(b'>' as i8, begin);
            if end == usize::MAX {
                if !IsValidUTF8(t, (*this).status_) {
                    return false;
                }
                RegexpStatus::set_code((*this).status_, kRegexpBadNamedCapture);
                RegexpStatus::set_error_arg((*this).status_, t);
                return false;
            }
            let capture = basic_string_view::<i8, char_traits_i8>::new_T(t.data(), end.wrapping_add(1));
            let name = basic_string_view::<i8, char_traits_i8>::new_T(t.data().add(begin), end.wrapping_sub(begin));
            if !IsValidUTF8(name, (*this).status_) {
                return false;
            }
            if !IsValidCaptureName(name) {
                RegexpStatus::set_code((*this).status_, kRegexpBadNamedCapture);
                RegexpStatus::set_error_arg((*this).status_, capture);
                return false;
            }
            if !Self::DoLeftParen(this, name) {
                // DoLeftParen's failure set status_.
                return false;
            }
            basic_string_view::<i8, char_traits_i8>::remove_prefix(s, capture.size());
            return true;
        }
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // "(?"
        let mut negated = false;
        let mut sawflags = false;
        let mut nflags = (*this).flags_ as i32;
        let mut c: i32 = 0;
        'BadPerlOp: {
            let mut done = false;
            while !done {
                if t.empty() {
                    break 'BadPerlOp;
                }
                if StringViewToRune(&raw mut c, &raw mut t, (*this).status_) < 0 {
                    return false;
                }
                match c {
                    // Parse flags.
                    105 /* 'i' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= op_not(Regexp::FoldCase) as i32;
                        } else {
                            nflags |= Regexp::FoldCase as i32;
                        }
                    }
                    // opposite of our OneLine
                    109 /* 'm' */ => {
                        sawflags = true;
                        if negated {
                            nflags |= Regexp::OneLine as i32;
                        } else {
                            nflags &= op_not(Regexp::OneLine) as i32;
                        }
                    }
                    115 /* 's' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= op_not(Regexp::DotNL) as i32;
                        } else {
                            nflags |= Regexp::DotNL as i32;
                        }
                    }
                    85 /* 'U' */ => {
                        sawflags = true;
                        if negated {
                            nflags &= op_not(Regexp::NonGreedy) as i32;
                        } else {
                            nflags |= Regexp::NonGreedy as i32;
                        }
                    }
                    // Negation
                    45 /* '-' */ => {
                        if negated {
                            break 'BadPerlOp;
                        }
                        negated = true;
                        sawflags = false;
                    }
                    // Open new group.
                    58 /* ':' */ => {
                        if !Self::DoLeftParenNoCapture(this) {
                            // DoLeftParenNoCapture's failure set status_.
                            return false;
                        }
                        done = true;
                    }
                    // Finish flags.
                    41 /* ')' */ => {
                        done = true;
                    }
                    _ => break 'BadPerlOp,
                }
            }
            if negated && !sawflags {
                break 'BadPerlOp;
            }
            (*this).flags_ = nflags as Regexp_ParseFlags;
            *s = t;
            return true;
        }
        RegexpStatus::set_code((*this).status_, kRegexpBadPerlOp);
        RegexpStatus::set_error_arg(
            (*this).status_,
            basic_string_view::<i8, char_traits_i8>::new_T((*s).data(), rt::ptr_diff(t.data(), (*s).data()) as usize),
        );
        false
    }
}

/// Converts latin1 (assumed to be encoded as Latin1 bytes)
/// into UTF8 encoding in string.
/// Can't use EncodingUtils::EncodeLatin1AsUTF8 because it is
/// deprecated and because it rejects code points 0x80-0x9F.
pub unsafe fn ConvertLatin1ToUTF8(latin1: basic_string_view<i8, char_traits_i8>, utf: *mut basic_string<i8>) {
    let mut buf = rt::room!([i8; UTFmax as usize]);
    <basic_string<i8>>::clear(utf);
    for i in 0..latin1.size() {
        let r = *latin1.op_index(i) as i32 & 0xFF;
        let n = runetochar(&raw mut buf as *mut i8, &raw const r);
        <basic_string<i8>>::append_i8_ptr_usize(utf, &raw mut buf as *const i8, n as usize);
    }
}

impl Regexp {
    /// Parses string s to produce regular expression, returned.
    /// Caller must release return value with re->Decref().
    /// On failure, sets *status (if status != NULL) and returns NULL.
    /// Parses the regular expression given by s,
    /// returning the corresponding Regexp tree.
    /// The caller must Decref the return value when done with it.
    /// Returns NULL on error.
    pub unsafe fn Parse(
        s: basic_string_view<i8, char_traits_i8>,
        global_flags: Regexp_ParseFlags,
        mut status: *mut RegexpStatus,
    ) -> *mut Self {
        let mut jump: i32 = 0;
        // Make status non-NULL (easier on everyone else).
        let mut xstatus = RegexpStatus::new();
        let _xstatus = rt::guard(&raw mut xstatus);
        if status.is_null() {
            status = &raw mut xstatus;
        }
        rt::local!(ps, Regexp_ParseState);
        Regexp_ParseState::ctor(ps, global_flags, s, status);
        let _ps = rt::guard(ps);
        let mut t = s;
        // Convert regexp to UTF-8 (easier on the rest of the parser).
        if op_and(global_flags, Self::Latin1) != 0 {
            let tmp = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
            <basic_string<i8>>::ctor(tmp);
            ConvertLatin1ToUTF8(t, tmp);
            RegexpStatus::set_tmp(status, tmp);
            t = <basic_string<i8>>::to_string_view(tmp);
        }
        if op_and(global_flags, Self::Literal) != 0 {
            // Special parse loop for literal string.
            while !t.empty() {
                let mut r: i32 = 0;
                if StringViewToRune(&raw mut r, &raw mut t, status) < 0 {
                    return std::ptr::null_mut::<Self>();
                }
                if !Regexp_ParseState::PushLiteral(ps, r) {
                    return std::ptr::null_mut::<Self>();
                }
            }
            return Regexp_ParseState::DoFinish(ps);
        }
        let mut lastunary = basic_string_view::<i8, char_traits_i8>::new();
        while !t.empty() {
            let mut isunary = basic_string_view::<i8, char_traits_i8>::new();
            'Break2: {
                'switch: {
                    jump = match *t.op_index(0) as u8 {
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
                                                            if StringViewToRune(&raw mut r, &raw mut t, status) < 0 {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            if !Regexp_ParseState::PushLiteral(ps, r) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            break 'switch;
                                                        }
                                                        // "(?" introduces Perl escape.
                                                        if op_and(Regexp_ParseState::flags(ps), Self::PerlX) != 0
                                                            && (t.size() >= 2 && *t.op_index(1) as u8 == b'?')
                                                        {
                                                            // Flag changes and non-capturing groups.
                                                            if !Regexp_ParseState::ParsePerlFlags(ps, &raw mut t) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                            break 'switch;
                                                        }
                                                        if op_and(Regexp_ParseState::flags(ps), Self::NeverCapture) != 0
                                                        {
                                                            if !Regexp_ParseState::DoLeftParenNoCapture(ps) {
                                                                return std::ptr::null_mut::<Self>();
                                                            }
                                                        } else if !Regexp_ParseState::DoLeftParen(
                                                            ps,
                                                            basic_string_view::<i8, char_traits_i8>::new(),
                                                        ) {
                                                            return std::ptr::null_mut::<Self>();
                                                        }
                                                        basic_string_view::<i8, char_traits_i8>::remove_prefix(
                                                            &raw mut t, 1,
                                                        ); // '('
                                                        break 'switch;
                                                    }
                                                    if !Regexp_ParseState::DoVerticalBar(ps) {
                                                        return std::ptr::null_mut::<Self>();
                                                    }
                                                    basic_string_view::<i8, char_traits_i8>::remove_prefix(
                                                        &raw mut t, 1,
                                                    ); // '|'
                                                    break 'switch;
                                                }
                                                if !Regexp_ParseState::DoRightParen(ps) {
                                                    return std::ptr::null_mut::<Self>();
                                                }
                                                basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // ')'
                                                break 'switch;
                                            }
                                            if !Regexp_ParseState::PushCaret(ps) {
                                                return std::ptr::null_mut::<Self>();
                                            }
                                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '^'
                                            break 'switch;
                                        }
                                        if !Regexp_ParseState::PushDollar(ps) {
                                            return std::ptr::null_mut::<Self>();
                                        }
                                        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '$'
                                        break 'switch;
                                    }
                                    if !Regexp_ParseState::PushDot(ps) {
                                        return std::ptr::null_mut::<Self>();
                                    }
                                    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '.'
                                    break 'switch;
                                }
                                // Character class.
                                let mut re = std::ptr::null_mut::<Self>();
                                if !Regexp_ParseState::ParseCharClass(ps, &raw mut t, &raw mut re, status) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                if !Regexp_ParseState::PushRegexp(ps, re) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                break 'switch;
                            }
                            // Zero or more.
                            let mut op: RegexpOp = 0;
                            'Rep: {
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
                                        op = kRegexpStar;
                                        break 'Rep;
                                    }
                                    // One or more.
                                    op = kRegexpPlus;
                                    break 'Rep;
                                }
                                // Zero or one.
                                op = kRegexpQuest;
                            }
                            let mut opstr = t;
                            let mut nongreedy = false;
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '*' or '+' or '?'
                            if op_and(Regexp_ParseState::flags(ps), Self::PerlX) != 0 {
                                if !t.empty() && *t.op_index(0) as u8 == b'?' {
                                    nongreedy = true;
                                    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '?'
                                }
                                if !lastunary.empty() {
                                    // In Perl it is not allowed to stack repetition operators:
                                    //   a** is a syntax error, not a double-star.
                                    // (and a++ means something else entirely, which we don't support!)
                                    RegexpStatus::set_code(status, kRegexpRepeatOp);
                                    RegexpStatus::set_error_arg(
                                        status,
                                        basic_string_view::<i8, char_traits_i8>::new_T(
                                            lastunary.data(),
                                            rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                        ),
                                    );
                                    return std::ptr::null_mut::<Self>();
                                }
                            }
                            opstr = basic_string_view::<i8, char_traits_i8>::new_T(
                                opstr.data(),
                                rt::ptr_diff(t.data(), opstr.data()) as usize,
                            );
                            if !Regexp_ParseState::PushRepeatOp(ps, op, opstr, nongreedy) {
                                return std::ptr::null_mut::<Self>();
                            }
                            isunary = opstr;
                            break 'switch;
                        }
                        // Counted repetition.
                        let mut lo: i32 = 0;
                        let mut hi: i32 = 0;
                        let mut opstr = t;
                        if !MaybeParseRepetition(&raw mut t, &raw mut lo, &raw mut hi) {
                            // Treat like a literal.
                            if !Regexp_ParseState::PushLiteral(ps, b'{' as i32) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '{'
                            break 'switch;
                        }
                        let mut nongreedy = false;
                        if op_and(Regexp_ParseState::flags(ps), Self::PerlX) != 0 {
                            if !t.empty() && *t.op_index(0) as u8 == b'?' {
                                nongreedy = true;
                                basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 1); // '?'
                            }
                            if !lastunary.empty() {
                                // Not allowed to stack repetition operators.
                                RegexpStatus::set_code(status, kRegexpRepeatOp);
                                RegexpStatus::set_error_arg(
                                    status,
                                    basic_string_view::<i8, char_traits_i8>::new_T(
                                        lastunary.data(),
                                        rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                    ),
                                );
                                return std::ptr::null_mut::<Self>();
                            }
                        }
                        opstr = basic_string_view::<i8, char_traits_i8>::new_T(
                            opstr.data(),
                            rt::ptr_diff(t.data(), opstr.data()) as usize,
                        );
                        if !Regexp_ParseState::PushRepetition(ps, lo, hi, opstr, nongreedy) {
                            return std::ptr::null_mut::<Self>();
                        }
                        isunary = opstr;
                        break 'switch;
                    }
                    // Escaped character or Perl sequence.
                    // \b and \B: word boundary or not
                    if op_and(Regexp_ParseState::flags(ps), Self::PerlB) != 0
                        && t.size() >= 2
                        && (*t.op_index(1) as u8 == b'b' || *t.op_index(1) as u8 == b'B')
                    {
                        if !Regexp_ParseState::PushWordBoundary(ps, *t.op_index(1) as u8 == b'b') {
                            return std::ptr::null_mut::<Self>();
                        }
                        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'b'
                        break 'switch;
                    }
                    if op_and(Regexp_ParseState::flags(ps), Self::PerlX) != 0 && t.size() >= 2 {
                        if *t.op_index(1) as u8 == b'A' {
                            if !Regexp_ParseState::PushSimpleOp(ps, kRegexpBeginText) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'A'
                            break 'switch;
                        }
                        if *t.op_index(1) as u8 == b'z' {
                            if !Regexp_ParseState::PushSimpleOp(ps, kRegexpEndText) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'z'
                            break 'switch;
                        }
                        // Do not recognize \Z, because this library can't
                        // implement the exact Perl/PCRE semantics.
                        // (This library treats "(?-m)$" as \z, even though
                        // in Perl and PCRE it is equivalent to \Z.)

                        if *t.op_index(1) as u8 == b'C' {
                            // \C: any byte [sic]
                            if !Regexp_ParseState::PushSimpleOp(ps, kRegexpAnyByte) {
                                return std::ptr::null_mut::<Self>();
                            }
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'C'
                            break 'switch;
                        }
                        if *t.op_index(1) as u8 == b'Q' {
                            // \Q ... \E: the ... is always literals
                            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'Q'
                            while !t.empty() {
                                if t.size() >= 2 && *t.op_index(0) == 92 && *t.op_index(1) as u8 == b'E' {
                                    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut t, 2); // '\\', 'E'
                                    break;
                                }
                                let mut r: i32 = 0;
                                if StringViewToRune(&raw mut r, &raw mut t, status) < 0 {
                                    return std::ptr::null_mut::<Self>();
                                }
                                if !Regexp_ParseState::PushLiteral(ps, r) {
                                    return std::ptr::null_mut::<Self>();
                                }
                            }
                            break 'switch;
                        }
                    }
                    if t.size() >= 2 && (*t.op_index(1) as u8 == b'p' || *t.op_index(1) as u8 == b'P') {
                        let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
                        Self::ctor(p_2, kRegexpCharClass, op_and(Regexp_ParseState::flags(ps), op_not(Self::FoldCase)));
                        let mut re = p_2;
                        let p_3 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                        CharClassBuilder::ctor(p_3);
                        (*re).ccb_ = p_3;
                        match ParseUnicodeGroup(&raw mut t, Regexp_ParseState::flags(ps), (*re).ccb_, status) {
                            kParseOk => {
                                if !Regexp_ParseState::PushRegexp(ps, re) {
                                    return std::ptr::null_mut::<Self>();
                                }
                                break 'Break2;
                            }
                            kParseError => {
                                Self::Decref(re);
                                return std::ptr::null_mut::<Self>();
                            }
                            kParseNothing => {
                                Self::Decref(re);
                            }
                            _ => {}
                        }
                    }
                    let g = MaybeParsePerlCCEscape(&raw mut t, Regexp_ParseState::flags(ps));
                    if !g.is_null() {
                        let p_4 = rt::operator_new(size_of::<Self>()) as *mut Self;
                        Self::ctor(p_4, kRegexpCharClass, op_and(Regexp_ParseState::flags(ps), op_not(Self::FoldCase)));
                        let mut re = p_4;
                        let p_5 = rt::operator_new(size_of::<CharClassBuilder>()) as *mut CharClassBuilder;
                        CharClassBuilder::ctor(p_5);
                        (*re).ccb_ = p_5;
                        AddUGroup((*re).ccb_, g, (*g).sign, Regexp_ParseState::flags(ps));
                        if !Regexp_ParseState::PushRegexp(ps, re) {
                            return std::ptr::null_mut::<Self>();
                        }
                        break 'switch;
                    }
                    let mut r: i32 = 0;
                    if !ParseEscape(&raw mut t, &raw mut r, status, Regexp_ParseState::rune_max(ps)) {
                        return std::ptr::null_mut::<Self>();
                    }
                    if !Regexp_ParseState::PushLiteral(ps, r) {
                        return std::ptr::null_mut::<Self>();
                    }
                }
            }
            lastunary = isunary;
        }
        Regexp_ParseState::DoFinish(ps)
    }
}

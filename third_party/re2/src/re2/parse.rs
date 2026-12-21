// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/parse.cc

use std::ptr;
use crate::imports::{construct_with_file_and_severity, shl};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::ascii::{ascii_isalnum, ascii_isdigit};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{NewWith3Values, allocator};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::src::base::small_vector::NewWithObject;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn fuzzing_only_set_maximum_repeat_count(i: i32) { *MAXIMUM_REPEAT_COUNT.p().m() = i; }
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
    pub whole_regexp: string_view,
    pub status: Ptr<RegexpStatus>,
    pub stacktop: Ptr<Regexp>,
    /// number of capturing parens seen
    pub ncap: i32,
    /// maximum char value for this encoding
    pub rune_max: i32,
}

impl ParseState {
    #[inline]
    pub unsafe fn flags(&self) -> ParseFlags { self.flags }

    #[inline]
    pub unsafe fn rune_max(&self) -> i32 { self.rune_max }
}

impl rt::Destroy for ParseState {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseState) { ParseState::destroy(&*this) }
}

/// Pseudo-operators - only on parse stack.
pub const LEFT_PAREN: RegexpOp = MAX_REGEXP_OP.wrapping_add(1);

pub const VERTICAL_BAR: RegexpOp = MAX_REGEXP_OP.wrapping_add(2);

impl ParseState {
    pub unsafe fn construct(&self, flags: ParseFlags, whole_regexp: string_view, status: Ptr<RegexpStatus>) {
        self.m().flags = flags;
        self.m().whole_regexp = whole_regexp;
        self.m().status = status;
        self.m().stacktop = Ptr::null();
        self.m().ncap = 0;
        if bitand(self.flags, Regexp::LATIN1) != 0 {
            self.m().rune_max = 0xFF;
        } else {
            self.m().rune_max = RUNEMAX as i32;
        }
    }

    /// Cleans up by freeing all the regexps on the stack.
    pub unsafe fn destroy(&self) {
        let mut next = Ptr::<Regexp>::null();
        let mut re = self.stacktop;
        while !re.is_null() {
            next = re.down;
            re.m().down = Ptr::null();
            if re.op() == LEFT_PAREN {
                let p = *re.name_value();
                if !p.is_null() {
                    p.destroy();
                    rt::operator_delete(p.cast::<rt::c_void>());
                }
            }
            re.decref();
            re = next;
        }
    }

    /// Finishes the regexp if necessary, preparing it for use
    /// in a more complicated expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    /// Finishes the regexp if necessary, preparing it for use in
    /// a more complex expression.
    /// If it is a CharClassBuilder, converts into a CharClass.
    pub unsafe fn finish_regexp(&self, re: Ptr<Regexp>) -> Ptr<Regexp> {
        if re.is_null() {
            return Ptr::null();
        }
        re.m().down = Ptr::null();
        if re.op as i32 == REGEXP_CHAR_CLASS as i32 && !re.ccb.is_null() {
            let ccb = re.ccb;
            re.m().ccb = Ptr::null();
            re.m().cc = ccb.get_char_class();
            if !ccb.is_null() {
                ccb.destroy();
                rt::operator_delete(ccb.cast::<rt::c_void>());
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
    pub unsafe fn push_regexp(&self, mut re: Ptr<Regexp>) -> bool {
        self.maybe_concat_string(-1, Regexp::NO_PARSE_FLAGS);
        // Special case: a character class of one character is just
        // a literal.  This is a common idiom for escaping
        // single characters (e.g., [.] instead of \.), and some
        // analysis does better with fewer character classes.
        // Similarly, [Aa] can be rewritten as a literal A with ASCII case folding.
        if re.op as i32 == REGEXP_CHAR_CLASS as i32 && !re.ccb.is_null() {
            re.ccb.remove_above(self.rune_max);
            if re.ccb.size() == 1 {
                let r = re.ccb.begin().lo;
                re.decref();
                let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                p.construct(REGEXP_LITERAL, self.flags);
                re = p;
                *re.rune_value().m() = r;
            } else if re.ccb.size() == 2 {
                let r = re.ccb.begin().lo;
                if b'A' as i32 <= r && r <= b'Z' as i32 && re.ccb.contains(r + b'a' as i32 - b'A' as i32) {
                    re.decref();
                    let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                    p.construct(REGEXP_LITERAL, bitor(self.flags, Regexp::FOLD_CASE));
                    re = p;
                    *re.rune_value().m() = r + b'a' as i32 - b'A' as i32;
                }
            }
        }
        if !self.is_marker(re.op()) {
            re.m().simple = re.compute_simple() as u8;
        }
        re.m().down = self.stacktop;
        self.m().stacktop = re;
        true
    }
}

/// Returns the CaseFold* in the tables that contains rune.
/// If rune is not in the tables, returns the first CaseFold* after rune.
/// If rune is larger than any value in the tables, returns NULL.
/// Searches the case folding tables and returns the CaseFold* that contains r.
/// If there isn't one, returns the CaseFold* with smallest f->lo bigger than r.
/// If there isn't one, returns NULL.
pub unsafe fn lookup_case_fold(mut f: Ptr<CaseFold>, mut n: i32, r: i32) -> Ptr<CaseFold> {
    let ef = f.offset(n as isize);
    // Binary search for entry containing r.
    while n > 0 {
        let m = n / 2;
        if f.offset(m as isize).lo <= r && r <= f.offset(m as isize).hi {
            return f.offset(m as isize);
        }
        if r < f.offset(m as isize).lo {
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
    Ptr::null()
}

/// Returns the result of applying the fold f to the rune r.
pub unsafe fn apply_fold(f: Ptr<CaseFold>, r: i32) -> i32 {
    match f.delta {
        // even <-> odd but only applies to every other
        // even <-> odd
        EVEN_ODD_SKIP | EVEN_ODD => {
            if f.delta == EVEN_ODD_SKIP {
                if r.wrapping_sub(f.lo) % 2 != 0 {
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
            if f.delta == ODD_EVEN_SKIP {
                if r.wrapping_sub(f.lo) % 2 != 0 {
                    return r;
                }
            }
            if r % 2 == 1 {
                return r.wrapping_add(1);
            }
            r.wrapping_sub(1)
        }
        _ => r.wrapping_add(f.delta),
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
    let f = lookup_case_fold(UNICODE_CASEFOLD.p().cast(), *NUM_UNICODE_CASEFOLD.p(), r);
    if f.is_null() || r < f.lo {
        return r;
    }
    apply_fold(f, r)
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
pub unsafe fn add_folded_range_latin1(cc: Ptr<CharClassBuilder>, mut lo: i32, hi: i32) {
    while lo <= hi {
        cc.add_range(lo, lo);
        if b'A' as i32 <= lo && lo <= b'Z' as i32 {
            cc.add_range(lo - b'A' as i32 + b'a' as i32, lo - b'A' as i32 + b'a' as i32);
        }
        if b'a' as i32 <= lo && lo <= b'z' as i32 {
            cc.add_range(lo - b'a' as i32 + b'A' as i32, lo - b'a' as i32 + b'A' as i32);
        }
        lo = lo.wrapping_add(1);
    }
}

/// Add lo-hi to the class, along with their fold-equivalent characters.
/// If lo-hi is already in the class, assume that the fold-equivalent
/// chars are there too, so there's no work to do.
pub unsafe fn add_folded_range(cc: Ptr<CharClassBuilder>, mut lo: i32, hi: i32, depth: i32) {
    // add_folded_range calls itself recursively for each rune in the fold cycle.
    // Most folding cycles are small: there aren't any bigger than four in the
    // current Unicode tables.  make_unicode_casefold.py checks that
    // the cycles are not too long, and we double-check here using depth.
    if depth > 10 {
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                363,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<34>(Ptr::new(rt::literal(b"AddFoldedRange recurses too much.\0"))),
            );
        }
        return;
    }
    // lo-hi was already there? we're done
    if !cc.add_range(lo, hi) {
        return;
    }
    while lo <= hi {
        let f = lookup_case_fold(UNICODE_CASEFOLD.p().cast(), *NUM_UNICODE_CASEFOLD.p(), lo);
        // lo has no fold, nor does anything above lo
        if f.is_null() {
            break;
        }
        if lo < f.lo {
            // lo has no fold; next rune with a fold is f->lo
            lo = f.lo;
            continue;
        }
        // Add in the result of folding the range lo - f->hi
        // and that range's fold, recursively.
        let mut lo1 = lo;
        let mut hi1 = hi.min(f.hi);
        match f.delta {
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
                lo1 = lo1.wrapping_add(f.delta);
                hi1 = hi1.wrapping_add(f.delta);
            }
        }
        add_folded_range(cc, lo1, hi1, depth + 1);
        // Pick up where this fold left off.
        lo = f.hi.wrapping_add(1);
    }
}

impl ParseState {
    /// Pushes the literal rune r onto the stack.
    pub unsafe fn push_literal(&self, mut r: i32) -> bool {
        // Do case folding if needed.
        if bitand(self.flags, Regexp::FOLD_CASE) != 0 {
            if bitand(self.flags, Regexp::LATIN1) != 0
                && ((b'A' as i32 <= r && r <= b'Z' as i32) || (b'a' as i32 <= r && r <= b'z' as i32))
            {
                let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                re.construct(REGEXP_CHAR_CLASS, bitand(self.flags, bitnot(Regexp::FOLD_CASE)));
                let p = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
                p.construct();
                re.m().ccb = p;
                add_folded_range_latin1(re.ccb, r, r);
                return self.push_regexp(re);
            }
            if bitand(self.flags, Regexp::LATIN1) == 0 && cycle_fold_rune(r) != r {
                let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                re.construct(REGEXP_CHAR_CLASS, bitand(self.flags, bitnot(Regexp::FOLD_CASE)));
                let p = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
                p.construct();
                re.m().ccb = p;
                let r1 = r;
                loop {
                    if bitand(self.flags, Regexp::NEVER_NL) == 0 || r != b'\n' as i32 {
                        re.ccb.add_range(r, r);
                    }
                    r = cycle_fold_rune(r);
                    if r == r1 {
                        break;
                    }
                }
                return self.push_regexp(re);
            }
        }
        // Exclude newline if applicable.
        if bitand(self.flags, Regexp::NEVER_NL) != 0 && r == b'\n' as i32 {
            return self.push_regexp({
                let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                p.construct(REGEXP_NO_MATCH, self.flags);
                p
            });
        }
        // No fancy stuff worked.  Ordinary literal.
        if self.maybe_concat_string(r, self.flags) {
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(REGEXP_LITERAL, self.flags);
        *re.rune_value().m() = r;
        self.push_regexp(re)
    }

    /// Pushes a ^ onto the stack.
    pub unsafe fn push_caret(&self) -> bool {
        if bitand(self.flags, Regexp::ONE_LINE) != 0 {
            return self.push_simple_op(REGEXP_BEGIN_TEXT);
        }
        self.push_simple_op(REGEXP_BEGIN_LINE)
    }

    /// Pushes a \b (word == true) or \B (word == false) onto the stack.
    /// Pushes a \b or \B onto the stack.
    pub unsafe fn push_word_boundary(&self, word: bool) -> bool {
        if word {
            return self.push_simple_op(REGEXP_WORD_BOUNDARY);
        }
        self.push_simple_op(REGEXP_NO_WORD_BOUNDARY)
    }

    /// Pushes a $ onto the stack.
    pub unsafe fn push_dollar(&self) -> bool {
        if bitand(self.flags, Regexp::ONE_LINE) != 0 {
            // Clumsy marker so that mimics_pcre() can tell whether
            // this REGEXP_END_TEXT was a $ and not a \z.
            let oflags = self.flags;
            self.m().flags = bitor(self.flags, Regexp::WAS_DOLLAR);
            let ret_ = self.push_simple_op(REGEXP_END_TEXT);
            self.m().flags = oflags;
            return ret_;
        }
        self.push_simple_op(REGEXP_END_LINE)
    }

    /// Pushes a . onto the stack
    /// Pushes a . onto the stack.
    pub unsafe fn push_dot(&self) -> bool {
        if bitand(self.flags, Regexp::DOT_NL) != 0 && bitand(self.flags, Regexp::NEVER_NL) == 0 {
            return self.push_simple_op(REGEXP_ANY_CHAR);
        }
        // Rewrite . into [^\n]
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(REGEXP_CHAR_CLASS, bitand(self.flags, bitnot(Regexp::FOLD_CASE)));
        let p = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
        p.construct();
        re.m().ccb = p;
        re.ccb.add_range(0, b'\n' as i32 - 1);
        re.ccb.add_range(b'\n' as i32 + 1, self.rune_max);
        self.push_regexp(re)
    }

    /// Pushes a regexp with the given op (and no args) onto the stack.
    pub unsafe fn push_simple_op(&self, op: RegexpOp) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(op, self.flags);
        self.push_regexp(re)
    }

    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// s is the name of the operator, for use in error messages.
    /// Pushes a repeat operator regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    /// The char c is the name of the operator, for use in error messages.
    pub unsafe fn push_repeat_op(&self, op: RegexpOp, s: string_view, nongreedy: bool) -> bool {
        if self.stacktop.is_null() || self.is_marker(self.stacktop.op()) {
            self.status.set_code(RegexpStatusCode::RegexpRepeatArgument);
            self.status.set_error_arg(s);
            return false;
        }
        let mut fl = self.flags;
        if nongreedy {
            fl = bitxor(fl, Regexp::NON_GREEDY);
        }
        // Squash **, ++ and ??. Regexp::star() et al. handle this too, but
        // they're mostly for use during simplification, not during parsing.
        if op == self.stacktop.op() && fl == self.stacktop.parse_flags() {
            return true;
        }
        // Squash *+, *?, +*, +?, ?* and ?+. They all squash to *, so because
        // op is a repeat, we just have to check that stacktop->op() is too,
        // then adjust stacktop.
        if (self.stacktop.op() == REGEXP_STAR
            || self.stacktop.op() == REGEXP_PLUS
            || self.stacktop.op() == REGEXP_QUEST)
            && fl == self.stacktop.parse_flags()
        {
            self.stacktop.m().op = REGEXP_STAR as u8;
            return true;
        }
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(op, fl);
        re.alloc_sub(1);
        re.m().down = self.stacktop.down;
        *(*re).sub().add(0).m() = self.finish_regexp(self.stacktop);
        re.m().simple = re.compute_simple() as u8;
        self.m().stacktop = re;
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

rt::derives!(RepetitionWalker, base: RegexpWalker<i32>);

impl RepetitionWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>) };
        RegexpWalker::<i32>::construct(&this);
        this.vptr = Ptr::new(rt::table!(REPETITION_WALKER_VTABLE));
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
    unsafe fn destroy(this: *mut RepetitionWalker) { RepetitionWalker::destroy(&*this) }
}

pub static REPETITION_WALKER_VTABLE: rt::Const<(rt::VTable<RepetitionWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RepetitionWalkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
        copy: |p0, p1| unsafe { Ptr::new(p0 as *mut RegexpWalker<i32>).copy(p1) },
        short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
    },
},));

impl RepetitionWalker {
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, parent_arg: i32, stop: Ptr<bool>) -> i32 {
        let mut arg = parent_arg;
        if re.op() == REGEXP_REPEAT {
            let mut m = re.max();
            if m < 0 {
                m = re.min();
            }
            if m > 0 {
                arg /= m;
            }
        }
        arg
    }

    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: i32,
        pre_arg: i32,
        child_args: Ptr<i32>,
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

    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: i32) -> i32 {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                582,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<36>(Ptr::new(rt::literal(b"RepetitionWalker::ShortVisit called\0"))),
            );
        }
        0
    }
}

impl ParseState {
    /// Pushes a repetition regexp onto the stack.
    /// A valid argument for the operator must already be on the stack.
    pub unsafe fn push_repetition(&self, min: i32, max: i32, s: string_view, nongreedy: bool) -> bool {
        if (max != -1 && max < min) || min > *MAXIMUM_REPEAT_COUNT.p() || max > *MAXIMUM_REPEAT_COUNT.p() {
            self.status.set_code(RegexpStatusCode::RegexpRepeatSize);
            self.status.set_error_arg(s);
            return false;
        }
        if self.stacktop.is_null() || self.is_marker(self.stacktop.op()) {
            self.status.set_code(RegexpStatusCode::RegexpRepeatArgument);
            self.status.set_error_arg(s);
            return false;
        }
        let mut fl = self.flags;
        if nongreedy {
            fl = bitxor(fl, Regexp::NON_GREEDY);
        }
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(REGEXP_REPEAT, fl);
        *re.min_value().m() = min;
        *re.max_value().m() = max;
        re.alloc_sub(1);
        re.m().down = self.stacktop.down;
        *(*re).sub().add(0).m() = self.finish_regexp(self.stacktop);
        re.m().simple = re.compute_simple() as u8;
        self.m().stacktop = re;
        if min >= 2 || max >= 2 {
            rt::scoped!(RepetitionWalker, w = RepetitionWalker::new());
            if w.walk(self.stacktop, *MAXIMUM_REPEAT_COUNT.p()) == 0 {
                self.status.set_code(RegexpStatusCode::RegexpRepeatSize);
                self.status.set_error_arg(s);
                return false;
            }
        }
        true
    }

    /// Checks whether a particular regexp op is a marker.
    pub unsafe fn is_marker(&self, op: RegexpOp) -> bool { op as i32 >= LEFT_PAREN as i32 }

    /// Processes a left parenthesis in the input.
    /// Pushes a marker onto the stack.
    pub unsafe fn do_left_paren(&self, name: string_view) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(LEFT_PAREN, self.flags);
        self.m().ncap = self.ncap.wrapping_add(1);
        *re.cap_value().m() = self.ncap;
        if !name.data().is_null() {
            *re.name_value().m() = rt::new_at(
                rt::operator_new(size_of::<string>()).cast::<string>(),
                string::with_string_view(name, rt::zeroed!(allocator<i8>)),
            );
        }
        self.push_regexp(re)
    }

    /// Pushes a non-capturing marker onto the stack.
    pub unsafe fn do_left_paren_no_capture(&self) -> bool {
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(LEFT_PAREN, self.flags);
        *re.cap_value().m() = -1;
        self.push_regexp(re)
    }

    /// Processes a vertical bar in the input.
    pub unsafe fn do_vertical_bar(&self) -> bool {
        self.maybe_concat_string(-1, Regexp::NO_PARSE_FLAGS);
        self.do_concatenation();
        // Below the vertical bar is a list to alternate.
        // Above the vertical bar is a list to concatenate.
        // We just did the concatenation, so either swap
        // the result below the vertical bar or push a new
        // vertical bar on the stack.
        let mut r2 = Ptr::<Regexp>::null();
        let r1 = self.stacktop;
        if !r1.is_null()
            && !({
                r2 = r1.down;
                r2
            })
            .is_null()
            && r2.op() == VERTICAL_BAR
        {
            let r3 = r2.down;
            if !r3.is_null() && (r1.op() == REGEXP_ANY_CHAR || r3.op() == REGEXP_ANY_CHAR) {
                // AnyChar is above or below the vertical bar. Let it subsume
                // the other when the other is Literal, CharClass or AnyChar.
                if r3.op() == REGEXP_ANY_CHAR
                    && (r1.op() == REGEXP_LITERAL || r1.op() == REGEXP_CHAR_CLASS || r1.op() == REGEXP_ANY_CHAR)
                {
                    // Discard r1.
                    self.m().stacktop = r2;
                    r1.decref();
                    return true;
                }
                if r1.op() == REGEXP_ANY_CHAR
                    && (r3.op() == REGEXP_LITERAL || r3.op() == REGEXP_CHAR_CLASS || r3.op() == REGEXP_ANY_CHAR)
                {
                    // Rearrange the stack and discard r3.
                    r1.m().down = r3.down;
                    r2.m().down = r1;
                    self.m().stacktop = r2;
                    r3.decref();
                    return true;
                }
            }
            // Swap r1 below vertical bar (r2).
            r1.m().down = r2.down;
            r2.m().down = r1;
            self.m().stacktop = r2;
            return true;
        }
        self.push_simple_op(VERTICAL_BAR)
    }

    /// Processes a right parenthesis in the input.
    pub unsafe fn do_right_paren(&self) -> bool {
        // Finish the current concatenation and alternation.
        self.do_alternation();
        // The stack should be: LeftParen regexp
        // Remove the LeftParen, leaving the regexp,
        // parenthesized.
        let mut r2 = Ptr::<Regexp>::null();
        let r1 = self.stacktop;
        if r1.is_null()
            || ({
                r2 = r1.down;
                r2
            })
            .is_null()
            || r2.op() != LEFT_PAREN
        {
            self.status.set_code(RegexpStatusCode::RegexpUnexpectedParen);
            self.status.set_error_arg(self.whole_regexp);
            return false;
        }
        // Pop off r1, r2.  Will Decref or reuse below.
        self.m().stacktop = r2.down;
        // Restore flags from when paren opened.
        let mut re = r2;
        self.m().flags = re.parse_flags();
        // Rewrite LeftParen as capture if needed.
        if *re.cap_value() > 0 {
            re.m().op = REGEXP_CAPTURE as u8;
            // re->cap is already set
            re.alloc_sub(1);
            *(*re).sub().add(0).m() = self.finish_regexp(r1);
            re.m().simple = re.compute_simple() as u8;
        } else {
            re.decref();
            re = r1;
        }
        self.push_regexp(re)
    }

    /// Processes the end of input, returning the final regexp.
    pub unsafe fn do_finish(&self) -> Ptr<Regexp> {
        self.do_alternation();
        let re = self.stacktop;
        if !re.is_null() && !re.down.is_null() {
            self.status.set_code(RegexpStatusCode::RegexpMissingParen);
            self.status.set_error_arg(self.whole_regexp);
            return Ptr::null();
        }
        self.m().stacktop = Ptr::null();
        self.finish_regexp(re)
    }
}

impl Regexp {
    /// Returns the leading regexp in re's top-level concatenation.
    /// The returned Regexp* points at re or a sub-expression of re,
    /// so it must not be used after the caller calls re->decref().
    /// Returns the leading regexp that re starts with.
    /// The returned Regexp* points into a piece of re,
    /// so it must not be used after the caller calls re->decref().
    pub unsafe fn leading_regexp(re: Ptr<Self>) -> Ptr<Self> {
        if re.op() == REGEXP_EMPTY_MATCH {
            return Ptr::null();
        }
        if re.op() == REGEXP_CONCAT && re.nsub() >= 2 {
            let sub = (*re).sub();
            if (*sub.add(0)).op() == REGEXP_EMPTY_MATCH {
                return Ptr::null();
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
    pub unsafe fn remove_leading_regexp(re: Ptr<Self>) -> Ptr<Self> {
        if re.op() == REGEXP_EMPTY_MATCH {
            return re;
        }
        if re.op() == REGEXP_CONCAT && re.nsub() >= 2 {
            let sub = (*re).sub();
            if (*sub.add(0)).op() == REGEXP_EMPTY_MATCH {
                return re;
            }
            (*sub.add(0)).decref();
            *sub.add(0).m() = Ptr::null();
            if re.nsub() == 2 {
                // Collapse concatenation to single regexp.
                let nre = *sub.add(1);
                *sub.add(1).m() = Ptr::null();
                re.decref();
                return nre;
            }
            // 3 or more -> 2 or more.
            re.m().nsub = re.nsub.wrapping_sub(1);
            rt::memmove(
                sub.cast::<rt::c_void>(),
                sub.add(1).cast::<rt::c_void>(),
                re.nsub as usize * size_of::<Ptr<Self>>(),
            );
            return re;
        }
        let pf = re.parse_flags();
        re.decref();
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(REGEXP_EMPTY_MATCH, pf);
        p
    }

    /// Returns the leading string that re starts with.
    /// The returned Rune* points into a piece of re,
    /// so it must not be used after the caller calls re->decref().
    pub unsafe fn leading_string(mut re: Ptr<Self>, nrune: Ptr<i32>, flags: Ptr<ParseFlags>) -> Ptr<i32> {
        while re.op() == REGEXP_CONCAT && re.nsub() > 0 {
            re = *(*re).sub().add(0);
        }
        *flags.m() = re.parse_flags as ParseFlags & bitor(Self::FOLD_CASE, Self::LATIN1);
        if re.op() == REGEXP_LITERAL {
            *nrune.m() = 1;
            return re.rune_value();
        }
        if re.op() == REGEXP_LITERAL_STRING {
            *nrune.m() = *re.nrunes_value();
            return *re.runes_value();
        }
        *nrune.m() = 0;
        Ptr::null()
    }

    /// Removes the first n leading runes from the beginning of re.
    /// Edits re in place.
    pub unsafe fn remove_leading_string(mut re: Ptr<Self>, n: i32) {
        // Chase down concats to find first string.
        // For regexps generated by parser, nested concats are
        // flattened except when doing so would overflow the 16-bit
        // limit on the size of a concatenation, so we should never
        // see more than two here.
        let mut stk = rt::room!([Ptr<Self>; 4]);
        let mut d: usize = 0;
        while re.op() == REGEXP_CONCAT {
            if d < rt::len(stk.p()) {
                let v = d;
                d += 1;
                *stk.p().cast::<Ptr<Self>>().add(v).m() = re;
            }
            re = *(*re).sub().add(0);
        }
        // Remove leading string from re.
        if re.op() == REGEXP_LITERAL {
            *re.rune_value().m() = 0;
            re.m().op = REGEXP_EMPTY_MATCH as u8;
        } else if re.op() == REGEXP_LITERAL_STRING {
            if n >= *re.nrunes_value() {
                let p = *re.runes_value();
                if !p.is_null() {
                    rt::operator_delete_array(p.cast::<rt::c_void>());
                }
                *re.runes_value().m() = Ptr::null();
                *re.nrunes_value().m() = 0;
                re.m().op = REGEXP_EMPTY_MATCH as u8;
            } else if n == (*re.nrunes_value()).wrapping_sub(1) {
                let rune = *(*re.runes_value()).offset((*re.nrunes_value()).wrapping_sub(1) as isize);
                let p = *re.runes_value();
                if !p.is_null() {
                    rt::operator_delete_array(p.cast::<rt::c_void>());
                }
                *re.runes_value().m() = Ptr::null();
                *re.nrunes_value().m() = 0;
                *re.rune_value().m() = rune;
                re.m().op = REGEXP_LITERAL as u8;
            } else {
                let p = re.nrunes_value();
                *p.m() = (*p).wrapping_sub(n);
                rt::memmove(
                    (*re.runes_value()).cast::<rt::c_void>(),
                    (*re.runes_value()).offset(n as isize).cast::<rt::c_void>(),
                    (*re.nrunes_value() as usize).wrapping_mul(size_of::<i32>()),
                );
            }
        }
        // If re is now empty, concatenations might simplify too.
        while d > 0 {
            d -= 1;
            re = *stk.p().cast::<Ptr<Self>>().add(d);
            let sub = (*re).sub();
            if (*sub.add(0)).op() == REGEXP_EMPTY_MATCH {
                (*sub.add(0)).decref();
                *sub.add(0).m() = Ptr::null();
                // Delete first element of concat.
                match re.nsub() {
                    0 | 1 => {
                        // Impossible.
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                870,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<11>(Ptr::new(rt::literal(b"Concat of \0")))
                                    .shl_i32(re.nsub()),
                            );
                        }
                        re.m().submany = Ptr::null();
                        re.m().op = REGEXP_EMPTY_MATCH as u8;
                    }
                    2 => {
                        // Replace re with sub[1].
                        let old = *sub.add(1);
                        *sub.add(1).m() = Ptr::null();
                        re.swap(old);
                        old.decref();
                    }
                    _ => {
                        // Slide down.
                        re.m().nsub = re.nsub.wrapping_sub(1);
                        rt::memmove(
                            sub.cast::<rt::c_void>(),
                            sub.add(1).cast::<rt::c_void>(),
                            re.nsub as usize * size_of::<Ptr<Self>>(),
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
    pub prefix: Ptr<Regexp>,
    pub sub: Ptr<Ptr<Regexp>>,
    pub nsub: i32,
    pub nsuffix: i32,
}

impl Splice {
    #[inline]
    pub unsafe fn new(prefix: Ptr<Regexp>, sub: Ptr<Ptr<Regexp>>, nsub: i32) -> Self {
        Self { prefix, sub, nsub, nsuffix: -1 }
    }
}

rt::forward!(Splice as NewWith3Values<Ptr<Regexp>, Ptr<Ptr<Regexp>>, i32>: new(prefix: Ptr<Regexp>, sub: Ptr<Ptr<Regexp>>, nsub: i32) -> Self = Self::new);

/// Named so because it is used to implement an explicit stack, a Frame is: the
/// span of subexpressions of the alternation to be factored; the current round
/// of factoring; any Splices computed; and, for a factored prefix, an iterator
/// to the next Splice to be factored (i.e. in another Frame) because suffixes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub sub: Ptr<Ptr<Regexp>>,
    pub nsub: i32,
    pub round: i32,
    pub splices: vector<Splice, allocator<Splice>>,
    pub spliceidx: i32,
}

impl Frame {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            sub: other.sub,
            nsub: other.nsub,
            round: other.round,
            splices: vector::new_move(other.splices.p()),
            spliceidx: other.spliceidx,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.splices.destroy(); }
}

rt::forward!(Frame as NewWithZone<Ptr<Frame>, false, (), (), (), false>: new(other: Ptr<Frame>) -> Self = Self::new_move);

impl Frame {
    #[inline]
    pub unsafe fn new(sub: Ptr<Ptr<Regexp>>, nsub: i32) -> Self {
        Self { sub, nsub, round: 0, splices: vector::new(), spliceidx: 0 }
    }
}

rt::forward!(Frame as NewWithObject<Ptr<Ptr<Regexp>>, i32>: new(sub: Ptr<Ptr<Regexp>>, nsub: i32) -> Self = Self::new);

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
    pub unsafe fn factor_alternation(mut sub: Ptr<Ptr<Self>>, mut nsub: i32, flags: ParseFlags) -> i32 {
        rt::scoped!(vector<Frame, allocator<Frame>>, stk = vector::<Frame, allocator<Frame>>::new());
        stk.emplace_back_ref_ref_2::<Ptr<Ptr<Self>>, i32>(sub.p(), nsub.p());
        loop {
            let mut sub = stk.back_mut().sub.p();
            let mut nsub = stk.back_mut().nsub.p();
            let round = stk.back_mut().round.p();
            let splices = stk.back_mut().splices.p();
            let spliceidx = stk.back_mut().spliceidx.p();
            if splices.empty() {
                // Advance to the next round of factoring. Note that this covers
                // the initialised state: when splices is empty and round is 0.
                *round.m() = (*round).wrapping_add(1);
            } else if *spliceidx < splices.size() as i32 {
                // We have at least one more Splice to factor. Recurse logically.
                stk.emplace_back_ref_ref_2::<Ptr<Ptr<Self>>, i32>(
                    splices.index_mut(*spliceidx as usize).sub.p(),
                    splices.index_mut(*spliceidx as usize).nsub.p(),
                );
                continue;
            } else {
                // We have no more Splices to factor. Apply them.
                let iter = splices.begin_mut();
                let mut out: i32 = 0;
                let mut i: i32 = 0;
                while i < *nsub {
                    // Copy until we reach where the next Splice begins.
                    while (*sub).offset(i as isize) < iter.sub {
                        *(*sub)
                            .offset({
                                let v = out;
                                out = v.wrapping_add(1);
                                v
                            } as isize)
                            .m() = *(*sub).offset(i as isize);
                        i = i.wrapping_add(1);
                    }
                    match *round {
                        1 | 2 => {
                            // Assemble the Splice prefix and the suffixes.
                            let mut re = rt::room!([Ptr<Self>; 2]);
                            re[0] = iter.prefix;
                            re[1] = Self::alternate_no_factor(iter.sub, iter.nsuffix, flags);
                            *(*sub)
                                .offset({
                                    let v = out;
                                    out = v.wrapping_add(1);
                                    v
                                } as isize)
                                .m() = Self::concat(re.p().cast(), 2, flags);
                            i = i.wrapping_add(iter.nsub);
                        }
                        3 => {
                            // Just use the Splice prefix.
                            *(*sub)
                                .offset({
                                    let v = out;
                                    out = v.wrapping_add(1);
                                    v
                                } as isize)
                                .m() = iter.prefix;
                            i = i.wrapping_add(iter.nsub);
                        }
                        _ => {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                1000,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<16>(Ptr::new(rt::literal(b"unknown round: \0")))
                                    .shl_i32(*round),
                            );
                        }
                    }
                    // If we are done, copy until the end of sub.
                    let p = iter.inc();
                    let a = splices.end_mut();
                    if eq_wrap_iter(*p, a) {
                        while i < *nsub {
                            *(*sub)
                                .offset({
                                    let v = out;
                                    out = v.wrapping_add(1);
                                    v
                                } as isize)
                                .m() = *(*sub).offset(i as isize);
                            i += 1;
                        }
                    }
                }
                splices.clear();
                *nsub.m() = out;
                // Advance to the next round of factoring.
                *round.m() = (*round).wrapping_add(1);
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
                    if stk.size() == 1 {
                        // We are at the top of the stack. Just return.
                        return *nsub;
                    } else {
                        // Pop the stack and set the number of suffixes.
                        // (Note that references will be invalidated!)
                        let nsuffix = *nsub;
                        stk.pop_back_2();
                        stk.back_mut().splices.index_mut(stk.back_mut().spliceidx as usize).m().nsuffix = nsuffix;
                        let p = stk.back_mut().spliceidx.p();
                        *p.m() = (*p).wrapping_add(1);
                        continue;
                    }
                }
                _ => {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                        1039,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<16>(Ptr::new(rt::literal(b"unknown round: \0")))
                            .shl_i32(*round),
                    );
                }
            }
            // Set spliceidx depending on whether we have Splices to factor.
            if splices.empty() || *round == 3 {
                *spliceidx.m() = splices.size() as i32;
            } else {
                *spliceidx.m() = 0;
            }
        }
    }
}

impl FactorAlternationImpl {
    pub unsafe fn round1(
        sub: Ptr<Ptr<Regexp>>,
        nsub: i32,
        flags: ParseFlags,
        splices: Ptr<vector<Splice, allocator<Splice>>>,
    ) {
        // Round 1: Factor out common literal prefixes.
        let mut start: i32 = 0;
        let mut rune: Ptr<i32> = Ptr::null();
        let mut nrune: i32 = 0;
        let mut runeflags = Regexp::NO_PARSE_FLAGS;
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // begin with rune[0:nrune].
                let mut rune_i: Ptr<i32> = Ptr::null();
                let mut nrune_i: i32 = 0;
                let mut runeflags_i = Regexp::NO_PARSE_FLAGS;
                if i < nsub {
                    rune_i = Regexp::leading_string(*sub.offset(i as isize), nrune_i.p(), runeflags_i.p());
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
                    splices.emplace_back_with_3_args(prefix, sub.offset(start as isize), i.wrapping_sub(start));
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

    pub unsafe fn round2(
        sub: Ptr<Ptr<Regexp>>,
        nsub: i32,
        flags: ParseFlags,
        splices: Ptr<vector<Splice, allocator<Splice>>>,
    ) {
        // Round 2: Factor out common simple prefixes,
        // just the first piece of each concatenation.
        // This will be good enough a lot of the time.
        //
        // Complex subexpressions (e.g. involving quantifiers)
        // are not safe to factor because that collapses their
        // distinct paths through the automaton, which affects
        // correctness in some cases.
        let mut start: i32 = 0;
        let mut first: Ptr<Regexp> = Ptr::null();
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // begin with first.
                let mut first_i: Ptr<Regexp> = Ptr::null();
                if i < nsub {
                    first_i = Regexp::leading_regexp(*sub.offset(i as isize));
                    // first must be an empty-width op
                    // OR a char class, any char or any byte
                    // OR a fixed repeat of a literal, char class, any char or any byte.
                    if !first.is_null()
                        && (first.op() == REGEXP_BEGIN_LINE
                            || first.op() == REGEXP_END_LINE
                            || first.op() == REGEXP_WORD_BOUNDARY
                            || first.op() == REGEXP_NO_WORD_BOUNDARY
                            || first.op() == REGEXP_BEGIN_TEXT
                            || first.op() == REGEXP_END_TEXT
                            || first.op() == REGEXP_CHAR_CLASS
                            || first.op() == REGEXP_ANY_CHAR
                            || first.op() == REGEXP_ANY_BYTE
                            || (first.op() == REGEXP_REPEAT
                                && first.min() == first.max()
                                && ((*(*first).sub().add(0)).op() == REGEXP_LITERAL
                                    || (*(*first).sub().add(0)).op() == REGEXP_CHAR_CLASS
                                    || (*(*first).sub().add(0)).op() == REGEXP_ANY_CHAR
                                    || (*(*first).sub().add(0)).op() == REGEXP_ANY_BYTE)))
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
                    let prefix = first.incref();
                    for j in start..i {
                        *sub.offset(j as isize).m() = Regexp::remove_leading_regexp(*sub.offset(j as isize));
                    }
                    splices.emplace_back_with_3_args(prefix, sub.offset(start as isize), i.wrapping_sub(start));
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

    pub unsafe fn round3(
        sub: Ptr<Ptr<Regexp>>,
        nsub: i32,
        flags: ParseFlags,
        splices: Ptr<vector<Splice, allocator<Splice>>>,
    ) {
        // Round 3: Merge runs of literals and/or character classes.
        let mut start: i32 = 0;
        let mut first: Ptr<Regexp> = Ptr::null();
        let mut i: i32 = 0;
        while i <= nsub {
            'next: {
                // Invariant: sub[start:i] consists of regexps that all
                // are either literals (i.e. runes) or character classes.
                let mut first_i: Ptr<Regexp> = Ptr::null();
                if i < nsub {
                    first_i = *sub.offset(i as isize);
                    if !first.is_null()
                        && (first.op() == REGEXP_LITERAL || first.op() == REGEXP_CHAR_CLASS)
                        && (first_i.op() == REGEXP_LITERAL || first_i.op() == REGEXP_CHAR_CLASS)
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
                        if re.op() == REGEXP_CHAR_CLASS {
                            let cc = re.cc();
                            let mut it = cc.begin();
                            while it != cc.end() {
                                ccb.add_range_flags(it.lo, it.hi, re.parse_flags());
                                it = it.add(1);
                            }
                        } else if re.op() == REGEXP_LITERAL {
                            if bitand(re.parse_flags(), Regexp::FOLD_CASE) != 0 {
                                // add_folded_range() can terminate prematurely if the character class
                                // already contains the rune. For example, if it contains 'a' and we
                                // want to add folded 'a', it sees 'a' and stops without adding 'A'.
                                // To avoid that, we use an empty character class and then merge it.
                                rt::object!(tmp = CharClassBuilder::construct());
                                tmp.add_range_flags(re.rune(), re.rune(), re.parse_flags());
                                ccb.add_char_class(tmp);
                            } else {
                                ccb.add_range_flags(re.rune(), re.rune(), re.parse_flags());
                            }
                        } else {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                                1216,
                                LOG_DEBUG_FATAL,
                            );
                            rt::temp!(t_2, string);
                            rt::zeroed!(Voidify).and(Ptr::new(shl(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<21>(Ptr::new(rt::literal(b"RE2: unexpected op: \0")))
                                    .shl_value_2(Ptr::to(&mut re.op()))
                                    .shl_i8::<2>(Ptr::new(rt::literal(b" \0")))
                                    .raw(),
                                ({
                                    re.to_string(t_2.p());
                                    t_2.live()
                                })
                                .raw(),
                            )));
                        }
                        re.decref();
                    }
                    let re = Regexp::new_char_class(ccb.get_char_class(), bitand(flags, bitnot(Regexp::FOLD_CASE)));
                    splices.emplace_back_with_3_args(re, sub.offset(start as isize), i.wrapping_sub(start));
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
    pub unsafe fn do_collapse(&self, op: RegexpOp) {
        // Scan backward to marker, counting children of composite.
        let mut n: i32 = 0;
        let mut next: Ptr<Regexp> = Ptr::null();
        let mut sub = self.stacktop;
        while !sub.is_null() && !self.is_marker(sub.op()) {
            next = sub.down;
            if sub.op as i32 == op as i32 {
                n = n.wrapping_add(sub.nsub as i32);
            } else {
                n = n.wrapping_add(1);
            }
            sub = next;
        }
        // If there's just one child, leave it alone.
        // (Concat of one thing is that one thing; alternate of one thing is same.)
        if !self.stacktop.is_null() && self.stacktop.down == next {
            return;
        }
        // Construct op (alternation or concatenation), flattening op of op.
        rt::scoped!(PODArray<Ptr<Regexp>>, subs = PODArray::<Ptr<Regexp>>::with_len(n));
        next = Ptr::null();
        let mut i = n;
        sub = self.stacktop;
        while !sub.is_null() && !self.is_marker(sub.op()) {
            next = sub.down;
            if sub.op as i32 == op as i32 {
                let sub_subs = (*sub).sub();
                let mut k = sub.nsub as i32 - 1;
                while k >= 0 {
                    *subs
                        .index({
                            i = i.wrapping_sub(1);
                            i
                        })
                        .m() = (*sub_subs.offset(k as isize)).incref();
                    k -= 1;
                }
                sub.decref();
            } else {
                *subs
                    .index({
                        i = i.wrapping_sub(1);
                        i
                    })
                    .m() = self.finish_regexp(sub);
            }
            sub = next;
        }
        let re = Regexp::concat_or_alternate(op, subs.data(), n, self.flags, true);
        re.m().simple = re.compute_simple() as u8;
        re.m().down = next;
        self.m().stacktop = re;
    }

    /// Finishes the current concatenation,
    /// collapsing it into a single regexp on the stack.
    pub unsafe fn do_concatenation(&self) {
        let r1 = self.stacktop;
        if r1.is_null() || self.is_marker(r1.op()) {
            // empty concatenation is special case
            let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            re.construct(REGEXP_EMPTY_MATCH, self.flags);
            self.push_regexp(re);
        }
        self.do_collapse(REGEXP_CONCAT);
    }

    /// Finishes the current alternation,
    /// collapsing it to a single regexp on the stack.
    pub unsafe fn do_alternation(&self) {
        self.do_vertical_bar();
        // Now stack top is VERTICAL_BAR.
        let r1 = self.stacktop;
        self.m().stacktop = r1.down;
        r1.decref();
        self.do_collapse(REGEXP_ALTERNATE);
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
    pub unsafe fn maybe_concat_string(&self, r: i32, flags: ParseFlags) -> bool {
        let mut re2 = Ptr::<Regexp>::null();
        let re1 = self.stacktop;
        if re1.is_null()
            || ({
                re2 = re1.down;
                re2
            })
            .is_null()
        {
            return false;
        }
        if re1.op as i32 != REGEXP_LITERAL as i32 && re1.op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        if re2.op as i32 != REGEXP_LITERAL as i32 && re2.op as i32 != REGEXP_LITERAL_STRING as i32 {
            return false;
        }
        if (re1.parse_flags as i32 & Regexp::FOLD_CASE as i32) != (re2.parse_flags as i32 & Regexp::FOLD_CASE as i32) {
            return false;
        }
        if re2.op as i32 == REGEXP_LITERAL as i32 {
            // convert into string
            let rune = *re2.rune_value();
            re2.m().op = REGEXP_LITERAL_STRING as u8;
            *re2.nrunes_value().m() = 0;
            *re2.runes_value().m() = Ptr::null();
            re2.add_rune_to_string(rune);
        }
        // push re1 into re2.
        if re1.op as i32 == REGEXP_LITERAL as i32 {
            re2.add_rune_to_string(*re1.rune_value());
        } else {
            let mut i: i32 = 0;
            while i < *re1.nrunes_value() {
                re2.add_rune_to_string(*(*re1.runes_value()).offset(i as isize));
                i += 1;
            }
            *re1.nrunes_value().m() = 0;
            let p = *re1.runes_value();
            if !p.is_null() {
                rt::operator_delete_array(p.cast::<rt::c_void>());
            }
            *re1.runes_value().m() = Ptr::null();
        }
        // reuse re1 if possible
        if r >= 0 {
            re1.m().op = REGEXP_LITERAL as u8;
            *re1.rune_value().m() = r;
            re1.m().parse_flags = flags as u16;
            return true;
        }
        self.m().stacktop = re2;
        re1.decref();
        false
    }
}

// Lexing routines.

/// Parses a decimal integer, storing it in *np.
/// Sets *s to span the remainder of the string.
pub unsafe fn parse_integer(s: Ptr<string_view>, np: Ptr<i32>) -> bool {
    if s.empty() || !ascii_isdigit(*s.index(0) as u8 & 0xFF) {
        return false;
    }
    // Disallow leading zeros.
    if s.size() >= 2 && *s.index(0) as u8 == b'0' && ascii_isdigit(*s.index(1) as u8 & 0xFF) {
        return false;
    }
    let mut n: i32 = 0;
    let mut c: i32 = 0;
    while !s.empty()
        && ascii_isdigit({
            c = *s.index(0) as i32 & 0xFF;
            c
        } as u8)
    {
        // Avoid overflow.
        if n >= 100000000 {
            return false;
        }
        n = n.wrapping_mul(10).wrapping_add(c).wrapping_sub(b'0' as i32);
        s.remove_prefix(1); // digit
    }
    *np.m() = n;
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
pub unsafe fn maybe_parse_repetition(sp: Ptr<string_view>, lo: Ptr<i32>, hi: Ptr<i32>) -> bool {
    let mut s = *sp;
    if s.empty() || *s.index(0) as u8 != b'{' {
        return false;
    }
    s.remove_prefix(1); // '{'
    if !parse_integer(s.p(), lo) {
        return false;
    }
    if s.empty() {
        return false;
    }
    if *s.index(0) as u8 == b',' {
        s.remove_prefix(1); // ','
        if s.empty() {
            return false;
        }
        if *s.index(0) as u8 == b'}' {
            // {2,} means at least 2
            *hi.m() = -1;
        } else {
            // {2,4} means 2, 3, or 4.
            if !parse_integer(s.p(), hi) {
                return false;
            }
        }
    } else {
        // {2} means exactly two
        *hi.m() = *lo;
    }
    if s.empty() || *s.index(0) as u8 != b'}' {
        return false;
    }
    s.remove_prefix(1); // '}'
    *sp.m() = s;
    true
}

/// Removes the next Rune from the string_view and stores it in *r.
/// Returns number of bytes removed from sp.
/// Behaves as though there is a terminating NUL at the end of sp.
/// Argument order is backwards from usual Google style
/// but consistent with chartorune.
pub unsafe fn string_view_to_rune(r: Ptr<i32>, sp: Ptr<string_view>, status: Ptr<RegexpStatus>) -> i32 {
    // fullrune() takes int, not size_t. However, it just looks
    // at the leading byte and treats any length >= 4 the same.
    if fullrune(sp.data(), sp.size().min(4) as i32) != 0 {
        let mut n = chartorune(r, sp.data());
        // Some copies of chartorune have a bug that accepts
        // encodings of values in (10FFFF, 1FFFFF] as valid.
        // Those values break the character class algorithm,
        // which assumes Runemax is the largest rune.
        if *r > RUNEMAX as i32 {
            n = 1;
            *r.m() = RUNEERROR as i32;
        }
        if !(n == 1 && *r == RUNEERROR as i32) {
            // no decoding error
            sp.remove_prefix(n as usize);
            return n;
        }
    }
    if !status.is_null() {
        status.set_code(RegexpStatusCode::RegexpBadUTF8);
        status.set_error_arg(string_view::new());
    }
    -1
}

/// Returns whether name is valid UTF-8.
/// If not, sets status to RegexpBadUTF8.
pub unsafe fn is_valid_utf8(s: string_view, status: Ptr<RegexpStatus>) -> bool {
    let mut t = s;
    let mut r: i32 = 0;
    while !t.empty() {
        if string_view_to_rune(r.p(), t.p(), status) < 0 {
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
            t.p().raw(),
            c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
            1478,
            LOG_DEBUG_FATAL,
        );
        rt::zeroed!(Voidify)
            .and(t.live().internal_stream().shl_i8::<15>(Ptr::new(rt::literal(b"Bad hex digit \0"))).shl_i32(c));
    }
    0
}

/// Parse an escape sequence (e.g., \n, \{).
/// Sets *s to span the remainder of the string.
/// Sets *rp to the named character.
pub unsafe fn parse_escape(s: Ptr<string_view>, rp: Ptr<i32>, status: Ptr<RegexpStatus>, rune_max: i32) -> bool {
    let begin = s.data();
    if s.empty() || *s.index(0) != 92 {
        // Should not happen - caller always checks.
        status.set_code(RegexpStatusCode::RegexpInternalError);
        status.set_error_arg(string_view::new());
        return false;
    }
    if s.size() == 1 {
        status.set_code(RegexpStatusCode::RegexpTrailingBackslash);
        status.set_error_arg(string_view::new());
        return false;
    }
    let mut c: i32 = 0;
    let mut c1: i32 = 0;
    s.remove_prefix(1); // backslash
    if string_view_to_rune(c.p(), s, status) < 0 {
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
                    if s.empty() || *s.index(0) < b'0' as i8 || *s.index(0) > b'7' as i8 {
                        break 'bad_escape;
                    }
                }
                // consume up to three octal digits; already have one.
                code = c.wrapping_sub(b'0' as i32);
                if !s.empty() && b'0' as i32 <= {
                    c = *s.index(0) as i32;
                    c
                } && c <= b'7' as i32 {
                    code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                    s.remove_prefix(1);  // digit
                    if !s.empty() {
                        c = *s.index(0) as i32;
                        if b'0' as i32 <= c && c <= b'7' as i32 {
                            code = code.wrapping_mul(8).wrapping_add(c).wrapping_sub(b'0' as i32);
                            s.remove_prefix(1);  // digit
                        }
                    }
                }
                if code > rune_max {
                    break 'bad_escape;
                }
                *rp.m() = code;
                return true;
            }
            // Hexadecimal escapes
            120 /* 'x' */ => {
                if s.empty() {
                    break 'bad_escape;
                }
                if string_view_to_rune(c.p(), s, status) < 0 {
                    return false;
                }
                if c == b'{' as i32 {
                    // Any number of digits in braces.
                    // Update n as we consume the string, so that
                    // the whole thing gets shown in the error message.
                    // Perl accepts any text at all; it ignores all text
                    // after the first non-hex digit.  We require only hex digits,
                    // and at least one.
                    if string_view_to_rune(c.p(), s, status) < 0 {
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
                        if s.empty() {
                            break 'bad_escape;
                        }
                        if string_view_to_rune(c.p(), s, status) < 0 {
                            return false;
                        }
                    }
                    if c != b'}' as i32 || nhex == 0 {
                        break 'bad_escape;
                    }
                    *rp.m() = code;
                    return true;
                }
                // Easy case: two hex digits.
                if s.empty() {
                    break 'bad_escape;
                }
                if string_view_to_rune(c1.p(), s, status) < 0 {
                    return false;
                }
                if is_hex(c) == 0 || is_hex(c1) == 0 {
                    break 'bad_escape;
                }
                *rp.m() = un_hex(c).wrapping_mul(16).wrapping_add(un_hex(c1));
                return true;
            }
            // C escapes.
            110 /* 'n' */ => {
                *rp.m() = b'\n' as i32;
                return true;
            }
            114 /* 'r' */ => {
                *rp.m() = 13;
                return true;
            }
            116 /* 't' */ => {
                *rp.m() = 9;
                return true;
            }
            // Less common C escapes.
            97 /* 'a' */ => {
                *rp.m() = 7;
                return true;
            }
            102 /* 'f' */ => {
                *rp.m() = 12;
                return true;
            }
            118 /* 'v' */ => {
                *rp.m() = 11;
                return true;
            }
            _ => {
                if c < RUNESELF as i32 && !ascii_isalnum(c as u8) {
                    // Escaped non-word characters are always themselves.
                    // PCRE is not quite so rigorous: it accepts things like
                    // \q, but we don't.  We once rejected \_, but too many
                    // programs and people insist on using it, so allow \_.
                    *rp.m() = c;
                    return true;
                }
            }
        }
    }
    // Unrecognized escape sequence.
    status.set_code(RegexpStatusCode::RegexpBadEscape);
    status.set_error_arg(string_view::with_value(begin, rt::ptr_diff(s.data(), begin) as usize));
    false
}

impl CharClassBuilder {
    /// Add a range to the character class, but exclude newline if asked.
    /// Also handle case folding.
    pub unsafe fn add_range_flags(&self, lo: i32, hi: i32, parse_flags: ParseFlags) {
        // Take out \n if the flags say so.
        let cutnl = bitand(parse_flags, Regexp::CLASS_NL) == 0 || bitand(parse_flags, Regexp::NEVER_NL) != 0;
        if cutnl && lo <= b'\n' as i32 && b'\n' as i32 <= hi {
            if lo < b'\n' as i32 {
                self.add_range_flags(lo, b'\n' as i32 - 1, parse_flags);
            }
            if hi > b'\n' as i32 {
                self.add_range_flags(b'\n' as i32 + 1, hi, parse_flags);
            }
            return;
        }
        // If folding case, add fold-equivalent characters too.
        if bitand(parse_flags, Regexp::FOLD_CASE) != 0 {
            if bitand(parse_flags, Regexp::LATIN1) != 0 {
                add_folded_range_latin1(self.p(), lo, hi);
            } else {
                add_folded_range(self.p(), lo, hi, 0);
            }
        } else {
            self.add_range(lo, hi);
        }
    }
}

/// Look for a group with the given name.
pub unsafe fn lookup_group(name: string_view, groups: Ptr<UGroup>, ngroups: i32) -> Ptr<UGroup> {
    // Simple name lookup.
    for i in 0..ngroups {
        if eq(string_view::from_value(groups.offset(i as isize).name), name) {
            return groups.offset(i as isize);
        }
    }
    Ptr::null()
}

/// Look for a POSIX group with the given name (e.g., "[:^alpha:]")
pub unsafe fn lookup_posix_group(name: string_view) -> Ptr<UGroup> {
    lookup_group(name, POSIX_GROUPS.p().cast(), *NUM_POSIX_GROUPS.p())
}

pub unsafe fn lookup_perl_group(name: string_view) -> Ptr<UGroup> {
    lookup_group(name, PERL_GROUPS.p().cast(), *NUM_PERL_GROUPS.p())
}

/// Fake UGroup containing all Runes
pub static ANY16: rt::Global<[URange16; 1]> = rt::Global::new([URange16 { lo: 0, hi: 65535 }]);

pub static ANY32: rt::Global<[URange32; 1]> = rt::Global::new([URange32 { lo: 65536, hi: RUNEMAX as i32 }]);

pub static ANYGROUP: rt::Global<UGroup> = rt::Global::new(UGroup {
    name: Ptr::new(c"Any".as_ptr()),
    sign: 1,
    r16: ANY16.p().cast(),
    nr16: 1,
    r32: ANY32.p().cast(),
    nr32: 1,
});

/// Look for a Unicode group with the given name (e.g., "Han")
pub unsafe fn lookup_unicode_group(name: string_view) -> Ptr<UGroup> {
    // Special case: "Any" means any.
    if eq(name, string_view::of(c"Any")) {
        return ANYGROUP.p();
    }
    lookup_group(name, UNICODE_GROUPS.p().cast(), *NUM_UNICODE_GROUPS.p())
}

/// Add a UGroup or its negation to the character class.
pub unsafe fn add_u_group(cc: Ptr<CharClassBuilder>, g: Ptr<UGroup>, sign: i32, parse_flags: ParseFlags) {
    if sign == 1 {
        let mut i: i32 = 0;
        while i < g.nr16 {
            cc.add_range_flags(g.r16.offset(i as isize).lo as i32, g.r16.offset(i as isize).hi as i32, parse_flags);
            i += 1;
        }
        let mut i: i32 = 0;
        while i < g.nr32 {
            cc.add_range_flags(g.r32.offset(i as isize).lo, g.r32.offset(i as isize).hi, parse_flags);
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
                ccb1.add_range(b'\n' as i32, b'\n' as i32);
            }
            ccb1.negate();
            cc.add_char_class(ccb1);
            return;
        }
        let mut next: i32 = 0;
        let mut i: i32 = 0;
        while i < g.nr16 {
            if next < g.r16.offset(i as isize).lo as i32 {
                cc.add_range_flags(next, g.r16.offset(i as isize).lo as i32 - 1, parse_flags);
            }
            next = g.r16.offset(i as isize).hi as i32 + 1;
            i += 1;
        }
        let mut i: i32 = 0;
        while i < g.nr32 {
            if next < g.r32.offset(i as isize).lo {
                cc.add_range_flags(next, g.r32.offset(i as isize).lo.wrapping_sub(1), parse_flags);
            }
            next = g.r32.offset(i as isize).hi.wrapping_add(1);
            i += 1;
        }
        if next <= RUNEMAX as i32 {
            cc.add_range_flags(next, RUNEMAX as i32, parse_flags);
        }
    }
}

/// Maybe parse a Perl character class escape sequence.
/// Only recognizes the Perl character classes (\d \s \w \D \S \W),
/// not the Perl empty-string classes (\b \B \A \Z \z).
/// On success, sets *s to span the remainder of the string
/// and returns the corresponding UGroup.
/// The string_view must *NOT* be edited unless the call succeeds.
pub unsafe fn maybe_parse_perl_cc_escape(s: Ptr<string_view>, parse_flags: ParseFlags) -> Ptr<UGroup> {
    if bitand(parse_flags, Regexp::PERL_CLASSES) == 0 {
        return Ptr::null();
    }
    if s.size() < 2 || *s.index(0) != 92 {
        return Ptr::null();
    }
    // Could use string_view_to_rune, but there aren't
    // any non-ASCII Perl group names.
    let name = string_view::with_value(s.data(), 2);
    let g = lookup_perl_group(name);
    if g.is_null() {
        return Ptr::null();
    }
    s.remove_prefix(name.size());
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
    s: Ptr<string_view>,
    parse_flags: ParseFlags,
    cc: Ptr<CharClassBuilder>,
    status: Ptr<RegexpStatus>,
) -> ParseStatus {
    // Decide whether to parse.
    if bitand(parse_flags, Regexp::UNICODE_GROUPS) == 0 {
        return ParseStatus::ParseNothing;
    }
    if s.size() < 2 || *s.index(0) != 92 {
        return ParseStatus::ParseNothing;
    }
    let mut c = *s.index(1) as i32;
    if c != b'p' as i32 && c != b'P' as i32 {
        return ParseStatus::ParseNothing;
    }
    // Committed to parse.  Results:
    let mut sign: i32 = 1; // -1 = negated char class
    if c == b'P' as i32 {
        sign = sign.wrapping_neg();
    }
    let mut seq = *s; // \p{Han} or \pL
    s.remove_prefix(2); // '\\', 'p'
    if string_view_to_rune(c.p(), s, status) == 0 {
        return ParseStatus::ParseError;
    }
    let name: string_view; // Han or L
    if c != b'{' as i32 {
        // Name is the bit of string we just skipped over for c.
        let p = seq.data().add(2);
        name = string_view::with_value(p, rt::ptr_diff(s.data(), p) as usize);
    } else {
        // Name is in braces. Look for closing }
        let end = s.find_i8(b'}' as i8, 0);
        if end == usize::MAX {
            if !is_valid_utf8(seq, status) {
                return ParseStatus::ParseError;
            }
            status.set_code(RegexpStatusCode::RegexpBadCharRange);
            status.set_error_arg(seq);
            return ParseStatus::ParseError;
        }
        name = string_view::with_value(s.data(), end);
        s.remove_prefix(end.wrapping_add(1)); // with '}'
        if !is_valid_utf8(name, status) {
            return ParseStatus::ParseError;
        }
    }
    // Chop seq where s now begins.
    seq = string_view::with_value(seq.data(), rt::ptr_diff(s.data(), seq.data()) as usize);
    if !name.empty() && *name.index(0) as u8 == b'^' {
        sign = sign.wrapping_neg();
        name.remove_prefix(1); // '^'
    }
    // Look up the group in the RE2 Unicode data.
    let g = lookup_unicode_group(name);
    if g.is_null() {
        status.set_code(RegexpStatusCode::RegexpBadCharRange);
        status.set_error_arg(seq);
        return ParseStatus::ParseError;
    }
    add_u_group(cc, g, sign, parse_flags);
    ParseStatus::ParseOk
}

/// Parses a character class name like [:alnum:].
/// Sets *s to span the remainder of the string.
/// Adds the ranges corresponding to the class to ranges.
pub unsafe fn parse_cc_name(
    s: Ptr<string_view>,
    parse_flags: ParseFlags,
    cc: Ptr<CharClassBuilder>,
    status: Ptr<RegexpStatus>,
) -> ParseStatus {
    // Check begins with [:
    let p = s.data();
    let ep = s.data().add(s.size());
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
    let name = string_view::with_value(p, rt::ptr_diff(q, p) as usize);
    let g = lookup_posix_group(name);
    if g.is_null() {
        status.set_code(RegexpStatusCode::RegexpBadCharRange);
        status.set_error_arg(name);
        return ParseStatus::ParseError;
    }
    s.remove_prefix(name.size());
    add_u_group(cc, g, g.sign, parse_flags);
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
        &self,
        s: Ptr<string_view>,
        rp: Ptr<i32>,
        whole_class: string_view,
        status: Ptr<RegexpStatus>,
    ) -> bool {
        if s.empty() {
            status.set_code(RegexpStatusCode::RegexpMissingBracket);
            status.set_error_arg(whole_class);
            return false;
        }
        // Allow regular escape sequences even though
        // many need not be escaped in this context.
        if *s.index(0) == 92 {
            return parse_escape(s, rp, status, self.rune_max);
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
        &self,
        s: Ptr<string_view>,
        rr: Ptr<RuneRange>,
        whole_class: string_view,
        status: Ptr<RegexpStatus>,
    ) -> bool {
        let os = *s;
        if !self.parse_cc_character(s, rr.lo.p(), whole_class, status) {
            return false;
        }
        // [a-] means (a|-), so check for final ].
        if s.size() >= 2 && *s.index(0) as u8 == b'-' && *s.index(1) as u8 != b']' {
            s.remove_prefix(1); // '-'
            if !self.parse_cc_character(s, rr.hi.p(), whole_class, status) {
                return false;
            }
            if rr.hi < rr.lo {
                status.set_code(RegexpStatusCode::RegexpBadCharRange);
                status.set_error_arg(string_view::with_value(os.data(), rt::ptr_diff(s.data(), os.data()) as usize));
                return false;
            }
        } else {
            rr.m().hi = rr.lo;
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
        &self,
        s: Ptr<string_view>,
        out_re: Ptr<Ptr<Regexp>>,
        status: Ptr<RegexpStatus>,
    ) -> bool {
        let whole_class = *s;
        if s.empty() || *s.index(0) as u8 != b'[' {
            // Caller checked this.
            status.set_code(RegexpStatusCode::RegexpInternalError);
            status.set_error_arg(string_view::new());
            return false;
        }
        let mut negated = false;
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(REGEXP_CHAR_CLASS, bitand(self.flags, bitnot(Regexp::FOLD_CASE)));
        let p_2 = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
        p_2.construct();
        re.m().ccb = p_2;
        s.remove_prefix(1); // '['
        if !s.empty() && *s.index(0) as u8 == b'^' {
            s.remove_prefix(1); // '^'
            negated = true;
            if bitand(self.flags, Regexp::CLASS_NL) == 0 || bitand(self.flags, Regexp::NEVER_NL) != 0 {
                // If NL can't match implicitly, then pretend
                // negated classes include a leading \n.
                re.ccb.add_range(b'\n' as i32, b'\n' as i32);
            }
        }
        let mut first = true; // ] is okay as first char in class
        while !s.empty() && (*s.index(0) as u8 != b']' || first) {
            // - is only okay unescaped as first or last in class.
            // Except that Perl allows - anywhere.
            if *s.index(0) as u8 == b'-'
                && !first
                && bitand(self.flags, Regexp::PERL_X) == 0
                && (s.size() == 1 || *s.index(1) as u8 != b']')
            {
                let mut t = *s;
                t.remove_prefix(1); // '-'
                let mut r: i32 = 0;
                let n = string_view_to_rune(r.p(), t.p(), status);
                if n < 0 {
                    re.decref();
                    return false;
                }
                status.set_code(RegexpStatusCode::RegexpBadCharRange);
                status.set_error_arg(string_view::with_value(s.data(), 1i32.wrapping_add(n) as usize));
                re.decref();
                return false;
            }
            first = false;
            // Look for [:alnum:] etc.
            if s.size() > 2 && *s.index(0) as u8 == b'[' && *s.index(1) as u8 == b':' {
                match parse_cc_name(s, self.flags, re.ccb, status) {
                    ParseStatus::ParseOk => continue,
                    ParseStatus::ParseError => {
                        re.decref();
                        return false;
                    }
                    ParseStatus::ParseNothing => {}
                }
            }
            // Look for Unicode character group like \p{Han}
            if s.size() > 2 && *s.index(0) == 92 && (*s.index(1) as u8 == b'p' || *s.index(1) as u8 == b'P') {
                match parse_unicode_group(s, self.flags, re.ccb, status) {
                    ParseStatus::ParseOk => continue,
                    ParseStatus::ParseError => {
                        re.decref();
                        return false;
                    }
                    ParseStatus::ParseNothing => {}
                }
            }
            // Look for Perl character class symbols (extension).
            let g = maybe_parse_perl_cc_escape(s, self.flags);
            if !g.is_null() {
                add_u_group(re.ccb, g, g.sign, self.flags);
                continue;
            }
            // Otherwise assume single character or simple range.
            let mut rr = RuneRange::new();
            if !self.parse_cc_range(s, rr.p(), whole_class, status) {
                re.decref();
                return false;
            }
            // add_range_flags is usually called in response to a class like
            // \p{Foo} or [[:foo:]]; for those, it filters \n out unless
            // Regexp::CLASS_NL is set.  In an explicit range or singleton
            // like we just parsed, we do not filter \n out, so set ClassNL
            // in the flags.
            re.ccb.add_range_flags(rr.lo, rr.hi, bitor(self.flags, Regexp::CLASS_NL));
        }
        if s.empty() {
            status.set_code(RegexpStatusCode::RegexpMissingBracket);
            status.set_error_arg(whole_class);
            re.decref();
            return false;
        }
        s.remove_prefix(1); // ']'
        if negated {
            re.ccb.negate();
        }
        *out_re.m() = re;
        true
    }
}

/// Returns whether name is a valid capture name.
pub unsafe fn is_valid_capture_name(name: string_view) -> bool {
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
        *IS_VALID_CAPTURE_NAME_CC.start().m() = {
            rt::object!(ccb = CharClassBuilder::construct());
            {
                rt::local!(t, [Ptr<i8>; 10]);
                *t.cast::<Ptr<i8>>().m() = c"Lu".p();
                *t.cast::<Ptr<i8>>().add(1).m() = c"Ll".p();
                *t.cast::<Ptr<i8>>().add(2).m() = c"Lt".p();
                *t.cast::<Ptr<i8>>().add(3).m() = c"Lm".p();
                *t.cast::<Ptr<i8>>().add(4).m() = c"Lo".p();
                *t.cast::<Ptr<i8>>().add(5).m() = c"Nl".p();
                *t.cast::<Ptr<i8>>().add(6).m() = c"Mn".p();
                *t.cast::<Ptr<i8>>().add(7).m() = c"Mc".p();
                *t.cast::<Ptr<i8>>().add(8).m() = c"Nd".p();
                *t.cast::<Ptr<i8>>().add(9).m() = c"Pc".p();
                let range = initializer_list::<Ptr<i8>>::of(t.raw());
                for at_1 in rt::each(range.begin(), range.end()) {
                    let group = string_view::from_value(*at_1);
                    add_u_group(
                        ccb,
                        lookup_group(group, UNICODE_GROUPS.p().cast(), *NUM_UNICODE_GROUPS.p()),
                        1,
                        Regexp::NO_PARSE_FLAGS,
                    );
                }
            }
            ccb.get_char_class()
        };
        IS_VALID_CAPTURE_NAME_CC_GUARD.end();
    }
    let mut t = name;
    let mut r: i32 = 0;
    while !t.empty() {
        if string_view_to_rune(r.p(), t.p(), Ptr::null()) < 0 {
            return false;
        }
        if (*IS_VALID_CAPTURE_NAME_CC.p()).contains(r) {
            continue;
        }
        return false;
    }
    true
}

/// Historically, we effectively used [0-9A-Za-z_]+ to validate; that
/// followed Python 2 except for not restricting the first character.
/// As of Python 3, Unicode characters beyond ASCII are also allowed;
/// accordingly, we permit the Lu, Ll, Lt, Lm, Lo, Nl, Mn, Mc, Nd and
/// Pc categories, but again without restricting the first character.
/// Also, Unicode normalization (e.g. NFKC) isn't performed: Python 3
/// performs it for identifiers, but seemingly not for capture names;
/// if they start doing that for capture names, we won't follow suit.
pub static IS_VALID_CAPTURE_NAME_CC: rt::Late<Ptr<CharClass>> = rt::Late::zeroed();

pub static IS_VALID_CAPTURE_NAME_CC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ParseState {
    /// Parse a Perl flag set or non-capturing group from s.
    /// Parses a Perl flag setting or non-capturing group or both,
    /// like (?i) or (?: or (?i:.  Removes from s, updates parse state.
    /// The caller must check that s begins with "(?".
    /// Returns true on success.  If the Perl flag is not
    /// well-formed or not supported, sets status and returns false.
    pub unsafe fn parse_perl_flags(&self, s: Ptr<string_view>) -> bool {
        let mut t = *s;
        // Caller is supposed to check this.
        if bitand(self.flags, Regexp::PERL_X) == 0
            || t.size() < 2
            || *t.index(0) as u8 != b'('
            || *t.index(1) as u8 != b'?'
        {
            self.status.set_code(RegexpStatusCode::RegexpInternalError);
            {
                rt::temp!(t_2, LogMessage);
                construct_with_file_and_severity(
                    t_2.p().raw(),
                    c"../../third_party/re2/src/re2/parse.cc".as_ptr(),
                    2098,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t_2.live()
                        .internal_stream()
                        .shl_i8::<39>(Ptr::new(rt::literal(b"Bad call to ParseState::ParsePerlFlags\0"))),
                );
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
            self.status.set_code(RegexpStatusCode::RegexpBadPerlOp);
            self.status.set_error_arg(string_view::with_value(
                t.data(),
                if *t.index(2) as u8 == b'<' { 4i32 } else { 3i32 } as usize,
            ));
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
                if !is_valid_utf8(t, self.status) {
                    return false;
                }
                self.status.set_code(RegexpStatusCode::RegexpBadNamedCapture);
                self.status.set_error_arg(t);
                return false;
            }
            let capture = string_view::with_value(t.data(), end.wrapping_add(1));
            let name = string_view::with_value(t.data().add(begin), end.wrapping_sub(begin));
            if !is_valid_utf8(name, self.status) {
                return false;
            }
            if !is_valid_capture_name(name) {
                self.status.set_code(RegexpStatusCode::RegexpBadNamedCapture);
                self.status.set_error_arg(capture);
                return false;
            }
            if !self.do_left_paren(name) {
                // do_left_paren's failure set status.
                return false;
            }
            s.remove_prefix(capture.size());
            return true;
        }
        t.remove_prefix(2); // "(?"
        let mut negated = false;
        let mut sawflags = false;
        let mut nflags = self.flags as i32;
        let mut c: i32 = 0;
        'bad_perl_op: {
            let mut done = false;
            while !done {
                if t.empty() {
                    break 'bad_perl_op;
                }
                if string_view_to_rune(c.p(), t.p(), self.status) < 0 {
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
                    // opposite of our OneLine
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
                        if !self.do_left_paren_no_capture() {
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
            self.m().flags = nflags as ParseFlags;
            *s.m() = t;
            return true;
        }
        self.status.set_code(RegexpStatusCode::RegexpBadPerlOp);
        self.status.set_error_arg(string_view::with_value(s.data(), rt::ptr_diff(t.data(), s.data()) as usize));
        false
    }
}

/// Converts latin1 (assumed to be encoded as Latin1 bytes)
/// into UTF8 encoding in string.
/// Can't use EncodingUtils::EncodeLatin1AsUTF8 because it is
/// deprecated and because it rejects code points 0x80-0x9F.
pub unsafe fn convert_latin1_to_utf8(latin1: string_view, utf: Ptr<string>) {
    let mut buf = rt::room!([i8; UT_FMAX as usize]);
    utf.clear();
    for i in 0..latin1.size() {
        let mut r = *latin1.index(i) as i32 & 0xFF;
        let n = runetochar(buf.p().cast(), r.p());
        utf.append_with_n(buf.p().cast(), n as usize);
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
    pub unsafe fn parse(s: string_view, global_flags: ParseFlags, mut status: Ptr<RegexpStatus>) -> Ptr<Self> {
        let mut jump: i32 = 0;
        // Make status non-NULL (easier on everyone else).
        rt::scoped!(RegexpStatus, xstatus = RegexpStatus::new());
        if status.is_null() {
            status = xstatus.p();
        }
        rt::object!(ps = ParseState::construct(global_flags, s, status));
        let mut t = s;
        // Convert regexp to UTF-8 (easier on the rest of the parser).
        if bitand(global_flags, Self::LATIN1) != 0 {
            let tmp = rt::new_at(rt::operator_new(size_of::<string>()).cast::<string>(), string::new());
            convert_latin1_to_utf8(t, tmp);
            status.set_tmp(tmp);
            t = tmp.to_basic_string_view();
        }
        if bitand(global_flags, Self::LITERAL) != 0 {
            // Special parse loop for literal string.
            while !t.empty() {
                let mut r: i32 = 0;
                if string_view_to_rune(r.p(), t.p(), status) < 0 {
                    return Ptr::null();
                }
                if !ps.push_literal(r) {
                    return Ptr::null();
                }
            }
            return ps.do_finish();
        }
        let mut lastunary = string_view::new();
        while !t.empty() {
            let mut isunary = string_view::new();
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
                                                            if string_view_to_rune(r.p(), t.p(), status) < 0 {
                                                                return Ptr::null();
                                                            }
                                                            if !ps.push_literal(r) {
                                                                return Ptr::null();
                                                            }
                                                            break 'switch;
                                                        }
                                                        // "(?" introduces Perl escape.
                                                        if bitand(ps.flags(), Self::PERL_X) != 0
                                                            && (t.size() >= 2 && *t.index(1) as u8 == b'?')
                                                        {
                                                            // Flag changes and non-capturing groups.
                                                            if !ps.parse_perl_flags(t.p()) {
                                                                return Ptr::null();
                                                            }
                                                            break 'switch;
                                                        }
                                                        if bitand(ps.flags(), Self::NEVER_CAPTURE) != 0 {
                                                            if !ps.do_left_paren_no_capture() {
                                                                return Ptr::null();
                                                            }
                                                        } else if !ps.do_left_paren(string_view::new()) {
                                                            return Ptr::null();
                                                        }
                                                        t.remove_prefix(1); // '('
                                                        break 'switch;
                                                    }
                                                    if !ps.do_vertical_bar() {
                                                        return Ptr::null();
                                                    }
                                                    t.remove_prefix(1); // '|'
                                                    break 'switch;
                                                }
                                                if !ps.do_right_paren() {
                                                    return Ptr::null();
                                                }
                                                t.remove_prefix(1); // ')'
                                                break 'switch;
                                            }
                                            if !ps.push_caret() {
                                                return Ptr::null();
                                            }
                                            t.remove_prefix(1); // '^'
                                            break 'switch;
                                        }
                                        if !ps.push_dollar() {
                                            return Ptr::null();
                                        }
                                        t.remove_prefix(1); // '$'
                                        break 'switch;
                                    }
                                    if !ps.push_dot() {
                                        return Ptr::null();
                                    }
                                    t.remove_prefix(1); // '.'
                                    break 'switch;
                                }
                                // Character class.
                                let mut re = Ptr::<Self>::null();
                                if !ps.parse_char_class(t.p(), re.p(), status) {
                                    return Ptr::null();
                                }
                                if !ps.push_regexp(re) {
                                    return Ptr::null();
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
                            t.remove_prefix(1); // '*' or '+' or '?'
                            if bitand(ps.flags(), Self::PERL_X) != 0 {
                                if !t.empty() && *t.index(0) as u8 == b'?' {
                                    nongreedy = true;
                                    t.remove_prefix(1); // '?'
                                }
                                if !lastunary.empty() {
                                    // In Perl it is not allowed to stack repetition operators:
                                    //   a** is a syntax error, not a double-star.
                                    // (and a++ means something else entirely, which we don't support!)
                                    status.set_code(RegexpStatusCode::RegexpRepeatOp);
                                    status.set_error_arg(string_view::with_value(
                                        lastunary.data(),
                                        rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                    ));
                                    return Ptr::null();
                                }
                            }
                            opstr =
                                string_view::with_value(opstr.data(), rt::ptr_diff(t.data(), opstr.data()) as usize);
                            if !ps.push_repeat_op(op, opstr, nongreedy) {
                                return Ptr::null();
                            }
                            isunary = opstr;
                            break 'switch;
                        }
                        // Counted repetition.
                        let mut lo: i32 = 0;
                        let mut hi: i32 = 0;
                        let mut opstr = t;
                        if !maybe_parse_repetition(t.p(), lo.p(), hi.p()) {
                            // Treat like a literal.
                            if !ps.push_literal(b'{' as i32) {
                                return Ptr::null();
                            }
                            t.remove_prefix(1); // '{'
                            break 'switch;
                        }
                        let mut nongreedy = false;
                        if bitand(ps.flags(), Self::PERL_X) != 0 {
                            if !t.empty() && *t.index(0) as u8 == b'?' {
                                nongreedy = true;
                                t.remove_prefix(1); // '?'
                            }
                            if !lastunary.empty() {
                                // Not allowed to stack repetition operators.
                                status.set_code(RegexpStatusCode::RegexpRepeatOp);
                                status.set_error_arg(string_view::with_value(
                                    lastunary.data(),
                                    rt::ptr_diff(t.data(), lastunary.data()) as usize,
                                ));
                                return Ptr::null();
                            }
                        }
                        opstr = string_view::with_value(opstr.data(), rt::ptr_diff(t.data(), opstr.data()) as usize);
                        if !ps.push_repetition(lo, hi, opstr, nongreedy) {
                            return Ptr::null();
                        }
                        isunary = opstr;
                        break 'switch;
                    }
                    // Escaped character or Perl sequence.
                    // \b and \B: word boundary or not
                    if bitand(ps.flags(), Self::PERL_B) != 0
                        && t.size() >= 2
                        && (*t.index(1) as u8 == b'b' || *t.index(1) as u8 == b'B')
                    {
                        if !ps.push_word_boundary(*t.index(1) as u8 == b'b') {
                            return Ptr::null();
                        }
                        t.remove_prefix(2); // '\\', 'b'
                        break 'switch;
                    }
                    if bitand(ps.flags(), Self::PERL_X) != 0 && t.size() >= 2 {
                        if *t.index(1) as u8 == b'A' {
                            if !ps.push_simple_op(REGEXP_BEGIN_TEXT) {
                                return Ptr::null();
                            }
                            t.remove_prefix(2); // '\\', 'A'
                            break 'switch;
                        }
                        if *t.index(1) as u8 == b'z' {
                            if !ps.push_simple_op(REGEXP_END_TEXT) {
                                return Ptr::null();
                            }
                            t.remove_prefix(2); // '\\', 'z'
                            break 'switch;
                        }
                        // Do not recognize \Z, because this library can't
                        // implement the exact Perl/PCRE semantics.
                        // (This library treats "(?-m)$" as \z, even though
                        // in Perl and PCRE it is equivalent to \Z.)

                        if *t.index(1) as u8 == b'C' {
                            // \C: any byte [sic]
                            if !ps.push_simple_op(REGEXP_ANY_BYTE) {
                                return Ptr::null();
                            }
                            t.remove_prefix(2); // '\\', 'C'
                            break 'switch;
                        }
                        if *t.index(1) as u8 == b'Q' {
                            // \Q ... \E: the ... is always literals
                            t.remove_prefix(2); // '\\', 'Q'
                            while !t.empty() {
                                if t.size() >= 2 && *t.index(0) == 92 && *t.index(1) as u8 == b'E' {
                                    t.remove_prefix(2); // '\\', 'E'
                                    break;
                                }
                                let mut r: i32 = 0;
                                if string_view_to_rune(r.p(), t.p(), status) < 0 {
                                    return Ptr::null();
                                }
                                if !ps.push_literal(r) {
                                    return Ptr::null();
                                }
                            }
                            break 'switch;
                        }
                    }
                    if t.size() >= 2 && (*t.index(1) as u8 == b'p' || *t.index(1) as u8 == b'P') {
                        let p_2 = rt::operator_new(size_of::<Self>()).cast::<Self>();
                        p_2.construct(REGEXP_CHAR_CLASS, bitand(ps.flags(), bitnot(Self::FOLD_CASE)));
                        let mut re = p_2;
                        let p_3 = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
                        p_3.construct();
                        re.m().ccb = p_3;
                        match parse_unicode_group(t.p(), ps.flags(), re.ccb, status) {
                            ParseStatus::ParseOk => {
                                if !ps.push_regexp(re) {
                                    return Ptr::null();
                                }
                                break 'break2;
                            }
                            ParseStatus::ParseError => {
                                re.decref();
                                return Ptr::null();
                            }
                            ParseStatus::ParseNothing => {
                                re.decref();
                            }
                        }
                    }
                    let g = maybe_parse_perl_cc_escape(t.p(), ps.flags());
                    if !g.is_null() {
                        let p_2 = rt::operator_new(size_of::<Self>()).cast::<Self>();
                        p_2.construct(REGEXP_CHAR_CLASS, bitand(ps.flags(), bitnot(Self::FOLD_CASE)));
                        let mut re = p_2;
                        let p_3 = rt::operator_new(size_of::<CharClassBuilder>()).cast::<CharClassBuilder>();
                        p_3.construct();
                        re.m().ccb = p_3;
                        add_u_group(re.ccb, g, g.sign, ps.flags());
                        if !ps.push_regexp(re) {
                            return Ptr::null();
                        }
                        break 'switch;
                    }
                    let mut r: i32 = 0;
                    if !parse_escape(t.p(), r.p(), status, ps.rune_max()) {
                        return Ptr::null();
                    }
                    if !ps.push_literal(r) {
                        return Ptr::null();
                    }
                }
            }
            lastunary = isunary;
        }
        ps.do_finish()
    }
}

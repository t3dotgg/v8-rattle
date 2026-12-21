// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter.cc, third_party/re2/src/re2/prefilter.h

use std::ptr;
use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::allocator;
use crate::lib::set::SetStringLengthThenLex;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, add, cmp, string};
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, HashStateBase, MixingHashState};
use crate::third_party::re2::src::re2::parse::{apply_fold, lookup_case_fold};
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT,
    REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT,
    REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS, REGEXP_QUEST,
    REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::unicode_casefold::{NUM_UNICODE_TOLOWER, UNICODE_TOLOWER};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{RUNESELF, UT_FMAX};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter {
    /// Kind of Prefilter.
    pub op: PrefilterOp,
    /// Sub-matches for AND or OR Prefilter.
    pub subs: Ptr<vector<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>>,
    /// Actual string to match in leaf node.
    pub atom: string,
    /// If different prefilters have the same string atom, or if they are
    /// structurally the same (e.g., OR of same atom strings) they are
    /// considered the same unique nodes. This is the id for each unique
    /// node. This field is populated with a unique id for every node,
    /// and -1 for duplicate nodes.
    pub unique_id: i32,
}

// Instead of using Prefilter directly, use FilteredRE2; see filtered_re2.h

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrefilterOp {
    /// Everything matches
    ALL = 0,
    /// Nothing matches
    NONE,
    /// The string atom() must match
    ATOM,
    /// All in subs() must match
    AND,
    /// One of subs() must match
    OR,
}

/// A comparator used to store exact strings. We compare by length,
/// then lexicographically. This ordering makes it easier to reduce the
/// set of strings in simplify_string_set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LengthThenLex {
    pub _empty: u8,
}

impl LengthThenLex {
    #[inline]
    pub unsafe fn call(self, a: Ptr<string>, b: Ptr<string>) -> bool {
        a.size() < b.size()
            || (a.size() == b.size() && lt_strong_ordering_2(cmp(a, b), CmpUnspecifiedParam { _empty: 0 }))
    }
}

impl Prefilter {
    #[inline]
    pub unsafe fn op(&self) -> PrefilterOp { self.op }

    #[inline]
    pub unsafe fn atom(&self) -> Ptr<string> { self.atom.p() }

    #[inline]
    pub unsafe fn set_unique_id(&self, id: i32) { self.m().unique_id = id; }

    #[inline]
    pub unsafe fn unique_id(&self) -> i32 { self.unique_id }

    /// The children of the Prefilter node.
    #[inline]
    pub unsafe fn subs(&self) -> Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>> { self.subs }
}

#[inline]
pub unsafe fn absl_hash_value(mut h: MixingHashState, a: Ptr<Prefilter>) -> MixingHashState {
    h = HashStateBase::combine_with_value(h, a.op.p());
    if matches!(a.op, PrefilterOp::ATOM) {
        h = HashStateBase::combine_with_value_string(h, a.atom.p());
    } else if matches!(a.op, PrefilterOp::AND | PrefilterOp::OR) {
        h = HashStateBase::combine_with_value_usize(h, Ptr::to(&mut a.subs.size()));
        let mut i: usize = 0;
        while i < a.subs.size() {
            h = HashStateBase::combine_with_value(h, (*a.subs.index_mut(i)).unique_id.p());
            i += 1;
        }
    }
    h
}

#[inline]
pub unsafe fn eq(a: Ptr<Prefilter>, b: Ptr<Prefilter>) -> bool {
    if a == b {
        return true;
    }
    if a.op != b.op {
        return false;
    }
    if matches!(a.op, PrefilterOp::ATOM) {
        if !crate::lib::string::eq(a.atom.p(), b.atom.p()) {
            return false;
        }
    } else if matches!(a.op, PrefilterOp::AND | PrefilterOp::OR) {
        if a.subs.size() != b.subs.size() {
            return false;
        }
        for i in 0..a.subs.size() {
            if (*a.subs.index_mut(i)).unique_id != (*b.subs.index_mut(i)).unique_id {
                return false;
            }
        }
    }
    true
}

rt::forward!(MixingHashState as AbslHashValue<Ptr<Prefilter>>: absl_hash_value(h: Self, a: Ptr<Prefilter>) -> Self = absl_hash_value);

pub const EXTRA_DEBUG: bool = false;

impl Prefilter {
    /// Initializes a Prefilter, allocating subs as necessary.
    pub unsafe fn construct(&self, op: PrefilterOp) {
        self.m().atom = string::new();
        self.m().op = op;
        self.m().subs = Ptr::null();
        if matches!(self.op, PrefilterOp::AND | PrefilterOp::OR) {
            self.m().subs = rt::new_at(
                rt::operator_new(size_of::<vector<Ptr<Self>, allocator<Ptr<Self>>>>())
                    .cast::<vector<Ptr<Self>, allocator<Ptr<Self>>>>(),
                vector::<Ptr<Self>, allocator<Ptr<Self>>>::new(),
            );
        }
    }

    /// Destroys a Prefilter.
    pub unsafe fn destroy(&self) {
        if !self.subs.is_null() {
            let mut i: usize = 0;
            while i < self.subs.size() {
                let p = *self.subs.index_mut(i);
                if !p.is_null() {
                    p.destroy();
                    rt::operator_delete(p.cast::<rt::c_void>());
                }
                i += 1;
            }
            if !self.subs.is_null() {
                self.subs.destroy();
                rt::operator_delete(self.subs.cast::<rt::c_void>());
            }
            self.m().subs = Ptr::null();
        }
        self.atom.destroy();
    }

    /// Simplify if the node is an empty Or or And.
    pub unsafe fn simplify(&self) -> Ptr<Self> {
        if !matches!(self.op, PrefilterOp::AND | PrefilterOp::OR) {
            return self.p();
        }
        // Nothing left in the AND/OR.
        if self.subs.empty() {
            if matches!(self.op, PrefilterOp::AND) {
                self.m().op = PrefilterOp::ALL; // AND of nothing is true
            } else {
                self.m().op = PrefilterOp::NONE; // OR of nothing is false
            }
            return self.p();
        }
        // Just one subnode: throw away wrapper.
        if self.subs.size() == 1 {
            let a = *self.subs.index_mut(0);
            self.subs.clear();
            if !self.p().is_null() {
                self.destroy();
                rt::operator_delete(self.p().cast::<rt::c_void>());
            }
            return a.simplify();
        }
        self.p()
    }

    /// Generalized And/Or
    /// Combines two Prefilters together to create an "op" (AND or OR).
    /// The passed Prefilters will be part of the returned Prefilter or deleted.
    /// Does lots of work to avoid creating unnecessarily complicated structures.
    pub unsafe fn and_or(op: PrefilterOp, mut a: Ptr<Self>, mut b: Ptr<Self>) -> Ptr<Self> {
        // If a, b can be rewritten as op, do so.
        a = a.simplify();
        b = b.simplify();
        // Canonicalize: a->op <= b->op.
        if a.op() as i32 > b.op() as i32 {
            let t = a;
            a = b;
            b = t;
        }
        // Trivial cases.
        //    ALL AND b = b
        //    NONE OR b = b
        //    ALL OR b   = ALL
        //    NONE AND b = NONE
        // Don't need to look at b, because of canonicalization above.
        // ALL and NONE are smallest opcodes.
        if matches!(a.op(), PrefilterOp::ALL) || matches!(a.op(), PrefilterOp::NONE) {
            if (matches!(a.op(), PrefilterOp::ALL) && matches!(op, PrefilterOp::AND))
                || (matches!(a.op(), PrefilterOp::NONE) && matches!(op, PrefilterOp::OR))
            {
                if !a.is_null() {
                    a.destroy();
                    rt::operator_delete(a.cast::<rt::c_void>());
                }
                return b;
            } else {
                if !b.is_null() {
                    b.destroy();
                    rt::operator_delete(b.cast::<rt::c_void>());
                }
                return a;
            }
        }
        // If a and b match op, merge their contents.
        if a.op() == op && b.op() == op {
            let mut i: usize = 0;
            while i < b.subs().size() {
                let bb = *b.subs().index_mut(i);
                a.subs().push_back_copy(bb);
                i += 1;
            }
            b.subs().clear();
            if !b.is_null() {
                b.destroy();
                rt::operator_delete(b.cast::<rt::c_void>());
            }
            return a;
        }
        // If a already has the same op as the op that is under construction
        // add in b (similarly if b already has the same op, add in a).
        if b.op() == op {
            let t = a;
            a = b;
            b = t;
        }
        if a.op() == op {
            a.subs().push_back_copy(b);
            return a;
        }
        // Otherwise just return the op.
        let c = rt::operator_new(size_of::<Self>()).cast::<Self>();
        c.construct(op);
        c.subs().push_back_copy(a);
        c.subs().push_back_copy(b);
        c
    }

    /// Combines two prefilters together to create an AND. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn and(a: Ptr<Self>, b: Ptr<Self>) -> Ptr<Self> { Self::and_or(PrefilterOp::AND, a, b) }

    /// Combines two prefilters together to create an OR. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn or(a: Ptr<Self>, b: Ptr<Self>) -> Ptr<Self> { Self::and_or(PrefilterOp::OR, a, b) }

    /// Removes redundant strings from the set. A string is redundant if
    /// any of the other strings appear as a substring. The empty string
    /// is a special case, which is ignored.
    pub unsafe fn simplify_string_set(ss: Ptr<SetStringLengthThenLex>) {
        // Now make sure that the strings aren't redundant.  For example, if
        // we know "ab" is a required string, then it doesn't help at all to
        // know that "abc" is also a required string, so delete "abc". This
        // is because, when we are performing a string search to filter
        // regexps, matching "ab" will already allow this regexp to be a
        // candidate for match, so further matching "abc" is redundant.
        // Note that we must ignore "" because find() would find it at the
        // start of everything and thus we would end up erasing everything.
        //
        // The SSet sorts strings by length, then lexicographically. Note that
        // smaller strings appear first and all strings must be unique. These
        // observations let us skip string comparisons when possible.
        let i = ss.begin_mut();
        if ne_tree_const_iterator(i, ss.end_mut()) && i.empty() {
            i.inc();
        }
        while ne_tree_const_iterator(i, ss.end_mut()) {
            let mut j = i;
            j.inc();
            while ne_tree_const_iterator(j, ss.end_mut()) {
                if j.size() > i.size() && j.find(i.deref(), 0) != usize::MAX {
                    j = ss.erase_string(j);
                    continue;
                }
                j.inc();
            }
            i.inc();
        }
    }

    pub unsafe fn or_strings(ss: Ptr<SetStringLengthThenLex>) -> Ptr<Self> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(PrefilterOp::NONE);
        let mut or_prefilter = p;
        Self::simplify_string_set(ss);
        let i = ss.begin_mut();
        while ne_tree_const_iterator(i, ss.end_mut()) {
            or_prefilter = Self::or(or_prefilter, Self::from_string(i.deref()));
            i.inc();
        }
        or_prefilter
    }
}

pub unsafe fn to_lower_rune(mut r: i32) -> i32 {
    if r < RUNESELF as i32 {
        if b'A' as i32 <= r && r <= b'Z' as i32 {
            r += b'a' as i32 - b'A' as i32;
        }
        return r;
    }
    let f = lookup_case_fold(UNICODE_TOLOWER.p().cast(), *NUM_UNICODE_TOLOWER.p(), r);
    if f.is_null() || r < f.lo {
        return r;
    }
    apply_fold(f, r)
}

pub unsafe fn to_lower_rune_latin1(mut r: i32) -> i32 {
    if b'A' as i32 <= r && r <= b'Z' as i32 {
        r += b'a' as i32 - b'A' as i32;
    }
    r
}

impl Prefilter {
    pub unsafe fn from_string(str_: Ptr<string>) -> Ptr<Self> {
        let m = rt::operator_new(size_of::<Self>()).cast::<Self>();
        m.construct(PrefilterOp::ATOM);
        m.atom.assign_str_str_2(str_);
        m
    }
}

/// Information about a regexp used during computation of Prefilter.
/// Can be thought of as information about the set of strings matching
/// the given regular expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefilterInfo {
    pub exact: SetStringLengthThenLex,
    /// When is_exact is true, the strings that match
    /// are placed in exact. When it is no longer an exact
    /// set of strings that match this RE, then is_exact
    /// is false and the match_ contains the required match
    /// criteria.
    pub is_exact: bool,
    /// Accumulated Prefilter query that any
    /// match for this regexp is guaranteed to match.
    pub match_: Ptr<Prefilter>,
}

impl PrefilterInfo {
    #[inline]
    pub unsafe fn exact(&self) -> Ptr<SetStringLengthThenLex> { self.exact.p() }

    #[inline]
    pub unsafe fn is_exact(&self) -> bool { self.is_exact }

    pub unsafe fn construct(&self) {
        self.exact.construct();
        self.m().is_exact = false;
        self.m().match_ = Ptr::null();
    }

    pub unsafe fn destroy(&self) {
        if !self.match_.is_null() {
            self.match_.destroy();
            rt::operator_delete(self.match_.cast::<rt::c_void>());
        }
        self.exact.destroy_3();
    }

    /// Caller takes ownership of the Prefilter.
    pub unsafe fn take_match(&self) -> Ptr<Prefilter> {
        if self.is_exact {
            self.m().match_ = Prefilter::or_strings(self.exact.p());
            self.m().is_exact = false;
        }
        let m = self.match_;
        self.m().match_ = Ptr::null();
        m
    }

    /// Format Info as a string.
    /// Format a Info in string form.
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if self.is_exact {
            let mut n: i32 = 0;
            *ret.m() = string::new();
            let _s = rt::guard(ret);
            let i = self.exact.begin_mut();
            while ne_tree_const_iterator(i, self.exact.end_mut()) {
                let is = n > 0;
                n = n.wrapping_add(1);
                if is {
                    ret.add_assign_2(c",".p());
                }
                ret.add_assign(i.deref());
                i.inc();
            }
            core::mem::forget(_s);
            return;
        }
        if !self.match_.is_null() {
            self.match_.debug_string(ret);
            return;
        }
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }
}

impl Prefilter {
    /// Adds the cross-product of a and b to dst.
    /// (For each string i in a and j in b, add i+j.)
    pub unsafe fn cross_product(
        a: Ptr<SetStringLengthThenLex>,
        b: Ptr<SetStringLengthThenLex>,
        dst: Ptr<SetStringLengthThenLex>,
    ) {
        let i = a.begin();
        while ne_tree_const_iterator(i, a.end()) {
            let j = b.begin();
            while ne_tree_const_iterator(j, b.end()) {
                {
                    rt::object!(string, t = add::<i8, CharTraitsI8, BasicStringShortI8>(i.deref(), j.deref()));
                    dst.insert_move_2(t);
                }
                j.inc();
            }
            i.inc();
        }
    }
}

impl PrefilterInfo {
    /// Concats a and b. Requires that both are exact sets.
    /// Forms an exact set that is a crossproduct of a and b.
    pub unsafe fn concat(a: Ptr<Self>, b: Ptr<Self>) -> Ptr<Self> {
        if a.is_null() {
            return b;
        }
        let ab = rt::operator_new(size_of::<Self>()).cast::<Self>();
        ab.construct();
        Prefilter::cross_product(a.exact.p(), b.exact.p(), ab.exact.p());
        ab.m().is_exact = true;
        if !a.is_null() {
            a.destroy();
            rt::operator_delete(a.cast::<rt::c_void>());
        }
        if !b.is_null() {
            b.destroy();
            rt::operator_delete(b.cast::<rt::c_void>());
        }
        ab
    }

    /// Constructs an inexact Info for ab given a and b.
    /// Used only when a or b is not exact or when the
    /// exact cross product is likely to be too big.
    pub unsafe fn and(a: Ptr<Self>, b: Ptr<Self>) -> Ptr<Self> {
        if a.is_null() {
            return b;
        }
        if b.is_null() {
            return a;
        }
        let ab = rt::operator_new(size_of::<Self>()).cast::<Self>();
        ab.construct();
        ab.m().match_ = Prefilter::and(a.take_match(), b.take_match());
        ab.m().is_exact = false;
        if !a.is_null() {
            a.destroy();
            rt::operator_delete(a.cast::<rt::c_void>());
        }
        if !b.is_null() {
            b.destroy();
            rt::operator_delete(b.cast::<rt::c_void>());
        }
        ab
    }

    /// More constructors.  They delete their Info* arguments.
    /// Constructs Info for a|b given a and b.
    pub unsafe fn alt(mut a: Ptr<Self>, mut b: Ptr<Self>) -> Ptr<Self> {
        let ab = rt::operator_new(size_of::<Self>()).cast::<Self>();
        ab.construct();
        if a.is_exact && b.is_exact {
            // Avoid string copies by moving the larger exact set into
            // ab directly, then merge in the smaller set.
            if a.exact.size() < b.exact.size() {
                swap_mut(a.p(), b.p());
            }
            ab.exact.assign_move(a.exact.p());
            ab.exact.insert_copy_with_last(b.exact.begin_mut(), b.exact.end_mut());
            ab.m().is_exact = true;
        } else {
            // Either a or b has is_exact = false. If the other
            // one has is_exact = true, we move it to match_ and
            // then create a OR of a,b. The resulting Info has
            // is_exact = false.
            ab.m().match_ = Prefilter::or(a.take_match(), b.take_match());
            ab.m().is_exact = false;
        }
        if !a.is_null() {
            a.destroy();
            rt::operator_delete(a.cast::<rt::c_void>());
        }
        if !b.is_null() {
            b.destroy();
            rt::operator_delete(b.cast::<rt::c_void>());
        }
        ab
    }

    /// Constructs Info for a? given a.
    pub unsafe fn quest(a: Ptr<Self>) -> Ptr<Self> {
        let ab = rt::operator_new(size_of::<Self>()).cast::<Self>();
        ab.construct();
        ab.m().is_exact = false;
        let p = rt::operator_new(size_of::<Prefilter>()).cast::<Prefilter>();
        p.construct(PrefilterOp::ALL);
        ab.m().match_ = p;
        if !a.is_null() {
            a.destroy();
            rt::operator_delete(a.cast::<rt::c_void>());
        }
        ab
    }

    /// Constructs Info for a* given a.
    /// Same as a? -- not much to do.
    pub unsafe fn star(a: Ptr<Self>) -> Ptr<Self> { Self::quest(a) }

    /// Constructs Info for a+ given a. If a was exact set, it isn't
    /// anymore.
    pub unsafe fn plus(a: Ptr<Self>) -> Ptr<Self> {
        let ab = rt::operator_new(size_of::<Self>()).cast::<Self>();
        ab.construct();
        ab.m().match_ = a.take_match();
        ab.m().is_exact = false;
        if !a.is_null() {
            a.destroy();
            rt::operator_delete(a.cast::<rt::c_void>());
        }
        ab
    }
}

pub unsafe fn rune_to_string(ret: Ptr<string>, mut r: i32) {
    let mut buf = rt::room!([i8; UT_FMAX as usize]);
    let n = runetochar(buf.p().cast(), r.p());
    *ret.m() = string::with_value_and_n(buf.p().cast(), n as usize, rt::zeroed!(allocator<i8>));
}

pub unsafe fn rune_to_string_latin1(ret: Ptr<string>, r: i32) {
    let mut c = (r & 0xff) as i8;
    *ret.m() = string::with_value_and_n(c.p(), 1, rt::zeroed!(allocator<i8>));
}

impl PrefilterInfo {
    /// Constructs Info for literal rune.
    pub unsafe fn literal(r: i32) -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        {
            rt::object!(string, t = rune_to_string(to_lower_rune(r)));
            info.exact.insert_move_2(t);
        }
        info.m().is_exact = true;
        info
    }

    /// Constructs Info for literal rune for Latin1 encoded string.
    pub unsafe fn literal_latin1(r: i32) -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        {
            rt::object!(string, t = rune_to_string_latin1(to_lower_rune_latin1(r)));
            info.exact.insert_move_2(t);
        }
        info.m().is_exact = true;
        info
    }

    /// Constructs Info for dot (any character) or \C (any byte).
    pub unsafe fn any_char_or_any_byte() -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        let p = rt::operator_new(size_of::<Prefilter>()).cast::<Prefilter>();
        p.construct(PrefilterOp::ALL);
        info.m().match_ = p;
        info
    }

    /// Constructs Prefilter::Info for no possible match.
    pub unsafe fn no_match() -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        let p = rt::operator_new(size_of::<Prefilter>()).cast::<Prefilter>();
        p.construct(PrefilterOp::NONE);
        info.m().match_ = p;
        info
    }

    /// Constructs Prefilter::Info for any possible match.
    /// This Prefilter::Info is valid for any regular expression,
    /// since it makes no assertions whatsoever about the
    /// strings being matched.
    pub unsafe fn any_match() -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        let p = rt::operator_new(size_of::<Prefilter>()).cast::<Prefilter>();
        p.construct(PrefilterOp::ALL);
        info.m().match_ = p;
        info
    }

    /// Constructs Prefilter::Info for just the empty string.
    pub unsafe fn empty_string() -> Ptr<Self> {
        let info = rt::operator_new(size_of::<Self>()).cast::<Self>();
        info.construct();
        info.m().is_exact = true;
        info.exact.insert_move_2(Ptr::to(
            &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
        ));
        info
    }

    pub unsafe fn c_class(cc: Ptr<CharClass>, latin1: bool) -> Ptr<Self> {
        if EXTRA_DEBUG {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                    455,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<15>(Ptr::new(rt::literal(b"CharClassInfo:\0"))));
            }
            let mut i = cc.begin();
            while i != cc.end() {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                        457,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<3>(Ptr::new(rt::literal(b"  \0")))
                            .shl_i32(i.lo)
                            .shl_i8::<2>(Ptr::new(rt::literal(b"-\0")))
                            .shl_i32(i.hi),
                    );
                }
                i = i.add(1);
            }
        }
        // If the class is too large, it's okay to overestimate.
        if cc.size() > 10 {
            return Self::any_char_or_any_byte();
        }
        let a = rt::operator_new(size_of::<Self>()).cast::<Self>();
        a.construct();
        let mut i = cc.begin();
        while i != cc.end() {
            let mut r = i.lo;
            while r <= i.hi {
                if latin1 {
                    rt::object!(string, t = rune_to_string_latin1(to_lower_rune_latin1(r)));
                    a.exact.insert_move_2(t);
                } else {
                    rt::object!(string, t = rune_to_string(to_lower_rune(r)));
                    a.exact.insert_move_2(t);
                }
                r = r.wrapping_add(1);
            }
            i = i.add(1);
        }
        a.m().is_exact = true;
        if EXTRA_DEBUG {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 478);
            let a_2 = t.live().internal_stream().shl_i8::<4>(Ptr::new(rt::literal(b" = \0"))).raw();
            rt::object!(string, t_2 = a.to_string());
            rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_2.raw())));
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoWalker {
    pub base: RegexpWalker<Ptr<PrefilterInfo>>,
    pub latin1: bool,
}

rt::derives!(InfoWalker, base: RegexpWalker<Ptr<PrefilterInfo>>);

impl InfoWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<Ptr<PrefilterInfo>>::destroy(self); }

    #[inline]
    pub unsafe fn new(latin1: bool) -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<Ptr<PrefilterInfo>>), latin1: false };
        RegexpWalker::<Ptr<PrefilterInfo>>::construct(&this);
        this.vptr = Ptr::new(rt::table!(INFO_WALKER_VTABLE));
        this.latin1 = latin1;
        this
    }

    #[inline]
    pub unsafe fn latin1(&self) -> bool { self.latin1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoWalkerVtable {
    pub destroy: unsafe fn(*mut InfoWalker),
    pub delete: unsafe fn(*mut InfoWalker),
    pub pre_visit: unsafe fn(*mut InfoWalker, *mut Regexp, *mut PrefilterInfo, *mut bool) -> *mut PrefilterInfo,
    pub post_visit: unsafe fn(
        *mut InfoWalker,
        *mut Regexp,
        *mut PrefilterInfo,
        *mut PrefilterInfo,
        *mut Ptr<PrefilterInfo>,
        i32,
    ) -> *mut PrefilterInfo,
    pub copy: unsafe fn(*mut InfoWalker, *mut PrefilterInfo) -> *mut PrefilterInfo,
    pub short_visit: unsafe fn(*mut InfoWalker, *mut Regexp, *mut PrefilterInfo) -> *mut PrefilterInfo,
}

impl rt::Destroy for InfoWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut InfoWalker) { InfoWalker::destroy(&*this) }
}

pub static INFO_WALKER_VTABLE: rt::Const<(rt::VTable<InfoWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InfoWalkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            let p_ = Ptr::new(p0 as *mut RegexpWalker<Ptr<PrefilterInfo>>).pre_visit(
                Ptr::new(p1),
                Ptr::new(p2),
                Ptr::new(p3),
            );
            p_.raw()
        },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).post_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), p5);
            p_.raw()
        },
        copy: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut RegexpWalker<Ptr<PrefilterInfo>>).copy(Ptr::new(p1));
            p_.raw()
        },
        short_visit: |p0, p1, p2| unsafe {
            let p_ = (*p0).short_visit(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
    },
},));

impl Prefilter {
    pub unsafe fn build_info(re: Ptr<Regexp>) -> Ptr<PrefilterInfo> {
        if EXTRA_DEBUG {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 506);
            let a = t.live().internal_stream().shl_i8::<23>(Ptr::new(rt::literal(b"BuildPrefilter::Info: \0"))).raw();
            rt::object!(string, t_2 = re.to_string());
            rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
        }
        let latin1 = bitand(re.parse_flags(), Regexp::LATIN1) != 0;
        rt::scoped!(InfoWalker, w = InfoWalker::new(latin1));
        let info = w.walk_exponential(re, Ptr::null(), 100000);
        if w.stopped_early() {
            if !info.is_null() {
                info.destroy();
                rt::operator_delete(info.cast::<rt::c_void>());
            }
            return Ptr::null();
        }
        info
    }
}

impl InfoWalker {
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: Ptr<PrefilterInfo>) -> Ptr<PrefilterInfo> {
        PrefilterInfo::any_match()
    }

    /// Constructs the Prefilter::Info for the given regular expression.
    /// Assumes re is simplified.
    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: Ptr<PrefilterInfo>,
        pre_arg: Ptr<PrefilterInfo>,
        child_args: Ptr<Ptr<PrefilterInfo>>,
        nchild_args: i32,
    ) -> Ptr<PrefilterInfo> {
        let mut info = Ptr::<PrefilterInfo>::null();
        match re.op() {
            REGEXP_NO_MATCH => {
                info = PrefilterInfo::no_match();
            }
            // These ops match the empty string:
            // anywhere
            // at beginning of line
            // at end of line
            // at beginning of text
            // at end of text
            // at word boundary
            // not at word boundary
            REGEXP_EMPTY_MATCH
            | REGEXP_BEGIN_LINE
            | REGEXP_END_LINE
            | REGEXP_BEGIN_TEXT
            | REGEXP_END_TEXT
            | REGEXP_WORD_BOUNDARY
            | REGEXP_NO_WORD_BOUNDARY => {
                info = PrefilterInfo::empty_string();
            }
            REGEXP_LITERAL => {
                if self.latin1() {
                    info = PrefilterInfo::literal_latin1(re.rune());
                } else {
                    info = PrefilterInfo::literal(re.rune());
                }
            }
            REGEXP_LITERAL_STRING => 'switch: {
                if re.nrunes() == 0 {
                    info = PrefilterInfo::no_match();
                    break 'switch;
                }
                if self.latin1() {
                    info = PrefilterInfo::literal_latin1(*re.runes().add(0));
                    let mut i: i32 = 1;
                    while i < re.nrunes() {
                        info =
                            PrefilterInfo::concat(info, PrefilterInfo::literal_latin1(*re.runes().offset(i as isize)));
                        i += 1;
                    }
                } else {
                    info = PrefilterInfo::literal(*re.runes().add(0));
                    let mut i: i32 = 1;
                    while i < re.nrunes() {
                        info = PrefilterInfo::concat(info, PrefilterInfo::literal(*re.runes().offset(i as isize)));
                        i += 1;
                    }
                }
            }
            REGEXP_CONCAT => {
                // Accumulate in info.
                // Exact is concat of recent contiguous exact nodes.
                info = Ptr::null();
                let mut exact: Ptr<PrefilterInfo> = Ptr::null();
                for i in 0..nchild_args {
                    let ci = *child_args.offset(i as isize); // child info
                    if !ci.is_exact() || (!exact.is_null() && ci.exact().size().wrapping_mul(exact.exact().size()) > 16)
                    {
                        // Exact run is over.
                        info = PrefilterInfo::and(info, exact);
                        exact = Ptr::null();
                        // Add this child's info.
                        info = PrefilterInfo::and(info, ci);
                    } else {
                        // Append to exact run.
                        exact = PrefilterInfo::concat(exact, ci);
                    }
                }
                info = PrefilterInfo::and(info, exact);
            }
            REGEXP_ALTERNATE => {
                info = *child_args.add(0);
                for i in 1..nchild_args {
                    info = PrefilterInfo::alt(info, *child_args.offset(i as isize));
                }
            }
            REGEXP_STAR => {
                info = PrefilterInfo::star(*child_args.add(0));
            }
            REGEXP_QUEST => {
                info = PrefilterInfo::quest(*child_args.add(0));
            }
            REGEXP_PLUS => {
                info = PrefilterInfo::plus(*child_args.add(0));
            }
            REGEXP_ANY_CHAR | REGEXP_ANY_BYTE => {
                // Claim nothing, except that it's not empty.
                info = PrefilterInfo::any_char_or_any_byte();
            }
            REGEXP_CHAR_CLASS => {
                info = PrefilterInfo::c_class(re.cc(), self.latin1());
            }
            REGEXP_CAPTURE => {
                // These don't affect the set of matching strings.
                info = *child_args.add(0);
            }
            _ => {
                info = PrefilterInfo::empty_string();
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                    536,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<15>(Ptr::new(rt::literal(b"Bad regexp op \0")))
                        .shl_value_2(Ptr::to(&mut re.op())),
                );
            }
        }
        if EXTRA_DEBUG {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 639);
            let a = t.live().internal_stream().shl_i8::<11>(Ptr::new(rt::literal(b"BuildInfo \0"))).raw();
            rt::object!(string, t_2 = re.to_string());
            rt::temp!(t_3, string);
            rt::zeroed!(Voidify).and(Ptr::new(shl(
                (*shl(a, t_2.raw())).shl_i8::<3>(Ptr::new(rt::literal(b": \0"))).raw(),
                ({
                    if !info.is_null() {
                        info.to_string(t_3.p());
                    } else {
                        *t_3.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                    }
                    t_3.live()
                })
                .raw(),
            )));
        }
        info
    }
}

impl Prefilter {
    pub unsafe fn from_regexp(re: Ptr<Regexp>) -> Ptr<Self> {
        if re.is_null() {
            return Ptr::null();
        }
        let simple = re.simplify();
        if simple.is_null() {
            return Ptr::null();
        }
        let info = Self::build_info(simple);
        simple.decref();
        if info.is_null() {
            return Ptr::null();
        }
        let m = info.take_match();
        if !info.is_null() {
            info.destroy();
            rt::operator_delete(info.cast::<rt::c_void>());
        }
        m
    }

    /// Returns a readable debug string of the prefilter.
    pub unsafe fn debug_string(&self, ret: Ptr<string>) {
        match self.op {
            PrefilterOp::NONE => {
                *ret.m() = string::with_value(c"*no-matches*".p(), rt::zeroed!(allocator<i8>));
            }
            PrefilterOp::ATOM => {
                *ret.m() = string::new_copy(self.atom.p());
            }
            PrefilterOp::ALL => {
                *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            }
            PrefilterOp::AND => {
                *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                let _s = rt::guard(ret);
                let mut i: usize = 0;
                while i < self.subs.size() {
                    {
                        if i > 0 {
                            ret.add_assign_2(c" ".p());
                        }
                        let sub = *self.subs.index_mut(i);
                        rt::temp!(t, string);
                        ret.add_assign({
                            if !sub.is_null() {
                                sub.debug_string(t.p());
                            } else {
                                *t.p().m() = string::with_value(c"<nil>".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        });
                    }
                    i += 1;
                }
                core::mem::forget(_s);
            }
            PrefilterOp::OR => {
                *ret.m() = string::with_value(c"(".p(), rt::zeroed!(allocator<i8>));
                let _s = rt::guard(ret);
                let mut i: usize = 0;
                while i < self.subs.size() {
                    {
                        if i > 0 {
                            ret.add_assign_2(c"|".p());
                        }
                        let sub = *self.subs.index_mut(i);
                        rt::temp!(t, string);
                        ret.add_assign({
                            if !sub.is_null() {
                                sub.debug_string(t.p());
                            } else {
                                *t.p().m() = string::with_value(c"<nil>".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        });
                    }
                    i += 1;
                }
                ret.add_assign_2(c")".p());
                core::mem::forget(_s);
            }
        }
    }

    /// Given a RE2, return a Prefilter. The caller takes ownership of
    /// the Prefilter and should deallocate it. Returns NULL if Prefilter
    /// cannot be formed.
    pub unsafe fn from_re2(re2: Ptr<RE2>) -> Ptr<Self> {
        if re2.is_null() {
            return Ptr::null();
        }
        let regexp = re2.regexp();
        if regexp.is_null() {
            return Ptr::null();
        }
        Self::from_regexp(regexp)
    }
}

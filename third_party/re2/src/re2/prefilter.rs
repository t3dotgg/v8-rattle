// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter.cc, third_party/re2/src/re2/prefilter.h

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::allocator;
use crate::lib::set::SetStringLengthThenLex;
use crate::lib::string::{add_copy_copy, cmp, string};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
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
use crate::third_party::re2::src::re2::unicode_casefold::{CaseFold, NUM_UNICODE_TOLOWER, UNICODE_TOLOWER};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{RUNESELF, UT_FMAX};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter {
    /// Kind of Prefilter.
    pub op: PrefilterOp,
    /// Sub-matches for AND or OR Prefilter.
    pub subs: *mut vector<*mut Prefilter, allocator<*mut Prefilter>>,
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
    pub unsafe fn call(self, a: *const string, b: *const string) -> bool {
        string::size(a) < string::size(b)
            || (string::size(a) == string::size(b)
                && lt_strong_ordering_2(cmp(a, b), CmpUnspecifiedParam { _empty: 0 }))
    }
}

impl Prefilter {
    #[inline]
    pub unsafe fn op(this: *mut Self) -> PrefilterOp { (*this).op }

    #[inline]
    pub unsafe fn atom(this: *const Self) -> *const string { &raw const (*this).atom }

    #[inline]
    pub unsafe fn set_unique_id(this: *mut Self, id: i32) { (*this).unique_id = id; }

    #[inline]
    pub unsafe fn unique_id(this: *const Self) -> i32 { (*this).unique_id }

    /// The children of the Prefilter node.
    #[inline]
    pub unsafe fn subs(this: *mut Self) -> *mut vector<*mut Self, allocator<*mut Self>> { (*this).subs }
}

#[inline]
pub unsafe fn absl_hash_value(mut h: MixingHashState, a: *const Prefilter) -> MixingHashState {
    h = HashStateBase::combine_with_value::<PrefilterOp>(h, &raw const (*a).op);
    if matches!((*a).op, PrefilterOp::ATOM) {
        h = HashStateBase::combine_with_value_string(h, &raw const (*a).atom);
    } else if matches!((*a).op, PrefilterOp::AND | PrefilterOp::OR) {
        h = HashStateBase::combine_with_value_usize(
            h,
            &vector::<*mut Prefilter, allocator<*mut Prefilter>>::size((*a).subs),
        );
        let mut i: usize = 0;
        while i < vector::<*mut Prefilter, allocator<*mut Prefilter>>::size((*a).subs) {
            h = HashStateBase::combine_with_value::<i32>(
                h,
                &raw const (**vector::<*mut Prefilter, allocator<*mut Prefilter>>::index_mut((*a).subs, i)).unique_id,
            );
            i += 1;
        }
    }
    h
}

#[inline]
pub unsafe fn eq(a: *const Prefilter, b: *const Prefilter) -> bool {
    if a == b {
        return true;
    }
    if (*a).op != (*b).op {
        return false;
    }
    if matches!((*a).op, PrefilterOp::ATOM) {
        if !crate::lib::string::eq(&raw const (*a).atom, &raw const (*b).atom) {
            return false;
        }
    } else if matches!((*a).op, PrefilterOp::AND | PrefilterOp::OR) {
        if vector::<*mut Prefilter, allocator<*mut Prefilter>>::size((*a).subs)
            != vector::<*mut Prefilter, allocator<*mut Prefilter>>::size((*b).subs)
        {
            return false;
        }
        for i in 0..vector::<*mut Prefilter, allocator<*mut Prefilter>>::size((*a).subs) {
            if (**vector::<*mut Prefilter, allocator<*mut Prefilter>>::index_mut((*a).subs, i)).unique_id
                != (**vector::<*mut Prefilter, allocator<*mut Prefilter>>::index_mut((*b).subs, i)).unique_id
            {
                return false;
            }
        }
    }
    true
}

rt::forward!(MixingHashState as AbslHashValue<*const Prefilter>: absl_hash_value(h: Self, a: *const Prefilter) -> Self = absl_hash_value);

pub const EXTRA_DEBUG: bool = false;

impl Prefilter {
    /// Initializes a Prefilter, allocating subs as necessary.
    pub unsafe fn construct(this: *mut Self, op: PrefilterOp) {
        (*this).atom = string::new();
        (*this).op = op;
        (*this).subs = std::ptr::null_mut::<vector<*mut Self, allocator<*mut Self>>>();
        if matches!((*this).op, PrefilterOp::AND | PrefilterOp::OR) {
            (*this).subs = rt::new_at(
                rt::operator_new(size_of::<vector<*mut Self, allocator<*mut Self>>>())
                    as *mut vector<*mut Self, allocator<*mut Self>>,
                vector::<*mut Self, allocator<*mut Self>>::new(),
            );
        }
    }

    /// Destroys a Prefilter.
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).subs.is_null() {
            let mut i: usize = 0;
            while i < vector::<*mut Self, allocator<*mut Self>>::size((*this).subs) {
                let p = *vector::<*mut Self, allocator<*mut Self>>::index_mut((*this).subs, i);
                if !p.is_null() {
                    Self::destroy(p);
                    rt::operator_delete(p as *mut rt::c_void);
                }
                i += 1;
            }
            if !(*this).subs.is_null() {
                vector::<*mut Self, allocator<*mut Self>>::destroy((*this).subs);
                rt::operator_delete((*this).subs as *mut rt::c_void);
            }
            (*this).subs = std::ptr::null_mut::<vector<*mut Self, allocator<*mut Self>>>();
        }
        string::destroy(&raw mut (*this).atom);
    }

    /// Simplify if the node is an empty Or or And.
    pub unsafe fn simplify(this: *mut Self) -> *mut Self {
        if !matches!((*this).op, PrefilterOp::AND | PrefilterOp::OR) {
            return this;
        }
        // Nothing left in the AND/OR.
        if vector::<*mut Self, allocator<*mut Self>>::empty((*this).subs) {
            if matches!((*this).op, PrefilterOp::AND) {
                (*this).op = PrefilterOp::ALL; // AND of nothing is true
            } else {
                (*this).op = PrefilterOp::NONE; // OR of nothing is false
            }
            return this;
        }
        // Just one subnode: throw away wrapper.
        if vector::<*mut Self, allocator<*mut Self>>::size((*this).subs) == 1 {
            let a = *vector::<*mut Self, allocator<*mut Self>>::index_mut((*this).subs, 0);
            vector::<*mut Self, allocator<*mut Self>>::clear((*this).subs);
            if !this.is_null() {
                Self::destroy(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
            return Self::simplify(a);
        }
        this
    }

    /// Generalized And/Or
    /// Combines two Prefilters together to create an "op" (AND or OR).
    /// The passed Prefilters will be part of the returned Prefilter or deleted.
    /// Does lots of work to avoid creating unnecessarily complicated structures.
    pub unsafe fn and_or(op: PrefilterOp, mut a: *mut Self, mut b: *mut Self) -> *mut Self {
        // If a, b can be rewritten as op, do so.
        a = Self::simplify(a);
        b = Self::simplify(b);
        // Canonicalize: a->op <= b->op.
        if Self::op(a) as i32 > Self::op(b) as i32 {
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
        if matches!(Self::op(a), PrefilterOp::ALL) || matches!(Self::op(a), PrefilterOp::NONE) {
            if (matches!(Self::op(a), PrefilterOp::ALL) && matches!(op, PrefilterOp::AND))
                || (matches!(Self::op(a), PrefilterOp::NONE) && matches!(op, PrefilterOp::OR))
            {
                if !a.is_null() {
                    Self::destroy(a);
                    rt::operator_delete(a as *mut rt::c_void);
                }
                return b;
            } else {
                if !b.is_null() {
                    Self::destroy(b);
                    rt::operator_delete(b as *mut rt::c_void);
                }
                return a;
            }
        }
        // If a and b match op, merge their contents.
        if Self::op(a) == op && Self::op(b) == op {
            let mut i: usize = 0;
            while i < vector::<*mut Self, allocator<*mut Self>>::size(Self::subs(b)) {
                let bb = *vector::<*mut Self, allocator<*mut Self>>::index_mut(Self::subs(b), i);
                vector::<*mut Self, allocator<*mut Self>>::push_back_copy(Self::subs(a), bb);
                i += 1;
            }
            vector::<*mut Self, allocator<*mut Self>>::clear(Self::subs(b));
            if !b.is_null() {
                Self::destroy(b);
                rt::operator_delete(b as *mut rt::c_void);
            }
            return a;
        }
        // If a already has the same op as the op that is under construction
        // add in b (similarly if b already has the same op, add in a).
        if Self::op(b) == op {
            let t = a;
            a = b;
            b = t;
        }
        if Self::op(a) == op {
            vector::<*mut Self, allocator<*mut Self>>::push_back_copy(Self::subs(a), b);
            return a;
        }
        // Otherwise just return the op.
        let c = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(c, op);
        vector::<*mut Self, allocator<*mut Self>>::push_back_copy(Self::subs(c), a);
        vector::<*mut Self, allocator<*mut Self>>::push_back_copy(Self::subs(c), b);
        c
    }

    /// Combines two prefilters together to create an AND. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn and(a: *mut Self, b: *mut Self) -> *mut Self { Self::and_or(PrefilterOp::AND, a, b) }

    /// Combines two prefilters together to create an OR. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn or(a: *mut Self, b: *mut Self) -> *mut Self { Self::and_or(PrefilterOp::OR, a, b) }

    /// Removes redundant strings from the set. A string is redundant if
    /// any of the other strings appear as a substring. The empty string
    /// is a special case, which is ignored.
    pub unsafe fn simplify_string_set(ss: *mut SetStringLengthThenLex) {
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
        let mut i = SetStringLengthThenLex::begin_mut(ss);
        if ne_tree_const_iterator::<string, __tree_node<string, string>>(i, SetStringLengthThenLex::end_mut(ss))
            && string::empty(__tree_const_iterator::<string, *mut __tree_node<string, string>>::arrow(&raw const i))
        {
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut i);
        }
        while ne_tree_const_iterator::<string, __tree_node<string, string>>(i, SetStringLengthThenLex::end_mut(ss)) {
            let mut j = i;
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut j);
            while ne_tree_const_iterator::<string, __tree_node<string, string>>(j, SetStringLengthThenLex::end_mut(ss))
            {
                if string::size(__tree_const_iterator::<string, *mut __tree_node<string, string>>::arrow(&raw const j))
                    > string::size(__tree_const_iterator::<string, *mut __tree_node<string, string>>::arrow(
                        &raw const i,
                    ))
                    && string::find(
                        __tree_const_iterator::<string, *mut __tree_node<string, string>>::arrow(&raw const j),
                        __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                            &raw const i,
                        ),
                        0,
                    ) != usize::MAX
                {
                    j = SetStringLengthThenLex::erase_string(ss, j);
                    continue;
                }
                __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut j);
            }
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut i);
        }
    }

    pub unsafe fn or_strings(ss: *mut SetStringLengthThenLex) -> *mut Self {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, PrefilterOp::NONE);
        let mut or_prefilter = p;
        Self::simplify_string_set(ss);
        let mut i = SetStringLengthThenLex::begin_mut(ss);
        while ne_tree_const_iterator::<string, __tree_node<string, string>>(i, SetStringLengthThenLex::end_mut(ss)) {
            or_prefilter = Self::or(
                or_prefilter,
                Self::from_string(__tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                    &raw const i,
                )),
            );
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut i);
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
    let f = lookup_case_fold(UNICODE_TOLOWER.p() as *const CaseFold, *NUM_UNICODE_TOLOWER.p(), r);
    if f.is_null() || r < (*f).lo {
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
    pub unsafe fn from_string(str_: *const string) -> *mut Self {
        let m = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(m, PrefilterOp::ATOM);
        string::assign_str_str_2(&raw mut (*m).atom, str_);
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
    pub match_: *mut Prefilter,
}

impl PrefilterInfo {
    #[inline]
    pub unsafe fn exact(this: *mut Self) -> *mut SetStringLengthThenLex { &raw mut (*this).exact }

    #[inline]
    pub unsafe fn is_exact(this: *const Self) -> bool { (*this).is_exact }

    pub unsafe fn construct(this: *mut Self) {
        SetStringLengthThenLex::construct(&raw mut (*this).exact);
        (*this).is_exact = false;
        (*this).match_ = std::ptr::null_mut::<Prefilter>();
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).match_.is_null() {
            Prefilter::destroy((*this).match_);
            rt::operator_delete((*this).match_ as *mut rt::c_void);
        }
        SetStringLengthThenLex::destroy_3(&raw mut (*this).exact);
    }

    /// Caller takes ownership of the Prefilter.
    pub unsafe fn take_match(this: *mut Self) -> *mut Prefilter {
        if (*this).is_exact {
            (*this).match_ = Prefilter::or_strings(&raw mut (*this).exact);
            (*this).is_exact = false;
        }
        let m = (*this).match_;
        (*this).match_ = std::ptr::null_mut::<Prefilter>();
        m
    }

    /// Format Info as a string.
    /// Format a Info in string form.
    pub unsafe fn to_string(ret: *mut string, this: *mut Self) {
        if (*this).is_exact {
            let mut n: i32 = 0;
            *ret = string::new();
            let _s = rt::guard(ret);
            let mut i = SetStringLengthThenLex::begin_mut(&raw mut (*this).exact);
            while ne_tree_const_iterator::<string, __tree_node<string, string>>(
                i,
                SetStringLengthThenLex::end_mut(&raw mut (*this).exact),
            ) {
                let is = n > 0;
                n = n.wrapping_add(1);
                if is {
                    string::add_assign_2(ret, c",".as_ptr());
                }
                string::add_assign(
                    ret,
                    __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(&raw const i),
                );
                __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut i);
            }
            core::mem::forget(_s);
            return;
        }
        if !(*this).match_.is_null() {
            Prefilter::debug_string(ret, (*this).match_);
            return;
        }
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

impl Prefilter {
    /// Adds the cross-product of a and b to dst.
    /// (For each string i in a and j in b, add i+j.)
    pub unsafe fn cross_product(
        a: *const SetStringLengthThenLex,
        b: *const SetStringLengthThenLex,
        dst: *mut SetStringLengthThenLex,
    ) {
        let mut i = SetStringLengthThenLex::begin(a);
        while ne_tree_const_iterator::<string, __tree_node<string, string>>(i, SetStringLengthThenLex::end(a)) {
            let mut j = SetStringLengthThenLex::begin(b);
            while ne_tree_const_iterator::<string, __tree_node<string, string>>(j, SetStringLengthThenLex::end(b)) {
                {
                    rt::temp!(t, string);
                    add_copy_copy(
                        t.p(),
                        __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                            &raw const i,
                        ),
                        __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                            &raw const j,
                        ),
                    );
                    SetStringLengthThenLex::insert_length_then_lex(dst, t.live());
                }
                __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut j);
            }
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut i);
        }
    }
}

impl PrefilterInfo {
    /// Concats a and b. Requires that both are exact sets.
    /// Forms an exact set that is a crossproduct of a and b.
    pub unsafe fn concat(a: *mut Self, b: *mut Self) -> *mut Self {
        if a.is_null() {
            return b;
        }
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(ab);
        Prefilter::cross_product(&raw const (*a).exact, &raw const (*b).exact, &raw mut (*ab).exact);
        (*ab).is_exact = true;
        if !a.is_null() {
            Self::destroy(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::destroy(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// Constructs an inexact Info for ab given a and b.
    /// Used only when a or b is not exact or when the
    /// exact cross product is likely to be too big.
    pub unsafe fn and(a: *mut Self, b: *mut Self) -> *mut Self {
        if a.is_null() {
            return b;
        }
        if b.is_null() {
            return a;
        }
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(ab);
        (*ab).match_ = Prefilter::and(Self::take_match(a), Self::take_match(b));
        (*ab).is_exact = false;
        if !a.is_null() {
            Self::destroy(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::destroy(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// More constructors.  They delete their Info* arguments.
    /// Constructs Info for a|b given a and b.
    pub unsafe fn alt(mut a: *mut Self, mut b: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(ab);
        if (*a).is_exact && (*b).is_exact {
            // Avoid string copies by moving the larger exact set into
            // ab directly, then merge in the smaller set.
            if SetStringLengthThenLex::size(&raw const (*a).exact) < SetStringLengthThenLex::size(&raw const (*b).exact)
            {
                swap_mut::<*mut Self>(&raw mut a, &raw mut b);
            }
            SetStringLengthThenLex::assign_move_string(&raw mut (*ab).exact, &raw mut (*a).exact);
            SetStringLengthThenLex::insert_copy_with_last::<
                __tree_const_iterator<string, *mut __tree_node<string, string>>,
            >(
                &raw mut (*ab).exact,
                SetStringLengthThenLex::begin_mut(&raw mut (*b).exact),
                SetStringLengthThenLex::end_mut(&raw mut (*b).exact),
            );
            (*ab).is_exact = true;
        } else {
            // Either a or b has is_exact = false. If the other
            // one has is_exact = true, we move it to match_ and
            // then create a OR of a,b. The resulting Info has
            // is_exact = false.
            (*ab).match_ = Prefilter::or(Self::take_match(a), Self::take_match(b));
            (*ab).is_exact = false;
        }
        if !a.is_null() {
            Self::destroy(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::destroy(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// Constructs Info for a? given a.
    pub unsafe fn quest(a: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(ab);
        (*ab).is_exact = false;
        let p = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::construct(p, PrefilterOp::ALL);
        (*ab).match_ = p;
        if !a.is_null() {
            Self::destroy(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        ab
    }

    /// Constructs Info for a* given a.
    /// Same as a? -- not much to do.
    pub unsafe fn star(a: *mut Self) -> *mut Self { Self::quest(a) }

    /// Constructs Info for a+ given a. If a was exact set, it isn't
    /// anymore.
    pub unsafe fn plus(a: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(ab);
        (*ab).match_ = Self::take_match(a);
        (*ab).is_exact = false;
        if !a.is_null() {
            Self::destroy(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        ab
    }
}

pub unsafe fn rune_to_string(ret: *mut string, r: i32) {
    let mut buf = rt::room!([i8; UT_FMAX as usize]);
    let n = runetochar(&raw mut buf as *mut i8, &raw const r);
    *ret = string::with_s_and_n(&raw mut buf as *const i8, n as usize, rt::zeroed!(allocator<i8>));
}

pub unsafe fn rune_to_string_latin1(ret: *mut string, r: i32) {
    let c = (r & 0xff) as i8;
    *ret = string::with_s_and_n(&raw const c, 1, rt::zeroed!(allocator<i8>));
}

impl PrefilterInfo {
    /// Constructs Info for literal rune.
    pub unsafe fn literal(r: i32) -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        {
            rt::temp!(t, string);
            rune_to_string(t.p(), to_lower_rune(r));
            SetStringLengthThenLex::insert_length_then_lex(&raw mut (*info).exact, t.live());
        }
        (*info).is_exact = true;
        info
    }

    /// Constructs Info for literal rune for Latin1 encoded string.
    pub unsafe fn literal_latin1(r: i32) -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        {
            rt::temp!(t, string);
            rune_to_string_latin1(t.p(), to_lower_rune_latin1(r));
            SetStringLengthThenLex::insert_length_then_lex(&raw mut (*info).exact, t.live());
        }
        (*info).is_exact = true;
        info
    }

    /// Constructs Info for dot (any character) or \C (any byte).
    pub unsafe fn any_char_or_any_byte() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        let p = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::construct(p, PrefilterOp::ALL);
        (*info).match_ = p;
        info
    }

    /// Constructs Prefilter::Info for no possible match.
    pub unsafe fn no_match() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        let p = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::construct(p, PrefilterOp::NONE);
        (*info).match_ = p;
        info
    }

    /// Constructs Prefilter::Info for any possible match.
    /// This Prefilter::Info is valid for any regular expression,
    /// since it makes no assertions whatsoever about the
    /// strings being matched.
    pub unsafe fn any_match() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        let p = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::construct(p, PrefilterOp::ALL);
        (*info).match_ = p;
        info
    }

    /// Constructs Prefilter::Info for just the empty string.
    pub unsafe fn empty_string() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(info);
        (*info).is_exact = true;
        SetStringLengthThenLex::insert_length_then_lex(
            &raw mut (*info).exact,
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        info
    }

    pub unsafe fn c_class(cc: *mut CharClass, latin1: bool) -> *mut Self {
        if EXTRA_DEBUG {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 455);
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<15>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"CharClassInfo:\0"),
                ));
            }
            let mut i = CharClass::begin(cc);
            while i != CharClass::end(cc) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p(),
                        c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                        457,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                        LogMessage::shl_i8::<2>(
                            LogMessage::shl_i32(
                                LogMessage::shl_i8::<3>(LogMessage::internal_stream(t.live()), rt::literal(b"  \0")),
                                (*i).lo,
                            ),
                            rt::literal(b"-\0"),
                        ),
                        (*i).hi,
                    ));
                }
                i = i.add(1);
            }
        }
        // If the class is too large, it's okay to overestimate.
        if CharClass::size(cc) > 10 {
            return Self::any_char_or_any_byte();
        }
        let a = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(a);
        let mut i = CharClass::begin(cc);
        while i != CharClass::end(cc) {
            let mut r = (*i).lo;
            while r <= (*i).hi {
                if latin1 {
                    {
                        rt::temp!(t, string);
                        rune_to_string_latin1(t.p(), to_lower_rune_latin1(r));
                        SetStringLengthThenLex::insert_length_then_lex(&raw mut (*a).exact, t.live());
                    }
                } else {
                    {
                        rt::temp!(t, string);
                        rune_to_string(t.p(), to_lower_rune(r));
                        SetStringLengthThenLex::insert_length_then_lex(&raw mut (*a).exact, t.live());
                    }
                }
                r = r.wrapping_add(1);
            }
            i = i.add(1);
        }
        (*a).is_exact = true;
        if EXTRA_DEBUG {
            {
                rt::temp!(t, LogMessage);
                rt::temp!(t_2, string);
                construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 478);
                rt::zeroed!(Voidify).and(shl(
                    LogMessage::shl_i8::<4>(LogMessage::internal_stream(t.live()), rt::literal(b" = \0")),
                    {
                        Self::to_string(t_2.p(), a);
                        t_2.live()
                    },
                ));
            }
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfoWalker {
    pub base: RegexpWalker<*mut PrefilterInfo>,
    pub latin1: bool,
}

impl InfoWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RegexpWalker::<*mut PrefilterInfo>::destroy(this as *mut RegexpWalker<*mut PrefilterInfo>);
    }

    #[inline]
    pub unsafe fn new(latin1: bool) -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<*mut PrefilterInfo>), latin1: false };
        RegexpWalker::<*mut PrefilterInfo>::construct(&raw mut this as *mut RegexpWalker<*mut PrefilterInfo>);
        this.base.vptr = rt::table!(INFO_WALKER_VTABLE);
        this.latin1 = latin1;
        this
    }

    #[inline]
    pub unsafe fn latin1(this: *mut Self) -> bool { (*this).latin1 }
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
        *mut *mut PrefilterInfo,
        i32,
    ) -> *mut PrefilterInfo,
    pub copy: unsafe fn(*mut InfoWalker, *mut PrefilterInfo) -> *mut PrefilterInfo,
    pub short_visit: unsafe fn(*mut InfoWalker, *mut Regexp, *mut PrefilterInfo) -> *mut PrefilterInfo,
}

impl rt::Destroy for InfoWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut InfoWalker) { InfoWalker::destroy(this) }
}

pub static INFO_WALKER_VTABLE: rt::Const<(rt::VTable<InfoWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InfoWalkerVtable {
        destroy: InfoWalker::destroy,
        delete: |p0| unsafe {
            InfoWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            RegexpWalker::<*mut PrefilterInfo>::pre_visit(p0 as *mut RegexpWalker<*mut PrefilterInfo>, p1, p2, p3)
        },
        post_visit: InfoWalker::post_visit,
        copy: |p0, p1| unsafe {
            RegexpWalker::<*mut PrefilterInfo>::copy(p0 as *mut RegexpWalker<*mut PrefilterInfo>, p1)
        },
        short_visit: InfoWalker::short_visit,
    },
},));

impl Prefilter {
    pub unsafe fn build_info(re: *mut Regexp) -> *mut PrefilterInfo {
        if EXTRA_DEBUG {
            {
                rt::temp!(t, LogMessage);
                rt::temp!(t_2, string);
                construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 506);
                rt::zeroed!(Voidify).and(shl(
                    LogMessage::shl_i8::<23>(
                        LogMessage::internal_stream(t.live()),
                        rt::literal(b"BuildPrefilter::Info: \0"),
                    ),
                    {
                        Regexp::to_string(t_2.p(), re);
                        t_2.live()
                    },
                ));
            }
        }
        let latin1 = bitand(Regexp::parse_flags(re), Regexp::LATIN1) != 0;
        rt::scoped!(InfoWalker, w = InfoWalker::new(latin1));
        let info = RegexpWalker::<*mut PrefilterInfo>::walk_exponential(
            &raw mut w.base,
            re,
            std::ptr::null_mut::<PrefilterInfo>(),
            100000,
        );
        if RegexpWalker::<*mut PrefilterInfo>::stopped_early(&raw mut w.base) {
            if !info.is_null() {
                PrefilterInfo::destroy(info);
                rt::operator_delete(info as *mut rt::c_void);
            }
            return std::ptr::null_mut::<PrefilterInfo>();
        }
        info
    }
}

impl InfoWalker {
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, parent_arg: *mut PrefilterInfo) -> *mut PrefilterInfo {
        PrefilterInfo::any_match()
    }

    /// Constructs the Prefilter::Info for the given regular expression.
    /// Assumes re is simplified.
    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut PrefilterInfo,
        pre_arg: *mut PrefilterInfo,
        child_args: *mut *mut PrefilterInfo,
        nchild_args: i32,
    ) -> *mut PrefilterInfo {
        let mut info = std::ptr::null_mut::<PrefilterInfo>();
        match Regexp::op(re) {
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
                if Self::latin1(this) {
                    info = PrefilterInfo::literal_latin1(Regexp::rune(re));
                } else {
                    info = PrefilterInfo::literal(Regexp::rune(re));
                }
            }
            REGEXP_LITERAL_STRING => 'switch: {
                if Regexp::nrunes(re) == 0 {
                    info = PrefilterInfo::no_match();
                    break 'switch;
                }
                if Self::latin1(this) {
                    info = PrefilterInfo::literal_latin1(*Regexp::runes(re).add(0));
                    let mut i: i32 = 1;
                    while i < Regexp::nrunes(re) {
                        info = PrefilterInfo::concat(
                            info,
                            PrefilterInfo::literal_latin1(*Regexp::runes(re).offset(i as isize)),
                        );
                        i += 1;
                    }
                } else {
                    info = PrefilterInfo::literal(*Regexp::runes(re).add(0));
                    let mut i: i32 = 1;
                    while i < Regexp::nrunes(re) {
                        info =
                            PrefilterInfo::concat(info, PrefilterInfo::literal(*Regexp::runes(re).offset(i as isize)));
                        i += 1;
                    }
                }
            }
            REGEXP_CONCAT => {
                // Accumulate in info.
                // Exact is concat of recent contiguous exact nodes.
                info = std::ptr::null_mut::<PrefilterInfo>();
                let mut exact: *mut PrefilterInfo = std::ptr::null_mut::<PrefilterInfo>();
                for i in 0..nchild_args {
                    let ci = *child_args.offset(i as isize); // child info
                    if !PrefilterInfo::is_exact(ci)
                        || (!exact.is_null()
                            && SetStringLengthThenLex::size(PrefilterInfo::exact(ci))
                                .wrapping_mul(SetStringLengthThenLex::size(PrefilterInfo::exact(exact)))
                                > 16)
                    {
                        // Exact run is over.
                        info = PrefilterInfo::and(info, exact);
                        exact = std::ptr::null_mut::<PrefilterInfo>();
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
                info = PrefilterInfo::c_class(Regexp::cc(re), Self::latin1(this));
            }
            REGEXP_CAPTURE => {
                // These don't affect the set of matching strings.
                info = *child_args.add(0);
            }
            _ => {
                info = PrefilterInfo::empty_string();
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                        536,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_v(
                        LogMessage::shl_i8::<15>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"Bad regexp op \0"),
                        ),
                        &Regexp::op(re),
                    ));
                }
            }
        }
        if EXTRA_DEBUG {
            {
                rt::temp!(t, LogMessage);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 639);
                rt::zeroed!(Voidify).and(shl(
                    LogMessage::shl_i8::<3>(
                        shl(
                            LogMessage::shl_i8::<11>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"BuildInfo \0"),
                            ),
                            {
                                Regexp::to_string(t_2.p(), re);
                                t_2.live()
                            },
                        ),
                        rt::literal(b": \0"),
                    ),
                    {
                        if !info.is_null() {
                            PrefilterInfo::to_string(t_3.p(), info);
                        } else {
                            *t_3.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_3.live()
                    },
                ));
            }
        }
        info
    }
}

impl Prefilter {
    pub unsafe fn from_regexp(re: *mut Regexp) -> *mut Self {
        if re.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let simple = Regexp::simplify(re);
        if simple.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let info = Self::build_info(simple);
        Regexp::decref(simple);
        if info.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let m = PrefilterInfo::take_match(info);
        if !info.is_null() {
            PrefilterInfo::destroy(info);
            rt::operator_delete(info as *mut rt::c_void);
        }
        m
    }

    /// Returns a readable debug string of the prefilter.
    pub unsafe fn debug_string(ret: *mut string, this: *const Self) {
        match (*this).op {
            PrefilterOp::NONE => {
                *ret = string::with_s(c"*no-matches*".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            PrefilterOp::ATOM => {
                *ret = string::new_copy(&raw const (*this).atom);
            }
            PrefilterOp::ALL => {
                *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            }
            PrefilterOp::AND => {
                *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                let _s = rt::guard(ret);
                let mut i: usize = 0;
                while i < vector::<*mut Self, allocator<*mut Self>>::size((*this).subs) {
                    if i > 0 {
                        string::add_assign_2(ret, c" ".as_ptr());
                    }
                    let sub = *vector::<*mut Self, allocator<*mut Self>>::index_mut((*this).subs, i);
                    {
                        rt::temp!(t, string);
                        if !sub.is_null() {
                            Self::debug_string(t.p(), sub);
                        } else {
                            *t.p() = string::with_s(c"<nil>".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        string::add_assign(ret, t.live());
                    }
                    i += 1;
                }
                core::mem::forget(_s);
            }
            PrefilterOp::OR => {
                *ret = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                let _s = rt::guard(ret);
                let mut i: usize = 0;
                while i < vector::<*mut Self, allocator<*mut Self>>::size((*this).subs) {
                    if i > 0 {
                        string::add_assign_2(ret, c"|".as_ptr());
                    }
                    let sub = *vector::<*mut Self, allocator<*mut Self>>::index_mut((*this).subs, i);
                    {
                        rt::temp!(t, string);
                        if !sub.is_null() {
                            Self::debug_string(t.p(), sub);
                        } else {
                            *t.p() = string::with_s(c"<nil>".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        string::add_assign(ret, t.live());
                    }
                    i += 1;
                }
                string::add_assign_2(ret, c")".as_ptr());
                core::mem::forget(_s);
            }
        }
    }

    /// Given a RE2, return a Prefilter. The caller takes ownership of
    /// the Prefilter and should deallocate it. Returns NULL if Prefilter
    /// cannot be formed.
    pub unsafe fn from_re2(re2: *const RE2) -> *mut Self {
        if re2.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let regexp = RE2::regexp(re2);
        if regexp.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        Self::from_regexp(regexp)
    }
}

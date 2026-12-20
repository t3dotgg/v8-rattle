// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/prefilter.cc, third_party/re2/src/re2/prefilter.h

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr_op_ne_T_T_76893, __tree_const_iterator_string_3d7e, __tree_node_string_void_ptr};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_Prefilter_ptr;
use crate::lib::set::set_string_LengthThenLex;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_19611;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_Op;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};
use crate::third_party::re2::src::re2::parse::{ApplyFold, LookupCaseFold};
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, Regexp, kRegexpAlternate, kRegexpAnyByte, kRegexpAnyChar, kRegexpBeginLine, kRegexpBeginText,
    kRegexpCapture, kRegexpCharClass, kRegexpConcat, kRegexpEmptyMatch, kRegexpEndLine, kRegexpEndText, kRegexpLiteral,
    kRegexpLiteralString, kRegexpNoMatch, kRegexpNoWordBoundary, kRegexpPlus, kRegexpQuest, kRegexpStar,
    kRegexpWordBoundary, op_and,
};
use crate::third_party::re2::src::re2::unicode_casefold::{CaseFold, num_unicode_tolower, unicode_tolower};
use crate::third_party::re2::src::re2::walker::Regexp_Walker;
use crate::third_party::re2::src::util::rune::runetochar;
use crate::third_party::re2::src::util::utf::{Runeself, UTFmax};

pub const ExtraDebug: bool = false;

impl Prefilter {
    /// Initializes a Prefilter, allocating subs_ as necessary.
    pub unsafe fn ctor(this: *mut Self, op: Prefilter_Op) {
        <basic_string<i8>>::ctor(&raw mut (*this).atom_);
        (*this).op_ = op;
        (*this).subs_ = std::ptr::null_mut::<vector_Prefilter_ptr>();
        if (*this).op_ == Self::AND || (*this).op_ == Self::OR {
            (*this).subs_ = rt::new_at(
                rt::operator_new(size_of::<vector_Prefilter_ptr>()) as *mut vector_Prefilter_ptr,
                vector_Prefilter_ptr::new(),
            );
        }
    }

    /// Destroys a Prefilter.
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).subs_.is_null() {
            let mut i: usize = 0;
            while i < vector_Prefilter_ptr::size((*this).subs_) {
                let p_1 = *vector_Prefilter_ptr::op_index((*this).subs_, i);
                if !p_1.is_null() {
                    Self::dtor(p_1);
                    rt::operator_delete(p_1 as *mut rt::c_void);
                }
                i = i.wrapping_add(1);
            }
            if !(*this).subs_.is_null() {
                vector_Prefilter_ptr::__Cr_dtor_6810b((*this).subs_);
                rt::operator_delete((*this).subs_ as *mut rt::c_void);
            }
            (*this).subs_ = std::ptr::null_mut::<vector_Prefilter_ptr>();
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).atom_);
    }

    /// Simplify if the node is an empty Or or And.
    pub unsafe fn Simplify(this: *mut Self) -> *mut Self {
        if (*this).op_ != Self::AND && (*this).op_ != Self::OR {
            return this;
        }
        // Nothing left in the AND/OR.
        if vector_Prefilter_ptr::empty((*this).subs_) {
            if (*this).op_ == Self::AND {
                (*this).op_ = Self::ALL; // AND of nothing is true
            } else {
                (*this).op_ = Self::NONE; // OR of nothing is false
            }
            return this;
        }
        // Just one subnode: throw away wrapper.
        if vector_Prefilter_ptr::size((*this).subs_) == 1 {
            let a = *vector_Prefilter_ptr::op_index((*this).subs_, 0);
            vector_Prefilter_ptr::__Cr_clear_b473f((*this).subs_);
            if !this.is_null() {
                Self::dtor(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
            return Self::Simplify(a);
        }
        this
    }

    /// Generalized And/Or
    /// Combines two Prefilters together to create an "op" (AND or OR).
    /// The passed Prefilters will be part of the returned Prefilter or deleted.
    /// Does lots of work to avoid creating unnecessarily complicated structures.
    pub unsafe fn AndOr(op: Prefilter_Op, mut a: *mut Self, mut b: *mut Self) -> *mut Self {
        // If a, b can be rewritten as op, do so.
        a = Self::Simplify(a);
        b = Self::Simplify(b);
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
        if Self::op(a) == Self::ALL || Self::op(a) == Self::NONE {
            if (Self::op(a) == Self::ALL && op == Self::AND) || (Self::op(a) == Self::NONE && op == Self::OR) {
                if !a.is_null() {
                    Self::dtor(a);
                    rt::operator_delete(a as *mut rt::c_void);
                }
                return b;
            } else {
                if !b.is_null() {
                    Self::dtor(b);
                    rt::operator_delete(b as *mut rt::c_void);
                }
                return a;
            }
        }
        // If a and b match op, merge their contents.
        if Self::op(a) == op && Self::op(b) == op {
            let mut i: usize = 0;
            while i < vector_Prefilter_ptr::size(Self::subs(b)) {
                let bb = *vector_Prefilter_ptr::op_index(Self::subs(b), i);
                vector_Prefilter_ptr::__Cr_push_back_T_7444b(Self::subs(a), bb);
                i = i.wrapping_add(1);
            }
            vector_Prefilter_ptr::__Cr_clear_b473f(Self::subs(b));
            if !b.is_null() {
                Self::dtor(b);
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
            vector_Prefilter_ptr::__Cr_push_back_T_7444b(Self::subs(a), b);
            return a;
        }
        // Otherwise just return the op.
        let c = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(c, op);
        vector_Prefilter_ptr::__Cr_push_back_T_7444b(Self::subs(c), a);
        vector_Prefilter_ptr::__Cr_push_back_T_7444b(Self::subs(c), b);
        c
    }

    /// Combines two prefilters together to create an AND. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn And(a: *mut Self, b: *mut Self) -> *mut Self { Self::AndOr(Self::AND, a, b) }

    /// Combines two prefilters together to create an OR. The passed
    /// Prefilters will be part of the returned Prefilter or deleted.
    pub unsafe fn Or(a: *mut Self, b: *mut Self) -> *mut Self { Self::AndOr(Self::OR, a, b) }

    /// Removes redundant strings from the set. A string is redundant if
    /// any of the other strings appear as a substring. The empty string
    /// is a special case, which is ignored.
    pub unsafe fn SimplifyStringSet(ss: *mut set_string_LengthThenLex) {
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
        let mut i = set_string_LengthThenLex::__Cr_begin_23251::<__tree_node_string_void_ptr>(ss);
        if __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            i,
            set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(ss),
        ) && <basic_string<i8>>::__Cr_empty_const_672c8(
            __tree_const_iterator_string_3d7e::__Cr_op_arrow_const_8eb23(&raw const i),
        ) {
            __tree_const_iterator_string_3d7e::op_inc(&raw mut i);
        }
        while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            i,
            set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(ss),
        ) {
            let mut j = i;
            __tree_const_iterator_string_3d7e::op_inc(&raw mut j);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                j,
                set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(ss),
            ) {
                if <basic_string<i8>>::__Cr_size_const_a6eef(
                    __tree_const_iterator_string_3d7e::__Cr_op_arrow_const_8eb23(&raw const j),
                ) > <basic_string<i8>>::__Cr_size_const_a6eef(
                    __tree_const_iterator_string_3d7e::__Cr_op_arrow_const_8eb23(&raw const i),
                ) && <basic_string<i8>>::find_string_ref(
                    __tree_const_iterator_string_3d7e::__Cr_op_arrow_const_8eb23(&raw const j),
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const i),
                    0,
                ) != usize::MAX
                {
                    j = set_string_LengthThenLex::erase___tree_const_iterator_string_3d7e(ss, j);
                    continue;
                }
                __tree_const_iterator_string_3d7e::op_inc(&raw mut j);
            }
            __tree_const_iterator_string_3d7e::op_inc(&raw mut i);
        }
    }

    pub unsafe fn OrStrings(ss: *mut set_string_LengthThenLex) -> *mut Self {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, Self::NONE);
        let mut or_prefilter = p_1;
        Self::SimplifyStringSet(ss);
        let mut i = set_string_LengthThenLex::__Cr_begin_23251::<__tree_node_string_void_ptr>(ss);
        while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            i,
            set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(ss),
        ) {
            or_prefilter = Self::Or(
                or_prefilter,
                Self::FromString(__tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const i)),
            );
            __tree_const_iterator_string_3d7e::op_inc(&raw mut i);
        }
        or_prefilter
    }
}

pub unsafe fn ToLowerRune(mut r: i32) -> i32 {
    if r < Runeself as i32 {
        if b'A' as i32 <= r && r <= b'Z' as i32 {
            r = r.wrapping_add(b'a' as i32 - b'A' as i32);
        }
        return r;
    }
    let f = LookupCaseFold(unicode_tolower.p() as *const CaseFold, *num_unicode_tolower.p(), r);
    if f.is_null() || r < (*f).lo {
        return r;
    }
    ApplyFold(f, r)
}

pub unsafe fn ToLowerRuneLatin1(mut r: i32) -> i32 {
    if b'A' as i32 <= r && r <= b'Z' as i32 {
        r = r.wrapping_add(b'a' as i32 - b'A' as i32);
    }
    r
}

impl Prefilter {
    pub unsafe fn FromString(str_: *const basic_string<i8>) -> *mut Self {
        let m = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(m, Self::ATOM);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*m).atom_, str_);
        m
    }
}

/// Information about a regexp used during computation of Prefilter.
/// Can be thought of as information about the set of strings matching
/// the given regular expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter_Info {
    pub exact_: set_string_LengthThenLex,
    /// When is_exact_ is true, the strings that match
    /// are placed in exact_. When it is no longer an exact
    /// set of strings that match this RE, then is_exact_
    /// is false and the match_ contains the required match
    /// criteria.
    pub is_exact_: bool,
    /// Accumulated Prefilter query that any
    /// match for this regexp is guaranteed to match.
    pub match_: *mut Prefilter,
}

impl Prefilter_Info {
    #[inline]
    pub unsafe fn exact(this: *mut Self) -> *mut set_string_LengthThenLex { &raw mut (*this).exact_ }

    #[inline]
    pub unsafe fn is_exact(this: *const Self) -> bool { (*this).is_exact_ }

    pub unsafe fn ctor(this: *mut Self) {
        set_string_LengthThenLex::ctor(&raw mut (*this).exact_);
        (*this).is_exact_ = false;
        (*this).match_ = std::ptr::null_mut::<Prefilter>();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).match_.is_null() {
            Prefilter::dtor((*this).match_);
            rt::operator_delete((*this).match_ as *mut rt::c_void);
        }
        set_string_LengthThenLex::__Cr_dtor_f64a5(&raw mut (*this).exact_);
    }

    /// Caller takes ownership of the Prefilter.
    pub unsafe fn TakeMatch(this: *mut Self) -> *mut Prefilter {
        if (*this).is_exact_ {
            (*this).match_ = Prefilter::OrStrings(&raw mut (*this).exact_);
            (*this).is_exact_ = false;
        }
        let m = (*this).match_;
        (*this).match_ = std::ptr::null_mut::<Prefilter>();
        m
    }

    /// Format Info as a string.
    /// Format a Info in string form.
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *mut Self) {
        if (*this).is_exact_ {
            let mut n: i32 = 0;
            <basic_string<i8>>::ctor(ret);
            let _s = rt::guard(ret);
            let mut i =
                set_string_LengthThenLex::__Cr_begin_23251::<__tree_node_string_void_ptr>(&raw mut (*this).exact_);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                i,
                set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(&raw mut (*this).exact_),
            ) {
                let is_1 = n > 0;
                n = n.wrapping_add(1);
                if is_1 {
                    <basic_string<i8>>::op_add_assign_i8_ptr(ret, c",".as_ptr());
                }
                <basic_string<i8>>::op_add_assign_string_ref(
                    ret,
                    __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const i),
                );
                __tree_const_iterator_string_3d7e::op_inc(&raw mut i);
            }
            core::mem::forget(_s);
            return;
        }
        if !(*this).match_.is_null() {
            Prefilter::DebugString(ret, (*this).match_);
            return;
        }
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

impl Prefilter {
    /// Adds the cross-product of a and b to dst.
    /// (For each string i in a and j in b, add i+j.)
    pub unsafe fn CrossProduct(
        a: *const set_string_LengthThenLex,
        b: *const set_string_LengthThenLex,
        dst: *mut set_string_LengthThenLex,
    ) {
        let mut i = set_string_LengthThenLex::__Cr_begin_const_c3da7::<__tree_node_string_void_ptr>(a);
        while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
            i,
            set_string_LengthThenLex::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(a),
        ) {
            let mut j = set_string_LengthThenLex::__Cr_begin_const_c3da7::<__tree_node_string_void_ptr>(b);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                j,
                set_string_LengthThenLex::__Cr_end_const_3a711::<__tree_node_string_void_ptr>(b),
            ) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
                        t_1.p(),
                        __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const i),
                        __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const j),
                    );
                    set_string_LengthThenLex::__Cr_insert_string_ref_a2104(dst, t_1.live());
                }
                __tree_const_iterator_string_3d7e::op_inc(&raw mut j);
            }
            __tree_const_iterator_string_3d7e::op_inc(&raw mut i);
        }
    }
}

impl Prefilter_Info {
    /// Concats a and b. Requires that both are exact sets.
    /// Forms an exact set that is a crossproduct of a and b.
    pub unsafe fn Concat(a: *mut Self, b: *mut Self) -> *mut Self {
        if a.is_null() {
            return b;
        }
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(ab);
        Prefilter::CrossProduct(&raw const (*a).exact_, &raw const (*b).exact_, &raw mut (*ab).exact_);
        (*ab).is_exact_ = true;
        if !a.is_null() {
            Self::dtor(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::dtor(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// Constructs an inexact Info for ab given a and b.
    /// Used only when a or b is not exact or when the
    /// exact cross product is likely to be too big.
    pub unsafe fn And(a: *mut Self, b: *mut Self) -> *mut Self {
        if a.is_null() {
            return b;
        }
        if b.is_null() {
            return a;
        }
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(ab);
        (*ab).match_ = Prefilter::And(Self::TakeMatch(a), Self::TakeMatch(b));
        (*ab).is_exact_ = false;
        if !a.is_null() {
            Self::dtor(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::dtor(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// More constructors.  They delete their Info* arguments.
    /// Constructs Info for a|b given a and b.
    pub unsafe fn Alt(mut a: *mut Self, mut b: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(ab);
        if (*a).is_exact_ && (*b).is_exact_ {
            // Avoid string copies by moving the larger exact_ set into
            // ab directly, then merge in the smaller set.
            if set_string_LengthThenLex::__Cr_size_const_35003(&raw const (*a).exact_)
                < set_string_LengthThenLex::__Cr_size_const_35003(&raw const (*b).exact_)
            {
                __Cr_swap_T_T_41_4e003::<*mut Self>(&raw mut a, &raw mut b);
            }
            set_string_LengthThenLex::__Cr_op_assign_T_027f1(&raw mut (*ab).exact_, &raw mut (*a).exact_);
            set_string_LengthThenLex::insert_b9fb(
                &raw mut (*ab).exact_,
                set_string_LengthThenLex::__Cr_begin_23251::<__tree_node_string_void_ptr>(&raw mut (*b).exact_),
                set_string_LengthThenLex::__Cr_end_f4c17::<__tree_node_string_void_ptr>(&raw mut (*b).exact_),
            );
            (*ab).is_exact_ = true;
        } else {
            // Either a or b has is_exact_ = false. If the other
            // one has is_exact_ = true, we move it to match_ and
            // then create a OR of a,b. The resulting Info has
            // is_exact_ = false.
            (*ab).match_ = Prefilter::Or(Self::TakeMatch(a), Self::TakeMatch(b));
            (*ab).is_exact_ = false;
        }
        if !a.is_null() {
            Self::dtor(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        if !b.is_null() {
            Self::dtor(b);
            rt::operator_delete(b as *mut rt::c_void);
        }
        ab
    }

    /// Constructs Info for a? given a.
    pub unsafe fn Quest(a: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(ab);
        (*ab).is_exact_ = false;
        let p_2 = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::ctor(p_2, Prefilter::ALL);
        (*ab).match_ = p_2;
        if !a.is_null() {
            Self::dtor(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        ab
    }

    /// Constructs Info for a* given a.
    /// Same as a? -- not much to do.
    pub unsafe fn Star(a: *mut Self) -> *mut Self { Self::Quest(a) }

    /// Constructs Info for a+ given a. If a was exact set, it isn't
    /// anymore.
    pub unsafe fn Plus(a: *mut Self) -> *mut Self {
        let ab = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(ab);
        (*ab).match_ = Self::TakeMatch(a);
        (*ab).is_exact_ = false;
        if !a.is_null() {
            Self::dtor(a);
            rt::operator_delete(a as *mut rt::c_void);
        }
        ab
    }
}

pub unsafe fn RuneToString(ret: *mut basic_string<i8>, r: i32) {
    let mut buf = rt::room!([i8; UTFmax as usize]);
    let n = runetochar(&raw mut buf as *mut i8, &raw const r);
    <basic_string<i8>>::ctor_i8_ptr(ret, &raw mut buf as *const i8, n as usize, rt::zeroed!(allocator<i8>));
}

pub unsafe fn RuneToStringLatin1(ret: *mut basic_string<i8>, r: i32) {
    let c = (r & 0xff) as i8;
    <basic_string<i8>>::ctor_i8_ptr(ret, &raw const c, 1, rt::zeroed!(allocator<i8>));
}

impl Prefilter_Info {
    /// Constructs Info for literal rune.
    pub unsafe fn Literal(r: i32) -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        {
            rt::temp!(t_2, basic_string<i8>);
            RuneToString(t_2.p(), ToLowerRune(r));
            set_string_LengthThenLex::__Cr_insert_string_ref_a2104(&raw mut (*info).exact_, t_2.live());
        }
        (*info).is_exact_ = true;
        info
    }

    /// Constructs Info for literal rune for Latin1 encoded string.
    pub unsafe fn LiteralLatin1(r: i32) -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        {
            rt::temp!(t_2, basic_string<i8>);
            RuneToStringLatin1(t_2.p(), ToLowerRuneLatin1(r));
            set_string_LengthThenLex::__Cr_insert_string_ref_a2104(&raw mut (*info).exact_, t_2.live());
        }
        (*info).is_exact_ = true;
        info
    }

    /// Constructs Info for dot (any character) or \C (any byte).
    pub unsafe fn AnyCharOrAnyByte() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        let p_2 = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::ctor(p_2, Prefilter::ALL);
        (*info).match_ = p_2;
        info
    }

    /// Constructs Prefilter::Info for no possible match.
    pub unsafe fn NoMatch() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        let p_2 = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::ctor(p_2, Prefilter::NONE);
        (*info).match_ = p_2;
        info
    }

    /// Constructs Prefilter::Info for any possible match.
    /// This Prefilter::Info is valid for any regular expression,
    /// since it makes no assertions whatsoever about the
    /// strings being matched.
    pub unsafe fn AnyMatch() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        let p_2 = rt::operator_new(size_of::<Prefilter>()) as *mut Prefilter;
        Prefilter::ctor(p_2, Prefilter::ALL);
        (*info).match_ = p_2;
        info
    }

    /// Constructs Prefilter::Info for just the empty string.
    pub unsafe fn EmptyString() -> *mut Self {
        let info = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(info);
        (*info).is_exact_ = true;
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            set_string_LengthThenLex::__Cr_insert_string_ref_a2104(&raw mut (*info).exact_, t_2.live());
        }
        info
    }

    pub unsafe fn CClass(cc: *mut CharClass, latin1: bool) -> *mut Self {
        if ExtraDebug {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 455);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<15>(
                    LogMessage::InternalStream(t_1.live()),
                    c"CharClassInfo:".as_ptr() as *const [i8; 15],
                ));
            }
            let mut i = CharClass::begin(cc);
            while i != CharClass::end(cc) {
                {
                    rt::temp!(t_2, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 457);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                        LogMessage::op_shl_i8_array_ref::<2>(
                            LogMessage::op_shl_i32(
                                LogMessage::op_shl_i8_array_ref::<3>(
                                    LogMessage::InternalStream(t_2.live()),
                                    c"  ".as_ptr() as *const [i8; 3],
                                ),
                                (*i).lo,
                            ),
                            c"-".as_ptr() as *const [i8; 2],
                        ),
                        (*i).hi,
                    ));
                }
                i = i.add(1);
            }
        }
        // If the class is too large, it's okay to overestimate.
        if CharClass::size(cc) > 10 {
            return Self::AnyCharOrAnyByte();
        }
        let a = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(a);
        let mut i = CharClass::begin(cc);
        while i != CharClass::end(cc) {
            let mut r = (*i).lo;
            while r <= (*i).hi {
                if latin1 {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        RuneToStringLatin1(t_4.p(), ToLowerRuneLatin1(r));
                        set_string_LengthThenLex::__Cr_insert_string_ref_a2104(&raw mut (*a).exact_, t_4.live());
                    }
                } else {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        RuneToString(t_5.p(), ToLowerRune(r));
                        set_string_LengthThenLex::__Cr_insert_string_ref_a2104(&raw mut (*a).exact_, t_5.live());
                    }
                }
                r = r.wrapping_add(1);
            }
            i = i.add(1);
        }
        (*a).is_exact_ = true;
        if ExtraDebug {
            {
                rt::temp!(t_6, LogMessage);
                rt::temp!(t_7, basic_string<i8>);
                ctor_i8_ptr_i32_ErrorTag(t_6.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 478);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                    LogMessage::op_shl_i8_array_ref::<4>(
                        LogMessage::InternalStream(t_6.live()),
                        c" = ".as_ptr() as *const [i8; 4],
                    ),
                    {
                        Self::ToString(t_7.p(), a);
                        t_7.live()
                    },
                ));
            }
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter_Info_Walker {
    pub base: Regexp_Walker<*mut Prefilter_Info>,
    pub latin1_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter_Info_Walker_vtable {
    pub destroy: unsafe fn(*mut Prefilter_Info_Walker),
    pub delete: unsafe fn(*mut Prefilter_Info_Walker),
    pub PreVisit:
        unsafe fn(*mut Prefilter_Info_Walker, *mut Regexp, *mut Prefilter_Info, *mut bool) -> *mut Prefilter_Info,
    pub PostVisit: unsafe fn(
        *mut Prefilter_Info_Walker,
        *mut Regexp,
        *mut Prefilter_Info,
        *mut Prefilter_Info,
        *mut *mut Prefilter_Info,
        i32,
    ) -> *mut Prefilter_Info,
    pub Copy_: unsafe fn(*mut Prefilter_Info_Walker, *mut Prefilter_Info) -> *mut Prefilter_Info,
    pub ShortVisit: unsafe fn(*mut Prefilter_Info_Walker, *mut Regexp, *mut Prefilter_Info) -> *mut Prefilter_Info,
}

impl rt::Destroy for Prefilter_Info_Walker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Prefilter_Info_Walker) { Prefilter_Info_Walker::dtor(this) }
}

pub static Prefilter_Info_Walker_VTABLE: rt::Const<(rt::VTable<Prefilter_Info_Walker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Prefilter_Info_Walker_vtable {
            destroy: Prefilter_Info_Walker::dtor,
            delete: |p0| unsafe {
                Prefilter_Info_Walker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: |p0, p1, p2, p3| unsafe {
                Regexp_Walker::<*mut Prefilter_Info>::PreVisit_Info_ptr(
                    p0 as *mut Regexp_Walker<*mut Prefilter_Info>,
                    p1,
                    p2,
                    p3,
                )
            },
            PostVisit: Prefilter_Info_Walker::PostVisit,
            Copy_: |p0, p1| unsafe {
                Regexp_Walker::<*mut Prefilter_Info>::Copy__Info_ptr(p0 as *mut Regexp_Walker<*mut Prefilter_Info>, p1)
            },
            ShortVisit: Prefilter_Info_Walker::ShortVisit,
        },
    },));

impl Prefilter_Info_Walker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Regexp_Walker::<*mut Prefilter_Info>::re2_dtor_a7e49(this as *mut Regexp_Walker<*mut Prefilter_Info>);
    }

    #[inline]
    pub unsafe fn new(latin1: bool) -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<*mut Prefilter_Info>), latin1_: false };
        Regexp_Walker::<*mut Prefilter_Info>::re2_ctor_75dab(&raw mut this as *mut Regexp_Walker<*mut Prefilter_Info>);
        this.base.vptr = &raw const Prefilter_Info_Walker_VTABLE.0.0.slots as *const rt::Table;
        this.latin1_ = latin1;
        this
    }

    #[inline]
    pub unsafe fn latin1(this: *mut Self) -> bool { (*this).latin1_ }
}

impl Prefilter {
    pub unsafe fn BuildInfo(re: *mut Regexp) -> *mut Prefilter_Info {
        if ExtraDebug {
            {
                rt::temp!(t_1, LogMessage);
                rt::temp!(t_2, basic_string<i8>);
                ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 506);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                    LogMessage::op_shl_i8_array_ref::<23>(
                        LogMessage::InternalStream(t_1.live()),
                        c"BuildPrefilter::Info: ".as_ptr() as *const [i8; 23],
                    ),
                    {
                        Regexp::ToString(t_2.p(), re);
                        t_2.live()
                    },
                ));
            }
        }
        let latin1 = op_and(Regexp::parse_flags(re), Regexp::Latin1) != 0;
        let mut w = Prefilter_Info_Walker::new(latin1);
        let _w = rt::guard(&raw mut w);
        let info = Regexp_Walker::<*mut Prefilter_Info>::WalkExponential_Info_ptr(
            &raw mut w.base,
            re,
            std::ptr::null_mut::<Prefilter_Info>(),
            100000,
        );
        if Regexp_Walker::<*mut Prefilter_Info>::stopped_early(&raw mut w.base) {
            if !info.is_null() {
                Prefilter_Info::dtor(info);
                rt::operator_delete(info as *mut rt::c_void);
            }
            return std::ptr::null_mut::<Prefilter_Info>();
        }
        info
    }
}

impl Prefilter_Info_Walker {
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Prefilter_Info) -> *mut Prefilter_Info {
        Prefilter_Info::AnyMatch()
    }

    /// Constructs the Prefilter::Info for the given regular expression.
    /// Assumes re is simplified.
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Prefilter_Info,
        pre_arg: *mut Prefilter_Info,
        child_args: *mut *mut Prefilter_Info,
        nchild_args: i32,
    ) -> *mut Prefilter_Info {
        let mut info = std::ptr::null_mut::<Prefilter_Info>();
        match Regexp::op(re) {
            kRegexpNoMatch => {
                info = Prefilter_Info::NoMatch();
            }
            // These ops match the empty string:
            // anywhere
            // at beginning of line
            // at end of line
            // at beginning of text
            // at end of text
            // at word boundary
            // not at word boundary
            kRegexpEmptyMatch
            | kRegexpBeginLine
            | kRegexpEndLine
            | kRegexpBeginText
            | kRegexpEndText
            | kRegexpWordBoundary
            | kRegexpNoWordBoundary => {
                info = Prefilter_Info::EmptyString();
            }
            kRegexpLiteral => {
                if Self::latin1(this) {
                    info = Prefilter_Info::LiteralLatin1(Regexp::rune(re));
                } else {
                    info = Prefilter_Info::Literal(Regexp::rune(re));
                }
            }
            kRegexpLiteralString => 'switch: {
                if Regexp::nrunes(re) == 0 {
                    info = Prefilter_Info::NoMatch();
                    break 'switch;
                }
                if Self::latin1(this) {
                    info = Prefilter_Info::LiteralLatin1(*Regexp::runes(re).add(0));
                    let mut i: i32 = 1;
                    while i < Regexp::nrunes(re) {
                        info = Prefilter_Info::Concat(
                            info,
                            Prefilter_Info::LiteralLatin1(*Regexp::runes(re).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                } else {
                    info = Prefilter_Info::Literal(*Regexp::runes(re).add(0));
                    let mut i: i32 = 1;
                    while i < Regexp::nrunes(re) {
                        info = Prefilter_Info::Concat(
                            info,
                            Prefilter_Info::Literal(*Regexp::runes(re).offset(i as isize)),
                        );
                        i = i.wrapping_add(1);
                    }
                }
            }
            kRegexpConcat => {
                // Accumulate in info.
                // Exact is concat of recent contiguous exact nodes.
                info = std::ptr::null_mut::<Prefilter_Info>();
                let mut exact: *mut Prefilter_Info = std::ptr::null_mut::<Prefilter_Info>();
                for i in 0..nchild_args {
                    let ci = *child_args.offset(i as isize); // child info
                    if !Prefilter_Info::is_exact(ci)
                        || (!exact.is_null()
                            && set_string_LengthThenLex::__Cr_size_const_35003(Prefilter_Info::exact(ci)).wrapping_mul(
                                set_string_LengthThenLex::__Cr_size_const_35003(Prefilter_Info::exact(exact)),
                            ) > 16)
                    {
                        // Exact run is over.
                        info = Prefilter_Info::And(info, exact);
                        exact = std::ptr::null_mut::<Prefilter_Info>();
                        // Add this child's info.
                        info = Prefilter_Info::And(info, ci);
                    } else {
                        // Append to exact run.
                        exact = Prefilter_Info::Concat(exact, ci);
                    }
                }
                info = Prefilter_Info::And(info, exact);
            }
            kRegexpAlternate => {
                info = *child_args.add(0);
                for i in 1..nchild_args {
                    info = Prefilter_Info::Alt(info, *child_args.offset(i as isize));
                }
            }
            kRegexpStar => {
                info = Prefilter_Info::Star(*child_args.add(0));
            }
            kRegexpQuest => {
                info = Prefilter_Info::Quest(*child_args.add(0));
            }
            kRegexpPlus => {
                info = Prefilter_Info::Plus(*child_args.add(0));
            }
            kRegexpAnyChar | kRegexpAnyByte => {
                // Claim nothing, except that it's not empty.
                info = Prefilter_Info::AnyCharOrAnyByte();
            }
            kRegexpCharClass => {
                info = Prefilter_Info::CClass(Regexp::cc(re), Self::latin1(this));
            }
            kRegexpCapture => {
                // These don't affect the set of matching strings.
                info = *child_args.add(0);
            }
            _ => {
                info = Prefilter_Info::EmptyString();
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                        536,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<15>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Bad regexp op ".as_ptr() as *const [i8; 15],
                        ),
                        &Regexp::op(re),
                    ));
                }
            }
        }
        if ExtraDebug {
            {
                rt::temp!(t_2, LogMessage);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(), 639);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                    LogMessage::op_shl_i8_array_ref::<3>(
                        op_shl(
                            LogMessage::op_shl_i8_array_ref::<11>(
                                LogMessage::InternalStream(t_2.live()),
                                c"BuildInfo ".as_ptr() as *const [i8; 11],
                            ),
                            {
                                Regexp::ToString(t_3.p(), re);
                                t_3.live()
                            },
                        ),
                        c": ".as_ptr() as *const [i8; 3],
                    ),
                    {
                        if !info.is_null() {
                            Prefilter_Info::ToString(t_4.p(), info);
                        } else {
                            <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_4.live()
                    },
                ));
            }
        }
        info
    }
}

impl Prefilter {
    pub unsafe fn FromRegexp(re: *mut Regexp) -> *mut Self {
        if re.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let simple = Regexp::Simplify(re);
        if simple.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let info = Self::BuildInfo(simple);
        Regexp::Decref(simple);
        if info.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let m = Prefilter_Info::TakeMatch(info);
        if !info.is_null() {
            Prefilter_Info::dtor(info);
            rt::operator_delete(info as *mut rt::c_void);
        }
        m
    }

    /// Returns a readable debug string of the prefilter.
    pub unsafe fn DebugString(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).op_ {
            Self::NONE => {
                <basic_string<i8>>::ctor_0(ret, c"*no-matches*".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Self::ATOM => {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).atom_);
            }
            Self::ALL => {
                <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            }
            Self::AND => {
                <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                let _s = rt::guard(ret);
                let mut i: usize = 0;
                while i < vector_Prefilter_ptr::size((*this).subs_) {
                    if i > 0 {
                        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c" ".as_ptr());
                    }
                    let sub = *vector_Prefilter_ptr::op_index((*this).subs_, i);
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        if !sub.is_null() {
                            Self::DebugString(t_2.p(), sub);
                        } else {
                            <basic_string<i8>>::ctor_0(t_2.p(), c"<nil>".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
                    }
                    i = i.wrapping_add(1);
                }
                core::mem::forget(_s);
            }
            Self::OR => {
                <basic_string<i8>>::ctor_0(ret, c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                let _s_2 = rt::guard(ret);
                let mut i: usize = 0;
                while i < vector_Prefilter_ptr::size((*this).subs_) {
                    if i > 0 {
                        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"|".as_ptr());
                    }
                    let sub = *vector_Prefilter_ptr::op_index((*this).subs_, i);
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        if !sub.is_null() {
                            Self::DebugString(t_3.p(), sub);
                        } else {
                            <basic_string<i8>>::ctor_0(t_3.p(), c"<nil>".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        <basic_string<i8>>::op_add_assign_string_ref(ret, t_3.live());
                    }
                    i = i.wrapping_add(1);
                }
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c")".as_ptr());
                core::mem::forget(_s_2);
            }
            _ => {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/prefilter.cc".as_ptr(),
                        667,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<35>(
                            LogMessage::InternalStream(t_1.live()),
                            c"Bad op in Prefilter::DebugString: ".as_ptr() as *const [i8; 35],
                        ),
                        &raw const (*this).op_,
                    ));
                }
                StrFormat_Op(
                    ret,
                    &str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"op%d".as_ptr()),
                    (*this).op_,
                );
            }
        }
    }

    /// Given a RE2, return a Prefilter. The caller takes ownership of
    /// the Prefilter and should deallocate it. Returns NULL if Prefilter
    /// cannot be formed.
    pub unsafe fn FromRE2(re2: *const RE2) -> *mut Self {
        if re2.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let regexp = RE2::Regexp(re2);
        if regexp.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        Self::FromRegexp(regexp)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter {
    /// Kind of Prefilter.
    pub op_: Prefilter_Op,
    /// Sub-matches for AND or OR Prefilter.
    pub subs_: *mut vector_Prefilter_ptr,
    /// Actual string to match in leaf node.
    pub atom_: basic_string<i8>,
    /// If different prefilters have the same string atom, or if they are
    /// structurally the same (e.g., OR of same atom strings) they are
    /// considered the same unique nodes. This is the id for each unique
    /// node. This field is populated with a unique id for every node,
    /// and -1 for duplicate nodes.
    pub unique_id_: i32,
}

// Instead of using Prefilter directly, use FilteredRE2; see filtered_re2.h

pub type Prefilter_Op = u32;
impl Prefilter {
    /// Everything matches
    pub const ALL: Prefilter_Op = 0;
    /// Nothing matches
    pub const NONE: Prefilter_Op = 1;
    /// The string atom() must match
    pub const ATOM: Prefilter_Op = 2;
    /// All in subs() must match
    pub const AND: Prefilter_Op = 3;
    /// One of subs() must match
    pub const OR: Prefilter_Op = 4;

    #[inline]
    pub unsafe fn op(this: *mut Self) -> Prefilter_Op { (*this).op_ }

    #[inline]
    pub unsafe fn atom(this: *const Self) -> *const basic_string<i8> { &raw const (*this).atom_ }

    #[inline]
    pub unsafe fn set_unique_id(this: *mut Self, id: i32) { (*this).unique_id_ = id; }

    #[inline]
    pub unsafe fn unique_id(this: *const Self) -> i32 { (*this).unique_id_ }

    /// The children of the Prefilter node.
    #[inline]
    pub unsafe fn subs(this: *mut Self) -> *mut vector_Prefilter_ptr { (*this).subs_ }
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(mut h: MixingHashState, a: *const Prefilter) -> MixingHashState {
    h = HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<Prefilter_Op>(
        h,
        &raw const (*a).op_,
    );
    if (*a).op_ == Prefilter::ATOM {
        h = HashStateBase_MixingHashState::combine_string(h, &raw const (*a).atom_);
    } else if (*a).op_ == Prefilter::AND || (*a).op_ == Prefilter::OR {
        h = HashStateBase_MixingHashState::combine_usize(h, &vector_Prefilter_ptr::size((*a).subs_));
        let mut i: usize = 0;
        while i < vector_Prefilter_ptr::size((*a).subs_) {
            h = HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<i32>(
                h,
                &raw const (**vector_Prefilter_ptr::op_index((*a).subs_, i)).unique_id_,
            );
            i = i.wrapping_add(1);
        }
    }
    h
}

#[inline]
pub unsafe fn op_eq(a: *const Prefilter, b: *const Prefilter) -> bool {
    if a == b {
        return true;
    }
    if (*a).op_ != (*b).op_ {
        return false;
    }
    if (*a).op_ == Prefilter::ATOM {
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*a).atom_, &raw const (*b).atom_) {
            return false;
        }
    } else if (*a).op_ == Prefilter::AND || (*a).op_ == Prefilter::OR {
        if vector_Prefilter_ptr::size((*a).subs_) != vector_Prefilter_ptr::size((*b).subs_) {
            return false;
        }
        for i in 0..vector_Prefilter_ptr::size((*a).subs_) {
            if (**vector_Prefilter_ptr::op_index((*a).subs_, i)).unique_id_
                != (**vector_Prefilter_ptr::op_index((*b).subs_, i)).unique_id_
            {
                return false;
            }
        }
    }
    true
}

/// A comparator used to store exact strings. We compare by length,
/// then lexicographically. This ordering makes it easier to reduce the
/// set of strings in SimplifyStringSet.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefilter_LengthThenLex {
    pub _empty: u8,
}

impl Prefilter_LengthThenLex {
    #[inline]
    pub unsafe fn call(self, a: *const basic_string<i8>, b: *const basic_string<i8>) -> bool {
        <basic_string<i8>>::__Cr_size_const_a6eef(a) < <basic_string<i8>>::__Cr_size_const_a6eef(b)
            || (<basic_string<i8>>::__Cr_size_const_a6eef(a) == <basic_string<i8>>::__Cr_size_const_a6eef(b)
                && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    op_cmp_i8_char_traits_i8_allocator_i8_string_ref(a, b),
                    _CmpUnspecifiedParam { _empty: 0 },
                ))
    }
}

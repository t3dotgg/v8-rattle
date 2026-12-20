// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/filtered_re2.cc, third_party/re2/src/re2/filtered_re2.h

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl, op_shl_string_view};
use crate::lib::__memory::unique_ptr::unique_ptr_PrefilterTree;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_RE2_ptr, vector_i32, vector_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree;
use crate::third_party::re2::src::re2::re2::{RE2, RE2_ErrorCode, RE2_Options};

impl FilteredRE2 {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).re2_vec_ = vector_RE2_ptr::new();
        (*this).compiled_ = false;
        let p_1 = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::ctor(p_1);
        (*this).prefilter_tree_ = unique_ptr_PrefilterTree::new_165(p_1);
    }

    pub unsafe fn ctor_i32(this: *mut Self, min_atom_len: i32) {
        (*this).re2_vec_ = vector_RE2_ptr::new();
        (*this).compiled_ = false;
        let p_1 = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::ctor_i32(p_1, min_atom_len);
        (*this).prefilter_tree_ = unique_ptr_PrefilterTree::new_165(p_1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_RE2_ptr::size(&raw const (*this).re2_vec_) {
            let p_1 = *vector_RE2_ptr::op_index(&raw mut (*this).re2_vec_, i);
            if !p_1.is_null() {
                RE2::dtor(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
            i = i.wrapping_add(1);
        }
        unique_ptr_PrefilterTree::__Cr_dtor_ef5a0(&raw mut (*this).prefilter_tree_);
        vector_RE2_ptr::__Cr_dtor_6810b(&raw mut (*this).re2_vec_);
    }

    /// Movable.
    pub unsafe fn ctor_FilteredRE2_ref(this: *mut Self, other: *mut Self) {
        (*this).re2_vec_ = vector_RE2_ptr::__Cr_new_T_8c437(&raw mut (*other).re2_vec_);
        (*this).compiled_ = (*other).compiled_;
        (*this).prefilter_tree_ = unique_ptr_PrefilterTree::new(&raw mut (*other).prefilter_tree_);
        vector_RE2_ptr::__Cr_clear_b473f(&raw mut (*other).re2_vec_);
        vector_RE2_ptr::shrink_to_fit(&raw mut (*other).re2_vec_);
        (*other).compiled_ = false;
        let p_1 = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::ctor(p_1);
        unique_ptr_PrefilterTree::reset_PrefilterTree_ptr(&raw mut (*other).prefilter_tree_, p_1);
    }

    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::dtor(this);
        Self::ctor_FilteredRE2_ref(this, other);
        this
    }

    /// Uses RE2 constructor to create a RE2 object (re). Returns
    /// re->error_code(). If error_code is other than NoError, then re is
    /// deleted and not added to re2_vec_.
    pub unsafe fn Add(
        this: *mut Self,
        pattern: basic_string_view<i8, char_traits_i8>,
        options: *const RE2_Options,
        id: *mut i32,
    ) -> RE2_ErrorCode {
        let re = rt::operator_new(size_of::<RE2>()) as *mut RE2;
        RE2::ctor_string_view_Options_ref(re, pattern, options);
        let code = RE2::error_code(re);
        if !RE2::ok(re) {
            if RE2_Options::log_errors(options) {
                {
                    rt::temp!(t_2, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_2.p(), c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(), 58);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<15>(
                            op_shl_string_view(
                                LogMessage::op_shl_i8_array_ref::<48>(
                                    LogMessage::InternalStream(t_2.live()),
                                    c"Couldn't compile regular expression, skipping: ".as_ptr() as *const [i8; 48],
                                ),
                                pattern,
                            ),
                            c" due to error ".as_ptr() as *const [i8; 15],
                        ),
                        RE2::error(re),
                    ));
                }
            }
            if !re.is_null() {
                RE2::dtor(re);
                rt::operator_delete(re as *mut rt::c_void);
            }
        } else {
            *id = vector_RE2_ptr::size(&raw const (*this).re2_vec_) as i32;
            vector_RE2_ptr::__Cr_push_back_T_7444b(&raw mut (*this).re2_vec_, re);
        }
        code
    }

    /// Prepares the regexps added by Add for filtering.  Returns a set
    /// of strings that the caller should check for in candidate texts.
    /// The returned strings are lowercased and distinct. When doing
    /// string matching, it should be performed in a case-insensitive
    /// way or the search text should be lowercased first.  Call after
    /// all Add calls are done.
    pub unsafe fn Compile(this: *mut Self, atoms: *mut vector_string) {
        if (*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_ErrorTag(t_1.p(), c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(), 72);
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Compile called already.".as_ptr() as *const [i8; 24],
                ));
            }
            return;
        }
        // Similarly to PrefilterTree::Compile(), make compiling
        // a no-op if it's attempted before adding any patterns.
        if vector_RE2_ptr::empty(&raw const (*this).re2_vec_) {
            return;
        }
        let mut i: usize = 0;
        while i < vector_RE2_ptr::size(&raw const (*this).re2_vec_) {
            let prefilter = Prefilter::FromRE2(*vector_RE2_ptr::op_index(&raw mut (*this).re2_vec_, i));
            PrefilterTree::Add((*this).prefilter_tree_.op_arrow(), prefilter);
            i = i.wrapping_add(1);
        }
        vector_string::__Cr_clear_1091c(atoms);
        PrefilterTree::Compile((*this).prefilter_tree_.op_arrow(), atoms);
        (*this).compiled_ = true;
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Can be called prior to Compile.
    /// Does not do any filtering: simply tries to Match the
    /// regexps in a loop.
    pub unsafe fn SlowFirstMatch(this: *const Self, text: basic_string_view<i8, char_traits_i8>) -> i32 {
        let mut i: usize = 0;
        while i < vector_RE2_ptr::size(&raw const (*this).re2_vec_) {
            if RE2::PartialMatch(text, *vector_RE2_ptr::op_index_const(&raw const (*this).re2_vec_, i)) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        -1
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Compile has to be called before
    /// calling this.
    pub unsafe fn FirstMatch(
        this: *const Self,
        text: basic_string_view<i8, char_traits_i8>,
        atoms: *const vector_i32,
    ) -> i32 {
        if !(*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                    101,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<34>(
                    LogMessage::InternalStream(t_1.live()),
                    c"FirstMatch called before Compile.".as_ptr() as *const [i8; 34],
                ));
            }
            return -1;
        }
        let mut regexps = vector_i32::new();
        let _regexps = rt::guard(&raw mut regexps);
        PrefilterTree::RegexpsGivenStrings((*this).prefilter_tree_.op_arrow(), atoms, &raw mut regexps);
        let mut i: usize = 0;
        while i < vector_i32::size(&raw const regexps) {
            if RE2::PartialMatch(
                text,
                *vector_RE2_ptr::op_index_const(
                    &raw const (*this).re2_vec_,
                    *vector_i32::op_index(&raw mut regexps, i) as usize,
                ),
            ) {
                return *vector_i32::op_index(&raw mut regexps, i);
            }
            i = i.wrapping_add(1);
        }
        -1
    }

    /// Returns the indices of all matching regexps, after first clearing
    /// matched_regexps.
    pub unsafe fn AllMatches(
        this: *const Self,
        text: basic_string_view<i8, char_traits_i8>,
        atoms: *const vector_i32,
        matching_regexps: *mut vector_i32,
    ) -> bool {
        vector_i32::__Cr_clear_b473f(matching_regexps);
        let mut regexps = vector_i32::new();
        let _regexps = rt::guard(&raw mut regexps);
        PrefilterTree::RegexpsGivenStrings((*this).prefilter_tree_.op_arrow(), atoms, &raw mut regexps);
        let mut i: usize = 0;
        while i < vector_i32::size(&raw const regexps) {
            if RE2::PartialMatch(
                text,
                *vector_RE2_ptr::op_index_const(
                    &raw const (*this).re2_vec_,
                    *vector_i32::op_index(&raw mut regexps, i) as usize,
                ),
            ) {
                vector_i32::__Cr_push_back_T_7444b(matching_regexps, *vector_i32::op_index(&raw mut regexps, i));
            }
            i = i.wrapping_add(1);
        }
        !vector_i32::empty(matching_regexps)
    }

    /// Returns the indices of all potentially matching regexps after first
    /// clearing potential_regexps.
    /// A regexp is potentially matching if it passes the filter.
    /// If a regexp passes the filter it may still not match.
    /// A regexp that does not pass the filter is guaranteed to not match.
    pub unsafe fn AllPotentials(this: *const Self, atoms: *const vector_i32, potential_regexps: *mut vector_i32) {
        PrefilterTree::RegexpsGivenStrings((*this).prefilter_tree_.op_arrow(), atoms, potential_regexps);
    }

    /// Useful for testing and debugging.
    pub unsafe fn RegexpsGivenStrings(
        this: *mut Self,
        matched_atoms: *const vector_i32,
        passed_regexps: *mut vector_i32,
    ) {
        PrefilterTree::RegexpsGivenStrings((*this).prefilter_tree_.op_arrow(), matched_atoms, passed_regexps);
    }

    /// Print prefilter.
    pub unsafe fn PrintPrefilter(this: *mut Self, regexpid: i32) {
        PrefilterTree::PrintPrefilter((*this).prefilter_tree_.op_arrow(), regexpid);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilteredRE2 {
    /// All the regexps in the FilteredRE2.
    pub re2_vec_: vector_RE2_ptr,
    /// Has the FilteredRE2 been compiled using Compile()
    pub compiled_: bool,
    /// An AND-OR tree of string atoms used for filtering regexps.
    pub prefilter_tree_: unique_ptr_PrefilterTree,
}

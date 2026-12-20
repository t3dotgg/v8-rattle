// Copyright 2009 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/filtered_re2.cc, third_party/re2/src/re2/filtered_re2.h

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl, shl_string_view};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree;
use crate::third_party::re2::src::re2::re2::{ErrorCode, RE2, RE2Options};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilteredRE2 {
    /// All the regexps in the FilteredRE2.
    pub re2_vec: vector<*mut RE2, allocator<*mut RE2>>,
    /// Has the FilteredRE2 been compiled using Compile()
    pub compiled: bool,
    /// An AND-OR tree of string atoms used for filtering regexps.
    pub prefilter_tree: unique_ptr<PrefilterTree, default_delete<PrefilterTree>>,
}

impl FilteredRE2 {
    pub unsafe fn construct(this: *mut Self) {
        (*this).re2_vec = vector::<*mut RE2, allocator<*mut RE2>>::new();
        (*this).compiled = false;
        let p = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::construct(p);
        (*this).prefilter_tree = unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::with_p(p);
    }

    pub unsafe fn construct_with_min_atom_len(this: *mut Self, min_atom_len: i32) {
        (*this).re2_vec = vector::<*mut RE2, allocator<*mut RE2>>::new();
        (*this).compiled = false;
        let p = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::construct_with_min_atom_len(p, min_atom_len);
        (*this).prefilter_tree = unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::with_p(p);
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector::<*mut RE2, allocator<*mut RE2>>::size(&raw const (*this).re2_vec) {
            let p = *vector::<*mut RE2, allocator<*mut RE2>>::index_mut(&raw mut (*this).re2_vec, i);
            if !p.is_null() {
                RE2::destroy(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
            i += 1;
        }
        unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::destroy_2::<()>(&raw mut (*this).prefilter_tree);
        vector::<*mut RE2, allocator<*mut RE2>>::destroy(&raw mut (*this).re2_vec);
    }

    /// Movable.
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).re2_vec = vector::<*mut RE2, allocator<*mut RE2>>::new_move(&raw mut (*other).re2_vec);
        (*this).compiled = (*other).compiled;
        (*this).prefilter_tree =
            unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::new_move(&raw mut (*other).prefilter_tree);
        vector::<*mut RE2, allocator<*mut RE2>>::clear(&raw mut (*other).re2_vec);
        vector::<*mut RE2, allocator<*mut RE2>>::shrink_to_fit(&raw mut (*other).re2_vec);
        (*other).compiled = false;
        let p = rt::operator_new(size_of::<PrefilterTree>()) as *mut PrefilterTree;
        PrefilterTree::construct(p);
        unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::reset::<()>(&raw mut (*other).prefilter_tree, p);
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::destroy(this);
        Self::construct_move(this, other);
        this
    }

    /// Uses RE2 constructor to create a RE2 object (re). Returns
    /// re->error_code(). If error_code is other than NoError, then re is
    /// deleted and not added to re2_vec.
    pub unsafe fn add(this: *mut Self, pattern: string_view, options: *const RE2Options, id: *mut i32) -> ErrorCode {
        let re = rt::operator_new(size_of::<RE2>()) as *mut RE2;
        RE2::construct_string_view(re, pattern, options);
        let code = RE2::error_code(re);
        if !RE2::ok(re) {
            if RE2Options::log_errors(options) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p(),
                        c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                        58,
                    );
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<15>(
                            shl_string_view(
                                LogMessage::shl_i8::<48>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Couldn't compile regular expression, skipping: \0"),
                                ),
                                pattern,
                            ),
                            rt::literal(b" due to error \0"),
                        ),
                        RE2::error(re),
                    ));
                }
            }
            if !re.is_null() {
                RE2::destroy(re);
                rt::operator_delete(re as *mut rt::c_void);
            }
        } else {
            *id = vector::<*mut RE2, allocator<*mut RE2>>::size(&raw const (*this).re2_vec) as i32;
            vector::<*mut RE2, allocator<*mut RE2>>::push_back_copy(&raw mut (*this).re2_vec, re);
        }
        code
    }

    /// Prepares the regexps added by Add for filtering.  Returns a set
    /// of strings that the caller should check for in candidate texts.
    /// The returned strings are lowercased and distinct. When doing
    /// string matching, it should be performed in a case-insensitive
    /// way or the search text should be lowercased first.  Call after
    /// all Add calls are done.
    pub unsafe fn compile(this: *mut Self, atoms: *mut vector<string, allocator<string>>) {
        if (*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(), 72);
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Compile called already.\0"),
                ));
            }
            return;
        }
        // Similarly to PrefilterTree::Compile(), make compiling
        // a no-op if it's attempted before adding any patterns.
        if vector::<*mut RE2, allocator<*mut RE2>>::empty(&raw const (*this).re2_vec) {
            return;
        }
        let mut i: usize = 0;
        while i < vector::<*mut RE2, allocator<*mut RE2>>::size(&raw const (*this).re2_vec) {
            let prefilter =
                Prefilter::from_re2(*vector::<*mut RE2, allocator<*mut RE2>>::index_mut(&raw mut (*this).re2_vec, i));
            PrefilterTree::add((*this).prefilter_tree.arrow(), prefilter);
            i += 1;
        }
        vector::<string, allocator<string>>::clear_2(atoms);
        PrefilterTree::compile((*this).prefilter_tree.arrow(), atoms);
        (*this).compiled = true;
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Can be called prior to Compile.
    /// Does not do any filtering: simply tries to Match the
    /// regexps in a loop.
    pub unsafe fn slow_first_match(this: *const Self, text: string_view) -> i32 {
        let mut i: usize = 0;
        while i < vector::<*mut RE2, allocator<*mut RE2>>::size(&raw const (*this).re2_vec) {
            if RE2::partial_match(text, *vector::<*mut RE2, allocator<*mut RE2>>::index(&raw const (*this).re2_vec, i))
            {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Compile has to be called before
    /// calling this.
    pub unsafe fn first_match(this: *const Self, text: string_view, atoms: *const vector<i32, allocator<i32>>) -> i32 {
        if !(*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                    101,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<34>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"FirstMatch called before Compile.\0"),
                ));
            }
            return -1;
        }
        rt::scoped!(vector<i32, allocator<i32>>, regexps = vector::<i32, allocator<i32>>::new());
        PrefilterTree::regexps_given_strings((*this).prefilter_tree.arrow(), atoms, &raw mut regexps);
        let mut i: usize = 0;
        while i < vector::<i32, allocator<i32>>::size(&raw const regexps) {
            if RE2::partial_match(
                text,
                *vector::<*mut RE2, allocator<*mut RE2>>::index(
                    &raw const (*this).re2_vec,
                    *vector::<i32, allocator<i32>>::index_mut(&raw mut regexps, i) as usize,
                ),
            ) {
                return *vector::<i32, allocator<i32>>::index_mut(&raw mut regexps, i);
            }
            i += 1;
        }
        -1
    }

    /// Returns the indices of all matching regexps, after first clearing
    /// matched_regexps.
    pub unsafe fn all_matches(
        this: *const Self,
        text: string_view,
        atoms: *const vector<i32, allocator<i32>>,
        matching_regexps: *mut vector<i32, allocator<i32>>,
    ) -> bool {
        vector::<i32, allocator<i32>>::clear(matching_regexps);
        rt::scoped!(vector<i32, allocator<i32>>, regexps = vector::<i32, allocator<i32>>::new());
        PrefilterTree::regexps_given_strings((*this).prefilter_tree.arrow(), atoms, &raw mut regexps);
        let mut i: usize = 0;
        while i < vector::<i32, allocator<i32>>::size(&raw const regexps) {
            if RE2::partial_match(
                text,
                *vector::<*mut RE2, allocator<*mut RE2>>::index(
                    &raw const (*this).re2_vec,
                    *vector::<i32, allocator<i32>>::index_mut(&raw mut regexps, i) as usize,
                ),
            ) {
                vector::<i32, allocator<i32>>::push_back_copy(
                    matching_regexps,
                    *vector::<i32, allocator<i32>>::index_mut(&raw mut regexps, i),
                );
            }
            i += 1;
        }
        !vector::<i32, allocator<i32>>::empty(matching_regexps)
    }

    /// Returns the indices of all potentially matching regexps after first
    /// clearing potential_regexps.
    /// A regexp is potentially matching if it passes the filter.
    /// If a regexp passes the filter it may still not match.
    /// A regexp that does not pass the filter is guaranteed to not match.
    pub unsafe fn all_potentials(
        this: *const Self,
        atoms: *const vector<i32, allocator<i32>>,
        potential_regexps: *mut vector<i32, allocator<i32>>,
    ) {
        PrefilterTree::regexps_given_strings((*this).prefilter_tree.arrow(), atoms, potential_regexps);
    }

    /// Useful for testing and debugging.
    pub unsafe fn regexps_given_strings(
        this: *mut Self,
        matched_atoms: *const vector<i32, allocator<i32>>,
        passed_regexps: *mut vector<i32, allocator<i32>>,
    ) {
        PrefilterTree::regexps_given_strings((*this).prefilter_tree.arrow(), matched_atoms, passed_regexps);
    }

    /// Print prefilter.
    pub unsafe fn print_prefilter(this: *mut Self, regexpid: i32) {
        PrefilterTree::print_prefilter((*this).prefilter_tree.arrow(), regexpid);
    }
}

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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilteredRE2 {
    /// All the regexps in the FilteredRE2.
    pub re2_vec: vector<Ptr<RE2>, allocator<Ptr<RE2>>>,
    /// Has the FilteredRE2 been compiled using Compile()
    pub compiled: bool,
    /// An AND-OR tree of string atoms used for filtering regexps.
    pub prefilter_tree: unique_ptr<PrefilterTree, default_delete<PrefilterTree>>,
}

impl FilteredRE2 {
    pub unsafe fn construct(&self) {
        self.m().re2_vec = vector::<Ptr<RE2>, allocator<Ptr<RE2>>>::new();
        self.m().compiled = false;
        let p = rt::operator_new(size_of::<PrefilterTree>()).cast::<PrefilterTree>();
        p.construct();
        self.m().prefilter_tree = unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::with_ptr(p);
    }

    pub unsafe fn construct_with_min_atom_len(&self, min_atom_len: i32) {
        self.m().re2_vec = vector::<Ptr<RE2>, allocator<Ptr<RE2>>>::new();
        self.m().compiled = false;
        let p = rt::operator_new(size_of::<PrefilterTree>()).cast::<PrefilterTree>();
        p.construct_with_min_atom_len(min_atom_len);
        self.m().prefilter_tree = unique_ptr::<PrefilterTree, default_delete<PrefilterTree>>::with_ptr(p);
    }

    pub unsafe fn destroy(&self) {
        let mut i: usize = 0;
        while i < self.re2_vec.size() {
            let p = *self.re2_vec.index_mut(i);
            if !p.is_null() {
                p.destroy();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
            i += 1;
        }
        self.prefilter_tree.destroy::<(), (), (), ()>();
        self.re2_vec.destroy();
    }

    /// Movable.
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().re2_vec = vector::new_move(other.re2_vec.p());
        self.m().compiled = other.compiled;
        self.m().prefilter_tree = unique_ptr::new_move(other.prefilter_tree.p());
        other.re2_vec.clear();
        other.re2_vec.shrink_to_fit();
        other.m().compiled = false;
        other.prefilter_tree.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<PrefilterTree>()).cast::<PrefilterTree>();
            p.construct();
            p
        });
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.destroy();
        self.construct_move(other);
        self.p()
    }

    /// Uses RE2 constructor to create a RE2 object (re). Returns
    /// re->error_code(). If error_code is other than NoError, then re is
    /// deleted and not added to re2_vec.
    pub unsafe fn add(&self, pattern: string_view, options: Ptr<RE2Options>, id: Ptr<i32>) -> ErrorCode {
        let re = rt::operator_new(size_of::<RE2>()).cast::<RE2>();
        re.construct_string_view(pattern, options);
        let code = re.error_code();
        if !re.ok() {
            if options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                    58,
                );
                rt::zeroed!(Voidify).and(Ptr::new(shl(
                    (*shl_string_view(
                        t.live()
                            .internal_stream()
                            .shl_i8::<48>(Ptr::new(rt::literal(b"Couldn't compile regular expression, skipping: \0")))
                            .raw(),
                        rt::same_bytes(pattern),
                    ))
                    .shl_i8::<15>(Ptr::new(rt::literal(b" due to error \0")))
                    .raw(),
                    re.error().raw(),
                )));
            }
            if !re.is_null() {
                re.destroy();
                rt::operator_delete(re.cast::<rt::c_void>());
            }
        } else {
            *id.m() = self.re2_vec.size() as i32;
            self.re2_vec.push_back_copy(re);
        }
        code
    }

    /// Prepares the regexps added by Add for filtering.  Returns a set
    /// of strings that the caller should check for in candidate texts.
    /// The returned strings are lowercased and distinct. When doing
    /// string matching, it should be performed in a case-insensitive
    /// way or the search text should be lowercased first.  Call after
    /// all Add calls are done.
    pub unsafe fn compile(&self, atoms: Ptr<vector<string, allocator<string>>>) {
        if self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                    72,
                );
                rt::zeroed!(Voidify)
                    .and(t.live().internal_stream().shl_i8::<24>(Ptr::new(rt::literal(b"Compile called already.\0"))));
            }
            return;
        }
        // Similarly to PrefilterTree::Compile(), make compiling
        // a no-op if it's attempted before adding any patterns.
        if self.re2_vec.empty() {
            return;
        }
        let mut i: usize = 0;
        while i < self.re2_vec.size() {
            let prefilter = Prefilter::from_re2(*self.re2_vec.index_mut(i));
            (*self.prefilter_tree.arrow()).add(prefilter);
            i += 1;
        }
        atoms.clear_2();
        self.prefilter_tree.compile(atoms);
        self.m().compiled = true;
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Can be called prior to Compile.
    /// Does not do any filtering: simply tries to Match the
    /// regexps in a loop.
    pub unsafe fn slow_first_match(&self, text: string_view) -> i32 {
        let mut i: usize = 0;
        while i < self.re2_vec.size() {
            if RE2::partial_match(text, *self.re2_vec.index(i)) {
                return i as i32;
            }
            i += 1;
        }
        -1
    }

    /// Returns the index of the first matching regexp.
    /// Returns -1 on no match. Compile has to be called before
    /// calling this.
    pub unsafe fn first_match(&self, text: string_view, atoms: Ptr<vector<i32, allocator<i32>>>) -> i32 {
        if !self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/filtered_re2.cc".as_ptr(),
                    101,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<34>(Ptr::new(rt::literal(b"FirstMatch called before Compile.\0"))),
                );
            }
            return -1;
        }
        rt::scoped!(vector<i32, allocator<i32>>, regexps = vector::<i32, allocator<i32>>::new());
        self.prefilter_tree.regexps_given_strings(atoms, regexps.p());
        let mut i: usize = 0;
        while i < regexps.size() {
            if RE2::partial_match(text, *self.re2_vec.index(*regexps.index_mut(i) as usize)) {
                return *regexps.index_mut(i);
            }
            i += 1;
        }
        -1
    }

    /// Returns the indices of all matching regexps, after first clearing
    /// matched_regexps.
    pub unsafe fn all_matches(
        &self,
        text: string_view,
        atoms: Ptr<vector<i32, allocator<i32>>>,
        matching_regexps: Ptr<vector<i32, allocator<i32>>>,
    ) -> bool {
        matching_regexps.clear();
        rt::scoped!(vector<i32, allocator<i32>>, regexps = vector::<i32, allocator<i32>>::new());
        self.prefilter_tree.regexps_given_strings(atoms, regexps.p());
        let mut i: usize = 0;
        while i < regexps.size() {
            if RE2::partial_match(text, *self.re2_vec.index(*regexps.index_mut(i) as usize)) {
                matching_regexps.push_back_copy(*regexps.index_mut(i));
            }
            i += 1;
        }
        !matching_regexps.empty()
    }

    /// Returns the indices of all potentially matching regexps after first
    /// clearing potential_regexps.
    /// A regexp is potentially matching if it passes the filter.
    /// If a regexp passes the filter it may still not match.
    /// A regexp that does not pass the filter is guaranteed to not match.
    pub unsafe fn all_potentials(
        &self,
        atoms: Ptr<vector<i32, allocator<i32>>>,
        potential_regexps: Ptr<vector<i32, allocator<i32>>>,
    ) {
        self.prefilter_tree.regexps_given_strings(atoms, potential_regexps);
    }

    /// Useful for testing and debugging.
    pub unsafe fn regexps_given_strings(
        &self,
        matched_atoms: Ptr<vector<i32, allocator<i32>>>,
        passed_regexps: Ptr<vector<i32, allocator<i32>>>,
    ) {
        self.prefilter_tree.regexps_given_strings(matched_atoms, passed_regexps);
    }

    /// Print prefilter.
    pub unsafe fn print_prefilter(&self, regexpid: i32) { self.prefilter_tree.print_prefilter(regexpid); }
}

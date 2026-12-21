// Copyright 2010 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/set.cc, third_party/re2/src/re2/set.h

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl, shl_string_view};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{cmp, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairRegexp, vector};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{Prog, ProgAnchor, ProgMatchKind};
use crate::third_party::re2::src::re2::re2::{CONTEXT, RE2Anchor, RE2Options};
use crate::third_party::re2::src::re2::regexp::{ParseFlags, REGEXP_CONCAT, Regexp, RegexpStatus};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use rt::{Place as _, Ptr, Text as _};

/// An RE2::Set represents a collection of regexps that can
/// be searched for simultaneously.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2Set {
    pub options: RE2Options,
    pub anchor: RE2Anchor,
    pub elem: VectorStringPairRegexp,
    pub compiled: bool,
    pub size: i32,
    pub prog: unique_ptr<Prog, default_delete<Prog>>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetErrorKind {
    NoError = 0,
    /// The set is not compiled.
    NotCompiled,
    /// The DFA ran out of memory.
    OutOfMemory,
    /// The result is inconsistent. This should never happen.
    Inconsistent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetErrorInfo {
    pub kind: SetErrorKind,
}

impl RE2Set {
    pub unsafe fn construct(&self, options: Ptr<RE2Options>, anchor: RE2Anchor) {
        self.m().options = *options;
        self.m().anchor = anchor;
        self.m().elem = VectorStringPairRegexp::new();
        self.m().compiled = false;
        self.m().size = 0;
        self.m().prog = unique_ptr::<Prog, default_delete<Prog>>::new();
        self.options.set_never_capture(true); // might unblock some optimisations
    }

    pub unsafe fn destroy(&self) {
        let mut i: usize = 0;
        while i < self.elem.size() {
            self.elem.index_mut(i).second.decref();
            i += 1;
        }
        self.prog.destroy::<(), (), (), ()>();
        self.elem.destroy_2();
    }

    /// Movable.
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().options = other.options;
        self.m().anchor = other.anchor;
        self.m().elem = VectorStringPairRegexp::new_move(other.elem.p());
        self.m().compiled = other.compiled;
        self.m().size = other.size;
        self.m().prog = unique_ptr::new_move(other.prog.p());
        other.elem.clear_2();
        other.elem.shrink_to_fit();
        other.m().compiled = false;
        other.m().size = 0;
        other.prog.reset::<(), (), (), ()>(Ptr::null());
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.destroy();
        self.construct_move(other);
        self.p()
    }

    /// Returns the number of patterns in the set.
    /// Can be called before or after Compile().
    pub unsafe fn size(&self) -> i32 {
        if !self.compiled {
            return self.elem.size() as i32;
        }
        self.size
    }

    /// Adds pattern to the set using the options passed to the constructor.
    /// Returns the index that will identify the regexp in the output of Match(),
    /// or -1 if the regexp cannot be parsed.
    /// Indices are assigned in sequential order starting from 0.
    /// Errors do not increment the index; if error is not NULL, *error will hold
    /// the error message from the parser.
    pub unsafe fn add(&self, pattern: string_view, error: Ptr<string>) -> i32 {
        if self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    66,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<39>(Ptr::new(rt::literal(b"RE2::Set::Add() called after compiling\0"))),
                );
            }
            return -1;
        }
        let pf = self.options.parse_flags() as ParseFlags;
        rt::scoped!(RegexpStatus, status = RegexpStatus::new());
        let mut re = Regexp::parse(pattern, pf, status.p());
        if re.is_null() {
            if !error.is_null() {
                rt::object!(string, t = status.text());
                error.assign_move(t);
            }
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 78);
                let a = (*shl_string_view(
                    t.live().internal_stream().shl_i8::<16>(Ptr::new(rt::literal(b"Error parsing '\0"))).raw(),
                    rt::same_bytes(pattern),
                ))
                .shl_i8::<4>(Ptr::new(rt::literal(b"': \0")))
                .raw();
                rt::object!(string, t_2 = status.text());
                rt::zeroed!(Voidify).and(Ptr::new(shl(a, t_2.raw())));
            }
            return -1;
        }
        // Concatenate with match index and push on vector.
        let n = self.elem.size() as i32;
        let m = Regexp::have_match(n, pf);
        if re.op() == REGEXP_CONCAT {
            let nsub = re.nsub();
            rt::scoped!(PODArray<Ptr<Regexp>>, sub = PODArray::<Ptr<Regexp>>::with_len(nsub.wrapping_add(1)));
            for i in 0..nsub {
                *sub.index(i).m() = (*(*re).sub().offset(i as isize)).incref();
            }
            *sub.index(nsub).m() = m;
            re.decref();
            re = Regexp::concat(sub.data(), nsub.wrapping_add(1), pf);
        } else {
            let mut sub = rt::room!([Ptr<Regexp>; 2]);
            sub[0] = re;
            sub[1] = m;
            re = Regexp::concat(sub.p().cast(), 2, pf);
        }
        self.elem.emplace_back_with_2_args::<string, Ptr<Ptr<Regexp>>, Ptr<string>, _>(
            Ptr::to(&mut rt::scoped(string::with_string_view(pattern, rt::zeroed!(allocator<i8>))).0),
            re.p(),
        );
        n
    }

    /// Compiles the set in preparation for matching.
    /// Returns false if the compiler runs out of memory.
    /// Add() must not be called again after Compile().
    /// Compile() must be called before Match().
    pub unsafe fn compile(&self) -> bool {
        if self.compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    105,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<42>(Ptr::new(rt::literal(b"RE2::Set::Compile() called more than once\0"))),
                );
            }
            return false;
        }
        self.m().compiled = true;
        self.m().size = self.elem.size() as i32;
        // Sort the elements by their patterns. This is good enough for now
        // until we have a Regexp comparison function. (Maybe someday...)
        sort_with_comp_2::<
            _,
            Ptr<pair<string, Ptr<Regexp>>>,
            Ptr<pair<string, Ptr<Regexp>>>,
            __unwrap_iter_impl<__wrap_iter<Ptr<pair<string, Ptr<Regexp>>>>>,
        >(
            self.elem.begin_mut(),
            self.elem.end_mut(),
            |a: Ptr<pair<string, Ptr<Regexp>>>, b: Ptr<pair<string, Ptr<Regexp>>>| {
                lt_strong_ordering_2(cmp(a.first.p(), b.first.p()), CmpUnspecifiedParam { _empty: 0 })
            },
        );
        rt::scoped!(PODArray<Ptr<Regexp>>, sub = PODArray::<Ptr<Regexp>>::with_len(self.size));
        let mut i: i32 = 0;
        while i < self.size {
            *sub.index(i).m() = self.elem.index_mut(i as usize).second;
            i += 1;
        }
        self.elem.clear_2();
        self.elem.shrink_to_fit();
        let pf = self.options.parse_flags() as ParseFlags;
        let re = Regexp::alternate(sub.data(), self.size, pf);
        self.prog.reset::<(), (), (), ()>(Prog::compile_set(re, self.anchor, self.options.max_mem()));
        re.decref();
        !eq_unique_ptr(self.prog, Ptr::null())
    }

    /// Returns true if text matches at least one of the regexps in the set.
    /// Fills v (if not NULL) with the indices of the matching regexps.
    /// Callers must not expect v to be sorted.
    /// The indices are in the half-open interval [0, Size()).
    pub unsafe fn match_(&self, text: string_view, v: Ptr<vector<i32, allocator<i32>>>) -> bool {
        self.match_with_error_info(text, v, Ptr::null())
    }

    /// As above, but populates error_info (if not NULL) when none of the regexps
    /// in the set matched. This can inform callers when DFA execution fails, for
    /// example, because they might wish to handle that case differently.
    pub unsafe fn match_with_error_info(
        &self,
        text: string_view,
        v: Ptr<vector<i32, allocator<i32>>>,
        error_info: Ptr<SetErrorInfo>,
    ) -> bool {
        if !self.compiled {
            if !error_info.is_null() {
                error_info.m().kind = SetErrorKind::NotCompiled;
            }
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    142,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<42>(Ptr::new(rt::literal(b"RE2::Set::Match() called before compiling\0"))),
                );
            }
            return false;
        }
        *CONTEXT.p().m() = Ptr::null();
        let mut dfa_failed = false;
        rt::scoped!(unique_ptr<SparseSet, default_delete<SparseSet>>, matches = unique_ptr::<SparseSet, default_delete<SparseSet>>::new());
        if !v.is_null() {
            matches.reset::<(), (), (), ()>(rt::new_at(
                rt::operator_new(size_of::<SparseSet>()).cast::<SparseSet>(),
                SparseSet::new(self.size),
            ));
            v.clear();
        }
        let ret_ = self.prog.search_dfa(
            text,
            text,
            ProgAnchor::Anchored,
            ProgMatchKind::ManyMatch,
            Ptr::null(),
            dfa_failed.p(),
            matches.get(),
        );
        if dfa_failed {
            if self.options.log_errors() {
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 158);
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<20>(Ptr::new(rt::literal(b"DFA out of memory: \0")))
                        .shl_i8::<14>(Ptr::new(rt::literal(b"program size \0")))
                        .shl_i32(self.prog.size())
                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                        .shl_i8::<12>(Ptr::new(rt::literal(b"list count \0")))
                        .shl_i32(self.prog.list_count())
                        .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                        .shl_i8::<15>(Ptr::new(rt::literal(b"bytemap range \0")))
                        .shl_i32(self.prog.bytemap_range()),
                );
            }
            if !error_info.is_null() {
                error_info.m().kind = SetErrorKind::OutOfMemory;
            }
            return false;
        }
        if ret_ == false {
            if !error_info.is_null() {
                error_info.m().kind = SetErrorKind::NoError;
            }
            return false;
        }
        if !v.is_null() {
            if matches.empty() != 0 {
                if !error_info.is_null() {
                    error_info.m().kind = SetErrorKind::Inconsistent;
                }
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                        175,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live().internal_stream().shl_i8::<51>(Ptr::new(rt::literal(
                            b"RE2::Set::Match() matched, but no matches returned\0",
                        ))),
                    );
                }
                return false;
            }
            v.assign_first::<_, ()>(matches.begin(), matches.end());
        }
        if !error_info.is_null() {
            error_info.m().kind = SetErrorKind::NoError;
        }
        true
    }
}

// Copyright 2010 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/set.cc, third_party/re2/src/re2/set.h

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl, shl_string_view};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{cmp, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairRegexp, vector};
use crate::test_::unittests::copies::lib::algorithm::sort_string;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{Prog, ProgAnchor, ProgMatchKind};
use crate::third_party::re2::src::re2::re2::{CONTEXT, RE2, RE2Anchor, RE2Options};
use crate::third_party::re2::src::re2::regexp::{ParseFlags, REGEXP_CONCAT, Regexp, RegexpStatus};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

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
    pub unsafe fn construct(this: *mut Self, options: *const RE2Options, anchor: RE2Anchor) {
        (*this).options = *options;
        (*this).anchor = anchor;
        (*this).elem = VectorStringPairRegexp::new();
        (*this).compiled = false;
        (*this).size = 0;
        (*this).prog = unique_ptr::<Prog, default_delete<Prog>>::new();
        RE2Options::set_never_capture(&raw mut (*this).options, true); // might unblock some optimisations
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut i: usize = 0;
        while i < VectorStringPairRegexp::size(&raw const (*this).elem) {
            Regexp::decref((*VectorStringPairRegexp::index_mut(&raw mut (*this).elem, i)).second);
            i += 1;
        }
        unique_ptr::<Prog, default_delete<Prog>>::destroy_2::<()>(&raw mut (*this).prog);
        VectorStringPairRegexp::destroy_5(&raw mut (*this).elem);
    }

    /// Movable.
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).options = (*other).options;
        (*this).anchor = (*other).anchor;
        (*this).elem = VectorStringPairRegexp::new_move(&raw mut (*other).elem);
        (*this).compiled = (*other).compiled;
        (*this).size = (*other).size;
        (*this).prog = unique_ptr::<Prog, default_delete<Prog>>::new_move(&raw mut (*other).prog);
        VectorStringPairRegexp::clear_3(&raw mut (*other).elem);
        VectorStringPairRegexp::shrink_to_fit(&raw mut (*other).elem);
        (*other).compiled = false;
        (*other).size = 0;
        unique_ptr::<Prog, default_delete<Prog>>::reset::<()>(&raw mut (*other).prog, std::ptr::null_mut::<Prog>());
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::destroy(this);
        Self::construct_move(this, other);
        this
    }

    /// Returns the number of patterns in the set.
    /// Can be called before or after Compile().
    pub unsafe fn size(this: *const Self) -> i32 {
        if !(*this).compiled {
            return VectorStringPairRegexp::size(&raw const (*this).elem) as i32;
        }
        (*this).size
    }

    /// Adds pattern to the set using the options passed to the constructor.
    /// Returns the index that will identify the regexp in the output of Match(),
    /// or -1 if the regexp cannot be parsed.
    /// Indices are assigned in sequential order starting from 0.
    /// Errors do not increment the index; if error is not NULL, *error will hold
    /// the error message from the parser.
    pub unsafe fn add(this: *mut Self, pattern: string_view, error: *mut string) -> i32 {
        if (*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    66,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<39>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"RE2::Set::Add() called after compiling\0"),
                ));
            }
            return -1;
        }
        let pf = RE2Options::parse_flags(&raw const (*this).options) as ParseFlags;
        rt::scoped!(RegexpStatus, status = RegexpStatus::new());
        let mut re = Regexp::parse(pattern, pf, &raw mut status);
        if re.is_null() {
            if !error.is_null() {
                {
                    rt::temp!(t, string);
                    RegexpStatus::text(t.p(), &raw const status);
                    string::assign_move(error, t.live());
                }
            }
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    rt::temp!(t_2, string);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 78);
                    rt::zeroed!(Voidify).and(shl(
                        LogMessage::shl_i8::<4>(
                            shl_string_view(
                                LogMessage::shl_i8::<16>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Error parsing '\0"),
                                ),
                                pattern,
                            ),
                            rt::literal(b"': \0"),
                        ),
                        {
                            RegexpStatus::text(t_2.p(), &raw const status);
                            t_2.live()
                        },
                    ));
                }
            }
            return -1;
        }
        // Concatenate with match index and push on vector.
        let n = VectorStringPairRegexp::size(&raw const (*this).elem) as i32;
        let m = Regexp::have_match(n, pf);
        if Regexp::op(re) == REGEXP_CONCAT {
            let nsub = Regexp::nsub(re);
            rt::scoped!(PODArray<*mut Regexp>, sub = PODArray::<*mut Regexp>::with_len(nsub.wrapping_add(1)));
            for i in 0..nsub {
                *sub.index(i) = Regexp::incref(*Regexp::sub(re).offset(i as isize));
            }
            *sub.index(nsub) = m;
            Regexp::decref(re);
            re = Regexp::concat(sub.data(), nsub.wrapping_add(1), pf);
        } else {
            let mut sub = rt::room!([*mut Regexp; 2]);
            sub[0] = re;
            sub[1] = m;
            re = Regexp::concat(&raw mut sub as *mut *mut Regexp, 2, pf);
        }
        VectorStringPairRegexp::emplace_back::<*mut string, *mut *mut Regexp, string, *mut *mut Regexp>(
            &raw mut (*this).elem,
            &mut rt::scoped(string::with_t(pattern, rt::zeroed!(allocator<i8>))).0,
            &raw mut re,
        );
        n
    }

    /// Compiles the set in preparation for matching.
    /// Returns false if the compiler runs out of memory.
    /// Add() must not be called again after Compile().
    /// Compile() must be called before Match().
    pub unsafe fn compile(this: *mut Self) -> bool {
        if (*this).compiled {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    105,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<42>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"RE2::Set::Compile() called more than once\0"),
                ));
            }
            return false;
        }
        (*this).compiled = true;
        (*this).size = VectorStringPairRegexp::size(&raw const (*this).elem) as i32;
        // Sort the elements by their patterns. This is good enough for now
        // until we have a Regexp comparison function. (Maybe someday...)
        sort_string(
            VectorStringPairRegexp::begin_mut(&raw mut (*this).elem),
            VectorStringPairRegexp::end_mut(&raw mut (*this).elem),
            |a: *const pair<string, *mut Regexp>, b: *const pair<string, *mut Regexp>| {
                lt_strong_ordering_2(
                    cmp(&raw const (*a).first, &raw const (*b).first),
                    CmpUnspecifiedParam { _empty: 0 },
                )
            },
        );
        rt::scoped!(PODArray<*mut Regexp>, sub = PODArray::<*mut Regexp>::with_len((*this).size));
        let mut i: i32 = 0;
        while i < (*this).size {
            *sub.index(i) = (*VectorStringPairRegexp::index_mut(&raw mut (*this).elem, i as usize)).second;
            i += 1;
        }
        VectorStringPairRegexp::clear_3(&raw mut (*this).elem);
        VectorStringPairRegexp::shrink_to_fit(&raw mut (*this).elem);
        let pf = RE2Options::parse_flags(&raw const (*this).options) as ParseFlags;
        let re = Regexp::alternate(sub.data(), (*this).size, pf);
        unique_ptr::<Prog, default_delete<Prog>>::reset::<()>(
            &raw mut (*this).prog,
            Prog::compile_set(re, (*this).anchor, RE2Options::max_mem(&raw const (*this).options)),
        );
        Regexp::decref(re);
        !eq_unique_ptr::<Prog, default_delete<Prog>>((*this).prog, std::ptr::null_mut::<rt::c_void>())
    }

    /// Returns true if text matches at least one of the regexps in the set.
    /// Fills v (if not NULL) with the indices of the matching regexps.
    /// Callers must not expect v to be sorted.
    /// The indices are in the half-open interval [0, Size()).
    pub unsafe fn match_(this: *const Self, text: string_view, v: *mut vector<i32, allocator<i32>>) -> bool {
        Self::match_with_error_info(this, text, v, std::ptr::null_mut::<SetErrorInfo>())
    }

    /// As above, but populates error_info (if not NULL) when none of the regexps
    /// in the set matched. This can inform callers when DFA execution fails, for
    /// example, because they might wish to handle that case differently.
    pub unsafe fn match_with_error_info(
        this: *const Self,
        text: string_view,
        v: *mut vector<i32, allocator<i32>>,
        error_info: *mut SetErrorInfo,
    ) -> bool {
        if !(*this).compiled {
            if !error_info.is_null() {
                (*error_info).kind = SetErrorKind::NotCompiled;
            }
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    142,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<42>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"RE2::Set::Match() called before compiling\0"),
                ));
            }
            return false;
        }
        *CONTEXT.p() = std::ptr::null::<RE2>();
        let mut dfa_failed = false;
        rt::scoped!(unique_ptr<SparseSet, default_delete<SparseSet>>, matches = unique_ptr::<SparseSet, default_delete<SparseSet>>::new());
        if !v.is_null() {
            unique_ptr::<SparseSet, default_delete<SparseSet>>::reset::<()>(
                &raw mut matches,
                rt::new_at(rt::operator_new(size_of::<SparseSet>()) as *mut SparseSet, SparseSet::new((*this).size)),
            );
            vector::<i32, allocator<i32>>::clear(v);
        }
        let ret_ = Prog::search_dfa(
            (*this).prog.arrow(),
            text,
            text,
            ProgAnchor::Anchored,
            ProgMatchKind::ManyMatch,
            std::ptr::null_mut::<string_view>(),
            &raw mut dfa_failed,
            matches.get(),
        );
        if dfa_failed {
            if RE2Options::log_errors(&raw const (*this).options) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 158);
                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                        LogMessage::shl_i8::<15>(
                            LogMessage::shl_i8::<3>(
                                LogMessage::shl_i32(
                                    LogMessage::shl_i8::<12>(
                                        LogMessage::shl_i8::<3>(
                                            LogMessage::shl_i32(
                                                LogMessage::shl_i8::<14>(
                                                    LogMessage::shl_i8::<20>(
                                                        LogMessage::internal_stream(t.live()),
                                                        rt::literal(b"DFA out of memory: \0"),
                                                    ),
                                                    rt::literal(b"program size \0"),
                                                ),
                                                Prog::size((*this).prog.arrow()),
                                            ),
                                            rt::literal(b", \0"),
                                        ),
                                        rt::literal(b"list count \0"),
                                    ),
                                    Prog::list_count((*this).prog.arrow()),
                                ),
                                rt::literal(b", \0"),
                            ),
                            rt::literal(b"bytemap range \0"),
                        ),
                        Prog::bytemap_range((*this).prog.arrow()),
                    ));
                }
            }
            if !error_info.is_null() {
                (*error_info).kind = SetErrorKind::OutOfMemory;
            }
            return false;
        }
        if ret_ == false {
            if !error_info.is_null() {
                (*error_info).kind = SetErrorKind::NoError;
            }
            return false;
        }
        if !v.is_null() {
            if SparseSet::empty(matches.arrow()) != 0 {
                if !error_info.is_null() {
                    (*error_info).kind = SetErrorKind::Inconsistent;
                }
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                        175,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<51>(
                        LogMessage::internal_stream(t.live()),
                        rt::literal(b"RE2::Set::Match() matched, but no matches returned\0"),
                    ));
                }
                return false;
            }
            vector::<i32, allocator<i32>>::assign_first::<*mut i32, *mut i32, ()>(
                v,
                SparseSet::begin(matches.arrow()),
                SparseSet::end(matches.arrow()),
            );
        }
        if !error_info.is_null() {
            (*error_info).kind = SetErrorKind::NoError;
        }
        true
    }
}

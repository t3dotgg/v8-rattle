// Copyright 2010 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/set.cc, third_party/re2/src/re2/set.h

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl, op_shl_string_view};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_Prog, unique_ptr_SparseSet};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::lib::__vector::vector::{vector_i32, vector_pair_string_Regexp_ptr};
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::test_::unittests::copies::lib::__algorithm::sort::sort_d392;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::Prog;
use crate::third_party::re2::src::re2::re2::{RE2, RE2_Anchor, RE2_Options, context};
use crate::third_party::re2::src::re2::regexp::{Regexp, RegexpStatus, Regexp_ParseFlags, kRegexpConcat};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

impl RE2_Set {
    pub unsafe fn ctor_Options_ref(this: *mut Self, options: *const RE2_Options, anchor: RE2_Anchor) {
        (*this).options_ = *options;
        (*this).anchor_ = anchor;
        (*this).elem_ = vector_pair_string_Regexp_ptr::new();
        (*this).compiled_ = false;
        (*this).size_ = 0;
        (*this).prog_ = unique_ptr_Prog::new_157();
        RE2_Options::set_never_capture(&raw mut (*this).options_, true); // might unblock some optimisations
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut i: usize = 0;
        while i < vector_pair_string_Regexp_ptr::size(&raw const (*this).elem_) {
            Regexp::Decref((*vector_pair_string_Regexp_ptr::op_index(&raw mut (*this).elem_, i)).second);
            i = i.wrapping_add(1);
        }
        unique_ptr_Prog::__Cr_dtor_0105b(&raw mut (*this).prog_);
        vector_pair_string_Regexp_ptr::__Cr_dtor_b8547(&raw mut (*this).elem_);
    }

    /// Movable.
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).options_ = (*other).options_;
        (*this).anchor_ = (*other).anchor_;
        (*this).elem_ = vector_pair_string_Regexp_ptr::__Cr_new_T_8c437(&raw mut (*other).elem_);
        (*this).compiled_ = (*other).compiled_;
        (*this).size_ = (*other).size_;
        (*this).prog_ = unique_ptr_Prog::new(&raw mut (*other).prog_);
        vector_pair_string_Regexp_ptr::__Cr_clear_198a7(&raw mut (*other).elem_);
        vector_pair_string_Regexp_ptr::shrink_to_fit(&raw mut (*other).elem_);
        (*other).compiled_ = false;
        (*other).size_ = 0;
        unique_ptr_Prog::reset_Prog_ptr(&raw mut (*other).prog_, std::ptr::null_mut::<Prog>());
    }

    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::dtor(this);
        Self::ctor(this, other);
        this
    }

    /// Returns the number of patterns in the set.
    /// Can be called before or after Compile().
    pub unsafe fn Size(this: *const Self) -> i32 {
        if !(*this).compiled_ {
            return vector_pair_string_Regexp_ptr::size(&raw const (*this).elem_) as i32;
        }
        (*this).size_
    }

    /// Adds pattern to the set using the options passed to the constructor.
    /// Returns the index that will identify the regexp in the output of Match(),
    /// or -1 if the regexp cannot be parsed.
    /// Indices are assigned in sequential order starting from 0.
    /// Errors do not increment the index; if error is not NULL, *error will hold
    /// the error message from the parser.
    pub unsafe fn Add(
        this: *mut Self,
        pattern: basic_string_view<i8, char_traits_i8>,
        error: *mut basic_string<i8>,
    ) -> i32 {
        if (*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    66,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<39>(
                    LogMessage::InternalStream(t_1.live()),
                    c"RE2::Set::Add() called after compiling".as_ptr() as *const [i8; 39],
                ));
            }
            return -1;
        }
        let pf = RE2_Options::ParseFlags(&raw const (*this).options_) as Regexp_ParseFlags;
        let mut status = RegexpStatus::new();
        let _status = rt::guard(&raw mut status);
        let mut re = Regexp::Parse(pattern, pf, &raw mut status);
        if re.is_null() {
            if !error.is_null() {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    RegexpStatus::Text(t_2.p(), &raw const status);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
                }
            }
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_3, LogMessage);
                    rt::temp!(t_4, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_3.p(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 78);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<4>(
                            op_shl_string_view(
                                LogMessage::op_shl_i8_array_ref::<16>(
                                    LogMessage::InternalStream(t_3.live()),
                                    c"Error parsing '".as_ptr() as *const [i8; 16],
                                ),
                                pattern,
                            ),
                            c"': ".as_ptr() as *const [i8; 4],
                        ),
                        {
                            RegexpStatus::Text(t_4.p(), &raw const status);
                            t_4.live()
                        },
                    ));
                }
            }
            return -1;
        }
        // Concatenate with match index and push on vector.
        let n = vector_pair_string_Regexp_ptr::size(&raw const (*this).elem_) as i32;
        let m = Regexp::HaveMatch(n, pf);
        if Regexp::op(re) == kRegexpConcat {
            let nsub = Regexp::nsub(re);
            let mut sub = PODArray::<*mut Regexp>::new_i32(nsub.wrapping_add(1));
            let _sub = rt::guard(&raw mut sub);
            for i in 0..nsub {
                *sub.op_index(i) = Regexp::Incref(*Regexp::sub(re).offset(i as isize));
            }
            *sub.op_index(nsub) = m;
            Regexp::Decref(re);
            re = Regexp::Concat(sub.data(), nsub.wrapping_add(1), pf);
        } else {
            let mut sub = rt::room!([*mut Regexp; 2]);
            sub[0] = re;
            sub[1] = m;
            re = Regexp::Concat(&raw mut sub as *mut *mut Regexp, 2, pf);
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_5.p(), pattern, rt::zeroed!(allocator<i8>));
            vector_pair_string_Regexp_ptr::emplace_back_string_ref_T_1091(
                &raw mut (*this).elem_,
                t_5.live(),
                &raw mut re,
            );
        }
        n
    }

    /// Compiles the set in preparation for matching.
    /// Returns false if the compiler runs out of memory.
    /// Add() must not be called again after Compile().
    /// Compile() must be called before Match().
    pub unsafe fn Compile(this: *mut Self) -> bool {
        if (*this).compiled_ {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    105,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                    LogMessage::InternalStream(t_1.live()),
                    c"RE2::Set::Compile() called more than once".as_ptr() as *const [i8; 42],
                ));
            }
            return false;
        }
        (*this).compiled_ = true;
        (*this).size_ = vector_pair_string_Regexp_ptr::size(&raw const (*this).elem_) as i32;
        // Sort the elements by their patterns. This is good enough for now
        // until we have a Regexp comparison function. (Maybe someday...)
        sort_d392(
            vector_pair_string_Regexp_ptr::begin(&raw mut (*this).elem_),
            vector_pair_string_Regexp_ptr::end(&raw mut (*this).elem_),
            RE2_Set_Compile_Lambda { _empty: 0 },
        );
        let mut sub = PODArray::<*mut Regexp>::new_i32((*this).size_);
        let _sub = rt::guard(&raw mut sub);
        let mut i: i32 = 0;
        while i < (*this).size_ {
            *sub.op_index(i) = (*vector_pair_string_Regexp_ptr::op_index(&raw mut (*this).elem_, i as usize)).second;
            i = i.wrapping_add(1);
        }
        vector_pair_string_Regexp_ptr::__Cr_clear_198a7(&raw mut (*this).elem_);
        vector_pair_string_Regexp_ptr::shrink_to_fit(&raw mut (*this).elem_);
        let pf = RE2_Options::ParseFlags(&raw const (*this).options_) as Regexp_ParseFlags;
        let re = Regexp::Alternate(sub.data(), (*this).size_, pf);
        unique_ptr_Prog::reset_Prog_ptr(
            &raw mut (*this).prog_,
            Prog::CompileSet(re, (*this).anchor_, RE2_Options::max_mem(&raw const (*this).options_)),
        );
        Regexp::Decref(re);
        !op_eq::<Prog, __Cr_default_delete_b7b17<Prog>>((*this).prog_, std::ptr::null_mut::<rt::c_void>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Set_Compile_Lambda {
    pub _empty: u8,
}

impl RE2_Set_Compile_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const pair_string_Regexp_ptr, b: *const pair_string_Regexp_ptr) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(&raw const (*a).first, &raw const (*b).first),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl RE2_Set {
    /// Returns true if text matches at least one of the regexps in the set.
    /// Fills v (if not NULL) with the indices of the matching regexps.
    /// Callers must not expect v to be sorted.
    /// The indices are in the half-open interval [0, Size()).
    pub unsafe fn Match(this: *const Self, text: basic_string_view<i8, char_traits_i8>, v: *mut vector_i32) -> bool {
        Self::Match_ErrorInfo_ptr(this, text, v, std::ptr::null_mut::<RE2_Set_ErrorInfo>())
    }

    /// As above, but populates error_info (if not NULL) when none of the regexps
    /// in the set matched. This can inform callers when DFA execution fails, for
    /// example, because they might wish to handle that case differently.
    pub unsafe fn Match_ErrorInfo_ptr(
        this: *const Self,
        text: basic_string_view<i8, char_traits_i8>,
        v: *mut vector_i32,
        error_info: *mut RE2_Set_ErrorInfo,
    ) -> bool {
        if !(*this).compiled_ {
            if !error_info.is_null() {
                (*error_info).kind = Self::kNotCompiled;
            }
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                    142,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<42>(
                    LogMessage::InternalStream(t_1.live()),
                    c"RE2::Set::Match() called before compiling".as_ptr() as *const [i8; 42],
                ));
            }
            return false;
        }
        *context.p() = std::ptr::null::<RE2>();
        let mut dfa_failed = false;
        let mut matches = unique_ptr_SparseSet::new_157();
        let _matches = rt::guard(&raw mut matches);
        if !v.is_null() {
            unique_ptr_SparseSet::reset_SparseSet_ptr(
                &raw mut matches,
                rt::new_at(rt::operator_new(size_of::<SparseSet>()) as *mut SparseSet, SparseSet::new((*this).size_)),
            );
            vector_i32::__Cr_clear_b473f(v);
        }
        let ret_ = Prog::SearchDFA(
            (*this).prog_.op_arrow(),
            text,
            text,
            Prog::kAnchored,
            Prog::kManyMatch,
            std::ptr::null_mut::<basic_string_view<i8, char_traits_i8>>(),
            &raw mut dfa_failed,
            matches.get(),
        );
        if dfa_failed {
            if RE2_Options::log_errors(&raw const (*this).options_) {
                {
                    rt::temp!(t_3, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_3.p(), c"../../third_party/re2/src/re2/set.cc".as_ptr(), 158);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                        LogMessage::op_shl_i8_array_ref::<15>(
                            LogMessage::op_shl_i8_array_ref::<3>(
                                LogMessage::op_shl_i32(
                                    LogMessage::op_shl_i8_array_ref::<12>(
                                        LogMessage::op_shl_i8_array_ref::<3>(
                                            LogMessage::op_shl_i32(
                                                LogMessage::op_shl_i8_array_ref::<14>(
                                                    LogMessage::op_shl_i8_array_ref::<20>(
                                                        LogMessage::InternalStream(t_3.live()),
                                                        c"DFA out of memory: ".as_ptr() as *const [i8; 20],
                                                    ),
                                                    c"program size ".as_ptr() as *const [i8; 14],
                                                ),
                                                Prog::size((*this).prog_.op_arrow()),
                                            ),
                                            c", ".as_ptr() as *const [i8; 3],
                                        ),
                                        c"list count ".as_ptr() as *const [i8; 12],
                                    ),
                                    Prog::list_count((*this).prog_.op_arrow()),
                                ),
                                c", ".as_ptr() as *const [i8; 3],
                            ),
                            c"bytemap range ".as_ptr() as *const [i8; 15],
                        ),
                        Prog::bytemap_range((*this).prog_.op_arrow()),
                    ));
                }
            }
            if !error_info.is_null() {
                (*error_info).kind = Self::kOutOfMemory;
            }
            return false;
        }
        if ret_ == false {
            if !error_info.is_null() {
                (*error_info).kind = Self::kNoError;
            }
            return false;
        }
        if !v.is_null() {
            if SparseSet::empty(matches.op_arrow()) != 0 {
                if !error_info.is_null() {
                    (*error_info).kind = Self::kInconsistent;
                }
                {
                    rt::temp!(t_4, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_4.p(),
                        c"../../third_party/re2/src/re2/set.cc".as_ptr(),
                        175,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<51>(
                        LogMessage::InternalStream(t_4.live()),
                        c"RE2::Set::Match() matched, but no matches returned".as_ptr() as *const [i8; 51],
                    ));
                }
                return false;
            }
            vector_i32::__Cr_assign_T_T_319_1d1c1(
                v,
                SparseSet::begin(matches.op_arrow()),
                SparseSet::end(matches.op_arrow()),
            );
        }
        if !error_info.is_null() {
            (*error_info).kind = Self::kNoError;
        }
        true
    }
}

/// An RE2::Set represents a collection of regexps that can
/// be searched for simultaneously.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Set {
    pub options_: RE2_Options,
    pub anchor_: RE2_Anchor,
    pub elem_: vector_pair_string_Regexp_ptr,
    pub compiled_: bool,
    pub size_: i32,
    pub prog_: unique_ptr_Prog,
}

pub type RE2_Set_ErrorKind = u32;
impl RE2_Set {
    pub const kNoError: RE2_Set_ErrorKind = 0;
    /// The set is not compiled.
    pub const kNotCompiled: RE2_Set_ErrorKind = 1;
    /// The DFA ran out of memory.
    pub const kOutOfMemory: RE2_Set_ErrorKind = 2;
    /// The result is inconsistent. This should never happen.
    pub const kInconsistent: RE2_Set_ErrorKind = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RE2_Set_ErrorInfo {
    pub kind: RE2_Set_ErrorKind,
}

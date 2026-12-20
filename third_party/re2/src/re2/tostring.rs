// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/tostring.cc

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::string::{basic_string, strchr_i8_ptr_i32_83a14};
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrFormat_i32, StrFormat_i32_i32,
};
use crate::third_party::re2::src::re2::regexp::{
    CharClass, Regexp, kRegexpAlternate, kRegexpAnyByte, kRegexpAnyChar, kRegexpBeginLine, kRegexpBeginText,
    kRegexpCapture, kRegexpCharClass, kRegexpConcat, kRegexpEmptyMatch, kRegexpEndLine, kRegexpEndText,
    kRegexpHaveMatch, kRegexpLiteral, kRegexpLiteralString, kRegexpNoMatch, kRegexpNoWordBoundary, kRegexpPlus,
    kRegexpQuest, kRegexpRepeat, kRegexpStar, kRegexpWordBoundary, op_and,
};
use crate::third_party::re2::src::re2::walker::Regexp_Walker;

// Format a regular expression structure as a string.
// Tested by parse_test.cc

pub type Enum = u32;
pub const PrecAtom: Enum = 0;
pub const PrecUnary: Enum = 1;
pub const PrecConcat: Enum = 2;
pub const PrecAlternate: Enum = 3;
pub const PrecEmpty: Enum = 4;
pub const PrecParen: Enum = 5;
pub const PrecToplevel: Enum = 6;

/// Walker to generate string in s_.
/// The arg pointers are actually integers giving the
/// context precedence.
/// The child_args are always NULL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringWalker {
    pub base: Regexp_Walker<i32>,
    /// The string the walker appends to.
    pub t_: *mut basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringWalker_vtable {
    pub destroy: unsafe fn(*mut ToStringWalker),
    pub delete: unsafe fn(*mut ToStringWalker),
    pub PreVisit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub PostVisit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub Copy_: unsafe fn(*mut ToStringWalker, i32) -> i32,
    pub ShortVisit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for ToStringWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToStringWalker) { ToStringWalker::dtor(this) }
}

pub static ToStringWalker_VTABLE: rt::Const<(rt::VTable<ToStringWalker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ToStringWalker_vtable {
        destroy: ToStringWalker::dtor,
        delete: |p0| unsafe {
            ToStringWalker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: ToStringWalker::PreVisit,
        PostVisit: ToStringWalker::PostVisit,
        Copy_: |p0, p1| unsafe { Regexp_Walker::<i32>::Copy_(p0 as *mut Regexp_Walker<i32>, p1) },
        ShortVisit: ToStringWalker::ShortVisit,
    },
},));

impl ToStringWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Regexp_Walker::<i32>::re2_dtor_bd4dd(this as *mut Regexp_Walker<i32>); }

    #[inline]
    pub unsafe fn new(t: *mut basic_string<i8>) -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<i32>), t_: std::ptr::null_mut::<basic_string<i8>>() };
        Regexp_Walker::<i32>::re2_ctor_af455(&raw mut this as *mut Regexp_Walker<i32>);
        this.base.vptr = &raw const ToStringWalker_VTABLE.0.0.slots as *const rt::Table;
        this.t_ = t;
        this
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32) -> i32 { 0 }
}

impl Regexp {
    /// Returns a string representation of the current regexp,
    /// using as few parentheses as possible.
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::ctor(ret);
        let _t = rt::guard(ret);
        let mut w = ToStringWalker::new(ret);
        let _w = rt::guard(&raw mut w);
        Regexp_Walker::<i32>::WalkExponential(&raw mut w.base, this, PrecToplevel as i32, 100000);
        if Regexp_Walker::<i32>::stopped_early(&raw mut w.base) {
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c" [truncated]".as_ptr());
        }
        core::mem::forget(_t);
    }
}

impl ToStringWalker {
    /// Visits re before children are processed.
    /// Appends ( if needed and passes new precedence to children.
    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 {
        let prec = parent_arg;
        let mut nprec = PrecAtom as i32;
        match Regexp::op(re) {
            kRegexpNoMatch
            | kRegexpEmptyMatch
            | kRegexpLiteral
            | kRegexpAnyChar
            | kRegexpAnyByte
            | kRegexpBeginLine
            | kRegexpEndLine
            | kRegexpBeginText
            | kRegexpEndText
            | kRegexpWordBoundary
            | kRegexpNoWordBoundary
            | kRegexpCharClass
            | kRegexpHaveMatch => {
                nprec = PrecAtom as i32;
            }
            kRegexpConcat | kRegexpLiteralString => {
                if prec < PrecConcat as i32 {
                    <basic_string<i8>>::append((*this).t_, c"(?:".as_ptr());
                }
                nprec = PrecConcat as i32;
            }
            kRegexpAlternate => {
                if prec < PrecAlternate as i32 {
                    <basic_string<i8>>::append((*this).t_, c"(?:".as_ptr());
                }
                nprec = PrecAlternate as i32;
            }
            kRegexpCapture => {
                <basic_string<i8>>::append((*this).t_, c"(".as_ptr());
                if Regexp::cap(re) == 0 {
                    {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                            105,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<26>(
                            LogMessage::InternalStream(t_1.live()),
                            c"kRegexpCapture cap() == 0".as_ptr() as *const [i8; 26],
                        ));
                    }
                }
                if !Regexp::name(re).is_null() {
                    <basic_string<i8>>::append((*this).t_, c"?P<".as_ptr());
                    <basic_string<i8>>::append_string_ref((*this).t_, Regexp::name(re));
                    <basic_string<i8>>::append((*this).t_, c">".as_ptr());
                }
                nprec = PrecParen as i32;
            }
            kRegexpStar | kRegexpPlus | kRegexpQuest | kRegexpRepeat => {
                if prec < PrecUnary as i32 {
                    <basic_string<i8>>::append((*this).t_, c"(?:".as_ptr());
                }
                // The subprecedence here is PrecAtom instead of PrecUnary
                // because PCRE treats two unary ops in a row as a parse error.
                nprec = PrecAtom as i32;
            }
            _ => {}
        }
        nprec
    }
}

pub unsafe fn AppendLiteral(t: *mut basic_string<i8>, mut r: i32, foldcase: bool) {
    if r != 0 && r < 0x80 && !strchr_i8_ptr_i32_83a14(c"(){}[]*+?|.^$\\".as_ptr(), r).is_null() {
        <basic_string<i8>>::append_usize_i8(t, 1, 92);
        <basic_string<i8>>::append_usize_i8(t, 1, r as i8);
    } else if foldcase && b'a' as i32 <= r && r <= b'z' as i32 {
        r = r.wrapping_sub(b'a' as i32 - b'A' as i32);
        <basic_string<i8>>::append_usize_i8(t, 1, b'[' as i8);
        <basic_string<i8>>::append_usize_i8(t, 1, r as i8);
        <basic_string<i8>>::append_usize_i8(t, 1, (r as i8).wrapping_add(b'a' as i8).wrapping_sub(b'A' as i8));
        <basic_string<i8>>::append_usize_i8(t, 1, b']' as i8);
    } else {
        AppendCCRange(t, r, r);
    }
}

impl ToStringWalker {
    /// Visits re after children are processed.
    /// For childless regexps, all the work is done here.
    /// For regexps with children, append any unary suffixes or ).
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: i32,
        pre_arg: i32,
        child_args: *mut i32,
        nchild_args: i32,
    ) -> i32 {
        let prec = parent_arg;
        match Regexp::op(re) {
            kRegexpNoMatch => {
                // There's no simple symbol for "no match", but
                // [^0-Runemax] excludes everything.
                <basic_string<i8>>::append((*this).t_, c"[^\\x00-\\x{10ffff}]".as_ptr());
            }
            kRegexpEmptyMatch => {
                // Append (?:) to make empty string visible,
                // unless this is already being parenthesized.
                if prec < PrecEmpty as i32 {
                    <basic_string<i8>>::append((*this).t_, c"(?:)".as_ptr());
                }
            }
            kRegexpLiteral => {
                AppendLiteral((*this).t_, Regexp::rune(re), op_and(Regexp::parse_flags(re), Regexp::FoldCase) != 0);
            }
            kRegexpLiteralString => {
                let mut i: i32 = 0;
                while i < Regexp::nrunes(re) {
                    AppendLiteral(
                        (*this).t_,
                        *Regexp::runes(re).offset(i as isize),
                        op_and(Regexp::parse_flags(re), Regexp::FoldCase) != 0,
                    );
                    i = i.wrapping_add(1);
                }
                if prec < PrecConcat as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpConcat => {
                if prec < PrecConcat as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpAlternate => {
                // Clumsy but workable: the children all appended |
                // at the end of their strings, so just remove the last one.
                if *<basic_string<i8>>::__Cr_op_index_usize_7901d(
                    (*this).t_,
                    <basic_string<i8>>::__Cr_size_const_a6eef((*this).t_).wrapping_sub(1),
                ) as u8
                    == b'|'
                {
                    <basic_string<i8>>::erase_usize(
                        (*this).t_,
                        <basic_string<i8>>::__Cr_size_const_a6eef((*this).t_).wrapping_sub(1),
                        usize::MAX,
                    );
                } else {
                    {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                            188,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_string_ptr(
                            LogMessage::op_shl_i8_array_ref::<17>(
                                LogMessage::InternalStream(t_1.live()),
                                c"Bad final char: ".as_ptr() as *const [i8; 17],
                            ),
                            &raw const (*this).t_,
                        ));
                    }
                }
                if prec < PrecAlternate as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpStar => {
                <basic_string<i8>>::append((*this).t_, c"*".as_ptr());
                if op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0 {
                    <basic_string<i8>>::append((*this).t_, c"?".as_ptr());
                }
                if prec < PrecUnary as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpPlus => {
                <basic_string<i8>>::append((*this).t_, c"+".as_ptr());
                if op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0 {
                    <basic_string<i8>>::append((*this).t_, c"?".as_ptr());
                }
                if prec < PrecUnary as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpQuest => {
                <basic_string<i8>>::append((*this).t_, c"?".as_ptr());
                if op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0 {
                    <basic_string<i8>>::append((*this).t_, c"?".as_ptr());
                }
                if prec < PrecUnary as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpRepeat => {
                if Regexp::max(re) == -1 {
                    {
                        let mut t_3 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
                        let mut t_4 = rt::room!(i32);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::append_string_ref((*this).t_, {
                            StrFormat_i32(
                                t_2.p(),
                                {
                                    t_3 =
                                        str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"{%d,}".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = Regexp::min(re);
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        });
                    }
                } else if Regexp::min(re) == Regexp::max(re) {
                    {
                        let mut t_6 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
                        let mut t_7 = rt::room!(i32);
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::append_string_ref((*this).t_, {
                            StrFormat_i32(
                                t_5.p(),
                                {
                                    t_6 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"{%d}".as_ptr());
                                    &raw const t_6
                                },
                                {
                                    t_7 = Regexp::min(re);
                                    &raw const t_7
                                },
                            );
                            t_5.live()
                        });
                    }
                } else {
                    {
                        let mut t_9 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                        let mut t_10 = rt::room!(i32);
                        let mut t_11 = rt::room!(i32);
                        rt::temp!(t_8, basic_string<i8>);
                        <basic_string<i8>>::append_string_ref((*this).t_, {
                            StrFormat_i32_i32(
                                t_8.p(),
                                {
                                    t_9 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(
                                        c"{%d,%d}".as_ptr(),
                                    );
                                    &raw const t_9
                                },
                                {
                                    t_10 = Regexp::min(re);
                                    &raw const t_10
                                },
                                {
                                    t_11 = Regexp::max(re);
                                    &raw const t_11
                                },
                            );
                            t_8.live()
                        });
                    }
                }
                if op_and(Regexp::parse_flags(re), Regexp::NonGreedy) != 0 {
                    <basic_string<i8>>::append((*this).t_, c"?".as_ptr());
                }
                if prec < PrecUnary as i32 {
                    <basic_string<i8>>::append((*this).t_, c")".as_ptr());
                }
            }
            kRegexpAnyChar => {
                <basic_string<i8>>::append((*this).t_, c".".as_ptr());
            }
            kRegexpAnyByte => {
                <basic_string<i8>>::append((*this).t_, c"\\C".as_ptr());
            }
            kRegexpBeginLine => {
                <basic_string<i8>>::append((*this).t_, c"^".as_ptr());
            }
            kRegexpEndLine => {
                <basic_string<i8>>::append((*this).t_, c"$".as_ptr());
            }
            kRegexpBeginText => {
                <basic_string<i8>>::append((*this).t_, c"(?-m:^)".as_ptr());
            }
            kRegexpEndText => {
                if op_and(Regexp::parse_flags(re), Regexp::WasDollar) != 0 {
                    <basic_string<i8>>::append((*this).t_, c"(?-m:$)".as_ptr());
                } else {
                    <basic_string<i8>>::append((*this).t_, c"\\z".as_ptr());
                }
            }
            kRegexpWordBoundary => {
                <basic_string<i8>>::append((*this).t_, c"\\b".as_ptr());
            }
            kRegexpNoWordBoundary => {
                <basic_string<i8>>::append((*this).t_, c"\\B".as_ptr());
            }
            kRegexpCharClass => 'switch: {
                if CharClass::size(Regexp::cc(re)) == 0 {
                    <basic_string<i8>>::append((*this).t_, c"[^\\x00-\\x{10ffff}]".as_ptr());
                    break 'switch;
                }
                <basic_string<i8>>::append((*this).t_, c"[".as_ptr());
                // Heuristic: show class as negated if it contains the
                // non-character 0xFFFE and yet somehow isn't full.
                let mut cc = Regexp::cc(re);
                if CharClass::Contains(cc, 0xFFFE) && !CharClass::full(cc) {
                    cc = CharClass::Negate(cc);
                    <basic_string<i8>>::append((*this).t_, c"^".as_ptr());
                }
                let mut i = CharClass::begin(cc);
                while i != CharClass::end(cc) {
                    AppendCCRange((*this).t_, (*i).lo, (*i).hi);
                    i = i.add(1);
                }
                if cc != Regexp::cc(re) {
                    CharClass::Delete(cc);
                }
                <basic_string<i8>>::append((*this).t_, c"]".as_ptr());
            }
            kRegexpCapture => {
                <basic_string<i8>>::append((*this).t_, c")".as_ptr());
            }
            kRegexpHaveMatch => {
                // There's no syntax accepted by the parser to generate
                // this node (it is generated by RE2::Set) so make something
                // up that is readable but won't compile.
                {
                    let mut t_13 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
                    let mut t_14 = rt::room!(i32);
                    rt::temp!(t_12, basic_string<i8>);
                    <basic_string<i8>>::append_string_ref((*this).t_, {
                        StrFormat_i32(
                            t_12.p(),
                            {
                                t_13 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(
                                    c"(?HaveMatch:%d)".as_ptr(),
                                );
                                &raw const t_13
                            },
                            {
                                t_14 = Regexp::match_id(re);
                                &raw const t_14
                            },
                        );
                        t_12.live()
                    });
                }
            }
            _ => {}
        }
        // If the parent is an alternation, append the | for it.
        if prec == PrecAlternate as i32 {
            <basic_string<i8>>::append((*this).t_, c"|".as_ptr());
        }
        0
    }
}

/// Appends a rune for use in a character class to the string t.
pub unsafe fn AppendCCChar(t: *mut basic_string<i8>, r: i32) {
    if 0x20 <= r && r <= 0x7E {
        if !strchr_i8_ptr_i32_83a14(c"[]^-\\".as_ptr(), r).is_null() {
            <basic_string<i8>>::append(t, c"\\".as_ptr());
        }
        <basic_string<i8>>::append_usize_i8(t, 1, r as i8);
        return;
    }
    match r {
        13 /* '\r' */ => {
            <basic_string<i8>>::append(t, c"\\r".as_ptr());
            return;
        }
        9 /* '\t' */ => {
            <basic_string<i8>>::append(t, c"\\t".as_ptr());
            return;
        }
        10 /* '\n' */ => {
            <basic_string<i8>>::append(t, c"\\n".as_ptr());
            return;
        }
        12 => {
            <basic_string<i8>>::append(t, c"\\f".as_ptr());
            return;
        }
        _ => {}
    }
    if r < 0x100 {
        {
            let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
            let mut t_3 = rt::room!(i32);
            rt::temp!(t_1, basic_string<i8>);
            StrFormat_i32(
                t_1.p(),
                {
                    t_2 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"\\x%02x".as_ptr());
                    &raw const t_2
                },
                {
                    t_3 = { r };
                    &raw const t_3
                },
            );
            <basic_string<i8>>::op_add_assign_string_ref(t, t_1.live());
        }
        return;
    }
    {
        let mut t_5 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
        let mut t_6 = rt::room!(i32);
        rt::temp!(t_4, basic_string<i8>);
        StrFormat_i32(
            t_4.p(),
            {
                t_5 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"\\x{%x}".as_ptr());
                &raw const t_5
            },
            {
                t_6 = { r };
                &raw const t_6
            },
        );
        <basic_string<i8>>::op_add_assign_string_ref(t, t_4.live());
    }
}

/// Helper function.  See description below.
pub unsafe fn AppendCCRange(t: *mut basic_string<i8>, lo: i32, hi: i32) {
    if lo > hi {
        return;
    }
    AppendCCChar(t, lo);
    if lo < hi {
        <basic_string<i8>>::append(t, c"-".as_ptr());
        AppendCCChar(t, hi);
    }
}

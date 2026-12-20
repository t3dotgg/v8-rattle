// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/tostring.cc

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate_2};
use crate::lib::absl::strings::str_format::{str_format, str_format_3};
use crate::lib::string::{basic_string, strchr_str};
use crate::third_party::re2::src::re2::regexp::{
    CharClass, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT,
    REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT,
    REGEXP_HAVE_MATCH, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS,
    REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;

// Format a regular expression structure as a string.
// Tested by parse_test.cc

pub type Enum = u32;
pub const PREC_ATOM: Enum = 0;
pub const PREC_UNARY: Enum = 1;
pub const PREC_CONCAT: Enum = 2;
pub const PREC_ALTERNATE: Enum = 3;
pub const PREC_EMPTY: Enum = 4;
pub const PREC_PAREN: Enum = 5;
pub const PREC_TOPLEVEL: Enum = 6;

/// Walker to generate string in s_.
/// The arg pointers are actually integers giving the
/// context precedence.
/// The child_args are always NULL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringWalker {
    pub base: RegexpWalker<i32>,
    /// The string the walker appends to.
    pub t: *mut basic_string<i8>,
}

impl ToStringWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegexpWalker::<i32>::destroy(this as *mut RegexpWalker<i32>); }

    #[inline]
    pub unsafe fn new(t: *mut basic_string<i8>) -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), t: std::ptr::null_mut::<basic_string<i8>>() };
        RegexpWalker::<i32>::construct(&raw mut this as *mut RegexpWalker<i32>);
        this.base.vptr = &raw const TO_STRING_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this.t = t;
        this
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, parent_arg: i32) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringWalkerVtable {
    pub destroy: unsafe fn(*mut ToStringWalker),
    pub delete: unsafe fn(*mut ToStringWalker),
    pub pre_visit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32, *mut bool) -> i32,
    pub post_visit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32, i32, *mut i32, i32) -> i32,
    pub copy: unsafe fn(*mut ToStringWalker, i32) -> i32,
    pub short_visit: unsafe fn(*mut ToStringWalker, *mut Regexp, i32) -> i32,
}

impl rt::Destroy for ToStringWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToStringWalker) { ToStringWalker::destroy(this) }
}

pub static TO_STRING_WALKER_VTABLE: rt::Const<(rt::VTable<ToStringWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ToStringWalkerVtable {
        destroy: ToStringWalker::destroy,
        delete: |p0| unsafe {
            ToStringWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: ToStringWalker::pre_visit,
        post_visit: ToStringWalker::post_visit,
        copy: |p0, p1| unsafe { RegexpWalker::<i32>::copy(p0 as *mut RegexpWalker<i32>, p1) },
        short_visit: ToStringWalker::short_visit,
    },
},));

impl Regexp {
    /// Returns a string representation of the current regexp,
    /// using as few parentheses as possible.
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::construct(ret);
        let _t = rt::guard(ret);
        rt::scoped!(ToStringWalker, w = ToStringWalker::new(ret));
        RegexpWalker::<i32>::walk_exponential(&raw mut w.base, this, PREC_TOPLEVEL as i32, 100000);
        if RegexpWalker::<i32>::stopped_early(&raw mut w.base) {
            <basic_string<i8>>::add_assign_2(ret, c" [truncated]".as_ptr());
        }
        core::mem::forget(_t);
    }
}

impl ToStringWalker {
    /// Visits re before children are processed.
    /// Appends ( if needed and passes new precedence to children.
    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, parent_arg: i32, stop: *mut bool) -> i32 {
        let prec = parent_arg;
        let mut nprec = PREC_ATOM as i32;
        match Regexp::op(re) {
            REGEXP_NO_MATCH
            | REGEXP_EMPTY_MATCH
            | REGEXP_LITERAL
            | REGEXP_ANY_CHAR
            | REGEXP_ANY_BYTE
            | REGEXP_BEGIN_LINE
            | REGEXP_END_LINE
            | REGEXP_BEGIN_TEXT
            | REGEXP_END_TEXT
            | REGEXP_WORD_BOUNDARY
            | REGEXP_NO_WORD_BOUNDARY
            | REGEXP_CHAR_CLASS
            | REGEXP_HAVE_MATCH => {
                nprec = PREC_ATOM as i32;
            }
            REGEXP_CONCAT | REGEXP_LITERAL_STRING => {
                if prec < PREC_CONCAT as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c"(?:".as_ptr());
                }
                nprec = PREC_CONCAT as i32;
            }
            REGEXP_ALTERNATE => {
                if prec < PREC_ALTERNATE as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c"(?:".as_ptr());
                }
                nprec = PREC_ALTERNATE as i32;
            }
            REGEXP_CAPTURE => {
                <basic_string<i8>>::append_i8((*this).t, c"(".as_ptr());
                if Regexp::cap(re) == 0 {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                            105,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<26>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"kRegexpCapture cap() == 0\0"),
                        ));
                    }
                }
                if !Regexp::name(re).is_null() {
                    <basic_string<i8>>::append_i8((*this).t, c"?P<".as_ptr());
                    <basic_string<i8>>::append((*this).t, Regexp::name(re));
                    <basic_string<i8>>::append_i8((*this).t, c">".as_ptr());
                }
                nprec = PREC_PAREN as i32;
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT => {
                if prec < PREC_UNARY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c"(?:".as_ptr());
                }
                // The subprecedence here is PREC_ATOM instead of PREC_UNARY
                // because PCRE treats two unary ops in a row as a parse error.
                nprec = PREC_ATOM as i32;
            }
            _ => {}
        }
        nprec
    }
}

pub unsafe fn append_literal(t: *mut basic_string<i8>, mut r: i32, foldcase: bool) {
    if r != 0 && r < 0x80 && !strchr_str(c"(){}[]*+?|.^$\\".as_ptr(), r).is_null() {
        <basic_string<i8>>::append_usize(t, 1, 92);
        <basic_string<i8>>::append_usize(t, 1, r as i8);
    } else if foldcase && b'a' as i32 <= r && r <= b'z' as i32 {
        r -= b'a' as i32 - b'A' as i32;
        <basic_string<i8>>::append_usize(t, 1, b'[' as i8);
        <basic_string<i8>>::append_usize(t, 1, r as i8);
        <basic_string<i8>>::append_usize(t, 1, (r as i8).wrapping_add(b'a' as i8).wrapping_sub(b'A' as i8));
        <basic_string<i8>>::append_usize(t, 1, b']' as i8);
    } else {
        append_cc_range(t, r, r);
    }
}

impl ToStringWalker {
    /// Visits re after children are processed.
    /// For childless regexps, all the work is done here.
    /// For regexps with children, append any unary suffixes or ).
    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: i32,
        pre_arg: i32,
        child_args: *mut i32,
        nchild_args: i32,
    ) -> i32 {
        let prec = parent_arg;
        match Regexp::op(re) {
            REGEXP_NO_MATCH => {
                // There's no simple symbol for "no match", but
                // [^0-Runemax] excludes everything.
                <basic_string<i8>>::append_i8((*this).t, c"[^\\x00-\\x{10ffff}]".as_ptr());
            }
            REGEXP_EMPTY_MATCH => {
                // Append (?:) to make empty string visible,
                // unless this is already being parenthesized.
                if prec < PREC_EMPTY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c"(?:)".as_ptr());
                }
            }
            REGEXP_LITERAL => {
                append_literal((*this).t, Regexp::rune(re), bitand(Regexp::parse_flags(re), Regexp::FOLD_CASE) != 0);
            }
            REGEXP_LITERAL_STRING => {
                let mut i: i32 = 0;
                while i < Regexp::nrunes(re) {
                    append_literal(
                        (*this).t,
                        *Regexp::runes(re).offset(i as isize),
                        bitand(Regexp::parse_flags(re), Regexp::FOLD_CASE) != 0,
                    );
                    i += 1;
                }
                if prec < PREC_CONCAT as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_CONCAT => {
                if prec < PREC_CONCAT as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_ALTERNATE => {
                // Clumsy but workable: the children all appended |
                // at the end of their strings, so just remove the last one.
                if *<basic_string<i8>>::index_mut((*this).t, <basic_string<i8>>::size((*this).t).wrapping_sub(1)) as u8
                    == b'|'
                {
                    <basic_string<i8>>::erase_usize(
                        (*this).t,
                        <basic_string<i8>>::size((*this).t).wrapping_sub(1),
                        usize::MAX,
                    );
                } else {
                    {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                            188,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_v_string(
                            LogMessage::shl_i8::<17>(
                                LogMessage::internal_stream(t.live()),
                                rt::literal(b"Bad final char: \0"),
                            ),
                            &raw const (*this).t,
                        ));
                    }
                }
                if prec < PREC_ALTERNATE as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_STAR => {
                <basic_string<i8>>::append_i8((*this).t, c"*".as_ptr());
                if bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"?".as_ptr());
                }
                if prec < PREC_UNARY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_PLUS => {
                <basic_string<i8>>::append_i8((*this).t, c"+".as_ptr());
                if bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"?".as_ptr());
                }
                if prec < PREC_UNARY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_QUEST => {
                <basic_string<i8>>::append_i8((*this).t, c"?".as_ptr());
                if bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"?".as_ptr());
                }
                if prec < PREC_UNARY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_REPEAT => {
                if Regexp::max(re) == -1 {
                    {
                        let mut t = rt::room!(FormatSpecTemplate<655355>);
                        let mut t_3 = rt::room!(i32);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::append((*this).t, {
                            str_format::<655355, *const i32, i32>(
                                t_2.p(),
                                {
                                    t = FormatSpecTemplate::<655355>::new(c"{%d,}".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_3 = Regexp::min(re);
                                    &raw const t_3
                                },
                            );
                            t_2.live()
                        });
                    }
                } else if Regexp::min(re) == Regexp::max(re) {
                    {
                        let mut t = rt::room!(FormatSpecTemplate<655355>);
                        let mut t_2 = rt::room!(i32);
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::append((*this).t, {
                            str_format::<655355, *const i32, i32>(
                                t_3.p(),
                                {
                                    t = FormatSpecTemplate::<655355>::new(c"{%d}".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_2 = Regexp::min(re);
                                    &raw const t_2
                                },
                            );
                            t_3.live()
                        });
                    }
                } else {
                    {
                        let mut t = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                        let mut t_2 = rt::room!(i32);
                        let mut t_3 = rt::room!(i32);
                        rt::temp!(t_4, basic_string<i8>);
                        <basic_string<i8>>::append((*this).t, {
                            str_format_3::<655355, 655355, i32, i32>(
                                t_4.p(),
                                {
                                    t = FormatSpecTemplate_2::<655355, 655355>::new(c"{%d,%d}".as_ptr());
                                    &raw const t
                                },
                                {
                                    t_2 = Regexp::min(re);
                                    &raw const t_2
                                },
                                {
                                    t_3 = Regexp::max(re);
                                    &raw const t_3
                                },
                            );
                            t_4.live()
                        });
                    }
                }
                if bitand(Regexp::parse_flags(re), Regexp::NON_GREEDY) != 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"?".as_ptr());
                }
                if prec < PREC_UNARY as i32 {
                    <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
                }
            }
            REGEXP_ANY_CHAR => {
                <basic_string<i8>>::append_i8((*this).t, c".".as_ptr());
            }
            REGEXP_ANY_BYTE => {
                <basic_string<i8>>::append_i8((*this).t, c"\\C".as_ptr());
            }
            REGEXP_BEGIN_LINE => {
                <basic_string<i8>>::append_i8((*this).t, c"^".as_ptr());
            }
            REGEXP_END_LINE => {
                <basic_string<i8>>::append_i8((*this).t, c"$".as_ptr());
            }
            REGEXP_BEGIN_TEXT => {
                <basic_string<i8>>::append_i8((*this).t, c"(?-m:^)".as_ptr());
            }
            REGEXP_END_TEXT => {
                if bitand(Regexp::parse_flags(re), Regexp::WAS_DOLLAR) != 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"(?-m:$)".as_ptr());
                } else {
                    <basic_string<i8>>::append_i8((*this).t, c"\\z".as_ptr());
                }
            }
            REGEXP_WORD_BOUNDARY => {
                <basic_string<i8>>::append_i8((*this).t, c"\\b".as_ptr());
            }
            REGEXP_NO_WORD_BOUNDARY => {
                <basic_string<i8>>::append_i8((*this).t, c"\\B".as_ptr());
            }
            REGEXP_CHAR_CLASS => 'switch: {
                if CharClass::size(Regexp::cc(re)) == 0 {
                    <basic_string<i8>>::append_i8((*this).t, c"[^\\x00-\\x{10ffff}]".as_ptr());
                    break 'switch;
                }
                <basic_string<i8>>::append_i8((*this).t, c"[".as_ptr());
                // Heuristic: show class as negated if it contains the
                // non-character 0xFFFE and yet somehow isn't full.
                let mut cc = Regexp::cc(re);
                if CharClass::contains(cc, 0xFFFE) && !CharClass::full(cc) {
                    cc = CharClass::negate(cc);
                    <basic_string<i8>>::append_i8((*this).t, c"^".as_ptr());
                }
                let mut i = CharClass::begin(cc);
                while i != CharClass::end(cc) {
                    append_cc_range((*this).t, (*i).lo, (*i).hi);
                    i = i.add(1);
                }
                if cc != Regexp::cc(re) {
                    CharClass::delete(cc);
                }
                <basic_string<i8>>::append_i8((*this).t, c"]".as_ptr());
            }
            REGEXP_CAPTURE => {
                <basic_string<i8>>::append_i8((*this).t, c")".as_ptr());
            }
            REGEXP_HAVE_MATCH => {
                // There's no syntax accepted by the parser to generate
                // this node (it is generated by RE2::Set) so make something
                // up that is readable but won't compile.
                {
                    let mut t = rt::room!(FormatSpecTemplate<655355>);
                    let mut t_2 = rt::room!(i32);
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::append((*this).t, {
                        str_format::<655355, *const i32, i32>(
                            t_3.p(),
                            {
                                t = FormatSpecTemplate::<655355>::new(c"(?HaveMatch:%d)".as_ptr());
                                &raw const t
                            },
                            {
                                t_2 = Regexp::match_id(re);
                                &raw const t_2
                            },
                        );
                        t_3.live()
                    });
                }
            }
            _ => {}
        }
        // If the parent is an alternation, append the | for it.
        if prec == PREC_ALTERNATE as i32 {
            <basic_string<i8>>::append_i8((*this).t, c"|".as_ptr());
        }
        0
    }
}

/// Appends a rune for use in a character class to the string t.
pub unsafe fn append_cc_char(t: *mut basic_string<i8>, r: i32) {
    if 0x20 <= r && r <= 0x7E {
        if !strchr_str(c"[]^-\\".as_ptr(), r).is_null() {
            <basic_string<i8>>::append_i8(t, c"\\".as_ptr());
        }
        <basic_string<i8>>::append_usize(t, 1, r as i8);
        return;
    }
    match r {
        13 /* '\r' */ => {
            <basic_string<i8>>::append_i8(t, c"\\r".as_ptr());
            return;
        }
        9 /* '\t' */ => {
            <basic_string<i8>>::append_i8(t, c"\\t".as_ptr());
            return;
        }
        10 /* '\n' */ => {
            <basic_string<i8>>::append_i8(t, c"\\n".as_ptr());
            return;
        }
        12 => {
            <basic_string<i8>>::append_i8(t, c"\\f".as_ptr());
            return;
        }
        _ => {}
    }
    if r < 0x100 {
        {
            let mut t_2 = rt::room!(FormatSpecTemplate<655355>);
            let mut t_3 = rt::room!(i32);
            rt::temp!(t_4, basic_string<i8>);
            str_format::<655355, *const i32, i32>(
                t_4.p(),
                {
                    t_2 = FormatSpecTemplate::<655355>::new(c"\\x%02x".as_ptr());
                    &raw const t_2
                },
                {
                    t_3 = { r };
                    &raw const t_3
                },
            );
            <basic_string<i8>>::add_assign(t, t_4.live());
        }
        return;
    }
    {
        let mut t_2 = rt::room!(FormatSpecTemplate<655355>);
        let mut t_3 = rt::room!(i32);
        rt::temp!(t_4, basic_string<i8>);
        str_format::<655355, *const i32, i32>(
            t_4.p(),
            {
                t_2 = FormatSpecTemplate::<655355>::new(c"\\x{%x}".as_ptr());
                &raw const t_2
            },
            {
                t_3 = { r };
                &raw const t_3
            },
        );
        <basic_string<i8>>::add_assign(t, t_4.live());
    }
}

/// Helper function.  See description below.
pub unsafe fn append_cc_range(t: *mut basic_string<i8>, lo: i32, hi: i32) {
    if lo > hi {
        return;
    }
    append_cc_char(t, lo);
    if lo < hi {
        <basic_string<i8>>::append_i8(t, c"-".as_ptr());
        append_cc_char(t, hi);
    }
}

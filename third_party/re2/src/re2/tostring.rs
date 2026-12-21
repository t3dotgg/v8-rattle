// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/tostring.cc

use std::ptr;
use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2};
use crate::lib::absl::strings::str_format::{str_format_with_2_args, str_format_with_arg};
use crate::lib::string::{strchr_str, string};
use crate::third_party::re2::src::re2::regexp::{
    REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT, REGEXP_CAPTURE,
    REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT, REGEXP_HAVE_MATCH,
    REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS, REGEXP_QUEST,
    REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use rt::{Place as _, Ptr, Text as _};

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
    pub t: Ptr<string>,
}

rt::derives!(ToStringWalker, base: RegexpWalker<i32>);

impl ToStringWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn new(t: Ptr<string>) -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<i32>), t: Ptr::null() };
        RegexpWalker::<i32>::construct(&this);
        this.vptr = Ptr::new(rt::table!(TO_STRING_WALKER_VTABLE));
        this.t = t;
        this
    }

    #[inline]
    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: i32) -> i32 { 0 }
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
    unsafe fn destroy(this: *mut ToStringWalker) { ToStringWalker::destroy(&*this) }
}

pub static TO_STRING_WALKER_VTABLE: rt::Const<(rt::VTable<ToStringWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToStringWalkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe { (*p0).pre_visit(Ptr::new(p1), p2, Ptr::new(p3)) },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).post_visit(Ptr::new(p1), p2, p3, Ptr::new(p4), p5) },
        copy: |p0, p1| unsafe { Ptr::new(p0 as *mut RegexpWalker<i32>).copy(p1) },
        short_visit: |p0, p1, p2| unsafe { (*p0).short_visit(Ptr::new(p1), p2) },
    },
},));

impl Regexp {
    /// Returns a string representation of the current regexp,
    /// using as few parentheses as possible.
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _t = rt::guard(ret);
        rt::scoped!(ToStringWalker, w = ToStringWalker::new(ret));
        w.walk_exponential(self.p(), PREC_TOPLEVEL as i32, 100000);
        if w.stopped_early() {
            ret.add_assign_2(c" [truncated]".p());
        }
        core::mem::forget(_t);
    }
}

impl ToStringWalker {
    /// Visits re before children are processed.
    /// Appends ( if needed and passes new precedence to children.
    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, parent_arg: i32, stop: Ptr<bool>) -> i32 {
        let prec = parent_arg;
        let mut nprec = PREC_ATOM as i32;
        match re.op() {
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
                    self.t.append_i8(c"(?:".p());
                }
                nprec = PREC_CONCAT as i32;
            }
            REGEXP_ALTERNATE => {
                if prec < PREC_ALTERNATE as i32 {
                    self.t.append_i8(c"(?:".p());
                }
                nprec = PREC_ALTERNATE as i32;
            }
            REGEXP_CAPTURE => {
                self.t.append_i8(c"(".p());
                if re.cap() == 0 {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                        105,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live().internal_stream().shl_i8::<26>(Ptr::new(rt::literal(b"kRegexpCapture cap() == 0\0"))),
                    );
                }
                if !re.name().is_null() {
                    self.t.append_i8(c"?P<".p());
                    self.t.append(re.name());
                    self.t.append_i8(c">".p());
                }
                nprec = PREC_PAREN as i32;
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_REPEAT => {
                if prec < PREC_UNARY as i32 {
                    self.t.append_i8(c"(?:".p());
                }
                // The subprecedence here is PrecAtom instead of PrecUnary
                // because PCRE treats two unary ops in a row as a parse error.
                nprec = PREC_ATOM as i32;
            }
            _ => {}
        }
        nprec
    }
}

pub unsafe fn append_literal(t: Ptr<string>, mut r: i32, foldcase: bool) {
    if r != 0 && r < 0x80 && !strchr_str(c"(){}[]*+?|.^$\\".p(), r).is_null() {
        t.append_usize(1, 92);
        t.append_usize(1, r as i8);
    } else if foldcase && b'a' as i32 <= r && r <= b'z' as i32 {
        r -= b'a' as i32 - b'A' as i32;
        t.append_usize(1, b'[' as i8);
        t.append_usize(1, r as i8);
        t.append_usize(1, (r as i8).wrapping_add(b'a' as i8).wrapping_sub(b'A' as i8));
        t.append_usize(1, b']' as i8);
    } else {
        append_cc_range(t, r, r);
    }
}

impl ToStringWalker {
    /// Visits re after children are processed.
    /// For childless regexps, all the work is done here.
    /// For regexps with children, append any unary suffixes or ).
    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: i32,
        pre_arg: i32,
        child_args: Ptr<i32>,
        nchild_args: i32,
    ) -> i32 {
        let prec = parent_arg;
        match re.op() {
            REGEXP_NO_MATCH => {
                // There's no simple symbol for "no match", but
                // [^0-Runemax] excludes everything.
                self.t.append_i8(c"[^\\x00-\\x{10ffff}]".p());
            }
            REGEXP_EMPTY_MATCH => {
                // Append (?:) to make empty string visible,
                // unless this is already being parenthesized.
                if prec < PREC_EMPTY as i32 {
                    self.t.append_i8(c"(?:)".p());
                }
            }
            REGEXP_LITERAL => {
                append_literal(self.t, re.rune(), bitand(re.parse_flags(), Regexp::FOLD_CASE) != 0);
            }
            REGEXP_LITERAL_STRING => {
                let mut i: i32 = 0;
                while i < re.nrunes() {
                    append_literal(
                        self.t,
                        *re.runes().offset(i as isize),
                        bitand(re.parse_flags(), Regexp::FOLD_CASE) != 0,
                    );
                    i += 1;
                }
                if prec < PREC_CONCAT as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_CONCAT => {
                if prec < PREC_CONCAT as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_ALTERNATE => {
                // Clumsy but workable: the children all appended |
                // at the end of their strings, so just remove the last one.
                if *self.t.index_mut(self.t.size().wrapping_sub(1)) as u8 == b'|' {
                    self.t.erase_usize(self.t.size().wrapping_sub(1), usize::MAX);
                } else {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/tostring.cc".as_ptr(),
                        188,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<17>(Ptr::new(rt::literal(b"Bad final char: \0")))
                            .shl_value_string(self.t.p()),
                    );
                }
                if prec < PREC_ALTERNATE as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_STAR => {
                self.t.append_i8(c"*".p());
                if bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0 {
                    self.t.append_i8(c"?".p());
                }
                if prec < PREC_UNARY as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_PLUS => {
                self.t.append_i8(c"+".p());
                if bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0 {
                    self.t.append_i8(c"?".p());
                }
                if prec < PREC_UNARY as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_QUEST => {
                self.t.append_i8(c"?".p());
                if bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0 {
                    self.t.append_i8(c"?".p());
                }
                if prec < PREC_UNARY as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_REPEAT => {
                if re.max() == -1 {
                    let mut t = rt::room!(FormatSpecTemplate<655355>);
                    let mut t_3 = rt::room!(i32);
                    rt::temp!(t_2, string);
                    self.t.append({
                        t = FormatSpecTemplate::<655355>::new(c"{%d,}".p());
                        t_3 = re.min();
                        str_format_with_arg(t_2.p(), t.p(), t_3.p());
                        t_2.live()
                    });
                } else if re.min() == re.max() {
                    let mut t = rt::room!(FormatSpecTemplate<655355>);
                    let mut t_2 = rt::room!(i32);
                    rt::temp!(t_3, string);
                    self.t.append({
                        t = FormatSpecTemplate::<655355>::new(c"{%d}".p());
                        t_2 = re.min();
                        str_format_with_arg(t_3.p(), t.p(), t_2.p());
                        t_3.live()
                    });
                } else {
                    let mut t = rt::room!(FormatSpecTemplate2<655355, 655355>);
                    let mut t_2 = rt::room!(i32);
                    let mut t_3 = rt::room!(i32);
                    rt::temp!(t_4, string);
                    self.t.append({
                        t = FormatSpecTemplate2::<655355, 655355>::new(c"{%d,%d}".p());
                        t_2 = re.min();
                        t_3 = re.max();
                        str_format_with_2_args(t_4.p(), t.p(), t_2.p(), t_3.p());
                        t_4.live()
                    });
                }
                if bitand(re.parse_flags(), Regexp::NON_GREEDY) != 0 {
                    self.t.append_i8(c"?".p());
                }
                if prec < PREC_UNARY as i32 {
                    self.t.append_i8(c")".p());
                }
            }
            REGEXP_ANY_CHAR => {
                self.t.append_i8(c".".p());
            }
            REGEXP_ANY_BYTE => {
                self.t.append_i8(c"\\C".p());
            }
            REGEXP_BEGIN_LINE => {
                self.t.append_i8(c"^".p());
            }
            REGEXP_END_LINE => {
                self.t.append_i8(c"$".p());
            }
            REGEXP_BEGIN_TEXT => {
                self.t.append_i8(c"(?-m:^)".p());
            }
            REGEXP_END_TEXT => {
                if bitand(re.parse_flags(), Regexp::WAS_DOLLAR) != 0 {
                    self.t.append_i8(c"(?-m:$)".p());
                } else {
                    self.t.append_i8(c"\\z".p());
                }
            }
            REGEXP_WORD_BOUNDARY => {
                self.t.append_i8(c"\\b".p());
            }
            REGEXP_NO_WORD_BOUNDARY => {
                self.t.append_i8(c"\\B".p());
            }
            REGEXP_CHAR_CLASS => 'switch: {
                if re.cc().size() == 0 {
                    self.t.append_i8(c"[^\\x00-\\x{10ffff}]".p());
                    break 'switch;
                }
                self.t.append_i8(c"[".p());
                // Heuristic: show class as negated if it contains the
                // non-character 0xFFFE and yet somehow isn't full.
                let mut cc = re.cc();
                if cc.contains(0xFFFE) && !cc.full() {
                    cc = cc.negate();
                    self.t.append_i8(c"^".p());
                }
                let mut i = cc.begin();
                while i != cc.end() {
                    append_cc_range(self.t, i.lo, i.hi);
                    i = i.add(1);
                }
                if cc != re.cc() {
                    cc.delete();
                }
                self.t.append_i8(c"]".p());
            }
            REGEXP_CAPTURE => {
                self.t.append_i8(c")".p());
            }
            REGEXP_HAVE_MATCH => {
                // There's no syntax accepted by the parser to generate
                // this node (it is generated by RE2::Set) so make something
                // up that is readable but won't compile.
                let mut t = rt::room!(FormatSpecTemplate<655355>);
                let mut t_2 = rt::room!(i32);
                rt::temp!(t_3, string);
                self.t.append({
                    t = FormatSpecTemplate::<655355>::new(c"(?HaveMatch:%d)".p());
                    t_2 = re.match_id();
                    str_format_with_arg(t_3.p(), t.p(), t_2.p());
                    t_3.live()
                });
            }
            _ => {}
        }
        // If the parent is an alternation, append the | for it.
        if prec == PREC_ALTERNATE as i32 {
            self.t.append_i8(c"|".p());
        }
        0
    }
}

/// Appends a rune for use in a character class to the string t.
pub unsafe fn append_cc_char(t: Ptr<string>, r: i32) {
    if 0x20 <= r && r <= 0x7E {
        if !strchr_str(c"[]^-\\".p(), r).is_null() {
            t.append_i8(c"\\".p());
        }
        t.append_usize(1, r as i8);
        return;
    }
    match r {
        13 /* '\r' */ => {
            t.append_i8(c"\\r".p());
            return;
        }
        9 /* '\t' */ => {
            t.append_i8(c"\\t".p());
            return;
        }
        10 /* '\n' */ => {
            t.append_i8(c"\\n".p());
            return;
        }
        12 => {
            t.append_i8(c"\\f".p());
            return;
        }
        _ => {}
    }
    if r < 0x100 {
        {
            let mut t_2 = FormatSpecTemplate::<655355>::new(c"\\x%02x".p());
            let mut t_3: i32 = { r };
            rt::object!(string, t_4 = str_format_with_arg::<i32, 655355>(t_2.p(), t_3.p()));
            t.add_assign(t_4);
        }
        return;
    }
    let mut t_2 = FormatSpecTemplate::<655355>::new(c"\\x{%x}".p());
    let mut t_3: i32 = { r };
    rt::object!(string, t_4 = str_format_with_arg::<i32, 655355>(t_2.p(), t_3.p()));
    t.add_assign(t_4);
}

/// Helper function.  See description below.
pub unsafe fn append_cc_range(t: Ptr<string>, lo: i32, hi: i32) {
    if lo > hi {
        return;
    }
    append_cc_char(t, lo);
    if lo < hi {
        t.append_i8(c"-".p());
        append_cc_char(t, hi);
    }
}

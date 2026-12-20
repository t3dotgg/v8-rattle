// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/mimics_pcre.cc

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::third_party::re2::src::re2::regexp::{
    REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT, REGEXP_CAPTURE,
    REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT, REGEXP_HAVE_MATCH,
    REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS, REGEXP_QUEST,
    REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;

// Walker class to compute whether library handles a regexp
// exactly as PCRE would.  See comment at top for conditions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCREWalker {
    pub base: RegexpWalker<bool>,
}

impl PCREWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegexpWalker::<bool>::destroy(this as *mut RegexpWalker<bool>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<bool>) };
        RegexpWalker::<bool>::construct(&raw mut this as *mut RegexpWalker<bool>);
        this.base.vptr = &raw const PCRE_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, a: bool) -> bool {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/mimics_pcre.cc".as_ptr(),
                47,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<30>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"PCREWalker::ShortVisit called\0"),
            ));
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCREWalkerVtable {
    pub destroy: unsafe fn(*mut PCREWalker),
    pub delete: unsafe fn(*mut PCREWalker),
    pub pre_visit: unsafe fn(*mut PCREWalker, *mut Regexp, bool, *mut bool) -> bool,
    pub post_visit: unsafe fn(*mut PCREWalker, *mut Regexp, bool, bool, *mut bool, i32) -> bool,
    pub copy: unsafe fn(*mut PCREWalker, bool) -> bool,
    pub short_visit: unsafe fn(*mut PCREWalker, *mut Regexp, bool) -> bool,
}

impl rt::Destroy for PCREWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut PCREWalker) { PCREWalker::destroy(this) }
}

pub static PCRE_WALKER_VTABLE: rt::Const<(rt::VTable<PCREWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PCREWalkerVtable {
        destroy: PCREWalker::destroy,
        delete: |p0| unsafe {
            PCREWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            RegexpWalker::<bool>::pre_visit(p0 as *mut RegexpWalker<bool>, p1, p2, p3)
        },
        post_visit: PCREWalker::post_visit,
        copy: |p0, p1| unsafe { RegexpWalker::<bool>::copy(p0 as *mut RegexpWalker<bool>, p1) },
        short_visit: PCREWalker::short_visit,
    },
},));

impl PCREWalker {
    /// Called after visiting each of re's children and accumulating
    /// the return values in child_args.  So child_args contains whether
    /// this library mimics PCRE for those subexpressions.
    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: bool,
        pre_arg: bool,
        child_args: *mut bool,
        nchild_args: i32,
    ) -> bool {
        // If children failed, so do we.
        for i in 0..nchild_args {
            if !*child_args.offset(i as isize) {
                return false;
            }
        }
        // Otherwise look for other reasons to fail.
        match Regexp::op(re) {
            // Look for repeated empty string.
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
                if can_be_empty_string(*Regexp::sub(re).add(0)) {
                    return false;
                }
            }
            REGEXP_REPEAT => {
                if Regexp::max(re) == -1 && can_be_empty_string(*Regexp::sub(re).add(0)) {
                    return false;
                }
            }
            // Look for \v
            REGEXP_LITERAL => {
                if Regexp::rune(re) == 11 {
                    return false;
                }
            }
            // Look for $ in single-line mode.
            REGEXP_END_TEXT | REGEXP_EMPTY_MATCH => {
                if bitand(Regexp::parse_flags(re), Regexp::WAS_DOLLAR) != 0 {
                    return false;
                }
            }
            // Look for ^ in multi-line mode.
            REGEXP_BEGIN_LINE => {
                // No condition: in single-line mode ^ becomes REGEXP_BEGIN_TEXT.
                return false;
            }
            _ => {}
        }
        // Not proven guilty.
        true
    }
}

impl Regexp {
    /// Whether to expect this library to find exactly the same answer as PCRE
    /// when running this regexp.  Most regexps do mimic PCRE exactly, but a few
    /// obscure cases behave differently.  Technically this is more a property
    /// of the Prog than the Regexp, but the computation is much easier to do
    /// on the Regexp.  See mimics_pcre.cc for the exact conditions.
    /// Returns whether this regexp's behavior will mimic PCRE's exactly.
    pub unsafe fn mimics_pcre(this: *mut Self) -> bool {
        rt::scoped!(PCREWalker, w = PCREWalker::new());
        RegexpWalker::<bool>::walk(&raw mut w.base, this, true)
    }
}

// Walker class to compute whether a Regexp can match an empty string.
// It is okay to overestimate.  For example, \b\B cannot match an empty
// string, because \b and \B are mutually exclusive, but this isn't
// that smart and will say it can.  Spurious empty strings
// will reduce the number of regexps we sanity check against PCRE,
// but they won't break anything.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringWalker {
    pub base: RegexpWalker<bool>,
}

impl EmptyStringWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegexpWalker::<bool>::destroy(this as *mut RegexpWalker<bool>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<bool>) };
        RegexpWalker::<bool>::construct(&raw mut this as *mut RegexpWalker<bool>);
        this.base.vptr = &raw const EMPTY_STRING_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, a: bool) -> bool {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/mimics_pcre.cc".as_ptr(),
                131,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<37>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"EmptyStringWalker::ShortVisit called\0"),
            ));
        }
        a
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringWalkerVtable {
    pub destroy: unsafe fn(*mut EmptyStringWalker),
    pub delete: unsafe fn(*mut EmptyStringWalker),
    pub pre_visit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool, *mut bool) -> bool,
    pub post_visit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool, bool, *mut bool, i32) -> bool,
    pub copy: unsafe fn(*mut EmptyStringWalker, bool) -> bool,
    pub short_visit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool) -> bool,
}

impl rt::Destroy for EmptyStringWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmptyStringWalker) { EmptyStringWalker::destroy(this) }
}

pub static EMPTY_STRING_WALKER_VTABLE: rt::Const<(rt::VTable<EmptyStringWalkerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyStringWalkerVtable {
            destroy: EmptyStringWalker::destroy,
            delete: |p0| unsafe {
                EmptyStringWalker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            pre_visit: |p0, p1, p2, p3| unsafe {
                RegexpWalker::<bool>::pre_visit(p0 as *mut RegexpWalker<bool>, p1, p2, p3)
            },
            post_visit: EmptyStringWalker::post_visit,
            copy: |p0, p1| unsafe { RegexpWalker::<bool>::copy(p0 as *mut RegexpWalker<bool>, p1) },
            short_visit: EmptyStringWalker::short_visit,
        },
    },));

impl EmptyStringWalker {
    /// Called after visiting re's children.  child_args contains the return
    /// value from each of the children's PostVisits (i.e., whether each child
    /// can match an empty string).  Returns whether this clause can match an
    /// empty string.
    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: bool,
        pre_arg: bool,
        child_args: *mut bool,
        nchild_args: i32,
    ) -> bool {
        match Regexp::op(re) {
            // never empty
            REGEXP_NO_MATCH
            | REGEXP_LITERAL
            | REGEXP_ANY_CHAR
            | REGEXP_ANY_BYTE
            | REGEXP_CHAR_CLASS
            | REGEXP_LITERAL_STRING => return false,
            // always empty
            // always empty, when they match
            // can always be empty
            REGEXP_EMPTY_MATCH
            | REGEXP_BEGIN_LINE
            | REGEXP_END_LINE
            | REGEXP_NO_WORD_BOUNDARY
            | REGEXP_WORD_BOUNDARY
            | REGEXP_BEGIN_TEXT
            | REGEXP_END_TEXT
            | REGEXP_STAR
            | REGEXP_QUEST
            | REGEXP_HAVE_MATCH => return true,
            // can be empty if all children can
            REGEXP_CONCAT => {
                for i in 0..nchild_args {
                    if !*child_args.offset(i as isize) {
                        return false;
                    }
                }
                return true;
            }
            // can be empty if any child can
            REGEXP_ALTERNATE => {
                for i in 0..nchild_args {
                    if *child_args.offset(i as isize) {
                        return true;
                    }
                }
                return false;
            }
            // can be empty if the child can
            REGEXP_PLUS | REGEXP_CAPTURE => return *child_args.add(0),
            // can be empty if child can or is x{0}
            REGEXP_REPEAT => return *child_args.add(0) || Regexp::min(re) == 0,
            _ => {}
        }
        false
    }
}

// Determine whether this library should match PCRE exactly
// for a particular Regexp.  (If so, the testing framework can
// check that it does.)
//
// This library matches PCRE except in these cases:
//   * the regexp contains a repetition of an empty string,
//     like (a*)* or (a*)+.  In this case, PCRE will treat
//     the repetition sequence as ending with an empty string,
//     while this library does not.
//   * Perl and PCRE differ on whether \v matches \n.
//     For historical reasons, this library implements the Perl behavior.
//   * Perl and PCRE allow $ in one-line mode to match either the very
//     end of the text or just before a \n at the end of the text.
//     This library requires it to match only the end of the text.
//   * Similarly, Perl and PCRE do not allow ^ in multi-line mode to
//     match the end of the text if the last character is a \n.
//     This library does allow it.
//
// Regexp::mimics_pcre checks for any of these conditions.

/// Returns whether re might match an empty string.
/// Returns whether re can match an empty string.
pub unsafe fn can_be_empty_string(re: *mut Regexp) -> bool {
    rt::scoped!(EmptyStringWalker, w = EmptyStringWalker::new());
    RegexpWalker::<bool>::walk(&raw mut w.base, re, true)
}

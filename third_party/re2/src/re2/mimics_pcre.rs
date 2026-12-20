// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/mimics_pcre.cc

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::third_party::re2::src::re2::regexp::{
    Regexp, kRegexpAlternate, kRegexpAnyByte, kRegexpAnyChar, kRegexpBeginLine, kRegexpBeginText, kRegexpCapture,
    kRegexpCharClass, kRegexpConcat, kRegexpEmptyMatch, kRegexpEndLine, kRegexpEndText, kRegexpHaveMatch,
    kRegexpLiteral, kRegexpLiteralString, kRegexpNoMatch, kRegexpNoWordBoundary, kRegexpPlus, kRegexpQuest,
    kRegexpRepeat, kRegexpStar, kRegexpWordBoundary, op_and,
};
use crate::third_party::re2::src::re2::walker::Regexp_Walker;

// Walker class to compute whether library handles a regexp
// exactly as PCRE would.  See comment at top for conditions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCREWalker {
    pub base: Regexp_Walker<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCREWalker_vtable {
    pub destroy: unsafe fn(*mut PCREWalker),
    pub delete: unsafe fn(*mut PCREWalker),
    pub PreVisit: unsafe fn(*mut PCREWalker, *mut Regexp, bool, *mut bool) -> bool,
    pub PostVisit: unsafe fn(*mut PCREWalker, *mut Regexp, bool, bool, *mut bool, i32) -> bool,
    pub Copy_: unsafe fn(*mut PCREWalker, bool) -> bool,
    pub ShortVisit: unsafe fn(*mut PCREWalker, *mut Regexp, bool) -> bool,
}

impl rt::Destroy for PCREWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut PCREWalker) { PCREWalker::dtor(this) }
}

pub static PCREWalker_VTABLE: rt::Const<(rt::VTable<PCREWalker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PCREWalker_vtable {
        destroy: PCREWalker::dtor,
        delete: |p0| unsafe {
            PCREWalker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: |p0, p1, p2, p3| unsafe {
            Regexp_Walker::<bool>::PreVisit_bool(p0 as *mut Regexp_Walker<bool>, p1, p2, p3)
        },
        PostVisit: PCREWalker::PostVisit,
        Copy_: |p0, p1| unsafe { Regexp_Walker::<bool>::Copy__bool(p0 as *mut Regexp_Walker<bool>, p1) },
        ShortVisit: PCREWalker::ShortVisit,
    },
},));

impl PCREWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Regexp_Walker::<bool>::re2_dtor_50122(this as *mut Regexp_Walker<bool>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<bool>) };
        Regexp_Walker::<bool>::re2_ctor_aa911(&raw mut this as *mut Regexp_Walker<bool>);
        this.base.vptr = &raw const PCREWalker_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, a: bool) -> bool {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/mimics_pcre.cc".as_ptr(),
                47,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<30>(
                LogMessage::InternalStream(t_1.live()),
                c"PCREWalker::ShortVisit called".as_ptr() as *const [i8; 30],
            ));
        }
        a
    }

    /// Called after visiting each of re's children and accumulating
    /// the return values in child_args.  So child_args contains whether
    /// this library mimics PCRE for those subexpressions.
    pub unsafe fn PostVisit(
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
            kRegexpStar | kRegexpPlus | kRegexpQuest => {
                if CanBeEmptyString(*Regexp::sub(re).add(0)) {
                    return false;
                }
            }
            kRegexpRepeat => {
                if Regexp::max(re) == -1 && CanBeEmptyString(*Regexp::sub(re).add(0)) {
                    return false;
                }
            }
            // Look for \v
            kRegexpLiteral => {
                if Regexp::rune(re) == 11 {
                    return false;
                }
            }
            // Look for $ in single-line mode.
            kRegexpEndText | kRegexpEmptyMatch => {
                if op_and(Regexp::parse_flags(re), Regexp::WasDollar) != 0 {
                    return false;
                }
            }
            // Look for ^ in multi-line mode.
            kRegexpBeginLine => {
                // No condition: in single-line mode ^ becomes kRegexpBeginText.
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
    pub unsafe fn MimicsPCRE(this: *mut Self) -> bool {
        let mut w = PCREWalker::new();
        let _w = rt::guard(&raw mut w);
        Regexp_Walker::<bool>::Walk_bool(&raw mut w.base, this, true)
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
    pub base: Regexp_Walker<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringWalker_vtable {
    pub destroy: unsafe fn(*mut EmptyStringWalker),
    pub delete: unsafe fn(*mut EmptyStringWalker),
    pub PreVisit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool, *mut bool) -> bool,
    pub PostVisit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool, bool, *mut bool, i32) -> bool,
    pub Copy_: unsafe fn(*mut EmptyStringWalker, bool) -> bool,
    pub ShortVisit: unsafe fn(*mut EmptyStringWalker, *mut Regexp, bool) -> bool,
}

impl rt::Destroy for EmptyStringWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmptyStringWalker) { EmptyStringWalker::dtor(this) }
}

pub static EmptyStringWalker_VTABLE: rt::Const<(rt::VTable<EmptyStringWalker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyStringWalker_vtable {
            destroy: EmptyStringWalker::dtor,
            delete: |p0| unsafe {
                EmptyStringWalker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PreVisit: |p0, p1, p2, p3| unsafe {
                Regexp_Walker::<bool>::PreVisit_bool(p0 as *mut Regexp_Walker<bool>, p1, p2, p3)
            },
            PostVisit: EmptyStringWalker::PostVisit,
            Copy_: |p0, p1| unsafe { Regexp_Walker::<bool>::Copy__bool(p0 as *mut Regexp_Walker<bool>, p1) },
            ShortVisit: EmptyStringWalker::ShortVisit,
        },
    },));

impl EmptyStringWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Regexp_Walker::<bool>::re2_dtor_50122(this as *mut Regexp_Walker<bool>); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<bool>) };
        Regexp_Walker::<bool>::re2_ctor_aa911(&raw mut this as *mut Regexp_Walker<bool>);
        this.base.vptr = &raw const EmptyStringWalker_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, a: bool) -> bool {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/mimics_pcre.cc".as_ptr(),
                131,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<37>(
                LogMessage::InternalStream(t_1.live()),
                c"EmptyStringWalker::ShortVisit called".as_ptr() as *const [i8; 37],
            ));
        }
        a
    }

    /// Called after visiting re's children.  child_args contains the return
    /// value from each of the children's PostVisits (i.e., whether each child
    /// can match an empty string).  Returns whether this clause can match an
    /// empty string.
    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: bool,
        pre_arg: bool,
        child_args: *mut bool,
        nchild_args: i32,
    ) -> bool {
        match Regexp::op(re) {
            // never empty
            kRegexpNoMatch | kRegexpLiteral | kRegexpAnyChar | kRegexpAnyByte | kRegexpCharClass
            | kRegexpLiteralString => return false,
            // always empty
            // always empty, when they match
            // can always be empty
            kRegexpEmptyMatch
            | kRegexpBeginLine
            | kRegexpEndLine
            | kRegexpNoWordBoundary
            | kRegexpWordBoundary
            | kRegexpBeginText
            | kRegexpEndText
            | kRegexpStar
            | kRegexpQuest
            | kRegexpHaveMatch => return true,
            // can be empty if all children can
            kRegexpConcat => {
                for i in 0..nchild_args {
                    if !*child_args.offset(i as isize) {
                        return false;
                    }
                }
                return true;
            }
            // can be empty if any child can
            kRegexpAlternate => {
                for i in 0..nchild_args {
                    if *child_args.offset(i as isize) {
                        return true;
                    }
                }
                return false;
            }
            // can be empty if the child can
            kRegexpPlus | kRegexpCapture => return *child_args.add(0),
            // can be empty if child can or is x{0}
            kRegexpRepeat => return *child_args.add(0) || Regexp::min(re) == 0,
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
// Regexp::MimicsPCRE checks for any of these conditions.

/// Returns whether re might match an empty string.
/// Returns whether re can match an empty string.
pub unsafe fn CanBeEmptyString(re: *mut Regexp) -> bool {
    let mut w = EmptyStringWalker::new();
    let _w = rt::guard(&raw mut w);
    Regexp_Walker::<bool>::Walk_bool(&raw mut w.base, re, true)
}

// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/simplify.cc

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::test_::unittests::copies::lib::__algorithm::all_of::all_of_Regexp_ptr_ptr_fn;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, CharClassBuilder, Regexp, RegexpOp, RegexpStatus, Regexp_ParseFlags, kRegexpAlternate, kRegexpAnyByte,
    kRegexpAnyChar, kRegexpBeginLine, kRegexpBeginText, kRegexpCapture, kRegexpCharClass, kRegexpConcat,
    kRegexpEmptyMatch, kRegexpEndLine, kRegexpEndText, kRegexpHaveMatch, kRegexpInternalError, kRegexpLiteral,
    kRegexpLiteralString, kRegexpNoMatch, kRegexpNoWordBoundary, kRegexpPlus, kRegexpQuest, kRegexpRepeat, kRegexpStar,
    kRegexpWordBoundary, op_and,
};
use crate::third_party::re2::src::re2::walker::Regexp_Walker;

impl Regexp {
    // Rewrite POSIX and other features in re
    // to use simple extended regular expression features.
    // Also sort and simplify character classes.

    /// Parses the regexp src and then simplifies it and sets *dst to the
    /// string representation of the simplified form.  Returns true on success.
    /// Returns false and sets *status (if status != NULL) on parse error.
    /// Parses the regexp src and then simplifies it and sets *dst to the
    /// string representation of the simplified form.  Returns true on success.
    /// Returns false and sets *error (if error != NULL) on error.
    pub unsafe fn SimplifyRegexp(
        src: basic_string_view<i8, char_traits_i8>,
        flags: Regexp_ParseFlags,
        dst: *mut basic_string<i8>,
        status: *mut RegexpStatus,
    ) -> bool {
        let re = Self::Parse(src, flags, status);
        if re.is_null() {
            return false;
        }
        let sre = Self::Simplify(re);
        Self::Decref(re);
        if sre.is_null() {
            if !status.is_null() {
                RegexpStatus::set_code(status, kRegexpInternalError);
                RegexpStatus::set_error_arg(status, src);
            }
            return false;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::ToString(t_1.p(), sre);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(dst, t_1.live());
        }
        Self::Decref(sre);
        true
    }

    /// Computes whether Regexp is already simple.
    /// Assuming the simple_ flags on the children are accurate,
    /// is this Regexp* simple?
    pub unsafe fn ComputeSimple(this: *mut Self) -> bool {
        let mut subs = std::ptr::null_mut::<*mut Self>();
        match (*this).op_ as RegexpOp {
            kRegexpNoMatch
            | kRegexpEmptyMatch
            | kRegexpLiteral
            | kRegexpLiteralString
            | kRegexpBeginLine
            | kRegexpEndLine
            | kRegexpBeginText
            | kRegexpWordBoundary
            | kRegexpNoWordBoundary
            | kRegexpEndText
            | kRegexpAnyChar
            | kRegexpAnyByte
            | kRegexpHaveMatch => return true,
            kRegexpConcat | kRegexpAlternate => {
                // These are simple as long as the subpieces are simple.
                subs = Self::sub(this);
                for i in 0..(*this).nsub_ as i32 {
                    if !Self::simple(*subs.offset(i as isize)) {
                        return false;
                    }
                }
                return true;
            }
            kRegexpCharClass => {
                // Simple as long as the char class is not empty, not full.
                if !(*this).ccb_.is_null() {
                    return !CharClassBuilder::empty((*this).ccb_) && !CharClassBuilder::full((*this).ccb_);
                }
                return !CharClass::empty((*this).cc_) && !CharClass::full((*this).cc_);
            }
            kRegexpCapture => {
                subs = Self::sub(this);
                return Self::simple(*subs.add(0));
            }
            kRegexpStar | kRegexpPlus | kRegexpQuest => {
                subs = Self::sub(this);
                if !Self::simple(*subs.add(0)) {
                    return false;
                }
                match (**subs.add(0)).op_ as RegexpOp {
                    kRegexpStar | kRegexpPlus | kRegexpQuest | kRegexpEmptyMatch | kRegexpNoMatch => return false,
                    _ => {}
                }
                return true;
            }
            kRegexpRepeat => return false,
            _ => {}
        }
        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                100,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl(
                LogMessage::op_shl_i8_array_ref::<36>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Case not handled in ComputeSimple: ".as_ptr() as *const [i8; 36],
                ),
                (*this).op_,
            ));
        }
        false
    }
}

/// Walker subclass used by Simplify.
/// Coalesces runs of star/plus/quest/repeat of the same literal along with any
/// occurrences of that literal into repeats of that literal. It also works for
/// char classes, any char and any byte.
/// PostVisit creates the coalesced result, which should then be simplified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoalesceWalker {
    pub base: Regexp_Walker<*mut Regexp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoalesceWalker_vtable {
    pub destroy: unsafe fn(*mut CoalesceWalker),
    pub delete: unsafe fn(*mut CoalesceWalker),
    pub PreVisit: unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp, *mut bool) -> *mut Regexp,
    pub PostVisit:
        unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut *mut Regexp, i32) -> *mut Regexp,
    pub Copy_: unsafe fn(*mut CoalesceWalker, *mut Regexp) -> *mut Regexp,
    pub ShortVisit: unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for CoalesceWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoalesceWalker) { CoalesceWalker::dtor(this) }
}

pub static CoalesceWalker_VTABLE: rt::Const<(rt::VTable<CoalesceWalker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CoalesceWalker_vtable {
        destroy: CoalesceWalker::dtor,
        delete: |p0| unsafe {
            CoalesceWalker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: |p0, p1, p2, p3| unsafe {
            Regexp_Walker::<*mut Regexp>::PreVisit_Regexp_ptr(p0 as *mut Regexp_Walker<*mut Regexp>, p1, p2, p3)
        },
        PostVisit: CoalesceWalker::PostVisit,
        Copy_: CoalesceWalker::Copy_,
        ShortVisit: CoalesceWalker::ShortVisit,
    },
},));

impl CoalesceWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Regexp_Walker::<*mut Regexp>::re2_dtor_74ae8(this as *mut Regexp_Walker<*mut Regexp>);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<*mut Regexp>) };
        Regexp_Walker::<*mut Regexp>::re2_ctor_79bff(&raw mut this as *mut Regexp_Walker<*mut Regexp>);
        this.base.vptr = &raw const CoalesceWalker_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

/// Walker subclass used by Simplify.
/// The simplify walk is purely post-recursive: given the simplified children,
/// PostVisit creates the simplified result.
/// The child_args are simplified Regexp*s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyWalker {
    pub base: Regexp_Walker<*mut Regexp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyWalker_vtable {
    pub destroy: unsafe fn(*mut SimplifyWalker),
    pub delete: unsafe fn(*mut SimplifyWalker),
    pub PreVisit: unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp, *mut bool) -> *mut Regexp,
    pub PostVisit:
        unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut *mut Regexp, i32) -> *mut Regexp,
    pub Copy_: unsafe fn(*mut SimplifyWalker, *mut Regexp) -> *mut Regexp,
    pub ShortVisit: unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for SimplifyWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimplifyWalker) { SimplifyWalker::dtor(this) }
}

pub static SimplifyWalker_VTABLE: rt::Const<(rt::VTable<SimplifyWalker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifyWalker_vtable {
        destroy: SimplifyWalker::dtor,
        delete: |p0| unsafe {
            SimplifyWalker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PreVisit: SimplifyWalker::PreVisit,
        PostVisit: SimplifyWalker::PostVisit,
        Copy_: SimplifyWalker::Copy_,
        ShortVisit: SimplifyWalker::ShortVisit,
    },
},));

impl SimplifyWalker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Regexp_Walker::<*mut Regexp>::re2_dtor_74ae8(this as *mut Regexp_Walker<*mut Regexp>);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(Regexp_Walker<*mut Regexp>) };
        Regexp_Walker::<*mut Regexp>::re2_ctor_79bff(&raw mut this as *mut Regexp_Walker<*mut Regexp>);
        this.base.vptr = &raw const SimplifyWalker_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl Regexp {
    // Simplifies a regular expression, returning a new regexp.
    // The new regexp uses traditional Unix egrep features only,
    // plus the Perl (?:) non-capturing parentheses.
    // Otherwise, no POSIX or Perl additions.  The new regexp
    // captures exactly the same subexpressions (with the same indices)
    // as the original.
    // Does not edit current object.
    // Caller must Decref() return value when done with it.

    /// Returns a _new_ simplified version of the current regexp.
    /// Does not edit the current regexp.
    /// Caller must release return value with re->Decref().
    /// Simplified means that counted repetition has been rewritten
    /// into simpler terms and all Perl/POSIX features have been
    /// removed.  The result will capture exactly the same
    /// subexpressions the original did, unless formatted with ToString.
    pub unsafe fn Simplify(this: *mut Self) -> *mut Self {
        let mut cw = CoalesceWalker::new();
        let _cw = rt::guard(&raw mut cw);
        let cre = Regexp_Walker::<*mut Self>::Walk_Regexp_ptr(&raw mut cw.base, this, std::ptr::null_mut::<Self>());
        if cre.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if Regexp_Walker::<*mut Self>::stopped_early(&raw mut cw.base) {
            Self::Decref(cre);
            return std::ptr::null_mut::<Self>();
        }
        let mut sw = SimplifyWalker::new();
        let _sw = rt::guard(&raw mut sw);
        let sre = Regexp_Walker::<*mut Self>::Walk_Regexp_ptr(&raw mut sw.base, cre, std::ptr::null_mut::<Self>());
        Self::Decref(cre);
        if sre.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if Regexp_Walker::<*mut Self>::stopped_early(&raw mut sw.base) {
            Self::Decref(sre);
            return std::ptr::null_mut::<Self>();
        }
        sre
    }
}

/// Utility function for PostVisit implementations that compares re->sub() with
/// child_args to determine whether any child_args changed. In the common case,
/// where nothing changed, calls Decref() for all child_args and returns false,
/// so PostVisit must return re->Incref(). Otherwise, returns true.
pub unsafe fn ChildArgsChanged(re: *mut Regexp, child_args: *mut *mut Regexp) -> bool {
    for i in 0..Regexp::nsub(re) {
        let sub = *Regexp::sub(re).offset(i as isize);
        let newsub = *child_args.offset(i as isize);
        if newsub != sub {
            return true;
        }
    }
    let mut i: i32 = 0;
    while i < Regexp::nsub(re) {
        let newsub = *child_args.offset(i as isize);
        Regexp::Decref(newsub);
        i = i.wrapping_add(1);
    }
    false
}

impl CoalesceWalker {
    pub unsafe fn Copy_(this: *mut Self, re: *mut Regexp) -> *mut Regexp { Regexp::Incref(re) }

    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp) -> *mut Regexp {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                228,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<34>(
                LogMessage::InternalStream(t_1.live()),
                c"CoalesceWalker::ShortVisit called".as_ptr() as *const [i8; 34],
            ));
        }
        Regexp::Incref(re)
    }

    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        if Regexp::nsub(re) == 0 {
            return Regexp::Incref(re);
        }
        if Regexp::op(re) != kRegexpConcat {
            if !ChildArgsChanged(re, child_args) {
                return Regexp::Incref(re);
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(nre, Regexp::op(re), Regexp::parse_flags(re));
            Regexp::AllocSub(nre, Regexp::nsub(re));
            let nre_subs = Regexp::sub(nre);
            let mut i: i32 = 0;
            while i < Regexp::nsub(re) {
                *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                i = i.wrapping_add(1);
            }
            // Repeats and Captures have additional data that must be copied.
            if Regexp::op(re) == kRegexpRepeat {
                *(*nre).min_() = Regexp::min(re);
                *(*nre).max_() = Regexp::max(re);
            } else if Regexp::op(re) == kRegexpCapture {
                *(*nre).cap_() = Regexp::cap(re);
            }
            return nre;
        }
        let mut can_coalesce = false;
        let mut i: i32 = 0;
        while i < Regexp::nsub(re) {
            if i.wrapping_add(1) < Regexp::nsub(re)
                && Self::CanCoalesce(*child_args.offset(i as isize), *child_args.offset(i.wrapping_add(1) as isize))
            {
                can_coalesce = true;
                break;
            }
            i = i.wrapping_add(1);
        }
        if !can_coalesce {
            if !ChildArgsChanged(re, child_args) {
                return Regexp::Incref(re);
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(nre, Regexp::op(re), Regexp::parse_flags(re));
            Regexp::AllocSub(nre, Regexp::nsub(re));
            let nre_subs = Regexp::sub(nre);
            let mut i: i32 = 0;
            while i < Regexp::nsub(re) {
                *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                i = i.wrapping_add(1);
            }
            return nre;
        }
        let mut i: i32 = 0;
        while i < Regexp::nsub(re) {
            if i.wrapping_add(1) < Regexp::nsub(re)
                && Self::CanCoalesce(*child_args.offset(i as isize), *child_args.offset(i.wrapping_add(1) as isize))
            {
                Self::DoCoalesce(child_args.offset(i as isize), child_args.offset(i.wrapping_add(1) as isize));
            }
            i = i.wrapping_add(1);
        }
        // Determine how many empty matches were left by DoCoalesce.
        let mut n: i32 = 0;
        for i in n..Regexp::nsub(re) {
            if Regexp::op(*child_args.offset(i as isize)) == kRegexpEmptyMatch {
                n = n.wrapping_add(1);
            }
        }
        // Build a new op.
        let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(nre, Regexp::op(re), Regexp::parse_flags(re));
        Regexp::AllocSub(nre, Regexp::nsub(re).wrapping_sub(n));
        let nre_subs = Regexp::sub(nre);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < Regexp::nsub(re) {
            'next: {
                if Regexp::op(*child_args.offset(i as isize)) == kRegexpEmptyMatch {
                    Regexp::Decref(*child_args.offset(i as isize));
                    break 'next;
                }
                *nre_subs.offset(j as isize) = *child_args.offset(i as isize);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        nre
    }

    // These functions are declared inside CoalesceWalker so that
    // they can edit the private fields of the Regexps they construct.

    /// Returns true if r1 and r2 can be coalesced. In particular, ensures that
    /// the parse flags are consistent. (They will not be checked again later.)
    pub unsafe fn CanCoalesce(r1: *mut Regexp, r2: *mut Regexp) -> bool {
        // r1 must be a star/plus/quest/repeat of a literal, char class, any char or
        // any byte.
        if (Regexp::op(r1) == kRegexpStar
            || Regexp::op(r1) == kRegexpPlus
            || Regexp::op(r1) == kRegexpQuest
            || Regexp::op(r1) == kRegexpRepeat)
            && (Regexp::op(*Regexp::sub(r1).add(0)) == kRegexpLiteral
                || Regexp::op(*Regexp::sub(r1).add(0)) == kRegexpCharClass
                || Regexp::op(*Regexp::sub(r1).add(0)) == kRegexpAnyChar
                || Regexp::op(*Regexp::sub(r1).add(0)) == kRegexpAnyByte)
        {
            // r2 must be a star/plus/quest/repeat of the same literal, char class,
            // any char or any byte.
            // The parse flags must be consistent.
            if (Regexp::op(r2) == kRegexpStar
                || Regexp::op(r2) == kRegexpPlus
                || Regexp::op(r2) == kRegexpQuest
                || Regexp::op(r2) == kRegexpRepeat)
                && Regexp::Equal(*Regexp::sub(r1).add(0), *Regexp::sub(r2).add(0))
                && op_and(Regexp::parse_flags(r1), Regexp::NonGreedy)
                    == op_and(Regexp::parse_flags(r2), Regexp::NonGreedy)
            {
                return true;
            }
            // ... OR an occurrence of that literal, char class, any char or any byte
            if Regexp::Equal(*Regexp::sub(r1).add(0), r2) {
                return true;
            }
            // ... OR a literal string that begins with that literal.
            // The parse flags must be consistent.
            if Regexp::op(*Regexp::sub(r1).add(0)) == kRegexpLiteral
                && Regexp::op(r2) == kRegexpLiteralString
                && *Regexp::runes(r2).add(0) == Regexp::rune(*Regexp::sub(r1).add(0))
                && op_and(Regexp::parse_flags(*Regexp::sub(r1).add(0)), Regexp::FoldCase)
                    == op_and(Regexp::parse_flags(r2), Regexp::FoldCase)
            {
                return true;
            }
        }
        false
    }

    /// Coalesces *r1ptr and *r2ptr. In most cases, the array elements afterwards
    /// will be empty match and the coalesced op. In other cases, where part of a
    /// literal string was removed to be coalesced, the array elements afterwards
    /// will be the coalesced op and the remainder of the literal string.
    pub unsafe fn DoCoalesce(r1ptr: *mut *mut Regexp, r2ptr: *mut *mut Regexp) {
        let mut jump: i32 = 0;
        let r1 = *r1ptr;
        let r2 = *r2ptr;
        let nre = Regexp::Repeat(Regexp::Incref(*Regexp::sub(r1).add(0)), Regexp::parse_flags(r1), 0, 0);
        match Regexp::op(r1) {
            kRegexpStar => {
                *(*nre).min_() = 0;
                *(*nre).max_() = -1;
            }
            kRegexpPlus => {
                *(*nre).min_() = 1;
                *(*nre).max_() = -1;
            }
            kRegexpQuest => {
                *(*nre).min_() = 0;
                *(*nre).max_() = 1;
            }
            kRegexpRepeat => {
                *(*nre).min_() = Regexp::min(r1);
                *(*nre).max_() = Regexp::max(r1);
            }
            _ => {
                Regexp::Decref(nre);
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                        378,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                        LogMessage::op_shl_i8_array_ref::<32>(
                            LogMessage::InternalStream(t_1.live()),
                            c"DoCoalesce failed: r1->op() is ".as_ptr() as *const [i8; 32],
                        ),
                        &Regexp::op(r1),
                    ));
                }
                return;
            }
        }
        'switch: {
            jump = match Regexp::op(r2) {
                kRegexpStar => 1,
                kRegexpPlus => 2,
                kRegexpQuest => 3,
                kRegexpRepeat => 4,
                kRegexpLiteral => 5,
                kRegexpCharClass => 6,
                kRegexpAnyChar => 7,
                kRegexpAnyByte => 8,
                kRegexpLiteralString => 9,
                _ => 10,
            };
            let mut at_2: usize = 1001;
            match jump {
                1 => {
                    jump = 0;
                }
                2 => {
                    jump = 0;
                    at_2 = 1003;
                }
                3 => {
                    jump = 0;
                    at_2 = 1006;
                }
                4 => {
                    jump = 0;
                    at_2 = 1008;
                }
                5 => {
                    jump = 0;
                    at_2 = 1011;
                }
                6 => {
                    jump = 0;
                    at_2 = 1011;
                }
                7 => {
                    jump = 0;
                    at_2 = 1011;
                }
                8 => {
                    jump = 0;
                    at_2 = 1011;
                }
                9 => {
                    jump = 0;
                    at_2 = 1017;
                }
                10 => {
                    jump = 0;
                    at_2 = 1018;
                }
                _ => {}
            }
            loop {
                match at_2 {
                    1001 => {
                        *(*nre).max_() = -1;
                        at_2 = 1 /* LeaveEmpty */;
                    }
                    1003 => {
                        let p_3 = (*nre).min_();
                        *p_3 = (*p_3).wrapping_add(1);
                        *(*nre).max_() = -1;
                        at_2 = 1 /* LeaveEmpty */;
                    }
                    1006 => {
                        if Regexp::max(nre) != -1 {
                            let p_4 = (*nre).max_();
                            *p_4 = (*p_4).wrapping_add(1);
                        }
                        at_2 = 1 /* LeaveEmpty */;
                    }
                    1008 => {
                        let p_5 = (*nre).min_();
                        *p_5 = (*p_5).wrapping_add(Regexp::min(r2));
                        if Regexp::max(r2) == -1 {
                            *(*nre).max_() = -1;
                        } else if Regexp::max(nre) != -1 {
                            let p_6 = (*nre).max_();
                            *p_6 = (*p_6).wrapping_add(Regexp::max(r2));
                        }
                        at_2 = 1 /* LeaveEmpty */;
                    }
                    1011 => {
                        let p_7 = (*nre).min_();
                        *p_7 = (*p_7).wrapping_add(1);
                        if Regexp::max(nre) != -1 {
                            let p_8 = (*nre).max_();
                            *p_8 = (*p_8).wrapping_add(1);
                        }
                        at_2 = 1 /* LeaveEmpty */;
                    }
                    1 /* LeaveEmpty */ => {
                        let p_9 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                        Regexp::ctor(p_9, kRegexpEmptyMatch, Regexp::NoParseFlags);
                        *r1ptr = p_9;
                        *r2ptr = nre;
                        break 'switch;
                    }
                    1017 => {
                        let r = Regexp::rune(*Regexp::sub(r1).add(0));
                        // Determine how much of the literal string is removed.
                        // We know that we have at least one rune. :)
                        let mut n: i32 = 1;
                        while n < Regexp::nrunes(r2) && *Regexp::runes(r2).offset(n as isize) == r {
                            n = n.wrapping_add(1);
                        }
                        let p_10 = (*nre).min_();
                        *p_10 = (*p_10).wrapping_add(n);
                        if Regexp::max(nre) != -1 {
                            let p_11 = (*nre).max_();
                            *p_11 = (*p_11).wrapping_add(n);
                        }
                        if n == Regexp::nrunes(r2) {
                            at_2 = 1 /* LeaveEmpty */;
                            continue;
                        }
                        *r1ptr = nre;
                        *r2ptr = Regexp::LiteralString(Regexp::runes(r2).offset(n as isize), Regexp::nrunes(r2).wrapping_sub(n), Regexp::parse_flags(r2));
                        break 'switch;
                    }
                    _ => {
                        Regexp::Decref(nre);
                        {
                            rt::temp!(t_12, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(t_12.p(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 439, kLogDebugFatal);
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(LogMessage::op_shl_i8_array_ref::<32>(LogMessage::InternalStream(t_12.live()), c"DoCoalesce failed: r2->op() is ".as_ptr() as *const [i8; 32]), &Regexp::op(r2)));
                        }
                        return;
                    }
                }
            }
        }
        Regexp::Decref(r1);
        Regexp::Decref(r2);
    }
}

impl SimplifyWalker {
    pub unsafe fn Copy_(this: *mut Self, re: *mut Regexp) -> *mut Regexp { Regexp::Incref(re) }

    pub unsafe fn ShortVisit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp) -> *mut Regexp {
        // Should never be called: we use Walk(), not WalkExponential().

        {
            rt::temp!(t_1, LogMessage);
            ctor_i8_ptr_i32_LogSeverity(
                t_1.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                454,
                kLogDebugFatal,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<34>(
                LogMessage::InternalStream(t_1.live()),
                c"SimplifyWalker::ShortVisit called".as_ptr() as *const [i8; 34],
            ));
        }
        Regexp::Incref(re)
    }

    pub unsafe fn PreVisit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp, stop: *mut bool) -> *mut Regexp {
        if Regexp::simple(re) {
            *stop = true;
            return Regexp::Incref(re);
        }
        std::ptr::null_mut::<Regexp>()
    }

    pub unsafe fn PostVisit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        match Regexp::op(re) {
            kRegexpNoMatch
            | kRegexpEmptyMatch
            | kRegexpLiteral
            | kRegexpLiteralString
            | kRegexpBeginLine
            | kRegexpEndLine
            | kRegexpBeginText
            | kRegexpWordBoundary
            | kRegexpNoWordBoundary
            | kRegexpEndText
            | kRegexpAnyChar
            | kRegexpAnyByte
            | kRegexpHaveMatch => {
                // All these are always simple.
                (*re).simple_ = true as u8;
                return Regexp::Incref(re);
            }
            kRegexpConcat | kRegexpAlternate => {
                // These are simple as long as the subpieces are simple.
                if !ChildArgsChanged(re, child_args) {
                    (*re).simple_ = true as u8;
                    return Regexp::Incref(re);
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(nre, Regexp::op(re), Regexp::parse_flags(re));
                Regexp::AllocSub(nre, Regexp::nsub(re));
                let nre_subs = Regexp::sub(nre);
                let mut i: i32 = 0;
                while i < Regexp::nsub(re) {
                    *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                    i = i.wrapping_add(1);
                }
                (*nre).simple_ = true as u8;
                return nre;
            }
            kRegexpCapture => {
                let newsub = *child_args.add(0);
                if newsub == *Regexp::sub(re).add(0) {
                    Regexp::Decref(newsub);
                    (*re).simple_ = true as u8;
                    return Regexp::Incref(re);
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(nre, kRegexpCapture, Regexp::parse_flags(re));
                Regexp::AllocSub(nre, 1);
                *Regexp::sub(nre).add(0) = newsub;
                *(*nre).cap_() = Regexp::cap(re);
                (*nre).simple_ = true as u8;
                return nre;
            }
            kRegexpStar | kRegexpPlus | kRegexpQuest => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if Regexp::op(newsub) == kRegexpEmptyMatch {
                    return newsub;
                }
                // These are simple as long as the subpiece is simple.
                if newsub == *Regexp::sub(re).add(0) {
                    Regexp::Decref(newsub);
                    (*re).simple_ = true as u8;
                    return Regexp::Incref(re);
                }
                // These are also idempotent if flags are constant.
                if Regexp::op(re) == Regexp::op(newsub) && Regexp::parse_flags(re) == Regexp::parse_flags(newsub) {
                    return newsub;
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::ctor(nre, Regexp::op(re), Regexp::parse_flags(re));
                Regexp::AllocSub(nre, 1);
                *Regexp::sub(nre).add(0) = newsub;
                (*nre).simple_ = true as u8;
                return nre;
            }
            kRegexpRepeat => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if Regexp::op(newsub) == kRegexpEmptyMatch {
                    return newsub;
                }
                let nre = Self::SimplifyRepeat(newsub, *(*re).min_(), *(*re).max_(), Regexp::parse_flags(re));
                Regexp::Decref(newsub);
                (*nre).simple_ = true as u8;
                return nre;
            }
            kRegexpCharClass => {
                let nre = Self::SimplifyCharClass(re);
                (*nre).simple_ = true as u8;
                return nre;
            }
            _ => {}
        }
        {
            rt::temp!(t_4, LogMessage);
            ctor_i8_ptr_i32_ErrorTag(t_4.p(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 570);
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                LogMessage::op_shl_i8_array_ref::<28>(
                    LogMessage::InternalStream(t_4.live()),
                    c"Simplify case not handled: ".as_ptr() as *const [i8; 28],
                ),
                &Regexp::op(re),
            ));
        }
        Regexp::Incref(re)
    }

    // These functions are declared inside SimplifyWalker so that
    // they can edit the private fields of the Regexps they construct.

    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Caller must Decref return value when done with it.
    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Returns a new Regexp, handing the ref to the caller.
    pub unsafe fn Concat2(re1: *mut Regexp, re2: *mut Regexp, parse_flags: Regexp_ParseFlags) -> *mut Regexp {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::ctor(re, kRegexpConcat, parse_flags);
        Regexp::AllocSub(re, 2);
        let subs = Regexp::sub(re);
        *subs.add(0) = re1;
        *subs.add(1) = re2;
        re
    }
}

/// Returns true if re is an empty-width op.
pub unsafe fn IsEmptyOp(re: *mut Regexp) -> bool {
    Regexp::op(re) == kRegexpBeginLine
        || Regexp::op(re) == kRegexpEndLine
        || Regexp::op(re) == kRegexpWordBoundary
        || Regexp::op(re) == kRegexpNoWordBoundary
        || Regexp::op(re) == kRegexpBeginText
        || Regexp::op(re) == kRegexpEndText
}

impl SimplifyWalker {
    /// Simplifies the expression re{min,max} in terms of *, +, and ?.
    /// Returns a new regexp.  Does not edit re.  Does not consume reference to re.
    /// Caller must Decref return value when done with it.
    /// Simplifies the expression re{min,max} in terms of *, +, and ?.
    /// Returns a new regexp.  Does not edit re.  Does not consume reference to re.
    /// Caller must Decref return value when done with it.
    /// The result will *not* necessarily have the right capturing parens
    /// if you call ToString() and re-parse it: (x){2} becomes (x)(x),
    /// but in the Regexp* representation, both (x) are marked as $1.
    pub unsafe fn SimplifyRepeat(re: *mut Regexp, mut min: i32, mut max: i32, f: Regexp_ParseFlags) -> *mut Regexp {
        // For an empty-width op OR a concatenation or alternation of empty-width
        // ops, cap the repetition count at 1.
        if IsEmptyOp(re)
            || ((Regexp::op(re) == kRegexpConcat || Regexp::op(re) == kRegexpAlternate)
                && all_of_Regexp_ptr_ptr_fn(
                    Regexp::sub(re),
                    Regexp::sub(re).offset(Regexp::nsub(re) as isize),
                    Some(IsEmptyOp),
                ))
        {
            min = min.min(1);
            max = max.min(1);
        }
        // x{n,} means at least n matches of x.
        if max == -1 {
            // Special case: x{0,} is x*
            if min == 0 {
                return Regexp::Star(Regexp::Incref(re), f);
            }
            // Special case: x{1,} is x+
            if min == 1 {
                return Regexp::Plus(Regexp::Incref(re), f);
            }
            // General case: x{4,} is xxxx+
            let mut nre_subs = PODArray::<*mut Regexp>::new_i32(min);
            let _nre_subs = rt::guard(&raw mut nre_subs);
            for i in 0..min.wrapping_sub(1) {
                *nre_subs.op_index(i) = Regexp::Incref(re);
            }
            *nre_subs.op_index(min.wrapping_sub(1)) = Regexp::Plus(Regexp::Incref(re), f);
            return Regexp::Concat(nre_subs.data(), min, f);
        }
        // Special case: (x){0} matches only empty string.
        if min == 0 && max == 0 {
            let p_1 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(p_1, kRegexpEmptyMatch, f);
            return p_1;
        }
        // Special case: x{1} is just x.
        if min == 1 && max == 1 {
            return Regexp::Incref(re);
        }
        // General case: x{n,m} means n copies of x and m copies of x?.
        // The machine will do less work if we nest the final m copies,
        // so that x{2,5} = xx(x(x(x)?)?)?

        // Build leading prefix: xx.  Capturing only on the last one.
        let mut nre: *mut Regexp = std::ptr::null_mut::<Regexp>();
        if min > 0 {
            let mut nre_subs = PODArray::<*mut Regexp>::new_i32(min);
            let _nre_subs_2 = rt::guard(&raw mut nre_subs);
            for i in 0..min {
                *nre_subs.op_index(i) = Regexp::Incref(re);
            }
            nre = Regexp::Concat(nre_subs.data(), min, f);
        }
        // Build and attach suffix: (x(x(x)?)?)?
        if max > min {
            let mut suf = Regexp::Quest(Regexp::Incref(re), f);
            for _ in min.wrapping_add(1)..max {
                suf = Regexp::Quest(Self::Concat2(Regexp::Incref(re), suf, f), f);
            }
            if nre.is_null() {
                nre = suf;
            } else {
                nre = Self::Concat2(nre, suf, f);
            }
        }
        if nre.is_null() {
            // Some degenerate case, like min > max, or min < max < 0.
            // This shouldn't happen, because the parser rejects such regexps.
            {
                rt::temp!(t_2, LogMessage);
                rt::temp!(t_3, basic_string<i8>);
                ctor_i8_ptr_i32_LogSeverity(
                    t_2.p(),
                    c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                    667,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                    LogMessage::op_shl_i8_array_ref::<6>(
                        LogMessage::op_shl_i32(
                            LogMessage::op_shl_i8_array_ref::<6>(
                                op_shl(
                                    LogMessage::op_shl_i8_array_ref::<21>(
                                        LogMessage::InternalStream(t_2.live()),
                                        c"Malformed repeat of ".as_ptr() as *const [i8; 21],
                                    ),
                                    {
                                        Regexp::ToString(t_3.p(), re);
                                        t_3.live()
                                    },
                                ),
                                c" min ".as_ptr() as *const [i8; 6],
                            ),
                            min,
                        ),
                        c" max ".as_ptr() as *const [i8; 6],
                    ),
                    max,
                ));
            }
            let p_4 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(p_4, kRegexpNoMatch, f);
            return p_4;
        }
        nre
    }

    /// Simplifies a character class by expanding any named classes
    /// into rune ranges.  Does not edit re.  Does not consume ref to re.
    /// Caller must Decref return value when done with it.
    /// Simplifies a character class.
    /// Caller must Decref return value when done with it.
    pub unsafe fn SimplifyCharClass(re: *mut Regexp) -> *mut Regexp {
        let cc = Regexp::cc(re);
        // Special cases
        if CharClass::empty(cc) {
            let p_1 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(p_1, kRegexpNoMatch, Regexp::parse_flags(re));
            return p_1;
        }
        if CharClass::full(cc) {
            let p_2 = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::ctor(p_2, kRegexpAnyChar, Regexp::parse_flags(re));
            return p_2;
        }
        Regexp::Incref(re)
    }
}

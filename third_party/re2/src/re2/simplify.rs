// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/simplify.cc

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::algorithm::all_of_2;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::regexp::{
    CharClass, CharClassBuilder, ParseFlags, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE,
    REGEXP_BEGIN_TEXT, REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE,
    REGEXP_END_TEXT, REGEXP_HAVE_MATCH, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH,
    REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS, REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp,
    RegexpOp, RegexpStatus, RegexpStatusCode, bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;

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
    pub unsafe fn simplify_regexp(
        src: basic_string_view<i8, CharTraitsI8>,
        flags: ParseFlags,
        dst: *mut basic_string<i8>,
        status: *mut RegexpStatus,
    ) -> bool {
        let re = Self::parse(src, flags, status);
        if re.is_null() {
            return false;
        }
        let sre = Self::simplify(re);
        Self::decref(re);
        if sre.is_null() {
            if !status.is_null() {
                RegexpStatus::set_code(status, RegexpStatusCode::RegexpInternalError);
                RegexpStatus::set_error_arg(status, src);
            }
            return false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::to_string(t.p(), sre);
            <basic_string<i8>>::assign_move(dst, t.live());
        }
        Self::decref(sre);
        true
    }

    /// Computes whether Regexp is already simple.
    /// Assuming the simple flags on the children are accurate,
    /// is this Regexp* simple?
    pub unsafe fn compute_simple(this: *mut Self) -> bool {
        let mut subs = std::ptr::null_mut::<*mut Self>();
        match (*this).op as RegexpOp {
            REGEXP_NO_MATCH
            | REGEXP_EMPTY_MATCH
            | REGEXP_LITERAL
            | REGEXP_LITERAL_STRING
            | REGEXP_BEGIN_LINE
            | REGEXP_END_LINE
            | REGEXP_BEGIN_TEXT
            | REGEXP_WORD_BOUNDARY
            | REGEXP_NO_WORD_BOUNDARY
            | REGEXP_END_TEXT
            | REGEXP_ANY_CHAR
            | REGEXP_ANY_BYTE
            | REGEXP_HAVE_MATCH => return true,
            REGEXP_CONCAT | REGEXP_ALTERNATE => {
                // These are simple as long as the subpieces are simple.
                subs = Self::sub(this);
                for i in 0..(*this).nsub as i32 {
                    if !Self::simple(*subs.offset(i as isize)) {
                        return false;
                    }
                }
                return true;
            }
            REGEXP_CHAR_CLASS => {
                // Simple as long as the char class is not empty, not full.
                if !(*this).ccb.is_null() {
                    return !CharClassBuilder::empty((*this).ccb) && !CharClassBuilder::full((*this).ccb);
                }
                return !CharClass::empty((*this).cc) && !CharClass::full((*this).cc);
            }
            REGEXP_CAPTURE => {
                subs = Self::sub(this);
                return Self::simple(*subs.add(0));
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
                subs = Self::sub(this);
                if !Self::simple(*subs.add(0)) {
                    return false;
                }
                match (**subs.add(0)).op as RegexpOp {
                    REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST | REGEXP_EMPTY_MATCH | REGEXP_NO_MATCH => return false,
                    _ => {}
                }
                return true;
            }
            REGEXP_REPEAT => return false,
            _ => {}
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                100,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl(
                LogMessage::shl_i8::<36>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Case not handled in ComputeSimple: \0"),
                ),
                (*this).op,
            ));
        }
        false
    }
}

/// Walker subclass used by Simplify.
/// Coalesces runs of star/plus/quest/repeat of the same literal along with any
/// occurrences of that literal into repeats of that literal. It also works for
/// char classes, any char and any byte.
/// post_visit creates the coalesced result, which should then be simplified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoalesceWalker {
    pub base: RegexpWalker<*mut Regexp>,
}

impl CoalesceWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RegexpWalker::<*mut Regexp>::destroy(this as *mut RegexpWalker<*mut Regexp>);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<*mut Regexp>) };
        RegexpWalker::<*mut Regexp>::construct(&raw mut this as *mut RegexpWalker<*mut Regexp>);
        this.base.vptr = &raw const COALESCE_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoalesceWalkerVtable {
    pub destroy: unsafe fn(*mut CoalesceWalker),
    pub delete: unsafe fn(*mut CoalesceWalker),
    pub pre_visit: unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp, *mut bool) -> *mut Regexp,
    pub post_visit:
        unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut *mut Regexp, i32) -> *mut Regexp,
    pub copy: unsafe fn(*mut CoalesceWalker, *mut Regexp) -> *mut Regexp,
    pub short_visit: unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for CoalesceWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoalesceWalker) { CoalesceWalker::destroy(this) }
}

pub static COALESCE_WALKER_VTABLE: rt::Const<(rt::VTable<CoalesceWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CoalesceWalkerVtable {
        destroy: CoalesceWalker::destroy,
        delete: |p0| unsafe {
            CoalesceWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            RegexpWalker::<*mut Regexp>::pre_visit(p0 as *mut RegexpWalker<*mut Regexp>, p1, p2, p3)
        },
        post_visit: CoalesceWalker::post_visit,
        copy: CoalesceWalker::copy,
        short_visit: CoalesceWalker::short_visit,
    },
},));

/// Walker subclass used by Simplify.
/// The simplify walk is purely post-recursive: given the simplified children,
/// post_visit creates the simplified result.
/// The child_args are simplified Regexp*s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyWalker {
    pub base: RegexpWalker<*mut Regexp>,
}

impl SimplifyWalker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RegexpWalker::<*mut Regexp>::destroy(this as *mut RegexpWalker<*mut Regexp>);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<*mut Regexp>) };
        RegexpWalker::<*mut Regexp>::construct(&raw mut this as *mut RegexpWalker<*mut Regexp>);
        this.base.vptr = &raw const SIMPLIFY_WALKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyWalkerVtable {
    pub destroy: unsafe fn(*mut SimplifyWalker),
    pub delete: unsafe fn(*mut SimplifyWalker),
    pub pre_visit: unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp, *mut bool) -> *mut Regexp,
    pub post_visit:
        unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut *mut Regexp, i32) -> *mut Regexp,
    pub copy: unsafe fn(*mut SimplifyWalker, *mut Regexp) -> *mut Regexp,
    pub short_visit: unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for SimplifyWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimplifyWalker) { SimplifyWalker::destroy(this) }
}

pub static SIMPLIFY_WALKER_VTABLE: rt::Const<(rt::VTable<SimplifyWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimplifyWalkerVtable {
        destroy: SimplifyWalker::destroy,
        delete: |p0| unsafe {
            SimplifyWalker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        pre_visit: SimplifyWalker::pre_visit,
        post_visit: SimplifyWalker::post_visit,
        copy: SimplifyWalker::copy,
        short_visit: SimplifyWalker::short_visit,
    },
},));

impl Regexp {
    // Simplifies a regular expression, returning a new regexp.
    // The new regexp uses traditional Unix egrep features only,
    // plus the Perl (?:) non-capturing parentheses.
    // Otherwise, no POSIX or Perl additions.  The new regexp
    // captures exactly the same subexpressions (with the same indices)
    // as the original.
    // Does not edit current object.
    // Caller must decref() return value when done with it.

    /// Returns a _new_ simplified version of the current regexp.
    /// Does not edit the current regexp.
    /// Caller must release return value with re->decref().
    /// Simplified means that counted repetition has been rewritten
    /// into simpler terms and all Perl/POSIX features have been
    /// removed.  The result will capture exactly the same
    /// subexpressions the original did, unless formatted with ToString.
    pub unsafe fn simplify(this: *mut Self) -> *mut Self {
        rt::scoped!(CoalesceWalker, cw = CoalesceWalker::new());
        let cre = RegexpWalker::<*mut Self>::walk(&raw mut cw.base, this, std::ptr::null_mut::<Self>());
        if cre.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if RegexpWalker::<*mut Self>::stopped_early(&raw mut cw.base) {
            Self::decref(cre);
            return std::ptr::null_mut::<Self>();
        }
        rt::scoped!(SimplifyWalker, sw = SimplifyWalker::new());
        let sre = RegexpWalker::<*mut Self>::walk(&raw mut sw.base, cre, std::ptr::null_mut::<Self>());
        Self::decref(cre);
        if sre.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if RegexpWalker::<*mut Self>::stopped_early(&raw mut sw.base) {
            Self::decref(sre);
            return std::ptr::null_mut::<Self>();
        }
        sre
    }
}

/// Utility function for post_visit implementations that compares re->sub() with
/// child_args to determine whether any child_args changed. In the common case,
/// where nothing changed, calls decref() for all child_args and returns false,
/// so post_visit must return re->incref(). Otherwise, returns true.
pub unsafe fn child_args_changed(re: *mut Regexp, child_args: *mut *mut Regexp) -> bool {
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
        Regexp::decref(newsub);
        i += 1;
    }
    false
}

impl CoalesceWalker {
    pub unsafe fn copy(this: *mut Self, re: *mut Regexp) -> *mut Regexp { Regexp::incref(re) }

    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp) -> *mut Regexp {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                228,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<34>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"CoalesceWalker::ShortVisit called\0"),
            ));
        }
        Regexp::incref(re)
    }

    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        if Regexp::nsub(re) == 0 {
            return Regexp::incref(re);
        }
        if Regexp::op(re) != REGEXP_CONCAT {
            if !child_args_changed(re, child_args) {
                return Regexp::incref(re);
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(nre, Regexp::op(re), Regexp::parse_flags(re));
            Regexp::alloc_sub(nre, Regexp::nsub(re));
            let nre_subs = Regexp::sub(nre);
            let mut i: i32 = 0;
            while i < Regexp::nsub(re) {
                *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                i += 1;
            }
            // Repeats and Captures have additional data that must be copied.
            if Regexp::op(re) == REGEXP_REPEAT {
                *(*nre).min_value() = Regexp::min(re);
                *(*nre).max_value() = Regexp::max(re);
            } else if Regexp::op(re) == REGEXP_CAPTURE {
                *(*nre).cap_value() = Regexp::cap(re);
            }
            return nre;
        }
        let mut can_coalesce = false;
        let mut i: i32 = 0;
        while i < Regexp::nsub(re) {
            if i + 1 < Regexp::nsub(re)
                && Self::can_coalesce(*child_args.offset(i as isize), *child_args.offset((i + 1) as isize))
            {
                can_coalesce = true;
                break;
            }
            i += 1;
        }
        if !can_coalesce {
            if !child_args_changed(re, child_args) {
                return Regexp::incref(re);
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(nre, Regexp::op(re), Regexp::parse_flags(re));
            Regexp::alloc_sub(nre, Regexp::nsub(re));
            let nre_subs = Regexp::sub(nre);
            let mut i: i32 = 0;
            while i < Regexp::nsub(re) {
                *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                i += 1;
            }
            return nre;
        }
        let mut i: i32 = 0;
        while i < Regexp::nsub(re) {
            if i + 1 < Regexp::nsub(re)
                && Self::can_coalesce(*child_args.offset(i as isize), *child_args.offset((i + 1) as isize))
            {
                Self::do_coalesce(child_args.offset(i as isize), child_args.offset((i + 1) as isize));
            }
            i += 1;
        }
        // Determine how many empty matches were left by do_coalesce.
        let mut n: i32 = 0;
        for i in n..Regexp::nsub(re) {
            if Regexp::op(*child_args.offset(i as isize)) == REGEXP_EMPTY_MATCH {
                n = n.wrapping_add(1);
            }
        }
        // Build a new op.
        let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(nre, Regexp::op(re), Regexp::parse_flags(re));
        Regexp::alloc_sub(nre, Regexp::nsub(re).wrapping_sub(n));
        let nre_subs = Regexp::sub(nre);
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < Regexp::nsub(re) {
            'next: {
                if Regexp::op(*child_args.offset(i as isize)) == REGEXP_EMPTY_MATCH {
                    Regexp::decref(*child_args.offset(i as isize));
                    break 'next;
                }
                *nre_subs.offset(j as isize) = *child_args.offset(i as isize);
                j = j.wrapping_add(1);
            }
            i += 1;
        }
        nre
    }

    // These functions are declared inside CoalesceWalker so that
    // they can edit the private fields of the Regexps they construct.

    /// Returns true if r1 and r2 can be coalesced. In particular, ensures that
    /// the parse flags are consistent. (They will not be checked again later.)
    pub unsafe fn can_coalesce(r1: *mut Regexp, r2: *mut Regexp) -> bool {
        // r1 must be a star/plus/quest/repeat of a literal, char class, any char or
        // any byte.
        if (Regexp::op(r1) == REGEXP_STAR
            || Regexp::op(r1) == REGEXP_PLUS
            || Regexp::op(r1) == REGEXP_QUEST
            || Regexp::op(r1) == REGEXP_REPEAT)
            && (Regexp::op(*Regexp::sub(r1).add(0)) == REGEXP_LITERAL
                || Regexp::op(*Regexp::sub(r1).add(0)) == REGEXP_CHAR_CLASS
                || Regexp::op(*Regexp::sub(r1).add(0)) == REGEXP_ANY_CHAR
                || Regexp::op(*Regexp::sub(r1).add(0)) == REGEXP_ANY_BYTE)
        {
            // r2 must be a star/plus/quest/repeat of the same literal, char class,
            // any char or any byte.
            // The parse flags must be consistent.
            if (Regexp::op(r2) == REGEXP_STAR
                || Regexp::op(r2) == REGEXP_PLUS
                || Regexp::op(r2) == REGEXP_QUEST
                || Regexp::op(r2) == REGEXP_REPEAT)
                && Regexp::equal(*Regexp::sub(r1).add(0), *Regexp::sub(r2).add(0))
                && bitand(Regexp::parse_flags(r1), Regexp::NON_GREEDY)
                    == bitand(Regexp::parse_flags(r2), Regexp::NON_GREEDY)
            {
                return true;
            }
            // ... OR an occurrence of that literal, char class, any char or any byte
            if Regexp::equal(*Regexp::sub(r1).add(0), r2) {
                return true;
            }
            // ... OR a literal string that begins with that literal.
            // The parse flags must be consistent.
            if Regexp::op(*Regexp::sub(r1).add(0)) == REGEXP_LITERAL
                && Regexp::op(r2) == REGEXP_LITERAL_STRING
                && *Regexp::runes(r2).add(0) == Regexp::rune(*Regexp::sub(r1).add(0))
                && bitand(Regexp::parse_flags(*Regexp::sub(r1).add(0)), Regexp::FOLD_CASE)
                    == bitand(Regexp::parse_flags(r2), Regexp::FOLD_CASE)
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
    pub unsafe fn do_coalesce(r1ptr: *mut *mut Regexp, r2ptr: *mut *mut Regexp) {
        let mut jump: i32 = 0;
        let r1 = *r1ptr;
        let r2 = *r2ptr;
        let nre = Regexp::repeat(Regexp::incref(*Regexp::sub(r1).add(0)), Regexp::parse_flags(r1), 0, 0);
        match Regexp::op(r1) {
            REGEXP_STAR => {
                *(*nre).min_value() = 0;
                *(*nre).max_value() = -1;
            }
            REGEXP_PLUS => {
                *(*nre).min_value() = 1;
                *(*nre).max_value() = -1;
            }
            REGEXP_QUEST => {
                *(*nre).min_value() = 0;
                *(*nre).max_value() = 1;
            }
            REGEXP_REPEAT => {
                *(*nre).min_value() = Regexp::min(r1);
                *(*nre).max_value() = Regexp::max(r1);
            }
            _ => {
                Regexp::decref(nre);
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                        378,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_v(
                        LogMessage::shl_i8::<32>(
                            LogMessage::internal_stream(t.live()),
                            rt::literal(b"DoCoalesce failed: r1->op() is \0"),
                        ),
                        &Regexp::op(r1),
                    ));
                }
                return;
            }
        }
        'switch: {
            jump = match Regexp::op(r2) {
                REGEXP_STAR => 1,
                REGEXP_PLUS => 2,
                REGEXP_QUEST => 3,
                REGEXP_REPEAT => 4,
                REGEXP_LITERAL => 5,
                REGEXP_CHAR_CLASS => 6,
                REGEXP_ANY_CHAR => 7,
                REGEXP_ANY_BYTE => 8,
                REGEXP_LITERAL_STRING => 9,
                _ => 10,
            };
            let mut at: usize = 1001;
            match jump {
                1 => {
                    jump = 0;
                }
                2 => {
                    jump = 0;
                    at = 1003;
                }
                3 => {
                    jump = 0;
                    at = 1006;
                }
                4 => {
                    jump = 0;
                    at = 1008;
                }
                5 => {
                    jump = 0;
                    at = 1011;
                }
                6 => {
                    jump = 0;
                    at = 1011;
                }
                7 => {
                    jump = 0;
                    at = 1011;
                }
                8 => {
                    jump = 0;
                    at = 1011;
                }
                9 => {
                    jump = 0;
                    at = 1017;
                }
                10 => {
                    jump = 0;
                    at = 1018;
                }
                _ => {}
            }
            loop {
                match at {
                    1001 => {
                        *(*nre).max_value() = -1;
                        at = 1 /* LeaveEmpty */;
                    }
                    1003 => {
                        let p = (*nre).min_value();
                        *p = (*p).wrapping_add(1);
                        *(*nre).max_value() = -1;
                        at = 1 /* LeaveEmpty */;
                    }
                    1006 => {
                        if Regexp::max(nre) != -1 {
                            let p = (*nre).max_value();
                            *p = (*p).wrapping_add(1);
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1008 => {
                        let p = (*nre).min_value();
                        *p = (*p).wrapping_add(Regexp::min(r2));
                        if Regexp::max(r2) == -1 {
                            *(*nre).max_value() = -1;
                        } else if Regexp::max(nre) != -1 {
                            let p_2 = (*nre).max_value();
                            *p_2 = (*p_2).wrapping_add(Regexp::max(r2));
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1011 => {
                        let p = (*nre).min_value();
                        *p = (*p).wrapping_add(1);
                        if Regexp::max(nre) != -1 {
                            let p_2 = (*nre).max_value();
                            *p_2 = (*p_2).wrapping_add(1);
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1 /* LeaveEmpty */ => {
                        let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                        Regexp::construct(p, REGEXP_EMPTY_MATCH, Regexp::NO_PARSE_FLAGS);
                        *r1ptr = p;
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
                        let p = (*nre).min_value();
                        *p = (*p).wrapping_add(n);
                        if Regexp::max(nre) != -1 {
                            let p_2 = (*nre).max_value();
                            *p_2 = (*p_2).wrapping_add(n);
                        }
                        if n == Regexp::nrunes(r2) {
                            at = 1 /* LeaveEmpty */;
                            continue;
                        }
                        *r1ptr = nre;
                        *r2ptr = Regexp::literal_string(Regexp::runes(r2).offset(n as isize), Regexp::nrunes(r2).wrapping_sub(n), Regexp::parse_flags(r2));
                        break 'switch;
                    }
                    _ => {
                        Regexp::decref(nre);
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(t.p(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 439, LOG_DEBUG_FATAL);
                            rt::zeroed!(Voidify).and(LogMessage::shl_v(LogMessage::shl_i8::<32>(LogMessage::internal_stream(t.live()), rt::literal(b"DoCoalesce failed: r2->op() is \0")), &Regexp::op(r2)));
                        }
                        return;
                    }
                }
            }
        }
        Regexp::decref(r1);
        Regexp::decref(r2);
    }
}

impl SimplifyWalker {
    pub unsafe fn copy(this: *mut Self, re: *mut Regexp) -> *mut Regexp { Regexp::incref(re) }

    pub unsafe fn short_visit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp) -> *mut Regexp {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                454,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<34>(
                LogMessage::internal_stream(t.live()),
                rt::literal(b"SimplifyWalker::ShortVisit called\0"),
            ));
        }
        Regexp::incref(re)
    }

    pub unsafe fn pre_visit(this: *mut Self, re: *mut Regexp, parent_arg: *mut Regexp, stop: *mut bool) -> *mut Regexp {
        if Regexp::simple(re) {
            *stop = true;
            return Regexp::incref(re);
        }
        std::ptr::null_mut::<Regexp>()
    }

    pub unsafe fn post_visit(
        this: *mut Self,
        re: *mut Regexp,
        parent_arg: *mut Regexp,
        pre_arg: *mut Regexp,
        child_args: *mut *mut Regexp,
        nchild_args: i32,
    ) -> *mut Regexp {
        match Regexp::op(re) {
            REGEXP_NO_MATCH
            | REGEXP_EMPTY_MATCH
            | REGEXP_LITERAL
            | REGEXP_LITERAL_STRING
            | REGEXP_BEGIN_LINE
            | REGEXP_END_LINE
            | REGEXP_BEGIN_TEXT
            | REGEXP_WORD_BOUNDARY
            | REGEXP_NO_WORD_BOUNDARY
            | REGEXP_END_TEXT
            | REGEXP_ANY_CHAR
            | REGEXP_ANY_BYTE
            | REGEXP_HAVE_MATCH => {
                // All these are always simple.
                (*re).simple = true as u8;
                return Regexp::incref(re);
            }
            REGEXP_CONCAT | REGEXP_ALTERNATE => {
                // These are simple as long as the subpieces are simple.
                if !child_args_changed(re, child_args) {
                    (*re).simple = true as u8;
                    return Regexp::incref(re);
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(nre, Regexp::op(re), Regexp::parse_flags(re));
                Regexp::alloc_sub(nre, Regexp::nsub(re));
                let nre_subs = Regexp::sub(nre);
                let mut i: i32 = 0;
                while i < Regexp::nsub(re) {
                    *nre_subs.offset(i as isize) = *child_args.offset(i as isize);
                    i += 1;
                }
                (*nre).simple = true as u8;
                return nre;
            }
            REGEXP_CAPTURE => {
                let newsub = *child_args.add(0);
                if newsub == *Regexp::sub(re).add(0) {
                    Regexp::decref(newsub);
                    (*re).simple = true as u8;
                    return Regexp::incref(re);
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(nre, REGEXP_CAPTURE, Regexp::parse_flags(re));
                Regexp::alloc_sub(nre, 1);
                *Regexp::sub(nre).add(0) = newsub;
                *(*nre).cap_value() = Regexp::cap(re);
                (*nre).simple = true as u8;
                return nre;
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if Regexp::op(newsub) == REGEXP_EMPTY_MATCH {
                    return newsub;
                }
                // These are simple as long as the subpiece is simple.
                if newsub == *Regexp::sub(re).add(0) {
                    Regexp::decref(newsub);
                    (*re).simple = true as u8;
                    return Regexp::incref(re);
                }
                // These are also idempotent if flags are constant.
                if Regexp::op(re) == Regexp::op(newsub) && Regexp::parse_flags(re) == Regexp::parse_flags(newsub) {
                    return newsub;
                }
                let nre = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
                Regexp::construct(nre, Regexp::op(re), Regexp::parse_flags(re));
                Regexp::alloc_sub(nre, 1);
                *Regexp::sub(nre).add(0) = newsub;
                (*nre).simple = true as u8;
                return nre;
            }
            REGEXP_REPEAT => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if Regexp::op(newsub) == REGEXP_EMPTY_MATCH {
                    return newsub;
                }
                let nre =
                    Self::simplify_repeat(newsub, *(*re).min_value(), *(*re).max_value(), Regexp::parse_flags(re));
                Regexp::decref(newsub);
                (*nre).simple = true as u8;
                return nre;
            }
            REGEXP_CHAR_CLASS => {
                let nre = Self::simplify_char_class(re);
                (*nre).simple = true as u8;
                return nre;
            }
            _ => {}
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 570);
            rt::zeroed!(Voidify).and(LogMessage::shl_v(
                LogMessage::shl_i8::<28>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"Simplify case not handled: \0"),
                ),
                &Regexp::op(re),
            ));
        }
        Regexp::incref(re)
    }

    // These functions are declared inside SimplifyWalker so that
    // they can edit the private fields of the Regexps they construct.

    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Caller must Decref return value when done with it.
    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Returns a new Regexp, handing the ref to the caller.
    pub unsafe fn concat2(re1: *mut Regexp, re2: *mut Regexp, parse_flags: ParseFlags) -> *mut Regexp {
        let re = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
        Regexp::construct(re, REGEXP_CONCAT, parse_flags);
        Regexp::alloc_sub(re, 2);
        let subs = Regexp::sub(re);
        *subs.add(0) = re1;
        *subs.add(1) = re2;
        re
    }
}

/// Returns true if re is an empty-width op.
pub unsafe fn is_empty_op(re: *mut Regexp) -> bool {
    Regexp::op(re) == REGEXP_BEGIN_LINE
        || Regexp::op(re) == REGEXP_END_LINE
        || Regexp::op(re) == REGEXP_WORD_BOUNDARY
        || Regexp::op(re) == REGEXP_NO_WORD_BOUNDARY
        || Regexp::op(re) == REGEXP_BEGIN_TEXT
        || Regexp::op(re) == REGEXP_END_TEXT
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
    pub unsafe fn simplify_repeat(re: *mut Regexp, mut min: i32, mut max: i32, f: ParseFlags) -> *mut Regexp {
        // For an empty-width op OR a concatenation or alternation of empty-width
        // ops, cap the repetition count at 1.
        if is_empty_op(re)
            || ((Regexp::op(re) == REGEXP_CONCAT || Regexp::op(re) == REGEXP_ALTERNATE)
                && all_of_2::<*mut *mut Regexp, Option<unsafe fn(*mut Regexp) -> bool>>(
                    Regexp::sub(re),
                    Regexp::sub(re).offset(Regexp::nsub(re) as isize),
                    Some(is_empty_op),
                ))
        {
            min = min.min(1);
            max = max.min(1);
        }
        // x{n,} means at least n matches of x.
        if max == -1 {
            // Special case: x{0,} is x*
            if min == 0 {
                return Regexp::star(Regexp::incref(re), f);
            }
            // Special case: x{1,} is x+
            if min == 1 {
                return Regexp::plus(Regexp::incref(re), f);
            }
            // General case: x{4,} is xxxx+
            rt::scoped!(PODArray<*mut Regexp>, nre_subs = PODArray::<*mut Regexp>::with_len(min));
            for i in 0..min.wrapping_sub(1) {
                *nre_subs.index(i) = Regexp::incref(re);
            }
            *nre_subs.index(min.wrapping_sub(1)) = Regexp::plus(Regexp::incref(re), f);
            return Regexp::concat(nre_subs.data(), min, f);
        }
        // Special case: (x){0} matches only empty string.
        if min == 0 && max == 0 {
            let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(p, REGEXP_EMPTY_MATCH, f);
            return p;
        }
        // Special case: x{1} is just x.
        if min == 1 && max == 1 {
            return Regexp::incref(re);
        }
        // General case: x{n,m} means n copies of x and m copies of x?.
        // The machine will do less work if we nest the final m copies,
        // so that x{2,5} = xx(x(x(x)?)?)?

        // Build leading prefix: xx.  Capturing only on the last one.
        let mut nre: *mut Regexp = std::ptr::null_mut::<Regexp>();
        if min > 0 {
            rt::scoped!(PODArray<*mut Regexp>, nre_subs = PODArray::<*mut Regexp>::with_len(min));
            for i in 0..min {
                *nre_subs.index(i) = Regexp::incref(re);
            }
            nre = Regexp::concat(nre_subs.data(), min, f);
        }
        // Build and attach suffix: (x(x(x)?)?)?
        if max > min {
            let mut suf = Regexp::quest(Regexp::incref(re), f);
            for _ in min.wrapping_add(1)..max {
                suf = Regexp::quest(Self::concat2(Regexp::incref(re), suf, f), f);
            }
            if nre.is_null() {
                nre = suf;
            } else {
                nre = Self::concat2(nre, suf, f);
            }
        }
        if nre.is_null() {
            // Some degenerate case, like min > max, or min < max < 0.
            // This shouldn't happen, because the parser rejects such regexps.
            {
                rt::temp!(t, LogMessage);
                rt::temp!(t_2, basic_string<i8>);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                    667,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                    LogMessage::shl_i8::<6>(
                        LogMessage::shl_i32(
                            LogMessage::shl_i8::<6>(
                                shl(
                                    LogMessage::shl_i8::<21>(
                                        LogMessage::internal_stream(t.live()),
                                        rt::literal(b"Malformed repeat of \0"),
                                    ),
                                    {
                                        Regexp::to_string(t_2.p(), re);
                                        t_2.live()
                                    },
                                ),
                                rt::literal(b" min \0"),
                            ),
                            min,
                        ),
                        rt::literal(b" max \0"),
                    ),
                    max,
                ));
            }
            let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(p, REGEXP_NO_MATCH, f);
            return p;
        }
        nre
    }

    /// Simplifies a character class by expanding any named classes
    /// into rune ranges.  Does not edit re.  Does not consume ref to re.
    /// Caller must Decref return value when done with it.
    /// Simplifies a character class.
    /// Caller must Decref return value when done with it.
    pub unsafe fn simplify_char_class(re: *mut Regexp) -> *mut Regexp {
        let cc = Regexp::cc(re);
        // Special cases
        if CharClass::empty(cc) {
            let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(p, REGEXP_NO_MATCH, Regexp::parse_flags(re));
            return p;
        }
        if CharClass::full(cc) {
            let p = rt::operator_new(size_of::<Regexp>()) as *mut Regexp;
            Regexp::construct(p, REGEXP_ANY_CHAR, Regexp::parse_flags(re));
            return p;
        }
        Regexp::incref(re)
    }
}

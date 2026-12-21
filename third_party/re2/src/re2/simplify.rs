// Copyright 2006 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/simplify.cc

use std::ptr;
use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::algorithm::all_of_regexp;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::regexp::{
    ParseFlags, REGEXP_ALTERNATE, REGEXP_ANY_BYTE, REGEXP_ANY_CHAR, REGEXP_BEGIN_LINE, REGEXP_BEGIN_TEXT,
    REGEXP_CAPTURE, REGEXP_CHAR_CLASS, REGEXP_CONCAT, REGEXP_EMPTY_MATCH, REGEXP_END_LINE, REGEXP_END_TEXT,
    REGEXP_HAVE_MATCH, REGEXP_LITERAL, REGEXP_LITERAL_STRING, REGEXP_NO_MATCH, REGEXP_NO_WORD_BOUNDARY, REGEXP_PLUS,
    REGEXP_QUEST, REGEXP_REPEAT, REGEXP_STAR, REGEXP_WORD_BOUNDARY, Regexp, RegexpOp, RegexpStatus, RegexpStatusCode,
    bitand,
};
use crate::third_party::re2::src::re2::walker::RegexpWalker;
use rt::{Place as _, Ptr, Text as _};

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
        src: string_view,
        flags: ParseFlags,
        dst: Ptr<string>,
        status: Ptr<RegexpStatus>,
    ) -> bool {
        let re = Self::parse(src, flags, status);
        if re.is_null() {
            return false;
        }
        let sre = re.simplify();
        re.decref();
        if sre.is_null() {
            if !status.is_null() {
                status.set_code(RegexpStatusCode::RegexpInternalError);
                status.set_error_arg(src);
            }
            return false;
        }
        {
            rt::object!(string, t = sre.to_string());
            dst.assign_move(t);
        }
        sre.decref();
        true
    }

    /// Computes whether Regexp is already simple.
    /// Assuming the simple flags on the children are accurate,
    /// is this Regexp* simple?
    pub unsafe fn compute_simple(&self) -> bool {
        let mut subs = Ptr::<Ptr<Self>>::null();
        match self.op as RegexpOp {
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
                subs = self.sub();
                for i in 0..self.nsub as i32 {
                    if !(*subs.offset(i as isize)).simple() {
                        return false;
                    }
                }
                return true;
            }
            REGEXP_CHAR_CLASS => {
                // Simple as long as the char class is not empty, not full.
                if !self.ccb.is_null() {
                    return !self.ccb.empty() && !self.ccb.full();
                }
                return !self.cc.empty() && !self.cc.full();
            }
            REGEXP_CAPTURE => {
                subs = self.sub();
                return (*subs.add(0)).simple();
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
                subs = self.sub();
                if !(*subs.add(0)).simple() {
                    return false;
                }
                match (*subs.add(0)).op as RegexpOp {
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
                t.p().raw(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                100,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<36>(Ptr::new(rt::literal(b"Case not handled in ComputeSimple: \0")))
                    .shl(self.op),
            );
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
    pub base: RegexpWalker<Ptr<Regexp>>,
}

rt::derives!(CoalesceWalker, base: RegexpWalker<Ptr<Regexp>>);

impl CoalesceWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<Ptr<Regexp>>::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<Ptr<Regexp>>) };
        RegexpWalker::<Ptr<Regexp>>::construct(&this);
        this.vptr = Ptr::new(rt::table!(COALESCE_WALKER_VTABLE));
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
        unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut Ptr<Regexp>, i32) -> *mut Regexp,
    pub copy: unsafe fn(*mut CoalesceWalker, *mut Regexp) -> *mut Regexp,
    pub short_visit: unsafe fn(*mut CoalesceWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for CoalesceWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoalesceWalker) { CoalesceWalker::destroy(&*this) }
}

pub static COALESCE_WALKER_VTABLE: rt::Const<(rt::VTable<CoalesceWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CoalesceWalkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            let p_ = Ptr::new(p0 as *mut RegexpWalker<Ptr<Regexp>>).pre_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3));
            p_.raw()
        },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).post_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), p5);
            p_.raw()
        },
        copy: |p0, p1| unsafe {
            let p_ = (*p0).copy(Ptr::new(p1));
            p_.raw()
        },
        short_visit: |p0, p1, p2| unsafe {
            let p_ = (*p0).short_visit(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
    },
},));

/// Walker subclass used by Simplify.
/// The simplify walk is purely post-recursive: given the simplified children,
/// post_visit creates the simplified result.
/// The child_args are simplified Regexp*s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifyWalker {
    pub base: RegexpWalker<Ptr<Regexp>>,
}

rt::derives!(SimplifyWalker, base: RegexpWalker<Ptr<Regexp>>);

impl SimplifyWalker {
    #[inline]
    pub unsafe fn destroy(&self) { RegexpWalker::<Ptr<Regexp>>::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(RegexpWalker<Ptr<Regexp>>) };
        RegexpWalker::<Ptr<Regexp>>::construct(&this);
        this.vptr = Ptr::new(rt::table!(SIMPLIFY_WALKER_VTABLE));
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
        unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp, *mut Regexp, *mut Ptr<Regexp>, i32) -> *mut Regexp,
    pub copy: unsafe fn(*mut SimplifyWalker, *mut Regexp) -> *mut Regexp,
    pub short_visit: unsafe fn(*mut SimplifyWalker, *mut Regexp, *mut Regexp) -> *mut Regexp,
}

impl rt::Destroy for SimplifyWalker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimplifyWalker) { SimplifyWalker::destroy(&*this) }
}

pub static SIMPLIFY_WALKER_VTABLE: rt::Const<(rt::VTable<SimplifyWalkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimplifyWalkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        pre_visit: |p0, p1, p2, p3| unsafe {
            let p_ = (*p0).pre_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3));
            p_.raw()
        },
        post_visit: |p0, p1, p2, p3, p4, p5| unsafe {
            let p_ = (*p0).post_visit(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), p5);
            p_.raw()
        },
        copy: |p0, p1| unsafe {
            let p_ = (*p0).copy(Ptr::new(p1));
            p_.raw()
        },
        short_visit: |p0, p1, p2| unsafe {
            let p_ = (*p0).short_visit(Ptr::new(p1), Ptr::new(p2));
            p_.raw()
        },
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
    pub unsafe fn simplify(&self) -> Ptr<Self> {
        rt::scoped!(CoalesceWalker, cw = CoalesceWalker::new());
        let cre = cw.walk(self.p(), Ptr::null());
        if cre.is_null() {
            return Ptr::null();
        }
        if cw.stopped_early() {
            cre.decref();
            return Ptr::null();
        }
        rt::scoped!(SimplifyWalker, sw = SimplifyWalker::new());
        let sre = sw.walk(cre, Ptr::null());
        cre.decref();
        if sre.is_null() {
            return Ptr::null();
        }
        if sw.stopped_early() {
            sre.decref();
            return Ptr::null();
        }
        sre
    }
}

/// Utility function for post_visit implementations that compares re->sub() with
/// child_args to determine whether any child_args changed. In the common case,
/// where nothing changed, calls decref() for all child_args and returns false,
/// so post_visit must return re->incref(). Otherwise, returns true.
pub unsafe fn child_args_changed(re: Ptr<Regexp>, child_args: Ptr<Ptr<Regexp>>) -> bool {
    for i in 0..re.nsub() {
        let sub = *(*re).sub().offset(i as isize);
        let newsub = *child_args.offset(i as isize);
        if newsub != sub {
            return true;
        }
    }
    let mut i: i32 = 0;
    while i < re.nsub() {
        let newsub = *child_args.offset(i as isize);
        newsub.decref();
        i += 1;
    }
    false
}

impl CoalesceWalker {
    pub unsafe fn copy(&self, re: Ptr<Regexp>) -> Ptr<Regexp> { re.incref() }

    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: Ptr<Regexp>) -> Ptr<Regexp> {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                228,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<34>(Ptr::new(rt::literal(b"CoalesceWalker::ShortVisit called\0"))),
            );
        }
        re.incref()
    }

    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: Ptr<Regexp>,
        pre_arg: Ptr<Regexp>,
        child_args: Ptr<Ptr<Regexp>>,
        nchild_args: i32,
    ) -> Ptr<Regexp> {
        if re.nsub() == 0 {
            return re.incref();
        }
        if re.op() != REGEXP_CONCAT {
            if !child_args_changed(re, child_args) {
                return re.incref();
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            nre.construct(re.op(), re.parse_flags());
            nre.alloc_sub(re.nsub());
            let nre_subs = (*nre).sub();
            let mut i: i32 = 0;
            while i < re.nsub() {
                *nre_subs.offset(i as isize).m() = *child_args.offset(i as isize);
                i += 1;
            }
            // Repeats and Captures have additional data that must be copied.
            if re.op() == REGEXP_REPEAT {
                *nre.min_value().m() = re.min();
                *nre.max_value().m() = re.max();
            } else if re.op() == REGEXP_CAPTURE {
                *nre.cap_value().m() = re.cap();
            }
            return nre;
        }
        let mut can_coalesce = false;
        let mut i: i32 = 0;
        while i < re.nsub() {
            if i + 1 < re.nsub()
                && Self::can_coalesce(*child_args.offset(i as isize), *child_args.offset((i + 1) as isize))
            {
                can_coalesce = true;
                break;
            }
            i += 1;
        }
        if !can_coalesce {
            if !child_args_changed(re, child_args) {
                return re.incref();
            }
            // Something changed. Build a new op.
            let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            nre.construct(re.op(), re.parse_flags());
            nre.alloc_sub(re.nsub());
            let nre_subs = (*nre).sub();
            let mut i: i32 = 0;
            while i < re.nsub() {
                *nre_subs.offset(i as isize).m() = *child_args.offset(i as isize);
                i += 1;
            }
            return nre;
        }
        let mut i: i32 = 0;
        while i < re.nsub() {
            if i + 1 < re.nsub()
                && Self::can_coalesce(*child_args.offset(i as isize), *child_args.offset((i + 1) as isize))
            {
                Self::do_coalesce(child_args.offset(i as isize), child_args.offset((i + 1) as isize));
            }
            i += 1;
        }
        // Determine how many empty matches were left by do_coalesce.
        let mut n: i32 = 0;
        for i in n..re.nsub() {
            if (*child_args.offset(i as isize)).op() == REGEXP_EMPTY_MATCH {
                n = n.wrapping_add(1);
            }
        }
        // Build a new op.
        let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        nre.construct(re.op(), re.parse_flags());
        nre.alloc_sub(re.nsub().wrapping_sub(n));
        let nre_subs = (*nre).sub();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        while i < re.nsub() {
            'next: {
                if (*child_args.offset(i as isize)).op() == REGEXP_EMPTY_MATCH {
                    (*child_args.offset(i as isize)).decref();
                    break 'next;
                }
                *nre_subs.offset(j as isize).m() = *child_args.offset(i as isize);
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
    pub unsafe fn can_coalesce(r1: Ptr<Regexp>, r2: Ptr<Regexp>) -> bool {
        // r1 must be a star/plus/quest/repeat of a literal, char class, any char or
        // any byte.
        if (r1.op() == REGEXP_STAR || r1.op() == REGEXP_PLUS || r1.op() == REGEXP_QUEST || r1.op() == REGEXP_REPEAT)
            && ((*(*r1).sub().add(0)).op() == REGEXP_LITERAL
                || (*(*r1).sub().add(0)).op() == REGEXP_CHAR_CLASS
                || (*(*r1).sub().add(0)).op() == REGEXP_ANY_CHAR
                || (*(*r1).sub().add(0)).op() == REGEXP_ANY_BYTE)
        {
            // r2 must be a star/plus/quest/repeat of the same literal, char class,
            // any char or any byte.
            // The parse flags must be consistent.
            if (r2.op() == REGEXP_STAR || r2.op() == REGEXP_PLUS || r2.op() == REGEXP_QUEST || r2.op() == REGEXP_REPEAT)
                && Regexp::equal(*(*r1).sub().add(0), *(*r2).sub().add(0))
                && bitand(r1.parse_flags(), Regexp::NON_GREEDY) == bitand(r2.parse_flags(), Regexp::NON_GREEDY)
            {
                return true;
            }
            // ... OR an occurrence of that literal, char class, any char or any byte
            if Regexp::equal(*(*r1).sub().add(0), r2) {
                return true;
            }
            // ... OR a literal string that begins with that literal.
            // The parse flags must be consistent.
            if (*(*r1).sub().add(0)).op() == REGEXP_LITERAL
                && r2.op() == REGEXP_LITERAL_STRING
                && *r2.runes().add(0) == (*(*r1).sub().add(0)).rune()
                && bitand((*(*r1).sub().add(0)).parse_flags(), Regexp::FOLD_CASE)
                    == bitand(r2.parse_flags(), Regexp::FOLD_CASE)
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
    pub unsafe fn do_coalesce(r1ptr: Ptr<Ptr<Regexp>>, r2ptr: Ptr<Ptr<Regexp>>) {
        let mut jump: i32 = 0;
        let r1 = *r1ptr;
        let r2 = *r2ptr;
        let nre = Regexp::repeat((*(*r1).sub().add(0)).incref(), r1.parse_flags(), 0, 0);
        match r1.op() {
            REGEXP_STAR => {
                *nre.min_value().m() = 0;
                *nre.max_value().m() = -1;
            }
            REGEXP_PLUS => {
                *nre.min_value().m() = 1;
                *nre.max_value().m() = -1;
            }
            REGEXP_QUEST => {
                *nre.min_value().m() = 0;
                *nre.max_value().m() = 1;
            }
            REGEXP_REPEAT => {
                *nre.min_value().m() = r1.min();
                *nre.max_value().m() = r1.max();
            }
            _ => {
                nre.decref();
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                        378,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<32>(Ptr::new(rt::literal(b"DoCoalesce failed: r1->op() is \0")))
                            .shl_value_2(Ptr::to(&mut r1.op())),
                    );
                }
                return;
            }
        }
        'switch: {
            jump = match r2.op() {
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
                        *nre.max_value().m() = -1;
                        at = 1 /* LeaveEmpty */;
                    }
                    1003 => {
                        let p = nre.min_value();
                        *p.m() = (*p).wrapping_add(1);
                        *nre.max_value().m() = -1;
                        at = 1 /* LeaveEmpty */;
                    }
                    1006 => {
                        if nre.max() != -1 {
                            let p = nre.max_value();
                            *p.m() = (*p).wrapping_add(1);
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1008 => {
                        let p = nre.min_value();
                        *p.m() = (*p).wrapping_add(r2.min());
                        if r2.max() == -1 {
                            *nre.max_value().m() = -1;
                        } else if nre.max() != -1 {
                            let p_2 = nre.max_value();
                            *p_2.m() = (*p_2).wrapping_add(r2.max());
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1011 => {
                        let p = nre.min_value();
                        *p.m() = (*p).wrapping_add(1);
                        if nre.max() != -1 {
                            let p_2 = nre.max_value();
                            *p_2.m() = (*p_2).wrapping_add(1);
                        }
                        at = 1 /* LeaveEmpty */;
                    }
                    1 /* LeaveEmpty */ => {
                        let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                        p.construct(REGEXP_EMPTY_MATCH, Regexp::NO_PARSE_FLAGS);
                        *r1ptr.m() = p;
                        *r2ptr.m() = nre;
                        break 'switch;
                    }
                    1017 => {
                        let r = (*(*r1).sub().add(0)).rune();
                        // Determine how much of the literal string is removed.
                        // We know that we have at least one rune. :)
                        let mut n: i32 = 1;
                        while n < r2.nrunes() && *r2.runes().offset(n as isize) == r {
                            n = n.wrapping_add(1);
                        }
                        let p = nre.min_value();
                        *p.m() = (*p).wrapping_add(n);
                        if nre.max() != -1 {
                            let p_2 = nre.max_value();
                            *p_2.m() = (*p_2).wrapping_add(n);
                        }
                        if n == r2.nrunes() {
                            at = 1 /* LeaveEmpty */;
                            continue;
                        }
                        *r1ptr.m() = nre;
                        *r2ptr.m() = Regexp::literal_string(r2.runes().offset(n as isize), r2.nrunes().wrapping_sub(n), r2.parse_flags());
                        break 'switch;
                    }
                    _ => {
                        nre.decref();
                        {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(t.p().raw(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 439, LOG_DEBUG_FATAL);
                            rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<32>(Ptr::new(rt::literal(b"DoCoalesce failed: r2->op() is \0"))).shl_value_2(Ptr::to(&mut r2.op())));
                        }
                        return;
                    }
                }
            }
        }
        r1.decref();
        r2.decref();
    }
}

impl SimplifyWalker {
    pub unsafe fn copy(&self, re: Ptr<Regexp>) -> Ptr<Regexp> { re.incref() }

    pub unsafe fn short_visit(&self, re: Ptr<Regexp>, parent_arg: Ptr<Regexp>) -> Ptr<Regexp> {
        // Should never be called: we use walk(), not walk_exponential().

        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_severity(
                t.p().raw(),
                c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                454,
                LOG_DEBUG_FATAL,
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<34>(Ptr::new(rt::literal(b"SimplifyWalker::ShortVisit called\0"))),
            );
        }
        re.incref()
    }

    pub unsafe fn pre_visit(&self, re: Ptr<Regexp>, parent_arg: Ptr<Regexp>, stop: Ptr<bool>) -> Ptr<Regexp> {
        if re.simple() {
            *stop.m() = true;
            return re.incref();
        }
        Ptr::null()
    }

    pub unsafe fn post_visit(
        &self,
        re: Ptr<Regexp>,
        parent_arg: Ptr<Regexp>,
        pre_arg: Ptr<Regexp>,
        child_args: Ptr<Ptr<Regexp>>,
        nchild_args: i32,
    ) -> Ptr<Regexp> {
        match re.op() {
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
                re.m().simple = true as u8;
                return re.incref();
            }
            REGEXP_CONCAT | REGEXP_ALTERNATE => {
                // These are simple as long as the subpieces are simple.
                if !child_args_changed(re, child_args) {
                    re.m().simple = true as u8;
                    return re.incref();
                }
                let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                nre.construct(re.op(), re.parse_flags());
                nre.alloc_sub(re.nsub());
                let nre_subs = (*nre).sub();
                let mut i: i32 = 0;
                while i < re.nsub() {
                    *nre_subs.offset(i as isize).m() = *child_args.offset(i as isize);
                    i += 1;
                }
                nre.m().simple = true as u8;
                return nre;
            }
            REGEXP_CAPTURE => {
                let newsub = *child_args.add(0);
                if newsub == *(*re).sub().add(0) {
                    newsub.decref();
                    re.m().simple = true as u8;
                    return re.incref();
                }
                let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                nre.construct(REGEXP_CAPTURE, re.parse_flags());
                nre.alloc_sub(1);
                *(*nre).sub().add(0).m() = newsub;
                *nre.cap_value().m() = re.cap();
                nre.m().simple = true as u8;
                return nre;
            }
            REGEXP_STAR | REGEXP_PLUS | REGEXP_QUEST => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if newsub.op() == REGEXP_EMPTY_MATCH {
                    return newsub;
                }
                // These are simple as long as the subpiece is simple.
                if newsub == *(*re).sub().add(0) {
                    newsub.decref();
                    re.m().simple = true as u8;
                    return re.incref();
                }
                // These are also idempotent if flags are constant.
                if re.op() == newsub.op() && re.parse_flags() == newsub.parse_flags() {
                    return newsub;
                }
                let nre = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
                nre.construct(re.op(), re.parse_flags());
                nre.alloc_sub(1);
                *(*nre).sub().add(0).m() = newsub;
                nre.m().simple = true as u8;
                return nre;
            }
            REGEXP_REPEAT => {
                let newsub = *child_args.add(0);
                // Special case: repeat the empty string as much as
                // you want, but it's still the empty string.
                if newsub.op() == REGEXP_EMPTY_MATCH {
                    return newsub;
                }
                let nre = Self::simplify_repeat(newsub, *re.min_value(), *re.max_value(), re.parse_flags());
                newsub.decref();
                nre.m().simple = true as u8;
                return nre;
            }
            REGEXP_CHAR_CLASS => {
                let nre = Self::simplify_char_class(re);
                nre.m().simple = true as u8;
                return nre;
            }
            _ => {}
        }
        {
            rt::temp!(t, LogMessage);
            construct_with_file_and_error_tag(t.p().raw(), c"../../third_party/re2/src/re2/simplify.cc".as_ptr(), 570);
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<28>(Ptr::new(rt::literal(b"Simplify case not handled: \0")))
                    .shl_value_2(Ptr::to(&mut re.op())),
            );
        }
        re.incref()
    }

    // These functions are declared inside SimplifyWalker so that
    // they can edit the private fields of the Regexps they construct.

    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Caller must Decref return value when done with it.
    /// Creates a concatenation of two Regexp, consuming refs to re1 and re2.
    /// Returns a new Regexp, handing the ref to the caller.
    pub unsafe fn concat2(re1: Ptr<Regexp>, re2: Ptr<Regexp>, parse_flags: ParseFlags) -> Ptr<Regexp> {
        let re = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
        re.construct(REGEXP_CONCAT, parse_flags);
        re.alloc_sub(2);
        let subs = (*re).sub();
        *subs.add(0).m() = re1;
        *subs.add(1).m() = re2;
        re
    }
}

pub unsafe fn is_empty_op_plain(p0: *mut Regexp) -> bool { is_empty_op(Ptr::new(p0)) }

/// Returns true if re is an empty-width op.
pub unsafe fn is_empty_op(re: Ptr<Regexp>) -> bool {
    re.op() == REGEXP_BEGIN_LINE
        || re.op() == REGEXP_END_LINE
        || re.op() == REGEXP_WORD_BOUNDARY
        || re.op() == REGEXP_NO_WORD_BOUNDARY
        || re.op() == REGEXP_BEGIN_TEXT
        || re.op() == REGEXP_END_TEXT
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
    pub unsafe fn simplify_repeat(re: Ptr<Regexp>, mut min: i32, mut max: i32, f: ParseFlags) -> Ptr<Regexp> {
        // For an empty-width op OR a concatenation or alternation of empty-width
        // ops, cap the repetition count at 1.
        if is_empty_op(re)
            || ((re.op() == REGEXP_CONCAT || re.op() == REGEXP_ALTERNATE)
                && all_of_regexp((*re).sub(), (*re).sub().offset(re.nsub() as isize), Some(is_empty_op_plain)))
        {
            min = min.min(1);
            max = max.min(1);
        }
        // x{n,} means at least n matches of x.
        if max == -1 {
            // Special case: x{0,} is x*
            if min == 0 {
                return Regexp::star(re.incref(), f);
            }
            // Special case: x{1,} is x+
            if min == 1 {
                return Regexp::plus(re.incref(), f);
            }
            // General case: x{4,} is xxxx+
            rt::scoped!(PODArray<Ptr<Regexp>>, nre_subs = PODArray::<Ptr<Regexp>>::with_len(min));
            for i in 0..min.wrapping_sub(1) {
                *nre_subs.index(i).m() = re.incref();
            }
            *nre_subs.index(min.wrapping_sub(1)).m() = Regexp::plus(re.incref(), f);
            return Regexp::concat(nre_subs.data(), min, f);
        }
        // Special case: (x){0} matches only empty string.
        if min == 0 && max == 0 {
            let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            p.construct(REGEXP_EMPTY_MATCH, f);
            return p;
        }
        // Special case: x{1} is just x.
        if min == 1 && max == 1 {
            return re.incref();
        }
        // General case: x{n,m} means n copies of x and m copies of x?.
        // The machine will do less work if we nest the final m copies,
        // so that x{2,5} = xx(x(x(x)?)?)?

        // Build leading prefix: xx.  Capturing only on the last one.
        let mut nre: Ptr<Regexp> = Ptr::null();
        if min > 0 {
            rt::scoped!(PODArray<Ptr<Regexp>>, nre_subs = PODArray::<Ptr<Regexp>>::with_len(min));
            for i in 0..min {
                *nre_subs.index(i).m() = re.incref();
            }
            nre = Regexp::concat(nre_subs.data(), min, f);
        }
        // Build and attach suffix: (x(x(x)?)?)?
        if max > min {
            let mut suf = Regexp::quest(re.incref(), f);
            for _ in min.wrapping_add(1)..max {
                suf = Regexp::quest(Self::concat2(re.incref(), suf, f), f);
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
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/simplify.cc".as_ptr(),
                    667,
                    LOG_DEBUG_FATAL,
                );
                let a = t.live().internal_stream().shl_i8::<21>(Ptr::new(rt::literal(b"Malformed repeat of \0"))).raw();
                rt::object!(string, t_2 = re.to_string());
                rt::zeroed!(Voidify).and(
                    (*shl(a, t_2.raw()))
                        .shl_i8::<6>(Ptr::new(rt::literal(b" min \0")))
                        .shl_i32(min)
                        .shl_i8::<6>(Ptr::new(rt::literal(b" max \0")))
                        .shl_i32(max),
                );
            }
            let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            p.construct(REGEXP_NO_MATCH, f);
            return p;
        }
        nre
    }

    /// Simplifies a character class by expanding any named classes
    /// into rune ranges.  Does not edit re.  Does not consume ref to re.
    /// Caller must Decref return value when done with it.
    /// Simplifies a character class.
    /// Caller must Decref return value when done with it.
    pub unsafe fn simplify_char_class(re: Ptr<Regexp>) -> Ptr<Regexp> {
        let cc = re.cc();
        // Special cases
        if cc.empty() {
            let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            p.construct(REGEXP_NO_MATCH, re.parse_flags());
            return p;
        }
        if cc.full() {
            let p = rt::operator_new(size_of::<Regexp>()).cast::<Regexp>();
            p.construct(REGEXP_ANY_CHAR, re.parse_flags());
            return p;
        }
        re.incref()
    }
}

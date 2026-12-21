// Copyright 2006-2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/nfa.cc

use crate::imports::{construct_with_file_and_severity, stderr};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate4};
use crate::lib::absl::strings::str_format::{
    fprintf_with_2_args, fprintf_with_arg, str_format_with_2_args, str_format_with_arg,
};
use crate::lib::deque::{deque, eq};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::swap_mut;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{fprintf_io_file, fprintf_string_view};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{InstOp, Prog, ProgAnchor, ProgMatchKind, begin_ptr, end_ptr};
use crate::third_party::re2::src::re2::sparse_array::SparseArray;
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use rt::{Place as _, Ptr, Text as _};

// Tested by search_test.cc.
//
// Prog::search_nfa, an NFA search.
// This is an actual NFA like the theorists talk about,
// not the pseudo-NFA found in backtracking regexp implementations.
//
// IMPLEMENTATION
//
// This algorithm is a variant of one that appeared in Rob Pike's sam editor,
// which is a variant of the one described in Thompson's 1968 CACM paper.
// See http://swtch.com/~rsc/regexp/ for various history.  The main feature
// over the DFA implementation is that it tracks submatch boundaries.
//
// When the choice of submatch boundaries is ambiguous, this particular
// implementation makes the same choices that traditional backtracking
// implementations (in particular, Perl and PCRE) do.
// Note that unlike in Perl and PCRE, this algorithm *cannot* take exponential
// time in the length of the input.
//
// Like Thompson's original machine and like the DFA implementation, this
// implementation notices a match only once it is one byte past it.

pub const EXTRA_DEBUG: bool = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFA {
    /// underlying program
    pub prog: Ptr<Prog>,
    /// start instruction in program
    pub start: i32,
    /// number of submatches to track
    pub ncapture: i32,
    /// whether searching for longest match
    pub longest: bool,
    /// whether match must end at text.end()
    pub endmatch: bool,
    /// beginning of text (for FormatSubmatch)
    pub btext: Ptr<i8>,
    /// end of text (for endmatch)
    pub etext: Ptr<i8>,
    pub q0: SparseArray<Ptr<NFAThread>>,
    /// pre-allocated for Search.
    pub q1: SparseArray<Ptr<NFAThread>>,
    /// pre-allocated for add_to_threadq
    pub stack: PODArray<AddState>,
    /// thread arena
    pub arena: deque<NFAThread>,
    /// thread freelist
    pub freelist: Ptr<NFAThread>,
    /// best match so far
    pub match_: Ptr<Ptr<i8>>,
    /// any match so far?
    pub matched: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFAThread {
    /// when on free list
    pub next: Ptr<NFAThread>,
    pub capture: Ptr<Ptr<i8>>,
}

impl NFAThread {
    #[inline(always)]
    pub unsafe fn ref_(&self) -> Ptr<i32> { Ptr::new(&raw const self.next as *mut i32) }
}

/// State for explicit stack in add_to_threadq.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddState {
    /// Inst to process
    pub id: i32,
    /// if not null, set t0 = t before processing id
    pub t: Ptr<NFAThread>,
}

impl NFA {
    #[inline]
    pub unsafe fn copy_capture(&self, dst: Ptr<Ptr<i8>>, src: Ptr<Ptr<i8>>) {
        rt::memmove(
            dst.cast::<rt::c_void>(),
            src.cast::<rt::c_void>(),
            (self.ncapture as usize).wrapping_mul(size_of::<Ptr<i8>>()),
        );
    }
}

impl rt::Destroy for NFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut NFA) { NFA::destroy(&*this) }
}

impl NFA {
    pub unsafe fn construct(&self, prog: Ptr<Prog>) {
        self.m().q0 = SparseArray::<Ptr<NFAThread>>::new();
        self.m().q1 = SparseArray::<Ptr<NFAThread>>::new();
        self.m().stack = PODArray::<AddState>::new();
        self.m().arena = deque::<NFAThread>::new();
        self.m().prog = prog;
        self.m().start = self.prog.start();
        self.m().ncapture = 0;
        self.m().longest = false;
        self.m().endmatch = false;
        self.m().btext = Ptr::null();
        self.m().etext = Ptr::null();
        self.q0.resize(self.prog.size());
        self.q1.resize(self.prog.size());
        // See NFA::add_to_threadq() for why this is so.
        let nstack: i32 = 2i32
            .wrapping_mul(self.prog.inst_count(InstOp::InstCapture))
            .wrapping_add(self.prog.inst_count(InstOp::InstEmptyWidth))
            .wrapping_add(self.prog.inst_count(InstOp::InstNop))
            .wrapping_add(1); // + 1 for start inst
        self.stack.assign_move(Ptr::to(&mut rt::scoped(PODArray::<AddState>::with_len(nstack)).0));
        self.m().freelist = Ptr::null();
        self.m().match_ = Ptr::null();
        self.m().matched = false;
    }

    pub unsafe fn destroy(&self) {
        if !self.match_.is_null() {
            rt::operator_delete_array(self.match_.cast::<rt::c_void>());
        }
        let begin = self.arena.begin_mut::<32>();
        let end = self.arena.end_mut::<32>();
        while !eq(begin, end) {
            let t = begin.deref();
            if !t.capture.is_null() {
                rt::operator_delete_array(t.capture.cast::<rt::c_void>());
            }
            begin.inc::<32>();
        }
        self.arena.destroy::<32, 32>();
        self.stack.destroy();
        self.q1.destroy();
        self.q0.destroy();
    }

    #[inline]
    pub unsafe fn alloc_thread(&self) -> Ptr<NFAThread> {
        let mut t = self.freelist;
        if !t.is_null() {
            self.m().freelist = t.next;
            *t.ref_().m() = 1;
            // We don't need to touch t->capture because
            // the caller will immediately overwrite it.
            return t;
        }
        self.arena.emplace_back::<32>();
        t = self.arena.back_mut::<32>();
        *t.ref_().m() = 1;
        t.m().capture = rt::operator_new_array(rt::array_size::<Ptr<i8>>(self.ncapture as usize, 0)).cast();
        t
    }

    #[inline]
    pub unsafe fn incref(&self, t: Ptr<NFAThread>) -> Ptr<NFAThread> {
        let p = t.ref_();
        *p.m() = (*p).wrapping_add(1);
        t
    }

    #[inline]
    pub unsafe fn decref(&self, t: Ptr<NFAThread>) {
        let p = t.ref_();
        *p.m() = (*p).wrapping_sub(1);
        if *t.ref_() > 0 {
            return;
        }
        t.m().next = self.freelist;
        self.m().freelist = t;
    }

    /// Follows all empty arrows from id0 and enqueues all the states reached.
    /// Enqueues only the byte_range instructions that match byte c.
    /// context is used (with p) for evaluating empty-width specials.
    /// p is the current input position, and t0 is the current thread.
    pub unsafe fn add_to_threadq(
        &self,
        q: Ptr<SparseArray<Ptr<NFAThread>>>,
        id0: i32,
        c: i32,
        context: string_view,
        p: Ptr<i8>,
        mut t0: Ptr<NFAThread>,
    ) {
        let mut jump: i32 = 0;
        if id0 == 0 {
            return;
        }
        // Use stack to hold our stack of instructions yet to process.
        // It was preallocated as follows:
        //   two entries per Capture;
        //   one entry per empty_width; and
        //   one entry per Nop.
        // This reflects the maximum number of stack pushes that each can
        // perform. (Each instruction can be processed at most once.)
        let stk = self.stack.data();
        let mut nstk: i32 = 0;
        *stk.offset(nstk as isize).m() = AddState { id: id0, t: Ptr::null() };
        nstk = nstk.wrapping_add(1);
        'outer: while nstk > 0 {
            nstk = nstk.wrapping_sub(1);
            let mut a = *stk.offset(nstk as isize);
            'loop_: loop {
                if !a.t.is_null() {
                    // t0 was a thread that we allocated and copied in order to
                    // record the capture, so we must now decref it.
                    self.decref(t0);
                    t0 = a.t;
                }
                let id = a.id;
                if id == 0 {
                    continue 'outer;
                }
                if q.has_index(id) {
                    if EXTRA_DEBUG {
                        rt::temp!(t, string);
                        fprintf_with_2_args::<_, string, _, _, _>(
                            *stderr.p(),
                            Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c"  [%d%s]\n".p())),
                            id.p(),
                            {
                                self.format_capture(t.p(), t0.capture);
                                t.live()
                            },
                        );
                    }
                    continue 'outer;
                }
                // Create entry in q no matter what.  We might fill it in below,
                // or we might not.  Even if not, it is necessary to have it,
                // so that we don't revisit id0 during the recursion.
                q.set_new(id, Ptr::to(&mut Ptr::null()));
                let tp = q.get_existing(id);
                let mut j: i32 = 0;
                let mut t = Ptr::<NFAThread>::null();
                let ip = self.prog.inst(id);
                'switch: {
                    jump = match ip.opcode() {
                        InstOp::InstFail => 2,
                        InstOp::InstAltMatch => 3,
                        InstOp::InstNop => 4,
                        InstOp::InstCapture => 5,
                        InstOp::InstByteRange => 6,
                        InstOp::InstMatch => 7,
                        InstOp::InstEmptyWidth => 8,
                        _ => 1,
                    };
                    'case: {
                        'next: {
                            'case2: {
                                'case3: {
                                    'case4: {
                                        'case5: {
                                            'case6: {
                                                'case7: {
                                                    match jump {
                                                        1 => {
                                                            jump = 0;
                                                        }
                                                        2 => {
                                                            jump = 0;
                                                            break 'case7;
                                                        }
                                                        3 => {
                                                            jump = 0;
                                                            break 'case6;
                                                        }
                                                        4 => {
                                                            jump = 0;
                                                            break 'case5;
                                                        }
                                                        5 => {
                                                            jump = 0;
                                                            break 'case4;
                                                        }
                                                        6 => {
                                                            jump = 0;
                                                            break 'case3;
                                                        }
                                                        7 => {
                                                            jump = 0;
                                                            break 'case2;
                                                        }
                                                        8 => {
                                                            jump = 0;
                                                            break 'case;
                                                        }
                                                        _ => {}
                                                    }
                                                    {
                                                        rt::temp!(t_2, LogMessage);
                                                        construct_with_file_and_severity(
                                                            t_2.p().raw(),
                                                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                                            243,
                                                            LOG_DEBUG_FATAL,
                                                        );
                                                        rt::zeroed!(Voidify).and(
                                                            t_2.live()
                                                                .internal_stream()
                                                                .shl_i8::<11>(Ptr::new(rt::literal(b"unhandled \0")))
                                                                .shl_value_inst_op(Ptr::to(&mut ip.opcode()))
                                                                .shl_i8::<17>(Ptr::new(rt::literal(
                                                                    b" in AddToThreadq\0",
                                                                ))),
                                                        );
                                                    }
                                                    break 'switch;
                                                }
                                                break 'switch;
                                            }
                                            // Save state; will pick up at next byte.
                                            t = self.incref(t0);
                                            *tp.m() = t;
                                            a = AddState { id: id.wrapping_add(1), t: Ptr::null() };
                                            continue 'loop_;
                                        }
                                        if ip.last() == 0 {
                                            *stk.offset(nstk as isize).m() =
                                                AddState { id: id.wrapping_add(1), t: Ptr::null() };
                                            nstk = nstk.wrapping_add(1);
                                        }
                                        // Continue on.
                                        a = AddState { id: ip.out(), t: Ptr::null() };
                                        continue 'loop_;
                                    }
                                    if ip.last() == 0 {
                                        *stk.offset(nstk as isize).m() =
                                            AddState { id: id.wrapping_add(1), t: Ptr::null() };
                                        nstk = nstk.wrapping_add(1);
                                    }
                                    j = ip.cap();
                                    if j < self.ncapture {
                                        // Push a dummy whose only job is to restore t0
                                        // once we finish exploring this possibility.
                                        *stk.offset(nstk as isize).m() = AddState { id: 0, t: t0 };
                                        nstk = nstk.wrapping_add(1);
                                        // Record capture.
                                        t = self.alloc_thread();
                                        self.copy_capture(t.capture, t0.capture);
                                        *t.capture.offset(j as isize).m() = p;
                                        t0 = t;
                                    }
                                    a = AddState { id: ip.out(), t: Ptr::null() };
                                    continue 'loop_;
                                }
                                if !ip.matches(c) {
                                    break 'next;
                                }
                                // Save state; will pick up at next byte.
                                t = self.incref(t0);
                                *tp.m() = t;
                                if EXTRA_DEBUG {
                                    rt::temp!(t_2, string);
                                    fprintf_with_2_args::<_, string, _, _, _>(
                                        *stderr.p(),
                                        Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c" + %d%s\n".p())),
                                        id.p(),
                                        {
                                            self.format_capture(t_2.p(), t0.capture);
                                            t_2.live()
                                        },
                                    );
                                }
                                if ip.hint() == 0 {
                                    break 'switch;
                                }
                                a = AddState { id: id.wrapping_add(ip.hint()), t: Ptr::null() };
                                continue 'loop_;
                            }
                            // Save state; will pick up at next byte.
                            t = self.incref(t0);
                            *tp.m() = t;
                            if EXTRA_DEBUG {
                                rt::temp!(t_2, string);
                                fprintf_with_2_args::<_, string, _, _, _>(
                                    *stderr.p(),
                                    Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c" ! %d%s\n".p())),
                                    id.p(),
                                    {
                                        self.format_capture(t_2.p(), t0.capture);
                                        t_2.live()
                                    },
                                );
                            }
                        }
                        if ip.last() != 0 {
                            break 'switch;
                        }
                        a = AddState { id: id.wrapping_add(1), t: Ptr::null() };
                        continue 'loop_;
                    }
                    if ip.last() == 0 {
                        *stk.offset(nstk as isize).m() = AddState { id: id.wrapping_add(1), t: Ptr::null() };
                        nstk = nstk.wrapping_add(1);
                    }
                    // Continue on if we have all the right flag bits.
                    if (ip.empty() & !Prog::empty_flags(context, p)) != 0 {
                        break 'switch;
                    }
                    a = AddState { id: ip.out(), t: Ptr::null() };
                    continue 'loop_;
                }
                break;
            }
        }
    }

    /// Run runq on byte c, appending new states to nextq.
    /// Updates matched and match_ as new, better matches are found.
    /// context is used (with p) for evaluating empty-width specials.
    /// p is the position of byte c in the input string for add_to_threadq;
    /// p-1 will be used when processing Match instructions.
    /// Frees all the threads on runq.
    /// If there is a shortcut to the end, returns that shortcut.
    pub unsafe fn step(
        &self,
        runq: Ptr<SparseArray<Ptr<NFAThread>>>,
        nextq: Ptr<SparseArray<Ptr<NFAThread>>>,
        c: i32,
        context: string_view,
        p: Ptr<i8>,
    ) -> i32 {
        nextq.clear();
        let mut i = runq.begin();
        while i != runq.end() {
            'next: {
                let t = *i.value_mut();
                if t.is_null() {
                    break 'next;
                }
                if self.longest {
                    // Can skip any threads started after our current best match.
                    if self.matched && *self.match_.add(0) < *t.capture.add(0) {
                        self.decref(t);
                        break 'next;
                    }
                }
                let id = i.index();
                let ip = self.prog.inst(id);
                match ip.opcode() {
                    InstOp::InstByteRange => {
                        self.add_to_threadq(nextq, ip.out(), c, context, p, t);
                    }
                    InstOp::InstAltMatch => 'switch: {
                        if i != runq.begin() {
                            break 'switch;
                        }
                        // The match is ours if we want it.
                        if ip.greedy(self.prog) || self.longest {
                            self.copy_capture(self.match_, t.capture);
                            self.m().matched = true;
                            self.decref(t);
                            i = i.add(1);
                            while i != runq.end() {
                                if !(*i.value_mut()).is_null() {
                                    self.decref(*i.value_mut());
                                }
                                i = i.add(1);
                            }
                            runq.clear();
                            if ip.greedy(self.prog) {
                                return ip.out1();
                            }
                            return ip.out();
                        }
                    }
                    InstOp::InstMatch => 'switch: {
                        // Avoid invoking undefined behavior (arithmetic on a null pointer)
                        // by storing p instead of p-1. (What would the latter even mean?!)
                        // This complements the special case in NFA::search().
                        if p.is_null() {
                            self.copy_capture(self.match_, t.capture);
                            *self.match_.add(1).m() = p;
                            self.m().matched = true;
                            break 'switch;
                        }
                        if self.endmatch && p.sub(1) != self.etext {
                            break 'switch;
                        }
                        if self.longest {
                            // Leftmost-longest mode: save this match only if
                            // it is either farther to the left or at the same
                            // point but longer than an existing match.
                            if !self.matched
                                || *t.capture.add(0) < *self.match_.add(0)
                                || (*t.capture.add(0) == *self.match_.add(0) && p.sub(1) > *self.match_.add(1))
                            {
                                self.copy_capture(self.match_, t.capture);
                                *self.match_.add(1).m() = p.sub(1);
                                self.m().matched = true;
                            }
                        } else {
                            // Leftmost-biased mode: this match is by definition
                            // better than what we've already found (see next line).
                            self.copy_capture(self.match_, t.capture);
                            *self.match_.add(1).m() = p.sub(1);
                            self.m().matched = true;
                            // Cut off the threads that can only find matches
                            // worse than the one we just found: don't run the
                            // rest of the current Threadq.
                            self.decref(t);
                            i = i.add(1);
                            while i != runq.end() {
                                if !(*i.value_mut()).is_null() {
                                    self.decref(*i.value_mut());
                                }
                                i = i.add(1);
                            }
                            runq.clear();
                            return 0;
                        }
                    }
                    _ => {
                        // Should only see the values handled below.
                        rt::temp!(t_2, LogMessage);
                        construct_with_file_and_severity(
                            t_2.p().raw(),
                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                            355,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t_2.live()
                                .internal_stream()
                                .shl_i8::<11>(Ptr::new(rt::literal(b"Unhandled \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode()))
                                .shl_i8::<9>(Ptr::new(rt::literal(b" in step\0"))),
                        );
                    }
                }
                self.decref(t);
            }
            i = i.add(1);
        }
        runq.clear();
        0
    }

    /// Returns text version of capture information, for debugging.
    pub unsafe fn format_capture(&self, ret: Ptr<string>, capture: Ptr<Ptr<i8>>) {
        *ret.m() = string::new();
        let _s = rt::guard(ret);
        let mut i: i32 = 0;
        while i < self.ncapture {
            if (*capture.offset(i as isize)).is_null() {
                ret.add_assign_2(c"(?,?)".p());
            } else if (*capture.offset((i + 1) as isize)).is_null() {
                let mut t = FormatSpecTemplate::<655355>::new(c"(%d,?)".p());
                let mut t_2: isize = rt::ptr_diff(*capture.offset(i as isize), self.btext);
                rt::object!(string, t_3 = str_format_with_arg::<isize, 655355>(t.p(), t_2.p()));
                ret.add_assign(t_3);
            } else {
                let mut t = FormatSpecTemplate2::<655355, 655355>::new(c"(%d,%d)".p());
                let mut t_2: isize = rt::ptr_diff(*capture.offset(i as isize), self.btext);
                let mut t_3: isize = rt::ptr_diff(*capture.offset((i + 1) as isize), self.btext);
                rt::object!(
                    string,
                    t_4 = str_format_with_2_args::<isize, isize, 655355, 655355>(t.p(), t_2.p(), t_3.p())
                );
                ret.add_assign(t_4);
            }
            i = i.wrapping_add(2);
        }
        core::mem::forget(_s);
    }

    /// Searches for a matching string.
    ///   * If anchored is true, only considers matches starting at offset.
    ///     Otherwise finds lefmost match at or after offset.
    ///   * If longest is true, returns the longest match starting
    ///     at the chosen start point.  Otherwise returns the so-called
    ///     left-biased match, the one traditional backtracking engines
    ///     (like Perl and PCRE) find.
    /// Records submatch boundaries in submatch[1..nsubmatch-1].
    /// Submatch[0] is the entire match.  When there is a choice in
    /// which text matches each subexpression, the submatch boundaries
    /// are chosen to match what a backtracking implementation would choose.
    pub unsafe fn search(
        &self,
        text: string_view,
        mut context: string_view,
        mut anchored: bool,
        mut longest: bool,
        submatch: Ptr<string_view>,
        nsubmatch: i32,
    ) -> bool {
        if self.start == 0 {
            return false;
        }
        if context.data().is_null() {
            context = text;
        }
        // Sanity check: make sure that text lies within context.
        if begin_ptr(text) < begin_ptr(context) || end_ptr(text) > end_ptr(context) {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    460,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live().internal_stream().shl_i8::<30>(Ptr::new(rt::literal(b"context does not contain text\0"))),
                );
            }
            return false;
        }
        if self.prog.anchor_start() && begin_ptr(context) != begin_ptr(text) {
            return false;
        }
        if self.prog.anchor_end() && end_ptr(context) != end_ptr(text) {
            return false;
        }
        anchored |= self.prog.anchor_start();
        if self.prog.anchor_end() {
            longest = true;
            self.m().endmatch = true;
        }
        if nsubmatch < 0 {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    475,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<21>(Ptr::new(rt::literal(b"Bad args: nsubmatch=\0")))
                        .shl_i32(nsubmatch),
                );
            }
            return false;
        }
        // Save search parameters.
        self.m().ncapture = 2i32.wrapping_mul(nsubmatch);
        self.m().longest = longest;
        if nsubmatch == 0 {
            // We need to maintain match[0], both to distinguish the
            // longest match (if longest is true) and also to tell
            // whether we've seen any matches at all.
            self.m().ncapture = 2;
        }
        self.m().match_ = rt::operator_new_array(rt::array_size::<Ptr<i8>>(self.ncapture as usize, 0)).cast();
        rt::memset(self.match_.cast::<rt::c_void>(), 0i32, (self.ncapture as usize).wrapping_mul(size_of::<Ptr<i8>>()));
        self.m().matched = false;
        // For debugging prints.
        self.m().btext = context.data();
        // For convenience.
        self.m().etext = text.data().add(text.size());
        if EXTRA_DEBUG {
            fprintf_string_view(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate4::<524292, 524292, 655355>::new(
                    c"NFA::Search %s (context: %s) anchored=%d longest=%d\n".p(),
                )),
                text.p(),
                context.p(),
                anchored.p(),
                longest.p(),
            );
        }
        // Set up search.
        let mut runq = self.q0.p();
        let mut nextq = self.q1.p();
        runq.clear();
        nextq.clear();
        // Loop over the text, stepping the machine.
        let mut p = text.data();
        loop {
            if EXTRA_DEBUG {
                let mut c: i32 = 0;
                if p == self.btext {
                    c = b'^' as i32;
                } else if p > self.etext {
                    c = b'$' as i32;
                } else if p < self.etext {
                    c = *p.add(0) as i32 & 0xFF;
                }
                fprintf_with_arg(*stderr.p(), Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"%c:".p())), c.p());
                let mut i = runq.begin();
                while i != runq.end() {
                    'next: {
                        let t = *i.value_mut();
                        if t.is_null() {
                            break 'next;
                        }
                        rt::temp!(t_2, string);
                        fprintf_with_2_args::<_, string, _, _, Ptr<i32>>(
                            *stderr.p(),
                            Ptr::to(&mut FormatSpecTemplate2::<655355, 524292>::new(c" %d%s".p())),
                            Ptr::to(&mut i.index()),
                            {
                                self.format_capture(t_2.p(), t.capture);
                                t_2.live()
                            },
                        );
                    }
                    i = i.add(1);
                }
                fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"\n".p())));
            }
            // This is a no-op the first time around the loop because runq is empty.
            let mut id = self.step(runq, nextq, if p < self.etext { *p.add(0) as i32 & 0xFF } else { -1 }, context, p);
            swap_mut(nextq.p(), runq.p());
            nextq.clear();
            if id != 0 {
                // We're done: full match ahead.
                p = self.etext;
                loop {
                    let ip = self.prog.inst(id);
                    match ip.opcode() {
                        InstOp::InstCapture => {
                            if ip.cap() < self.ncapture {
                                *self.match_.offset(ip.cap() as isize).m() = p;
                            }
                            id = ip.out();
                            continue;
                        }
                        InstOp::InstNop => {
                            id = ip.out();
                            continue;
                        }
                        InstOp::InstMatch => {
                            *self.match_.add(1).m() = p;
                            self.m().matched = true;
                        }
                        _ => {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p().raw(),
                                c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                543,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(
                                t.live()
                                    .internal_stream()
                                    .shl_i8::<37>(Ptr::new(rt::literal(b"Unexpected opcode in short circuit: \0")))
                                    .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                            );
                        }
                    }
                    break;
                }
                break;
            }
            if p > self.etext {
                break;
            }
            // Start a new thread if there have not been any matches.
            // (No point in starting a new thread if there have been
            // matches, since it would be to the right of the match
            // we already found.)
            if !self.matched && (!anchored || p == text.data()) {
                // Try to use prefix accel (e.g. memchr) to skip ahead.
                // The search must be unanchored and there must be zero
                // possible matches already.
                if !anchored && runq.size() == 0 && p < self.etext && self.prog.can_prefix_accel() {
                    p = self.prog.prefix_accel(p.cast(), rt::ptr_diff(self.etext, p) as usize).cast();
                    if p.is_null() {
                        p = self.etext;
                    }
                }
                let t = self.alloc_thread();
                self.copy_capture(t.capture, self.match_);
                *t.capture.add(0).m() = p;
                self.add_to_threadq(
                    runq,
                    self.start,
                    if p < self.etext { *p.add(0) as i32 & 0xFF } else { -1 },
                    context,
                    p,
                    t,
                );
                self.decref(t);
            }
            // If all the threads have died, stop early.
            if runq.size() == 0 {
                if EXTRA_DEBUG {
                    fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"dead\n".p())));
                }
                break;
            }
            // Avoid invoking undefined behavior (arithmetic on a null pointer)
            // by simply not continuing the loop.
            // This complements the special case in NFA::step().
            if p.is_null() {
                self.step(runq, nextq, -1, context, p);
                swap_mut(nextq.p(), runq.p());
                nextq.clear();
                break;
            }
            p = p.add(1);
        }
        let mut i = runq.begin();
        while i != runq.end() {
            if !(*i.value_mut()).is_null() {
                self.decref(*i.value_mut());
            }
            i = i.add(1);
        }
        if self.matched {
            for i in 0..nsubmatch {
                *submatch.offset(i as isize).m() = string_view::with_value(
                    *self.match_.offset(2i32.wrapping_mul(i) as isize),
                    rt::ptr_diff(
                        *self.match_.offset(2i32.wrapping_mul(i).wrapping_add(1) as isize),
                        *self.match_.offset(2i32.wrapping_mul(i) as isize),
                    ) as usize,
                );
            }
            if EXTRA_DEBUG {
                fprintf_with_2_args::<_, isize, _, _, Ptr<isize>>(
                    *stderr.p(),
                    Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"match (%d,%d)\n".p())),
                    Ptr::to(&mut rt::ptr_diff(*self.match_.add(0), self.btext)),
                    Ptr::to(&mut rt::ptr_diff(*self.match_.add(1), self.btext)),
                );
            }
            return true;
        }
        false
    }
}

impl Prog {
    // Execution engines.  They all search for the regexp (run the prog)
    // in text, which is in the larger context (used for ^ $ \b etc).
    // Anchor and kind control the kind of search.
    // Returns true if match found, false if not.
    // If match found, fills match[0..nmatch-1] with submatch info.
    // match[0] is overall match, match[1] is first set of parens, etc.
    // If a particular submatch is not matched during the regexp match,
    // it is set to NULL.
    //
    // Matching text == absl::string_view() is treated as any other empty
    // string, but note that on return, it will not be possible to distinguish
    // submatches that matched that empty string from submatches that didn't
    // match anything.  Either way, match[i] == NULL.

    /// Search using NFA: can find submatches but kind of slow.
    pub unsafe fn search_nfa(
        &self,
        text: string_view,
        context: string_view,
        mut anchor: ProgAnchor,
        kind: ProgMatchKind,
        mut match_: Ptr<string_view>,
        mut nmatch: i32,
    ) -> bool {
        if EXTRA_DEBUG {
            rt::object!(string, t = self.dump());
        }
        rt::object!(nfa = NFA::construct(self.p()));
        let mut sp = string_view::new();
        if matches!(kind, ProgMatchKind::FullMatch) {
            anchor = ProgAnchor::Anchored;
            if nmatch == 0 {
                match_ = sp.p();
                nmatch = 1;
            }
        }
        if !nfa.search(
            text,
            context,
            matches!(anchor, ProgAnchor::Anchored),
            !matches!(kind, ProgMatchKind::FirstMatch),
            match_,
            nmatch,
        ) {
            return false;
        }
        if matches!(kind, ProgMatchKind::FullMatch) && end_ptr(*match_.add(0)) != end_ptr(text) {
            return false;
        }
        true
    }

    /// Outputs the program fanout into the given sparse array.
    /// For each instruction i in the program reachable from the start, compute the
    /// number of instructions reachable from i by following only empty transitions
    /// and record that count as fanout[i].
    ///
    /// fanout holds the results and is also the work queue for the outer iteration.
    /// reachable holds the reached nodes for the inner iteration.
    pub unsafe fn fanout(&self, fanout: Ptr<SparseArray<i32>>) {
        rt::scoped!(SparseSet, reachable = SparseSet::new(self.size()));
        fanout.clear();
        fanout.set_new(self.start(), Ptr::to(&mut 0));
        let mut i = fanout.begin();
        while i != fanout.end() {
            let count = i.value_mut();
            reachable.clear();
            reachable.insert(i.index());
            let mut j = reachable.begin();
            while j != reachable.end() {
                let id = *j;
                let ip = self.inst(id);
                match ip.opcode() {
                    InstOp::InstByteRange => {
                        if ip.last() == 0 {
                            reachable.insert(id.wrapping_add(1));
                        }
                        *count.m() = (*count).wrapping_add(1);
                        if !fanout.has_index(ip.out()) {
                            fanout.set_new(ip.out(), Ptr::to(&mut 0));
                        }
                    }
                    InstOp::InstAltMatch => {
                        reachable.insert(id.wrapping_add(1));
                    }
                    InstOp::InstCapture | InstOp::InstEmptyWidth | InstOp::InstNop => {
                        if ip.last() == 0 {
                            reachable.insert(id.wrapping_add(1));
                        }
                        reachable.insert(ip.out());
                    }
                    InstOp::InstMatch => {
                        if ip.last() == 0 {
                            reachable.insert(id.wrapping_add(1));
                        }
                    }
                    InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p().raw(),
                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                            674,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(
                            t.live()
                                .internal_stream()
                                .shl_i8::<11>(Ptr::new(rt::literal(b"unhandled \0")))
                                .shl_value_inst_op(Ptr::to(&mut ip.opcode()))
                                .shl_i8::<19>(Ptr::new(rt::literal(b" in Prog::Fanout()\0"))),
                        );
                    }
                }
                j = j.add(1);
            }
            i = i.add(1);
        }
    }
}

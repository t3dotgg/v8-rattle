// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/bitstate.cc

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::string_view::string_view;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{InstOp, Prog, ProgAnchor, ProgMatchKind, begin_ptr, end_ptr};
use rt::{Place as _, Ptr, Text as _};

// Tested by search_test.cc, exhaustive_test.cc, tester.cc

// Prog::search_bit_state is a regular expression search with submatch
// tracking for small regular expressions and texts.  Similarly to
// testing/backtrack.cc, it allocates a bitmap with (count of
// lists) * (length of text) bits to make sure it never explores the
// same (instruction list, character position) multiple times.  This
// limits the search to run in time linear in the length of the text.
//
// Unlike testing/backtrack.cc, search_bit_state is not recursive
// on the text.
//
// search_bit_state is a fast replacement for the NFA code on small
// regexps and texts when search_one_pass cannot be used.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Job {
    pub id: i32,
    /// run length encoding
    pub rle: i32,
    pub p: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitState {
    /// Search parameters
    /// program being run
    pub prog: Ptr<Prog>,
    /// text being searched
    pub text: string_view,
    /// greater context of text being searched
    pub context: string_view,
    /// whether search is anchored at text.begin()
    pub anchored: bool,
    /// whether search wants leftmost-longest match
    pub longest: bool,
    /// whether match must end at text.end()
    pub endmatch: bool,
    /// submatches to fill in
    pub submatch: Ptr<string_view>,
    ///   # of submatches to fill in
    pub nsubmatch: i32,
    /// bitmap: (list ID, char*) pairs visited
    pub visited: PODArray<usize>,
    /// capture registers
    pub cap: PODArray<Ptr<i8>>,
    /// stack of text positions to explore
    pub job: PODArray<Job>,
    /// stack size
    pub njob: i32,
}

impl BitState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.job.destroy();
        self.cap.destroy();
        self.visited.destroy();
    }

    /// Search state
    pub const VISITED_BITS: i32 = 64;
}

impl rt::Destroy for BitState {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitState) { BitState::destroy(&*this) }
}

impl BitState {
    pub unsafe fn construct(&self, prog: Ptr<Prog>) {
        self.m().prog = prog;
        self.m().text = string_view::new();
        self.m().context = string_view::new();
        self.m().anchored = false;
        self.m().longest = false;
        self.m().endmatch = false;
        self.m().submatch = Ptr::null();
        self.m().nsubmatch = 0;
        self.m().visited = PODArray::<usize>::new();
        self.m().cap = PODArray::<Ptr<i8>>::new();
        self.m().job = PODArray::<Job>::new();
        self.m().njob = 0;
    }

    /// Given the text being searched and current visited state,
    /// as well as a list ID, should the search visit the (list ID, p) pair?
    /// If so, remember that it was visited so that the next time,
    /// we don't repeat the visit.
    /// We pass text and visited to this as a static method so that the
    /// caller can do those loads once instead of this code dereferencing
    /// them multiple times.
    #[inline]
    pub unsafe fn should_visit(text: string_view, visited: Ptr<usize>, list_id: u16, p: Ptr<i8>) -> bool {
        let n = (list_id as i32)
            .wrapping_mul(text.size().wrapping_add(1) as i32)
            .wrapping_add(rt::ptr_diff(p, text.data()) as i32);
        if (*visited.offset((n / Self::VISITED_BITS) as isize) & (1 << (n & (Self::VISITED_BITS - 1)))) != 0 {
            return false;
        }
        *visited.offset((n / Self::VISITED_BITS) as isize).m() |= 1 << (n & (Self::VISITED_BITS - 1));
        true
    }

    /// Grow the stack.
    pub unsafe fn grow_stack(&self) {
        rt::scoped!(PODArray<Job>, tmp = PODArray::<Job>::with_len(2i32.wrapping_mul(self.job.size())));
        rt::memmove(
            tmp.data().cast::<rt::c_void>(),
            self.job.data().cast::<rt::c_void>(),
            (self.njob as usize).wrapping_mul(size_of::<Job>()),
        );
        self.job.assign_move(tmp.p());
    }

    /// Push (id, p) onto the stack, growing it if necessary.
    pub unsafe fn push(&self, id: i32, p: Ptr<i8>) {
        if self.njob >= self.job.size() {
            self.grow_stack();
            if self.njob >= self.job.size() {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                        116,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<21>(Ptr::new(rt::literal(b"GrowStack() failed: \0")))
                            .shl_i8::<9>(Ptr::new(rt::literal(b"njob_ = \0")))
                            .shl_i32(self.njob)
                            .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                            .shl_i8::<15>(Ptr::new(rt::literal(b"job_.size() = \0")))
                            .shl_i32(self.job.size()),
                    );
                }
                return;
            }
        }
        // If id < 0, it's undoing a Capture,
        // so we mustn't interfere with that.
        if id >= 0 && self.njob > 0 {
            let top = self.job.index(self.njob.wrapping_sub(1));
            if id == top.id && p == top.p.offset(top.rle as isize).add(1) && top.rle < i32::MAX {
                top.m().rle = top.rle.wrapping_add(1);
                return;
            }
        }
        let v = self.njob;
        self.m().njob = v.wrapping_add(1);
        let top = self.job.index(v);
        top.m().id = id;
        top.m().rle = 0;
        top.m().p = p;
    }

    /// Try a search from instruction id0 in state p0.
    /// Return whether it succeeded.
    pub unsafe fn try_search(&self, id0: i32, p0: Ptr<i8>) -> bool {
        let mut jump: i32 = 0;
        let mut matched = false;
        let end = self.text.data().add(self.text.size());
        let list_heads = self.prog.list_heads();
        let visited = self.visited.data();
        self.m().njob = 0;
        // Push() no longer checks should_visit(),
        // so we must perform the check ourselves.
        if Self::should_visit(self.text, visited, *list_heads.offset(id0 as isize), p0) {
            self.push(id0, p0);
        }
        while self.njob > 0 {
            // Pop job off stack.
            self.m().njob = self.njob.wrapping_sub(1);
            let mut id = self.job.index(self.njob).id;
            let rle = self.job.index(self.njob).rle.p();
            let mut p = self.job.index(self.njob).p;
            if id < 0 {
                // Undo the Capture.
                *self.cap.index(self.prog.inst(id.wrapping_neg()).cap()).m() = p;
                continue;
            }
            if *rle > 0 {
                p = p.offset(*rle as isize);
                // Revivify job on stack.
                *rle.m() = (*rle).wrapping_sub(1);
                self.m().njob = self.njob.wrapping_add(1);
            }
            'loop_: loop {
                // Visit id, p.
                let ip = self.prog.inst(id);
                'switch: {
                    jump = match ip.opcode() {
                        InstOp::InstFail => 2,
                        InstOp::InstAltMatch => 3,
                        InstOp::InstByteRange => 4,
                        InstOp::InstCapture => 5,
                        InstOp::InstEmptyWidth => 6,
                        InstOp::InstNop => 7,
                        InstOp::InstMatch => 8,
                        _ => 1,
                    };
                    'case: {
                        'check_and_loop: {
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
                                                        rt::temp!(t, LogMessage);
                                                        construct_with_file_and_severity(
                                                            t.p().raw(),
                                                            c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                                                            178,
                                                            LOG_DEBUG_FATAL,
                                                        );
                                                        rt::zeroed!(Voidify).and(
                                                            t.live()
                                                                .internal_stream()
                                                                .shl_i8::<20>(Ptr::new(rt::literal(
                                                                    b"Unexpected opcode: \0",
                                                                )))
                                                                .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                                                        );
                                                    }
                                                    return false;
                                                }
                                                break 'switch;
                                            }
                                            if ip.greedy(self.prog) {
                                                // out1 is the Match instruction.
                                                id = ip.out1();
                                                p = end;
                                                continue 'loop_;
                                            }
                                            if self.longest {
                                                // ip must be non-greedy...
                                                // out is the Match instruction.
                                                id = ip.out();
                                                p = end;
                                                continue 'loop_;
                                            }
                                            jump = 9;
                                            break 'case;
                                        }
                                        let mut c: i32 = -1;
                                        if p < end {
                                            c = *p as i32 & 0xFF;
                                        }
                                        if !ip.matches(c) {
                                            jump = 9;
                                            break 'case;
                                        }
                                        if ip.hint() != 0 {
                                            self.push(id.wrapping_add(ip.hint()), p); // try the next when we're done
                                        }
                                        id = ip.out();
                                        p = p.add(1);
                                        break 'check_and_loop;
                                    }
                                    if ip.last() == 0 {
                                        self.push(id.wrapping_add(1), p); // try the next when we're done
                                    }
                                    if 0 <= ip.cap() && ip.cap() < self.cap.size() {
                                        // Capture p to register, but save old value first.
                                        self.push(id.wrapping_neg(), *self.cap.index(ip.cap())); // undo when we're done
                                        *self.cap.index(ip.cap()).m() = p;
                                    }
                                    id = ip.out();
                                    break 'check_and_loop;
                                }
                                if (ip.empty() & !Prog::empty_flags(self.context, p)) != 0 {
                                    jump = 9;
                                    break 'case;
                                }
                                if ip.last() == 0 {
                                    self.push(id.wrapping_add(1), p); // try the next when we're done
                                }
                                id = ip.out();
                                break 'check_and_loop;
                            }
                            if ip.last() == 0 {
                                self.push(id.wrapping_add(1), p); // try the next when we're done
                            }
                            id = ip.out();
                        }
                        if Self::should_visit(self.text, visited, *list_heads.offset(id as isize), p) {
                            continue 'loop_;
                        }
                        break 'switch;
                    }
                    'next: {
                        match jump {
                            9 /* Next */ => {
                                jump = 0;
                                break 'next;
                            }
                            _ => {}
                        }
                        if self.endmatch && p != end {
                            break 'next;
                        }
                        // We found a match.  If the caller doesn't care
                        // where the match is, no point going further.
                        if self.nsubmatch == 0 {
                            return true;
                        }
                        // Record best match so far.
                        // Only need to check end point, because this entire
                        // call is only considering one start position.
                        matched = true;
                        *self.cap.index(1).m() = p;
                        if self.submatch.add(0).data().is_null()
                            || (self.longest && p > self.submatch.add(0).data().add(self.submatch.add(0).size()))
                        {
                            let mut i: i32 = 0;
                            while i < self.nsubmatch {
                                *self.submatch.offset(i as isize).m() = string_view::with_value(
                                    *self.cap.index(2i32.wrapping_mul(i)),
                                    rt::ptr_diff(
                                        *self.cap.index(2i32.wrapping_mul(i).wrapping_add(1)),
                                        *self.cap.index(2i32.wrapping_mul(i)),
                                    ) as usize,
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                        // If going for first match, we're done.
                        if !self.longest {
                            return true;
                        }
                        // If we used the entire text, no longer match is possible.
                        if p == end {
                            return true;
                        }
                    }
                    // Otherwise, continue on in hope of a longer match.
                    // Note the absence of the should_visit() check here
                    // due to execution remaining in the same list.
                    if ip.last() == 0 {
                        id = id.wrapping_add(1);
                        continue 'loop_;
                    }
                }
                break;
            }
        }
        matched
    }

    /// The usual Search prototype.
    /// Can only call Search once per BitState.
    /// Search text (within context) for prog.
    pub unsafe fn search(
        &self,
        text: string_view,
        context: string_view,
        anchored: bool,
        longest: bool,
        submatch: Ptr<string_view>,
        nsubmatch: i32,
    ) -> bool {
        // Search parameters.
        self.m().text = text;
        self.m().context = context;
        if self.context.data().is_null() {
            self.m().context = text;
        }
        if self.prog.anchor_start() && begin_ptr(self.context) != begin_ptr(text) {
            return false;
        }
        if self.prog.anchor_end() && end_ptr(self.context) != end_ptr(text) {
            return false;
        }
        self.m().anchored = anchored || self.prog.anchor_start();
        self.m().longest = longest || self.prog.anchor_end();
        self.m().endmatch = self.prog.anchor_end();
        self.m().submatch = submatch;
        self.m().nsubmatch = nsubmatch;
        let mut i: i32 = 0;
        while i < self.nsubmatch {
            *self.submatch.offset(i as isize).m() = string_view::new();
            i += 1;
        }
        // Allocate scratch space.
        let mut nvisited = self.prog.list_count().wrapping_mul(text.size().wrapping_add(1) as i32);
        nvisited = nvisited.wrapping_add(Self::VISITED_BITS).wrapping_sub(1) / Self::VISITED_BITS;
        self.visited.assign_move(Ptr::to(&mut rt::scoped(PODArray::<usize>::with_len(nvisited)).0));
        rt::memset(
            self.visited.data().cast::<rt::c_void>(),
            0i32,
            (nvisited as usize).wrapping_mul(size_of::<usize>()),
        );
        let mut ncap: i32 = 2i32.wrapping_mul(nsubmatch);
        if ncap < 2 {
            ncap = 2;
        }
        self.cap.assign_move(Ptr::to(&mut rt::scoped(PODArray::<Ptr<i8>>::with_len(ncap)).0));
        rt::memset(self.cap.data().cast::<rt::c_void>(), 0i32, (ncap as usize).wrapping_mul(size_of::<Ptr<i8>>()));
        // When sizeof(Job) == 16, we start with a nice round 1KiB. :)
        self.job.assign_move(Ptr::to(&mut rt::scoped(PODArray::<Job>::with_len(64)).0));
        // Anchored search must start at text.begin().
        if self.anchored {
            *self.cap.index(0).m() = text.data();
            return self.try_search(self.prog.start(), text.data());
        }
        // Unanchored search, starting from each possible text position.
        // Notice that we have to try the empty string at the end of
        // the text, so the loop condition is p <= text.end(), not p < text.end().
        // This looks like it's quadratic in the size of the text,
        // but we are not clearing visited between calls to try_search,
        // so no work is duplicated and it ends up still being linear.
        let etext = text.data().add(text.size());
        let mut p = text.data();
        while p <= etext {
            // Try to use prefix accel (e.g. memchr) to skip ahead.
            if p < etext && self.prog.can_prefix_accel() {
                p = self.prog.prefix_accel(p.cast(), rt::ptr_diff(etext, p) as usize).cast();
                if p.is_null() {
                    p = etext;
                }
            }
            *self.cap.index(0).m() = p;
            // Match must be leftmost; done.
            if self.try_search(self.prog.start(), p) {
                return true;
            }
            // Avoid invoking undefined behavior (arithmetic on a null pointer)
            // by simply not continuing the loop.
            if p.is_null() {
                break;
            }
            p = p.add(1);
        }
        false
    }
}

impl Prog {
    /// Bit-state search.
    pub unsafe fn search_bit_state(
        &self,
        text: string_view,
        context: string_view,
        mut anchor: ProgAnchor,
        kind: ProgMatchKind,
        mut match_: Ptr<string_view>,
        mut nmatch: i32,
    ) -> bool {
        // If full match, we ask for an anchored longest match
        // and then check that match[0] == text.
        // So make sure match[0] exists.
        let mut sp0 = string_view::new();
        if matches!(kind, ProgMatchKind::FullMatch) {
            anchor = ProgAnchor::Anchored;
            if nmatch < 1 {
                match_ = sp0.p();
                nmatch = 1;
            }
        }
        // Run the search.
        rt::object!(b = BitState::construct(self.p()));
        let anchored = matches!(anchor, ProgAnchor::Anchored);
        let longest = !matches!(kind, ProgMatchKind::FirstMatch);
        if !b.search(text, context, anchored, longest, match_, nmatch) {
            return false;
        }
        if matches!(kind, ProgMatchKind::FullMatch) && end_ptr(*match_.add(0)) != end_ptr(text) {
            return false;
        }
        true
    }
}

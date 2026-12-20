// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/bitstate.cc

use crate::imports::construct_with_file_and_severity;
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{InstOp, Prog, ProgAnchor, ProgInst, ProgMatchKind, begin_ptr, end_ptr};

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
    pub p: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitState {
    /// Search parameters
    /// program being run
    pub prog: *mut Prog,
    /// text being searched
    pub text: basic_string_view<i8, CharTraitsI8>,
    /// greater context of text being searched
    pub context: basic_string_view<i8, CharTraitsI8>,
    /// whether search is anchored at text.begin()
    pub anchored: bool,
    /// whether search wants leftmost-longest match
    pub longest: bool,
    /// whether match must end at text.end()
    pub endmatch: bool,
    /// submatches to fill in
    pub submatch: *mut basic_string_view<i8, CharTraitsI8>,
    ///   # of submatches to fill in
    pub nsubmatch: i32,
    /// bitmap: (list ID, char*) pairs visited
    pub visited: PODArray<usize>,
    /// capture registers
    pub cap: PODArray<*const i8>,
    /// stack of text positions to explore
    pub job: PODArray<Job>,
    /// stack size
    pub njob: i32,
}

impl BitState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PODArray::<Job>::destroy(&raw mut (*this).job);
        PODArray::<*const i8>::destroy(&raw mut (*this).cap);
        PODArray::<usize>::destroy(&raw mut (*this).visited);
    }

    /// Search state
    pub const VISITED_BITS: i32 = 64;
}

impl rt::Destroy for BitState {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitState) { BitState::destroy(this) }
}

impl BitState {
    pub unsafe fn construct(this: *mut Self, prog: *mut Prog) {
        (*this).prog = prog;
        (*this).text = basic_string_view::<i8, CharTraitsI8>::new();
        (*this).context = basic_string_view::<i8, CharTraitsI8>::new();
        (*this).anchored = false;
        (*this).longest = false;
        (*this).endmatch = false;
        (*this).submatch = std::ptr::null_mut::<basic_string_view<i8, CharTraitsI8>>();
        (*this).nsubmatch = 0;
        (*this).visited = PODArray::<usize>::new();
        (*this).cap = PODArray::<*const i8>::new();
        (*this).job = PODArray::<Job>::new();
        (*this).njob = 0;
    }

    /// Given the text being searched and current visited state,
    /// as well as a list ID, should the search visit the (list ID, p) pair?
    /// If so, remember that it was visited so that the next time,
    /// we don't repeat the visit.
    /// We pass text and visited to this as a static method so that the
    /// caller can do those loads once instead of this code dereferencing
    /// them multiple times.
    #[inline]
    pub unsafe fn should_visit(
        text: basic_string_view<i8, CharTraitsI8>,
        visited: *mut usize,
        list_id: u16,
        p: *const i8,
    ) -> bool {
        let n = (list_id as i32)
            .wrapping_mul(text.size().wrapping_add(1) as i32)
            .wrapping_add(rt::ptr_diff(p, text.data()) as i32);
        if (*visited.offset((n / Self::VISITED_BITS) as isize) & (1 << (n & (Self::VISITED_BITS - 1)))) != 0 {
            return false;
        }
        *visited.offset((n / Self::VISITED_BITS) as isize) |= 1 << (n & (Self::VISITED_BITS - 1));
        true
    }

    /// Grow the stack.
    pub unsafe fn grow_stack(this: *mut Self) {
        rt::scoped!(
            PODArray<Job>,
            tmp = PODArray::<Job>::with_len(2i32.wrapping_mul(PODArray::<Job>::size(&raw const (*this).job)))
        );
        rt::memmove(
            tmp.data() as *mut rt::c_void,
            (*this).job.data() as *const rt::c_void,
            ((*this).njob as usize).wrapping_mul(size_of::<Job>()),
        );
        PODArray::<Job>::assign_move(&raw mut (*this).job, &raw mut tmp);
    }

    /// Push (id, p) onto the stack, growing it if necessary.
    pub unsafe fn push(this: *mut Self, id: i32, p: *const i8) {
        if (*this).njob >= PODArray::<Job>::size(&raw const (*this).job) {
            Self::grow_stack(this);
            if (*this).njob >= PODArray::<Job>::size(&raw const (*this).job) {
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_severity(
                        t.p(),
                        c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                        116,
                        LOG_DEBUG_FATAL,
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                        LogMessage::shl_i8::<15>(
                            LogMessage::shl_i8::<3>(
                                LogMessage::shl_i32(
                                    LogMessage::shl_i8::<9>(
                                        LogMessage::shl_i8::<21>(
                                            LogMessage::internal_stream(t.live()),
                                            rt::literal(b"GrowStack() failed: \0"),
                                        ),
                                        rt::literal(b"njob_ = \0"),
                                    ),
                                    (*this).njob,
                                ),
                                rt::literal(b", \0"),
                            ),
                            rt::literal(b"job_.size() = \0"),
                        ),
                        PODArray::<Job>::size(&raw const (*this).job),
                    ));
                }
                return;
            }
        }
        // If id < 0, it's undoing a Capture,
        // so we mustn't interfere with that.
        if id >= 0 && (*this).njob > 0 {
            let top = (*this).job.index((*this).njob.wrapping_sub(1));
            if id == (*top).id && p == (*top).p.offset((*top).rle as isize).add(1) && (*top).rle < i32::MAX {
                (*top).rle = (*top).rle.wrapping_add(1);
                return;
            }
        }
        let v = (*this).njob;
        (*this).njob = v.wrapping_add(1);
        let top = (*this).job.index(v);
        (*top).id = id;
        (*top).rle = 0;
        (*top).p = p;
    }

    /// Try a search from instruction id0 in state p0.
    /// Return whether it succeeded.
    pub unsafe fn try_search(this: *mut Self, id0: i32, p0: *const i8) -> bool {
        let mut jump: i32 = 0;
        let mut matched = false;
        let end = (*this).text.data().add((*this).text.size());
        let list_heads = Prog::list_heads((*this).prog);
        let visited = (*this).visited.data();
        (*this).njob = 0;
        // Push() no longer checks should_visit(),
        // so we must perform the check ourselves.
        if Self::should_visit((*this).text, visited, *list_heads.offset(id0 as isize), p0) {
            Self::push(this, id0, p0);
        }
        while (*this).njob > 0 {
            // Pop job off stack.
            (*this).njob = (*this).njob.wrapping_sub(1);
            let mut id = (*(*this).job.index((*this).njob)).id;
            let rle = &raw mut (*(*this).job.index((*this).njob)).rle;
            let mut p = (*(*this).job.index((*this).njob)).p;
            if id < 0 {
                // Undo the Capture.
                *(*this).cap.index(ProgInst::cap(Prog::inst((*this).prog, id.wrapping_neg()))) = p;
                continue;
            }
            if *rle > 0 {
                p = p.offset(*rle as isize);
                // Revivify job on stack.
                *rle = (*rle).wrapping_sub(1);
                (*this).njob = (*this).njob.wrapping_add(1);
            }
            'loop_: loop {
                // Visit id, p.
                let ip = Prog::inst((*this).prog, id);
                'switch: {
                    jump = match ProgInst::opcode(ip) {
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
                                                            t.p(),
                                                            c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                                                            178,
                                                            LOG_DEBUG_FATAL,
                                                        );
                                                        rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                                                            LogMessage::shl_i8::<20>(
                                                                LogMessage::internal_stream(t.live()),
                                                                rt::literal(b"Unexpected opcode: \0"),
                                                            ),
                                                            &ProgInst::opcode(ip),
                                                        ));
                                                    }
                                                    return false;
                                                }
                                                break 'switch;
                                            }
                                            if ProgInst::greedy(ip, (*this).prog) {
                                                // out1 is the Match instruction.
                                                id = ProgInst::out1(ip);
                                                p = end;
                                                continue 'loop_;
                                            }
                                            if (*this).longest {
                                                // ip must be non-greedy...
                                                // out is the Match instruction.
                                                id = ProgInst::out(ip);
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
                                        if !ProgInst::matches(ip, c) {
                                            jump = 9;
                                            break 'case;
                                        }
                                        if ProgInst::hint(ip) != 0 {
                                            Self::push(this, id.wrapping_add(ProgInst::hint(ip)), p); // try the next when we're done
                                        }
                                        id = ProgInst::out(ip);
                                        p = p.add(1);
                                        break 'check_and_loop;
                                    }
                                    if ProgInst::last(ip) == 0 {
                                        Self::push(this, id.wrapping_add(1), p); // try the next when we're done
                                    }
                                    if 0 <= ProgInst::cap(ip)
                                        && ProgInst::cap(ip) < PODArray::<*const i8>::size(&raw const (*this).cap)
                                    {
                                        // Capture p to register, but save old value first.
                                        Self::push(this, id.wrapping_neg(), *(*this).cap.index(ProgInst::cap(ip))); // undo when we're done
                                        *(*this).cap.index(ProgInst::cap(ip)) = p;
                                    }
                                    id = ProgInst::out(ip);
                                    break 'check_and_loop;
                                }
                                if (ProgInst::empty(ip) & !Prog::empty_flags((*this).context, p)) != 0 {
                                    jump = 9;
                                    break 'case;
                                }
                                if ProgInst::last(ip) == 0 {
                                    Self::push(this, id.wrapping_add(1), p); // try the next when we're done
                                }
                                id = ProgInst::out(ip);
                                break 'check_and_loop;
                            }
                            if ProgInst::last(ip) == 0 {
                                Self::push(this, id.wrapping_add(1), p); // try the next when we're done
                            }
                            id = ProgInst::out(ip);
                        }
                        if Self::should_visit((*this).text, visited, *list_heads.offset(id as isize), p) {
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
                        if (*this).endmatch && p != end {
                            break 'next;
                        }
                        // We found a match.  If the caller doesn't care
                        // where the match is, no point going further.
                        if (*this).nsubmatch == 0 {
                            return true;
                        }
                        // Record best match so far.
                        // Only need to check end point, because this entire
                        // call is only considering one start position.
                        matched = true;
                        *(*this).cap.index(1) = p;
                        if (*(*this).submatch.add(0)).data().is_null()
                            || ((*this).longest
                                && p > (*(*this).submatch.add(0)).data().add((*(*this).submatch.add(0)).size()))
                        {
                            let mut i: i32 = 0;
                            while i < (*this).nsubmatch {
                                *(*this).submatch.offset(i as isize) = basic_string_view::<i8, CharTraitsI8>::with_s(
                                    *(*this).cap.index(2i32.wrapping_mul(i)),
                                    rt::ptr_diff(
                                        *(*this).cap.index(2i32.wrapping_mul(i).wrapping_add(1)),
                                        *(*this).cap.index(2i32.wrapping_mul(i)),
                                    ) as usize,
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                        // If going for first match, we're done.
                        if !(*this).longest {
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
                    if ProgInst::last(ip) == 0 {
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
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
        context: basic_string_view<i8, CharTraitsI8>,
        anchored: bool,
        longest: bool,
        submatch: *mut basic_string_view<i8, CharTraitsI8>,
        nsubmatch: i32,
    ) -> bool {
        // Search parameters.
        (*this).text = text;
        (*this).context = context;
        if (*this).context.data().is_null() {
            (*this).context = text;
        }
        if Prog::anchor_start((*this).prog) && begin_ptr((*this).context) != begin_ptr(text) {
            return false;
        }
        if Prog::anchor_end((*this).prog) && end_ptr((*this).context) != end_ptr(text) {
            return false;
        }
        (*this).anchored = anchored || Prog::anchor_start((*this).prog);
        (*this).longest = longest || Prog::anchor_end((*this).prog);
        (*this).endmatch = Prog::anchor_end((*this).prog);
        (*this).submatch = submatch;
        (*this).nsubmatch = nsubmatch;
        let mut i: i32 = 0;
        while i < (*this).nsubmatch {
            *(*this).submatch.offset(i as isize) = basic_string_view::<i8, CharTraitsI8>::new();
            i += 1;
        }
        // Allocate scratch space.
        let mut nvisited = Prog::list_count((*this).prog).wrapping_mul(text.size().wrapping_add(1) as i32);
        nvisited = nvisited.wrapping_add(Self::VISITED_BITS).wrapping_sub(1) / Self::VISITED_BITS;
        PODArray::<usize>::assign_move(
            &raw mut (*this).visited,
            &mut rt::scoped(PODArray::<usize>::with_len(nvisited)).0,
        );
        rt::memset(
            (*this).visited.data() as *mut rt::c_void,
            0i32,
            (nvisited as usize).wrapping_mul(size_of::<usize>()),
        );
        let mut ncap: i32 = 2i32.wrapping_mul(nsubmatch);
        if ncap < 2 {
            ncap = 2;
        }
        PODArray::<*const i8>::assign_move(
            &raw mut (*this).cap,
            &mut rt::scoped(PODArray::<*const i8>::with_len(ncap)).0,
        );
        rt::memset((*this).cap.data() as *mut rt::c_void, 0i32, (ncap as usize).wrapping_mul(size_of::<*const i8>()));
        // When sizeof(Job) == 16, we start with a nice round 1KiB. :)
        PODArray::<Job>::assign_move(&raw mut (*this).job, &mut rt::scoped(PODArray::<Job>::with_len(64)).0);
        // Anchored search must start at text.begin().
        if (*this).anchored {
            *(*this).cap.index(0) = text.data();
            return Self::try_search(this, Prog::start((*this).prog), text.data());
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
            if p < etext && Prog::can_prefix_accel((*this).prog) {
                p = Prog::prefix_accel((*this).prog, p as *const rt::c_void, rt::ptr_diff(etext, p) as usize)
                    as *const i8;
                if p.is_null() {
                    p = etext;
                }
            }
            *(*this).cap.index(0) = p;
            // Match must be leftmost; done.
            if Self::try_search(this, Prog::start((*this).prog), p) {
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
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
        context: basic_string_view<i8, CharTraitsI8>,
        mut anchor: ProgAnchor,
        kind: ProgMatchKind,
        mut match_: *mut basic_string_view<i8, CharTraitsI8>,
        mut nmatch: i32,
    ) -> bool {
        // If full match, we ask for an anchored longest match
        // and then check that match[0] == text.
        // So make sure match[0] exists.
        let mut sp0 = basic_string_view::<i8, CharTraitsI8>::new();
        if matches!(kind, ProgMatchKind::FullMatch) {
            anchor = ProgAnchor::Anchored;
            if nmatch < 1 {
                match_ = &raw mut sp0;
                nmatch = 1;
            }
        }
        // Run the search.
        rt::object!(b = BitState::construct(this));
        let anchored = matches!(anchor, ProgAnchor::Anchored);
        let longest = !matches!(kind, ProgMatchKind::FirstMatch);
        if !BitState::search(b, text, context, anchored, longest, match_, nmatch) {
            return false;
        }
        if matches!(kind, ProgMatchKind::FullMatch) && end_ptr(*match_.add(0)) != end_ptr(text) {
            return false;
        }
        true
    }
}

// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/bitstate.cc

use crate::imports::ctor_i8_ptr_i32_LogSeverity;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    BeginPtr, EndPtr, Prog, Prog_Anchor, Prog_Inst, Prog_MatchKind, kInstAltMatch, kInstByteRange, kInstCapture,
    kInstEmptyWidth, kInstFail, kInstMatch, kInstNop,
};

// Tested by search_test.cc, exhaustive_test.cc, tester.cc

// Prog::SearchBitState is a regular expression search with submatch
// tracking for small regular expressions and texts.  Similarly to
// testing/backtrack.cc, it allocates a bitmap with (count of
// lists) * (length of text) bits to make sure it never explores the
// same (instruction list, character position) multiple times.  This
// limits the search to run in time linear in the length of the text.
//
// Unlike testing/backtrack.cc, SearchBitState is not recursive
// on the text.
//
// SearchBitState is a fast replacement for the NFA code on small
// regexps and texts when SearchOnePass cannot be used.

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
    pub prog_: *mut Prog,
    /// text being searched
    pub text_: basic_string_view<i8, char_traits_i8>,
    /// greater context of text being searched
    pub context_: basic_string_view<i8, char_traits_i8>,
    /// whether search is anchored at text.begin()
    pub anchored_: bool,
    /// whether search wants leftmost-longest match
    pub longest_: bool,
    /// whether match must end at text.end()
    pub endmatch_: bool,
    /// submatches to fill in
    pub submatch_: *mut basic_string_view<i8, char_traits_i8>,
    ///   # of submatches to fill in
    pub nsubmatch_: i32,
    /// bitmap: (list ID, char*) pairs visited
    pub visited_: PODArray<usize>,
    /// capture registers
    pub cap_: PODArray<*const i8>,
    /// stack of text positions to explore
    pub job_: PODArray<Job>,
    /// stack size
    pub njob_: i32,
}

impl rt::Destroy for BitState {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitState) { BitState::dtor(this) }
}

impl BitState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PODArray::<Job>::dtor(&raw mut (*this).job_);
        PODArray::<*const i8>::dtor(&raw mut (*this).cap_);
        PODArray::<usize>::dtor(&raw mut (*this).visited_);
    }

    /// Search state
    pub const kVisitedBits: i32 = 64;

    pub unsafe fn ctor(this: *mut Self, prog: *mut Prog) {
        (*this).prog_ = prog;
        (*this).text_ = basic_string_view::<i8, char_traits_i8>::new();
        (*this).context_ = basic_string_view::<i8, char_traits_i8>::new();
        (*this).anchored_ = false;
        (*this).longest_ = false;
        (*this).endmatch_ = false;
        (*this).submatch_ = std::ptr::null_mut::<basic_string_view<i8, char_traits_i8>>();
        (*this).nsubmatch_ = 0;
        (*this).visited_ = PODArray::<usize>::new();
        (*this).cap_ = PODArray::<*const i8>::new();
        (*this).job_ = PODArray::<Job>::new();
        (*this).njob_ = 0;
    }

    /// Given the text being searched and current visited state,
    /// as well as a list ID, should the search visit the (list ID, p) pair?
    /// If so, remember that it was visited so that the next time,
    /// we don't repeat the visit.
    /// We pass text and visited to this as a static method so that the
    /// caller can do those loads once instead of this code dereferencing
    /// them multiple times.
    #[inline]
    pub unsafe fn ShouldVisit(
        text: basic_string_view<i8, char_traits_i8>,
        visited: *mut usize,
        list_id: u16,
        p: *const i8,
    ) -> bool {
        let n = (list_id as i32)
            .wrapping_mul(text.size().wrapping_add(1) as i32)
            .wrapping_add(rt::ptr_diff(p, text.data()) as i32);
        if (*visited.offset((n / Self::kVisitedBits) as isize)
            & 1usize.wrapping_shl((n & (Self::kVisitedBits - 1)) as u32))
            != 0
        {
            return false;
        }
        *visited.offset((n / Self::kVisitedBits) as isize) |=
            1usize.wrapping_shl((n & (Self::kVisitedBits - 1)) as u32);
        true
    }

    /// Grow the stack.
    pub unsafe fn GrowStack(this: *mut Self) {
        let mut tmp = PODArray::<Job>::new_i32(2i32.wrapping_mul(PODArray::<Job>::size(&raw const (*this).job_)));
        let _tmp = rt::guard(&raw mut tmp);
        rt::memmove(
            tmp.data() as *mut rt::c_void,
            (*this).job_.data() as *const rt::c_void,
            ((*this).njob_ as usize).wrapping_mul(size_of::<Job>()),
        );
        PODArray::<Job>::op_assign(&raw mut (*this).job_, &raw mut tmp);
    }

    /// Push (id, p) onto the stack, growing it if necessary.
    pub unsafe fn Push(this: *mut Self, id: i32, p: *const i8) {
        if (*this).njob_ >= PODArray::<Job>::size(&raw const (*this).job_) {
            Self::GrowStack(this);
            if (*this).njob_ >= PODArray::<Job>::size(&raw const (*this).job_) {
                {
                    rt::temp!(t_1, LogMessage);
                    ctor_i8_ptr_i32_LogSeverity(
                        t_1.p(),
                        c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                        116,
                        kLogDebugFatal,
                    );
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                        LogMessage::op_shl_i8_array_ref::<15>(
                            LogMessage::op_shl_i8_array_ref::<3>(
                                LogMessage::op_shl_i32(
                                    LogMessage::op_shl_i8_array_ref::<9>(
                                        LogMessage::op_shl_i8_array_ref::<21>(
                                            LogMessage::InternalStream(t_1.live()),
                                            c"GrowStack() failed: ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"njob_ = ".as_ptr() as *const [i8; 9],
                                    ),
                                    (*this).njob_,
                                ),
                                c", ".as_ptr() as *const [i8; 3],
                            ),
                            c"job_.size() = ".as_ptr() as *const [i8; 15],
                        ),
                        PODArray::<Job>::size(&raw const (*this).job_),
                    ));
                }
                return;
            }
        }
        // If id < 0, it's undoing a Capture,
        // so we mustn't interfere with that.
        if id >= 0 && (*this).njob_ > 0 {
            let top = (*this).job_.op_index((*this).njob_.wrapping_sub(1));
            if id == (*top).id && p == (*top).p.offset((*top).rle as isize).add(1) && (*top).rle < i32::MAX {
                (*top).rle = (*top).rle.wrapping_add(1);
                return;
            }
        }
        let v_2 = (*this).njob_;
        (*this).njob_ = v_2.wrapping_add(1);
        let top = (*this).job_.op_index(v_2);
        (*top).id = id;
        (*top).rle = 0;
        (*top).p = p;
    }

    /// Try a search from instruction id0 in state p0.
    /// Return whether it succeeded.
    pub unsafe fn TrySearch(this: *mut Self, id0: i32, p0: *const i8) -> bool {
        let mut jump: i32 = 0;
        let mut matched = false;
        let end = (*this).text_.data().add((*this).text_.size());
        let list_heads = Prog::list_heads((*this).prog_);
        let visited = (*this).visited_.data();
        (*this).njob_ = 0;
        // Push() no longer checks ShouldVisit(),
        // so we must perform the check ourselves.
        if Self::ShouldVisit((*this).text_, visited, *list_heads.offset(id0 as isize), p0) {
            Self::Push(this, id0, p0);
        }
        while (*this).njob_ > 0 {
            // Pop job off stack.
            (*this).njob_ = (*this).njob_.wrapping_sub(1);
            let mut id = (*(*this).job_.op_index((*this).njob_)).id;
            let rle = &raw mut (*(*this).job_.op_index((*this).njob_)).rle;
            let mut p = (*(*this).job_.op_index((*this).njob_)).p;
            if id < 0 {
                // Undo the Capture.
                *(*this).cap_.op_index(Prog_Inst::cap(Prog::inst((*this).prog_, id.wrapping_neg()))) = p;
                continue;
            }
            if *rle > 0 {
                p = p.offset(*rle as isize);
                // Revivify job on stack.
                *rle = (*rle).wrapping_sub(1);
                (*this).njob_ = (*this).njob_.wrapping_add(1);
            }
            'Loop: loop {
                // Visit id, p.
                let ip = Prog::inst((*this).prog_, id);
                'switch: {
                    jump = match Prog_Inst::opcode(ip) {
                        kInstFail => 2,
                        kInstAltMatch => 3,
                        kInstByteRange => 4,
                        kInstCapture => 5,
                        kInstEmptyWidth => 6,
                        kInstNop => 7,
                        kInstMatch => 8,
                        _ => 1,
                    };
                    'case: {
                        'CheckAndLoop: {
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
                                                        rt::temp!(t_1, LogMessage);
                                                        ctor_i8_ptr_i32_LogSeverity(
                                                            t_1.p(),
                                                            c"../../third_party/re2/src/re2/bitstate.cc".as_ptr(),
                                                            178,
                                                            kLogDebugFatal,
                                                        );
                                                        rt::zeroed!(Voidify).op_land_LogMessage_ref(
                                                            LogMessage::op_shl_T(
                                                                LogMessage::op_shl_i8_array_ref::<20>(
                                                                    LogMessage::InternalStream(t_1.live()),
                                                                    c"Unexpected opcode: ".as_ptr() as *const [i8; 20],
                                                                ),
                                                                &Prog_Inst::opcode(ip),
                                                            ),
                                                        );
                                                    }
                                                    return false;
                                                }
                                                break 'switch;
                                            }
                                            if Prog_Inst::greedy(ip, (*this).prog_) {
                                                // out1 is the Match instruction.
                                                id = Prog_Inst::out1(ip);
                                                p = end;
                                                continue 'Loop;
                                            }
                                            if (*this).longest_ {
                                                // ip must be non-greedy...
                                                // out is the Match instruction.
                                                id = Prog_Inst::out(ip);
                                                p = end;
                                                continue 'Loop;
                                            }
                                            jump = 9;
                                            break 'case;
                                        }
                                        let mut c: i32 = -1;
                                        if p < end {
                                            c = *p as i32 & 0xFF;
                                        }
                                        if !Prog_Inst::Matches(ip, c) {
                                            jump = 9;
                                            break 'case;
                                        }
                                        if Prog_Inst::hint(ip) != 0 {
                                            Self::Push(this, id.wrapping_add(Prog_Inst::hint(ip)), p); // try the next when we're done
                                        }
                                        id = Prog_Inst::out(ip);
                                        p = p.add(1);
                                        break 'CheckAndLoop;
                                    }
                                    if Prog_Inst::last(ip) == 0 {
                                        Self::Push(this, id.wrapping_add(1), p); // try the next when we're done
                                    }
                                    if 0 <= Prog_Inst::cap(ip)
                                        && Prog_Inst::cap(ip) < PODArray::<*const i8>::size(&raw const (*this).cap_)
                                    {
                                        // Capture p to register, but save old value first.
                                        Self::Push(this, id.wrapping_neg(), *(*this).cap_.op_index(Prog_Inst::cap(ip))); // undo when we're done
                                        *(*this).cap_.op_index(Prog_Inst::cap(ip)) = p;
                                    }
                                    id = Prog_Inst::out(ip);
                                    break 'CheckAndLoop;
                                }
                                if (Prog_Inst::empty(ip) & !Prog::EmptyFlags((*this).context_, p)) != 0 {
                                    jump = 9;
                                    break 'case;
                                }
                                if Prog_Inst::last(ip) == 0 {
                                    Self::Push(this, id.wrapping_add(1), p); // try the next when we're done
                                }
                                id = Prog_Inst::out(ip);
                                break 'CheckAndLoop;
                            }
                            if Prog_Inst::last(ip) == 0 {
                                Self::Push(this, id.wrapping_add(1), p); // try the next when we're done
                            }
                            id = Prog_Inst::out(ip);
                        }
                        if Self::ShouldVisit((*this).text_, visited, *list_heads.offset(id as isize), p) {
                            continue 'Loop;
                        }
                        break 'switch;
                    }
                    'Next: {
                        match jump {
                            9 /* Next */ => {
                                jump = 0;
                                break 'Next;
                            }
                            _ => {}
                        }
                        if (*this).endmatch_ && p != end {
                            break 'Next;
                        }
                        // We found a match.  If the caller doesn't care
                        // where the match is, no point going further.
                        if (*this).nsubmatch_ == 0 {
                            return true;
                        }
                        // Record best match so far.
                        // Only need to check end point, because this entire
                        // call is only considering one start position.
                        matched = true;
                        *(*this).cap_.op_index(1) = p;
                        if (*(*this).submatch_.add(0)).data().is_null()
                            || ((*this).longest_
                                && p > (*(*this).submatch_.add(0)).data().add((*(*this).submatch_.add(0)).size()))
                        {
                            let mut i: i32 = 0;
                            while i < (*this).nsubmatch_ {
                                *(*this).submatch_.offset(i as isize) = basic_string_view::<i8, char_traits_i8>::new_T(
                                    *(*this).cap_.op_index(2i32.wrapping_mul(i)),
                                    rt::ptr_diff(
                                        *(*this).cap_.op_index(2i32.wrapping_mul(i).wrapping_add(1)),
                                        *(*this).cap_.op_index(2i32.wrapping_mul(i)),
                                    ) as usize,
                                );
                                i = i.wrapping_add(1);
                            }
                        }
                        // If going for first match, we're done.
                        if !(*this).longest_ {
                            return true;
                        }
                        // If we used the entire text, no longer match is possible.
                        if p == end {
                            return true;
                        }
                    }
                    // Otherwise, continue on in hope of a longer match.
                    // Note the absence of the ShouldVisit() check here
                    // due to execution remaining in the same list.
                    if Prog_Inst::last(ip) == 0 {
                        id = id.wrapping_add(1);
                        continue 'Loop;
                    }
                }
                break;
            }
        }
        matched
    }

    /// The usual Search prototype.
    /// Can only call Search once per BitState.
    /// Search text (within context) for prog_.
    pub unsafe fn Search(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
        context: basic_string_view<i8, char_traits_i8>,
        anchored: bool,
        longest: bool,
        submatch: *mut basic_string_view<i8, char_traits_i8>,
        nsubmatch: i32,
    ) -> bool {
        // Search parameters.
        (*this).text_ = text;
        (*this).context_ = context;
        if (*this).context_.data().is_null() {
            (*this).context_ = text;
        }
        if Prog::anchor_start((*this).prog_) && BeginPtr((*this).context_) != BeginPtr(text) {
            return false;
        }
        if Prog::anchor_end((*this).prog_) && EndPtr((*this).context_) != EndPtr(text) {
            return false;
        }
        (*this).anchored_ = anchored || Prog::anchor_start((*this).prog_);
        (*this).longest_ = longest || Prog::anchor_end((*this).prog_);
        (*this).endmatch_ = Prog::anchor_end((*this).prog_);
        (*this).submatch_ = submatch;
        (*this).nsubmatch_ = nsubmatch;
        let mut i: i32 = 0;
        while i < (*this).nsubmatch_ {
            *(*this).submatch_.offset(i as isize) = basic_string_view::<i8, char_traits_i8>::new();
            i = i.wrapping_add(1);
        }
        // Allocate scratch space.
        let mut nvisited = Prog::list_count((*this).prog_).wrapping_mul(text.size().wrapping_add(1) as i32);
        nvisited = nvisited.wrapping_add(Self::kVisitedBits).wrapping_sub(1) / Self::kVisitedBits;
        PODArray::<usize>::op_assign(
            &raw mut (*this).visited_,
            &mut rt::scoped(PODArray::<usize>::new_i32(nvisited)).0,
        );
        rt::memset(
            (*this).visited_.data() as *mut rt::c_void,
            0i32,
            (nvisited as usize).wrapping_mul(size_of::<usize>()),
        );
        let mut ncap: i32 = 2i32.wrapping_mul(nsubmatch);
        if ncap < 2 {
            ncap = 2;
        }
        PODArray::<*const i8>::op_assign(
            &raw mut (*this).cap_,
            &mut rt::scoped(PODArray::<*const i8>::new_i32(ncap)).0,
        );
        rt::memset((*this).cap_.data() as *mut rt::c_void, 0i32, (ncap as usize).wrapping_mul(size_of::<*const i8>()));
        // When sizeof(Job) == 16, we start with a nice round 1KiB. :)
        PODArray::<Job>::op_assign(&raw mut (*this).job_, &mut rt::scoped(PODArray::<Job>::new_i32(64)).0);
        // Anchored search must start at text.begin().
        if (*this).anchored_ {
            *(*this).cap_.op_index(0) = text.data();
            return Self::TrySearch(this, Prog::start((*this).prog_), text.data());
        }
        // Unanchored search, starting from each possible text position.
        // Notice that we have to try the empty string at the end of
        // the text, so the loop condition is p <= text.end(), not p < text.end().
        // This looks like it's quadratic in the size of the text,
        // but we are not clearing visited_ between calls to TrySearch,
        // so no work is duplicated and it ends up still being linear.
        let etext = text.data().add(text.size());
        let mut p = text.data();
        while p <= etext {
            // Try to use prefix accel (e.g. memchr) to skip ahead.
            if p < etext && Prog::can_prefix_accel((*this).prog_) {
                p = Prog::PrefixAccel((*this).prog_, p as *const rt::c_void, rt::ptr_diff(etext, p) as usize)
                    as *const i8;
                if p.is_null() {
                    p = etext;
                }
            }
            *(*this).cap_.op_index(0) = p;
            // Match must be leftmost; done.
            if Self::TrySearch(this, Prog::start((*this).prog_), p) {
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
    pub unsafe fn SearchBitState(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
        context: basic_string_view<i8, char_traits_i8>,
        mut anchor: Prog_Anchor,
        kind: Prog_MatchKind,
        mut match_: *mut basic_string_view<i8, char_traits_i8>,
        mut nmatch: i32,
    ) -> bool {
        // If full match, we ask for an anchored longest match
        // and then check that match[0] == text.
        // So make sure match[0] exists.
        let mut sp0 = basic_string_view::<i8, char_traits_i8>::new();
        if kind == Self::kFullMatch {
            anchor = Self::kAnchored;
            if nmatch < 1 {
                match_ = &raw mut sp0;
                nmatch = 1;
            }
        }
        // Run the search.
        rt::local!(b, BitState);
        BitState::ctor(b, this);
        let _b = rt::guard(b);
        let anchored = anchor == Self::kAnchored;
        let longest = kind != Self::kFirstMatch;
        if !BitState::Search(b, text, context, anchored, longest, match_, nmatch) {
            return false;
        }
        if kind == Self::kFullMatch && EndPtr(*match_.add(0)) != EndPtr(text) {
            return false;
        }
        true
    }
}

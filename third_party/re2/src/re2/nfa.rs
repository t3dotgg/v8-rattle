// Copyright 2006-2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/nfa.cc

use crate::imports::{construct_with_file_and_severity, stderr};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate524292_524292_655355, FormatSpecTemplate_2,
};
use crate::lib::absl::strings::str_format::{f_print_f, f_print_f_format_spec_template, str_format, str_format_3};
use crate::lib::deque::{DequeIteratorNFAThread, deque, eq};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::swap_ref;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{f_print_f_io_file, f_print_f_string_view};
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{InstOp, Prog, ProgAnchor, ProgInst, ProgMatchKind, begin_ptr, end_ptr};
use crate::third_party::re2::src::re2::sparse_array::{IndexValue, SparseArray};
use crate::third_party::re2::src::re2::sparse_set::SparseSetT;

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
    pub prog: *mut Prog,
    /// start instruction in program
    pub start: i32,
    /// number of submatches to track
    pub ncapture: i32,
    /// whether searching for longest match
    pub longest: bool,
    /// whether match must end at text.end()
    pub endmatch: bool,
    /// beginning of text (for FormatSubmatch)
    pub btext: *const i8,
    /// end of text (for endmatch)
    pub etext: *const i8,
    pub q0: SparseArray<*mut NFAThread>,
    /// pre-allocated for Search.
    pub q1: SparseArray<*mut NFAThread>,
    /// pre-allocated for add_to_threadq
    pub stack: PODArray<AddState>,
    /// thread arena
    pub arena: deque<NFAThread>,
    /// thread freelist
    pub freelist: *mut NFAThread,
    /// best match so far
    pub match_: *mut *const i8,
    /// any match so far?
    pub matched: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFAThread {
    /// when on free list
    pub next: *mut NFAThread,
    pub capture: *mut *const i8,
}

impl NFAThread {
    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut i32 { &raw const self.next as *mut i32 }
}

/// State for explicit stack in add_to_threadq.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddState {
    /// Inst to process
    pub id: i32,
    /// if not null, set t0 = t before processing id
    pub t: *mut NFAThread,
}

impl NFA {
    #[inline]
    pub unsafe fn copy_capture(this: *mut Self, dst: *mut *const i8, src: *mut *const i8) {
        rt::memmove(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            ((*this).ncapture as usize).wrapping_mul(size_of::<*const i8>()),
        );
    }
}

impl rt::Destroy for NFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut NFA) { NFA::destroy(this) }
}

impl NFA {
    pub unsafe fn construct(this: *mut Self, prog: *mut Prog) {
        (*this).q0 = SparseArray::<*mut NFAThread>::new();
        (*this).q1 = SparseArray::<*mut NFAThread>::new();
        (*this).stack = PODArray::<AddState>::new();
        (*this).arena = deque::<NFAThread>::new();
        (*this).prog = prog;
        (*this).start = Prog::start((*this).prog);
        (*this).ncapture = 0;
        (*this).longest = false;
        (*this).endmatch = false;
        (*this).btext = std::ptr::null::<i8>();
        (*this).etext = std::ptr::null::<i8>();
        SparseArray::<*mut NFAThread>::resize(&raw mut (*this).q0, Prog::size((*this).prog));
        SparseArray::<*mut NFAThread>::resize(&raw mut (*this).q1, Prog::size((*this).prog));
        // See NFA::add_to_threadq() for why this is so.
        let nstack: i32 = 2i32
            .wrapping_mul(Prog::inst_count((*this).prog, InstOp::InstCapture))
            .wrapping_add(Prog::inst_count((*this).prog, InstOp::InstEmptyWidth))
            .wrapping_add(Prog::inst_count((*this).prog, InstOp::InstNop))
            .wrapping_add(1); // + 1 for start inst
        PODArray::<AddState>::assign_move(
            &raw mut (*this).stack,
            &mut rt::scoped(PODArray::<AddState>::with_len(nstack)).0,
        );
        (*this).freelist = std::ptr::null_mut::<NFAThread>();
        (*this).match_ = std::ptr::null_mut::<*const i8>();
        (*this).matched = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).match_.is_null() {
            rt::operator_delete((*this).match_ as *mut rt::c_void);
        }
        let mut begin = deque::<NFAThread>::begin::<32>(&raw mut (*this).arena);
        let end = deque::<NFAThread>::end::<32>(&raw mut (*this).arena);
        while !eq::<NFAThread>(begin, end) {
            let t = begin.deref() as *const NFAThread;
            if !(*t).capture.is_null() {
                rt::operator_delete((*t).capture as *mut rt::c_void);
            }
            DequeIteratorNFAThread::inc::<32>(&raw mut begin);
        }
        deque::<NFAThread>::destroy::<32, 32>(&raw mut (*this).arena);
        PODArray::<AddState>::destroy(&raw mut (*this).stack);
        SparseArray::<*mut NFAThread>::destroy(&raw mut (*this).q1);
        SparseArray::<*mut NFAThread>::destroy(&raw mut (*this).q0);
    }

    #[inline]
    pub unsafe fn alloc_thread(this: *mut Self) -> *mut NFAThread {
        let mut t = (*this).freelist;
        if !t.is_null() {
            (*this).freelist = (*t).next;
            *(*t).ref_() = 1;
            // We don't need to touch t->capture because
            // the caller will immediately overwrite it.
            return t;
        }
        deque::<NFAThread>::emplace_back::<32>(&raw mut (*this).arena);
        t = deque::<NFAThread>::back::<32>(&raw mut (*this).arena);
        *(*t).ref_() = 1;
        (*t).capture = rt::operator_new(rt::array_size::<*const i8>((*this).ncapture as usize, 0)) as *mut *const i8;
        t
    }

    #[inline]
    pub unsafe fn incref(this: *mut Self, t: *mut NFAThread) -> *mut NFAThread {
        let p = (*t).ref_();
        *p = (*p).wrapping_add(1);
        t
    }

    #[inline]
    pub unsafe fn decref(this: *mut Self, t: *mut NFAThread) {
        let p = (*t).ref_();
        *p = (*p).wrapping_sub(1);
        if *(*t).ref_() > 0 {
            return;
        }
        (*t).next = (*this).freelist;
        (*this).freelist = t;
    }

    /// Follows all empty arrows from id0 and enqueues all the states reached.
    /// Enqueues only the byte_range instructions that match byte c.
    /// context is used (with p) for evaluating empty-width specials.
    /// p is the current input position, and t0 is the current thread.
    pub unsafe fn add_to_threadq(
        this: *mut Self,
        q: *mut SparseArray<*mut NFAThread>,
        id0: i32,
        c: i32,
        context: basic_string_view<i8, CharTraitsI8>,
        p: *const i8,
        mut t0: *mut NFAThread,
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
        let stk = (*this).stack.data();
        let mut nstk: i32 = 0;
        *stk.offset(nstk as isize) = AddState { id: id0, t: std::ptr::null_mut::<NFAThread>() };
        nstk = nstk.wrapping_add(1);
        'outer: while nstk > 0 {
            nstk = nstk.wrapping_sub(1);
            let mut a = *stk.offset(nstk as isize);
            'loop_: loop {
                if !a.t.is_null() {
                    // t0 was a thread that we allocated and copied in order to
                    // record the capture, so we must now decref it.
                    Self::decref(this, t0);
                    t0 = a.t;
                }
                let id = a.id;
                if id == 0 {
                    continue 'outer;
                }
                if SparseArray::<*mut NFAThread>::has_index(q, id) {
                    if EXTRA_DEBUG {
                        {
                            rt::temp!(t, basic_string<i8>);
                            f_print_f_format_spec_template::<655355, 524292, *const i32, basic_string<i8>, i32>(
                                *stderr.p(),
                                &FormatSpecTemplate_2::<655355, 524292>::new(c"  [%d%s]\n".as_ptr()),
                                &raw const id,
                                {
                                    Self::format_capture(t.p(), this, (*t0).capture);
                                    t.live()
                                },
                            );
                        }
                    }
                    continue 'outer;
                }
                // Create entry in q no matter what.  We might fill it in below,
                // or we might not.  Even if not, it is necessary to have it,
                // so that we don't revisit id0 during the recursion.
                SparseArray::<*mut NFAThread>::set_new(q, id, &std::ptr::null_mut::<NFAThread>());
                let tp = SparseArray::<*mut NFAThread>::get_existing(q, id);
                let mut j: i32 = 0;
                let mut t = std::ptr::null_mut::<NFAThread>();
                let ip = Prog::inst((*this).prog, id);
                'switch: {
                    jump = match ProgInst::opcode(ip) {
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
                                                            t_2.p(),
                                                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                                            243,
                                                            LOG_DEBUG_FATAL,
                                                        );
                                                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<17>(
                                                            LogMessage::shl_v_inst_op(
                                                                LogMessage::shl_i8::<11>(
                                                                    LogMessage::internal_stream(t_2.live()),
                                                                    rt::literal(b"unhandled \0"),
                                                                ),
                                                                &ProgInst::opcode(ip),
                                                            ),
                                                            rt::literal(b" in AddToThreadq\0"),
                                                        ));
                                                    }
                                                    break 'switch;
                                                }
                                                break 'switch;
                                            }
                                            // Save state; will pick up at next byte.
                                            t = Self::incref(this, t0);
                                            *tp = t;
                                            a = AddState {
                                                id: id.wrapping_add(1),
                                                t: std::ptr::null_mut::<NFAThread>(),
                                            };
                                            continue 'loop_;
                                        }
                                        if ProgInst::last(ip) == 0 {
                                            *stk.offset(nstk as isize) = AddState {
                                                id: id.wrapping_add(1),
                                                t: std::ptr::null_mut::<NFAThread>(),
                                            };
                                            nstk = nstk.wrapping_add(1);
                                        }
                                        // Continue on.
                                        a = AddState { id: ProgInst::out(ip), t: std::ptr::null_mut::<NFAThread>() };
                                        continue 'loop_;
                                    }
                                    if ProgInst::last(ip) == 0 {
                                        *stk.offset(nstk as isize) =
                                            AddState { id: id.wrapping_add(1), t: std::ptr::null_mut::<NFAThread>() };
                                        nstk = nstk.wrapping_add(1);
                                    }
                                    j = ProgInst::cap(ip);
                                    if j < (*this).ncapture {
                                        // Push a dummy whose only job is to restore t0
                                        // once we finish exploring this possibility.
                                        *stk.offset(nstk as isize) = AddState { id: 0, t: t0 };
                                        nstk = nstk.wrapping_add(1);
                                        // Record capture.
                                        t = Self::alloc_thread(this);
                                        Self::copy_capture(this, (*t).capture, (*t0).capture);
                                        *(*t).capture.offset(j as isize) = p;
                                        t0 = t;
                                    }
                                    a = AddState { id: ProgInst::out(ip), t: std::ptr::null_mut::<NFAThread>() };
                                    continue 'loop_;
                                }
                                if !ProgInst::matches(ip, c) {
                                    break 'next;
                                }
                                // Save state; will pick up at next byte.
                                t = Self::incref(this, t0);
                                *tp = t;
                                if EXTRA_DEBUG {
                                    {
                                        rt::temp!(t_2, basic_string<i8>);
                                        f_print_f_format_spec_template::<
                                            655355,
                                            524292,
                                            *const i32,
                                            basic_string<i8>,
                                            i32,
                                        >(
                                            *stderr.p(),
                                            &FormatSpecTemplate_2::<655355, 524292>::new(c" + %d%s\n".as_ptr()),
                                            &raw const id,
                                            {
                                                Self::format_capture(t_2.p(), this, (*t0).capture);
                                                t_2.live()
                                            },
                                        );
                                    }
                                }
                                if ProgInst::hint(ip) == 0 {
                                    break 'switch;
                                }
                                a = AddState {
                                    id: id.wrapping_add(ProgInst::hint(ip)),
                                    t: std::ptr::null_mut::<NFAThread>(),
                                };
                                continue 'loop_;
                            }
                            // Save state; will pick up at next byte.
                            t = Self::incref(this, t0);
                            *tp = t;
                            if EXTRA_DEBUG {
                                {
                                    rt::temp!(t_2, basic_string<i8>);
                                    f_print_f_format_spec_template::<655355, 524292, *const i32, basic_string<i8>, i32>(
                                        *stderr.p(),
                                        &FormatSpecTemplate_2::<655355, 524292>::new(c" ! %d%s\n".as_ptr()),
                                        &raw const id,
                                        {
                                            Self::format_capture(t_2.p(), this, (*t0).capture);
                                            t_2.live()
                                        },
                                    );
                                }
                            }
                        }
                        if ProgInst::last(ip) != 0 {
                            break 'switch;
                        }
                        a = AddState { id: id.wrapping_add(1), t: std::ptr::null_mut::<NFAThread>() };
                        continue 'loop_;
                    }
                    if ProgInst::last(ip) == 0 {
                        *stk.offset(nstk as isize) =
                            AddState { id: id.wrapping_add(1), t: std::ptr::null_mut::<NFAThread>() };
                        nstk = nstk.wrapping_add(1);
                    }
                    // Continue on if we have all the right flag bits.
                    if (ProgInst::empty(ip) & !Prog::empty_flags(context, p)) != 0 {
                        break 'switch;
                    }
                    a = AddState { id: ProgInst::out(ip), t: std::ptr::null_mut::<NFAThread>() };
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
        this: *mut Self,
        runq: *mut SparseArray<*mut NFAThread>,
        nextq: *mut SparseArray<*mut NFAThread>,
        c: i32,
        context: basic_string_view<i8, CharTraitsI8>,
        p: *const i8,
    ) -> i32 {
        SparseArray::<*mut NFAThread>::clear(nextq);
        let mut i = SparseArray::<*mut NFAThread>::begin(runq);
        while i != SparseArray::<*mut NFAThread>::end(runq) {
            'next: {
                let t = *IndexValue::<*mut NFAThread>::value(i);
                if t.is_null() {
                    break 'next;
                }
                if (*this).longest {
                    // Can skip any threads started after our current best match.
                    if (*this).matched && *(*this).match_.add(0) < *(*t).capture.add(0) {
                        Self::decref(this, t);
                        break 'next;
                    }
                }
                let id = (*i).index();
                let ip = Prog::inst((*this).prog, id);
                match ProgInst::opcode(ip) {
                    InstOp::InstByteRange => {
                        Self::add_to_threadq(this, nextq, ProgInst::out(ip), c, context, p, t);
                    }
                    InstOp::InstAltMatch => 'switch: {
                        if i != SparseArray::<*mut NFAThread>::begin(runq) {
                            break 'switch;
                        }
                        // The match is ours if we want it.
                        if ProgInst::greedy(ip, (*this).prog) || (*this).longest {
                            Self::copy_capture(this, (*this).match_, (*t).capture);
                            (*this).matched = true;
                            Self::decref(this, t);
                            i = i.add(1);
                            while i != SparseArray::<*mut NFAThread>::end(runq) {
                                if !(*IndexValue::<*mut NFAThread>::value(i)).is_null() {
                                    Self::decref(this, *IndexValue::<*mut NFAThread>::value(i));
                                }
                                i = i.add(1);
                            }
                            SparseArray::<*mut NFAThread>::clear(runq);
                            if ProgInst::greedy(ip, (*this).prog) {
                                return ProgInst::out1(ip);
                            }
                            return ProgInst::out(ip);
                        }
                    }
                    InstOp::InstMatch => 'switch: {
                        // Avoid invoking undefined behavior (arithmetic on a null pointer)
                        // by storing p instead of p-1. (What would the latter even mean?!)
                        // This complements the special case in NFA::search().
                        if p.is_null() {
                            Self::copy_capture(this, (*this).match_, (*t).capture);
                            *(*this).match_.add(1) = p;
                            (*this).matched = true;
                            break 'switch;
                        }
                        if (*this).endmatch && p.sub(1) != (*this).etext {
                            break 'switch;
                        }
                        if (*this).longest {
                            // Leftmost-longest mode: save this match only if
                            // it is either farther to the left or at the same
                            // point but longer than an existing match.
                            if !(*this).matched
                                || *(*t).capture.add(0) < *(*this).match_.add(0)
                                || (*(*t).capture.add(0) == *(*this).match_.add(0) && p.sub(1) > *(*this).match_.add(1))
                            {
                                Self::copy_capture(this, (*this).match_, (*t).capture);
                                *(*this).match_.add(1) = p.sub(1);
                                (*this).matched = true;
                            }
                        } else {
                            // Leftmost-biased mode: this match is by definition
                            // better than what we've already found (see next line).
                            Self::copy_capture(this, (*this).match_, (*t).capture);
                            *(*this).match_.add(1) = p.sub(1);
                            (*this).matched = true;
                            // Cut off the threads that can only find matches
                            // worse than the one we just found: don't run the
                            // rest of the current Threadq.
                            Self::decref(this, t);
                            i = i.add(1);
                            while i != SparseArray::<*mut NFAThread>::end(runq) {
                                if !(*IndexValue::<*mut NFAThread>::value(i)).is_null() {
                                    Self::decref(this, *IndexValue::<*mut NFAThread>::value(i));
                                }
                                i = i.add(1);
                            }
                            SparseArray::<*mut NFAThread>::clear(runq);
                            return 0;
                        }
                    }
                    _ => {
                        // Should only see the values handled below.
                        {
                            rt::temp!(t_2, LogMessage);
                            construct_with_file_and_severity(
                                t_2.p(),
                                c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                355,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<9>(
                                LogMessage::shl_v_inst_op(
                                    LogMessage::shl_i8::<11>(
                                        LogMessage::internal_stream(t_2.live()),
                                        rt::literal(b"Unhandled \0"),
                                    ),
                                    &ProgInst::opcode(ip),
                                ),
                                rt::literal(b" in step\0"),
                            ));
                        }
                    }
                }
                Self::decref(this, t);
            }
            i = i.add(1);
        }
        SparseArray::<*mut NFAThread>::clear(runq);
        0
    }

    /// Returns text version of capture information, for debugging.
    pub unsafe fn format_capture(ret: *mut basic_string<i8>, this: *mut Self, capture: *mut *const i8) {
        <basic_string<i8>>::construct(ret);
        let _s = rt::guard(ret);
        let mut i: i32 = 0;
        while i < (*this).ncapture {
            if (*capture.offset(i as isize)).is_null() {
                <basic_string<i8>>::add_assign_2(ret, c"(?,?)".as_ptr());
            } else if (*capture.offset((i + 1) as isize)).is_null() {
                {
                    let mut t = rt::room!(FormatSpecTemplate<655355>);
                    let mut t_2 = rt::room!(isize);
                    rt::temp!(t_3, basic_string<i8>);
                    str_format::<655355, *const isize, isize>(
                        t_3.p(),
                        {
                            t = FormatSpecTemplate::<655355>::new(c"(%d,?)".as_ptr());
                            &raw const t
                        },
                        {
                            t_2 = rt::ptr_diff(*capture.offset(i as isize), (*this).btext);
                            &raw const t_2
                        },
                    );
                    <basic_string<i8>>::add_assign(ret, t_3.live());
                }
            } else {
                {
                    let mut t = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                    let mut t_2 = rt::room!(isize);
                    let mut t_3 = rt::room!(isize);
                    rt::temp!(t_4, basic_string<i8>);
                    str_format_3::<655355, 655355, isize, isize>(
                        t_4.p(),
                        {
                            t = FormatSpecTemplate_2::<655355, 655355>::new(c"(%d,%d)".as_ptr());
                            &raw const t
                        },
                        {
                            t_2 = rt::ptr_diff(*capture.offset(i as isize), (*this).btext);
                            &raw const t_2
                        },
                        {
                            t_3 = rt::ptr_diff(*capture.offset((i + 1) as isize), (*this).btext);
                            &raw const t_3
                        },
                    );
                    <basic_string<i8>>::add_assign(ret, t_4.live());
                }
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
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
        mut context: basic_string_view<i8, CharTraitsI8>,
        mut anchored: bool,
        mut longest: bool,
        submatch: *mut basic_string_view<i8, CharTraitsI8>,
        nsubmatch: i32,
    ) -> bool {
        if (*this).start == 0 {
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
                    t.p(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    460,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<30>(
                    LogMessage::internal_stream(t.live()),
                    rt::literal(b"context does not contain text\0"),
                ));
            }
            return false;
        }
        if Prog::anchor_start((*this).prog) && begin_ptr(context) != begin_ptr(text) {
            return false;
        }
        if Prog::anchor_end((*this).prog) && end_ptr(context) != end_ptr(text) {
            return false;
        }
        anchored |= Prog::anchor_start((*this).prog);
        if Prog::anchor_end((*this).prog) {
            longest = true;
            (*this).endmatch = true;
        }
        if nsubmatch < 0 {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    475,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i32(
                    LogMessage::shl_i8::<21>(
                        LogMessage::internal_stream(t.live()),
                        rt::literal(b"Bad args: nsubmatch=\0"),
                    ),
                    nsubmatch,
                ));
            }
            return false;
        }
        // Save search parameters.
        (*this).ncapture = 2i32.wrapping_mul(nsubmatch);
        (*this).longest = longest;
        if nsubmatch == 0 {
            // We need to maintain match[0], both to distinguish the
            // longest match (if longest is true) and also to tell
            // whether we've seen any matches at all.
            (*this).ncapture = 2;
        }
        (*this).match_ = rt::operator_new(rt::array_size::<*const i8>((*this).ncapture as usize, 0)) as *mut *const i8;
        rt::memset(
            (*this).match_ as *mut rt::c_void,
            0i32,
            ((*this).ncapture as usize).wrapping_mul(size_of::<*const i8>()),
        );
        (*this).matched = false;
        // For debugging prints.
        (*this).btext = context.data();
        // For convenience.
        (*this).etext = text.data().add(text.size());
        if EXTRA_DEBUG {
            f_print_f_string_view(
                *stderr.p(),
                &FormatSpecTemplate524292_524292_655355::new(
                    c"NFA::Search %s (context: %s) anchored=%d longest=%d\n".as_ptr(),
                ),
                &raw const text,
                &raw const context,
                &raw const anchored,
                &raw const longest,
            );
        }
        // Set up search.
        let mut runq = &raw mut (*this).q0;
        let mut nextq = &raw mut (*this).q1;
        SparseArray::<*mut NFAThread>::clear(runq);
        SparseArray::<*mut NFAThread>::clear(nextq);
        // Loop over the text, stepping the machine.
        let mut p = text.data();
        loop {
            if EXTRA_DEBUG {
                let mut c: i32 = 0;
                if p == (*this).btext {
                    c = b'^' as i32;
                } else if p > (*this).etext {
                    c = b'$' as i32;
                } else if p < (*this).etext {
                    c = *p.add(0) as i32 & 0xFF;
                }
                f_print_f::<655355, i32>(
                    *stderr.p(),
                    &FormatSpecTemplate::<655355>::new(c"%c:".as_ptr()),
                    &raw const c,
                );
                let mut i = SparseArray::<*mut NFAThread>::begin(runq);
                while i != SparseArray::<*mut NFAThread>::end(runq) {
                    'next: {
                        let t = *IndexValue::<*mut NFAThread>::value(i);
                        if t.is_null() {
                            break 'next;
                        }
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            f_print_f_format_spec_template::<655355, 524292, *const i32, basic_string<i8>, i32>(
                                *stderr.p(),
                                &FormatSpecTemplate_2::<655355, 524292>::new(c" %d%s".as_ptr()),
                                &(*i).index(),
                                {
                                    Self::format_capture(t_2.p(), this, (*t).capture);
                                    t_2.live()
                                },
                            );
                        }
                    }
                    i = i.add(1);
                }
                f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"\n".as_ptr()));
            }
            // This is a no-op the first time around the loop because runq is empty.
            let mut id =
                Self::step(this, runq, nextq, if p < (*this).etext { *p.add(0) as i32 & 0xFF } else { -1 }, context, p);
            swap_ref::<*mut SparseArray<*mut NFAThread>>(&raw mut nextq, &raw mut runq);
            SparseArray::<*mut NFAThread>::clear(nextq);
            if id != 0 {
                // We're done: full match ahead.
                p = (*this).etext;
                loop {
                    let ip = Prog::inst((*this).prog, id);
                    match ProgInst::opcode(ip) {
                        InstOp::InstCapture => {
                            if ProgInst::cap(ip) < (*this).ncapture {
                                *(*this).match_.offset(ProgInst::cap(ip) as isize) = p;
                            }
                            id = ProgInst::out(ip);
                            continue;
                        }
                        InstOp::InstNop => {
                            id = ProgInst::out(ip);
                            continue;
                        }
                        InstOp::InstMatch => {
                            *(*this).match_.add(1) = p;
                            (*this).matched = true;
                        }
                        _ => {
                            rt::temp!(t, LogMessage);
                            construct_with_file_and_severity(
                                t.p(),
                                c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                543,
                                LOG_DEBUG_FATAL,
                            );
                            rt::zeroed!(Voidify).and(LogMessage::shl_v_inst_op(
                                LogMessage::shl_i8::<37>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"Unexpected opcode in short circuit: \0"),
                                ),
                                &ProgInst::opcode(ip),
                            ));
                        }
                    }
                    break;
                }
                break;
            }
            if p > (*this).etext {
                break;
            }
            // Start a new thread if there have not been any matches.
            // (No point in starting a new thread if there have been
            // matches, since it would be to the right of the match
            // we already found.)
            if !(*this).matched && (!anchored || p == text.data()) {
                // Try to use prefix accel (e.g. memchr) to skip ahead.
                // The search must be unanchored and there must be zero
                // possible matches already.
                if !anchored
                    && SparseArray::<*mut NFAThread>::size(runq) == 0
                    && p < (*this).etext
                    && Prog::can_prefix_accel((*this).prog)
                {
                    p = Prog::prefix_accel(
                        (*this).prog,
                        p as *const rt::c_void,
                        rt::ptr_diff((*this).etext, p) as usize,
                    ) as *const i8;
                    if p.is_null() {
                        p = (*this).etext;
                    }
                }
                let t = Self::alloc_thread(this);
                Self::copy_capture(this, (*t).capture, (*this).match_);
                *(*t).capture.add(0) = p;
                Self::add_to_threadq(
                    this,
                    runq,
                    (*this).start,
                    if p < (*this).etext { *p.add(0) as i32 & 0xFF } else { -1 },
                    context,
                    p,
                    t,
                );
                Self::decref(this, t);
            }
            // If all the threads have died, stop early.
            if SparseArray::<*mut NFAThread>::size(runq) == 0 {
                if EXTRA_DEBUG {
                    f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"dead\n".as_ptr()));
                }
                break;
            }
            // Avoid invoking undefined behavior (arithmetic on a null pointer)
            // by simply not continuing the loop.
            // This complements the special case in NFA::step().
            if p.is_null() {
                Self::step(this, runq, nextq, -1, context, p);
                swap_ref::<*mut SparseArray<*mut NFAThread>>(&raw mut nextq, &raw mut runq);
                SparseArray::<*mut NFAThread>::clear(nextq);
                break;
            }
            p = p.add(1);
        }
        let mut i = SparseArray::<*mut NFAThread>::begin(runq);
        while i != SparseArray::<*mut NFAThread>::end(runq) {
            if !(*IndexValue::<*mut NFAThread>::value(i)).is_null() {
                Self::decref(this, *IndexValue::<*mut NFAThread>::value(i));
            }
            i = i.add(1);
        }
        if (*this).matched {
            for i in 0..nsubmatch {
                *submatch.offset(i as isize) = basic_string_view::<i8, CharTraitsI8>::with_s(
                    *(*this).match_.offset(2i32.wrapping_mul(i) as isize),
                    rt::ptr_diff(
                        *(*this).match_.offset(2i32.wrapping_mul(i).wrapping_add(1) as isize),
                        *(*this).match_.offset(2i32.wrapping_mul(i) as isize),
                    ) as usize,
                );
            }
            if EXTRA_DEBUG {
                f_print_f_format_spec_template::<655355, 655355, *const isize, isize, isize>(
                    *stderr.p(),
                    &FormatSpecTemplate_2::<655355, 655355>::new(c"match (%d,%d)\n".as_ptr()),
                    &rt::ptr_diff(*(*this).match_.add(0), (*this).btext),
                    &rt::ptr_diff(*(*this).match_.add(1), (*this).btext),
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
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
        context: basic_string_view<i8, CharTraitsI8>,
        mut anchor: ProgAnchor,
        kind: ProgMatchKind,
        mut match_: *mut basic_string_view<i8, CharTraitsI8>,
        mut nmatch: i32,
    ) -> bool {
        if EXTRA_DEBUG {
            {
                rt::temp!(t, basic_string<i8>);
                Self::dump(t.p(), this);
                t.live();
            }
        }
        rt::object!(nfa = NFA::construct(this));
        let mut sp = basic_string_view::<i8, CharTraitsI8>::new();
        if matches!(kind, ProgMatchKind::FullMatch) {
            anchor = ProgAnchor::Anchored;
            if nmatch == 0 {
                match_ = &raw mut sp;
                nmatch = 1;
            }
        }
        if !NFA::search(
            nfa,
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
    pub unsafe fn fanout(this: *mut Self, fanout: *mut SparseArray<i32>) {
        rt::scoped!(SparseSetT, reachable = SparseSetT::new(Self::size(this)));
        SparseArray::<i32>::clear(fanout);
        SparseArray::<i32>::set_new(fanout, Self::start(this), &0);
        let mut i = SparseArray::<i32>::begin(fanout);
        while i != SparseArray::<i32>::end(fanout) {
            let count = IndexValue::<i32>::value(i);
            SparseSetT::clear(&raw mut reachable);
            SparseSetT::insert(&raw mut reachable, (*i).index());
            let mut j = SparseSetT::begin(&raw mut reachable);
            while j != SparseSetT::end(&raw mut reachable) {
                let id = *j;
                let ip = Self::inst(this, id);
                match ProgInst::opcode(ip) {
                    InstOp::InstByteRange => {
                        if ProgInst::last(ip) == 0 {
                            SparseSetT::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                        *count = (*count).wrapping_add(1);
                        if !SparseArray::<i32>::has_index(fanout, ProgInst::out(ip)) {
                            SparseArray::<i32>::set_new(fanout, ProgInst::out(ip), &0);
                        }
                    }
                    InstOp::InstAltMatch => {
                        SparseSetT::insert(&raw mut reachable, id.wrapping_add(1));
                    }
                    InstOp::InstCapture | InstOp::InstEmptyWidth | InstOp::InstNop => {
                        if ProgInst::last(ip) == 0 {
                            SparseSetT::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                        SparseSetT::insert(&raw mut reachable, ProgInst::out(ip));
                    }
                    InstOp::InstMatch => {
                        if ProgInst::last(ip) == 0 {
                            SparseSetT::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                    }
                    InstOp::InstFail => {}
                    _ => {
                        rt::temp!(t, LogMessage);
                        construct_with_file_and_severity(
                            t.p(),
                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                            674,
                            LOG_DEBUG_FATAL,
                        );
                        rt::zeroed!(Voidify).and(LogMessage::shl_i8::<19>(
                            LogMessage::shl_v_inst_op(
                                LogMessage::shl_i8::<11>(
                                    LogMessage::internal_stream(t.live()),
                                    rt::literal(b"unhandled \0"),
                                ),
                                &ProgInst::opcode(ip),
                            ),
                            rt::literal(b" in Prog::Fanout()\0"),
                        ));
                    }
                }
                j = j.add(1);
            }
            i = i.add(1);
        }
    }
}

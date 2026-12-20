// Copyright 2006-2007 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/nfa.cc

use crate::imports::{ctor_i8_ptr_i32_LogSeverity, stderr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_655355;
use crate::test_::unittests::copies::lib::__utility::swap::swap_SparseArray_Thread_ptr_ptr;
use crate::test_::unittests::copies::lib::deque::{__deque_iterator_Thread_b3fa, deque_Thread, op_eq};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_524292_524292_655355_655355, FormatSpecTemplate_655355_524292,
    FormatSpecTemplate_655355_655355,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    FPrintF, FPrintF_i32, FPrintF_i32_string, FPrintF_isize_isize, FPrintF_string_view_f70d, StrFormat_isize,
    StrFormat_isize_isize,
};
use crate::third_party::re2::src::re2::pod_array::PODArray_AddState;
use crate::third_party::re2::src::re2::prog::{
    BeginPtr, EndPtr, Prog, Prog_Anchor, Prog_Inst, Prog_MatchKind, kInstAltMatch, kInstByteRange, kInstCapture,
    kInstEmptyWidth, kInstFail, kInstMatch, kInstNop,
};
use crate::third_party::re2::src::re2::sparse_array::{
    SparseArray_Thread_ptr, SparseArray_Thread_ptr_IndexValue, SparseArray_i32, SparseArray_i32_IndexValue,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

pub const ExtraDebug: bool = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFA {
    pub prog_: *mut Prog,
    pub start_: i32,
    pub ncapture_: i32,
    pub longest_: bool,
    pub endmatch_: bool,
    pub btext_: *const i8,
    pub etext_: *const i8,
    pub q0_: SparseArray_Thread_ptr,
    pub q1_: SparseArray_Thread_ptr,
    pub stack_: PODArray_AddState,
    pub arena_: deque_Thread,
    pub freelist_: *mut NFA_Thread,
    pub match_: *mut *const i8,
    pub matched_: bool,
}

impl rt::Destroy for NFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut NFA) { NFA::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFA_Thread {
    pub next: *mut NFA_Thread,
    pub capture: *mut *const i8,
}

impl NFA_Thread {
    #[inline(always)]
    pub unsafe fn ref_(&self) -> *mut i32 { &raw const *self as *mut i32 }
}

// State for explicit stack in AddToThreadq.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NFA_AddState {
    pub id: i32,
    pub t: *mut NFA_Thread,
}

impl NFA {
    #[inline]
    pub unsafe fn CopyCapture(this: *mut Self, dst: *mut *const i8, src: *mut *const i8) {
        rt::memmove(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            ((*this).ncapture_ as usize).wrapping_mul(size_of::<*const i8>()),
        );
    }

    pub unsafe fn ctor(this: *mut Self, prog: *mut Prog) {
        (*this).q0_ = SparseArray_Thread_ptr::new();
        (*this).q1_ = SparseArray_Thread_ptr::new();
        (*this).stack_ = PODArray_AddState::new();
        (*this).arena_ = deque_Thread::new();
        (*this).prog_ = prog;
        (*this).start_ = Prog::start((*this).prog_);
        (*this).ncapture_ = 0;
        (*this).longest_ = false;
        (*this).endmatch_ = false;
        (*this).btext_ = std::ptr::null::<i8>();
        (*this).etext_ = std::ptr::null::<i8>();
        SparseArray_Thread_ptr::resize(&raw mut (*this).q0_, Prog::size((*this).prog_));
        SparseArray_Thread_ptr::resize(&raw mut (*this).q1_, Prog::size((*this).prog_));
        // See NFA::AddToThreadq() for why this is so.
        let nstack: i32 = 2i32
            .wrapping_mul(Prog::inst_count((*this).prog_, kInstCapture))
            .wrapping_add(Prog::inst_count((*this).prog_, kInstEmptyWidth))
            .wrapping_add(Prog::inst_count((*this).prog_, kInstNop))
            .wrapping_add(1);
        PODArray_AddState::op_assign(&raw mut (*this).stack_, &mut rt::scoped(PODArray_AddState::new_i32(nstack)).0);
        (*this).freelist_ = std::ptr::null_mut::<NFA_Thread>();
        (*this).match_ = std::ptr::null_mut::<*const i8>();
        (*this).matched_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).match_.is_null() {
            rt::operator_delete((*this).match_ as *mut rt::c_void);
        }
        let mut begin_1 = deque_Thread::begin(&raw mut (*this).arena_);
        let end_1 = deque_Thread::end(&raw mut (*this).arena_);
        while !op_eq(begin_1, end_1) {
            let t: *const NFA_Thread = begin_1.op_deref();
            if !(*t).capture.is_null() {
                rt::operator_delete((*t).capture as *mut rt::c_void);
            }
            __deque_iterator_Thread_b3fa::op_inc(&raw mut begin_1);
        }
        deque_Thread::dtor(&raw mut (*this).arena_);
        PODArray_AddState::dtor(&raw mut (*this).stack_);
        SparseArray_Thread_ptr::dtor(&raw mut (*this).q1_);
        SparseArray_Thread_ptr::dtor(&raw mut (*this).q0_);
    }

    #[inline]
    pub unsafe fn AllocThread(this: *mut Self) -> *mut NFA_Thread {
        let mut t = (*this).freelist_;
        if !t.is_null() {
            (*this).freelist_ = (*t).next;
            *(*t).ref_() = 1;
            // We don't need to touch t->capture because
            // the caller will immediately overwrite it.
            return t;
        }
        deque_Thread::emplace_back(&raw mut (*this).arena_);
        t = deque_Thread::back(&raw mut (*this).arena_);
        *(*t).ref_() = 1;
        (*t).capture = rt::operator_new(rt::array_size::<*const i8>((*this).ncapture_ as usize, 0)) as *mut *const i8;
        t
    }

    #[inline]
    pub unsafe fn Incref(this: *mut Self, t: *mut NFA_Thread) -> *mut NFA_Thread {
        let p_1 = (*t).ref_();
        *p_1 = (*p_1).wrapping_add(1);
        t
    }

    #[inline]
    pub unsafe fn Decref(this: *mut Self, t: *mut NFA_Thread) {
        let p_1 = (*t).ref_();
        *p_1 = (*p_1).wrapping_sub(1);
        if *(*t).ref_() > 0 {
            return;
        }
        (*t).next = (*this).freelist_;
        (*this).freelist_ = t;
    }

    // Follows all empty arrows from id0 and enqueues all the states reached.
    // Enqueues only the ByteRange instructions that match byte c.
    // context is used (with p) for evaluating empty-width specials.
    // p is the current input position, and t0 is the current thread.
    pub unsafe fn AddToThreadq(
        this: *mut Self,
        q: *mut SparseArray_Thread_ptr,
        id0: i32,
        c: i32,
        context: string_view,
        p: *const i8,
        mut t0: *mut NFA_Thread,
    ) {
        let mut jump: i32 = 0;
        if id0 == 0 {
            return;
        }
        // Use stack_ to hold our stack of instructions yet to process.
        // It was preallocated as follows:
        //   two entries per Capture;
        //   one entry per EmptyWidth; and
        //   one entry per Nop.
        // This reflects the maximum number of stack pushes that each can
        // perform. (Each instruction can be processed at most once.)
        let stk: *mut NFA_AddState = (*this).stack_.data();
        let mut nstk: i32 = 0;
        *stk.offset(nstk as isize) = NFA_AddState { id: id0, t: std::ptr::null_mut::<NFA_Thread>() };
        nstk = nstk.wrapping_add(1);
        'outer: while nstk > 0 {
            nstk = nstk.wrapping_sub(1);
            let mut a = *stk.offset(nstk as isize);
            'Loop: loop {
                if !a.t.is_null() {
                    // t0 was a thread that we allocated and copied in order to
                    // record the capture, so we must now decref it.
                    Self::Decref(this, t0);
                    t0 = a.t;
                }
                let id = a.id;
                if id == 0 {
                    continue 'outer;
                }
                if SparseArray_Thread_ptr::has_index(q, id) {
                    if ExtraDebug {
                        {
                            rt::temp!(t_1, string);
                            FPrintF_i32_string(
                                *stderr.p(),
                                &FormatSpecTemplate_655355_524292::new(c"  [%d%s]\n".as_ptr()),
                                &raw const id,
                                {
                                    Self::FormatCapture(t_1.p(), this, (*t0).capture);
                                    t_1.live()
                                },
                            )
                        };
                    }
                    continue 'outer;
                }
                // Create entry in q no matter what.  We might fill it in below,
                // or we might not.  Even if not, it is necessary to have it,
                // so that we don't revisit id0 during the recursion.
                SparseArray_Thread_ptr::set_new(q, id, &std::ptr::null_mut::<NFA_Thread>());
                let tp = SparseArray_Thread_ptr::get_existing(q, id);
                let mut j: i32 = 0;
                let mut t = std::ptr::null_mut::<NFA_Thread>();
                let ip = Prog::inst((*this).prog_, id);
                'switch: {
                    jump = match Prog_Inst::opcode(ip) {
                        kInstFail => 2,
                        kInstAltMatch => 3,
                        kInstNop => 4,
                        kInstCapture => 5,
                        kInstByteRange => 6,
                        kInstMatch => 7,
                        kInstEmptyWidth => 8,
                        _ => 1,
                    };
                    'case: {
                        'Next: {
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
                                                        ctor_i8_ptr_i32_LogSeverity(
                                                            t_2.p(),
                                                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                                            243,
                                                            kLogDebugFatal,
                                                        );
                                                        rt::zeroed!(Voidify).op_land_LogMessage_ref(
                                                            LogMessage::op_shl_17(
                                                                LogMessage::op_shl_InstOp(
                                                                    LogMessage::op_shl_11(
                                                                        LogMessage::InternalStream(t_2.live()),
                                                                        c"unhandled ".as_ptr() as *const [i8; 11],
                                                                    ),
                                                                    &Prog_Inst::opcode(ip),
                                                                ),
                                                                c" in AddToThreadq".as_ptr() as *const [i8; 17],
                                                            ),
                                                        );
                                                    }
                                                    break 'switch;
                                                }
                                                break 'switch;
                                            }
                                            t = Self::Incref(this, t0);
                                            *tp = t;
                                            a = NFA_AddState {
                                                id: id.wrapping_add(1),
                                                t: std::ptr::null_mut::<NFA_Thread>(),
                                            };
                                            continue 'Loop;
                                        }
                                        if Prog_Inst::last(ip) == 0 {
                                            *stk.offset(nstk as isize) = NFA_AddState {
                                                id: id.wrapping_add(1),
                                                t: std::ptr::null_mut::<NFA_Thread>(),
                                            };
                                            nstk = nstk.wrapping_add(1);
                                        }
                                        // Continue on.
                                        a = NFA_AddState {
                                            id: Prog_Inst::out(ip),
                                            t: std::ptr::null_mut::<NFA_Thread>(),
                                        };
                                        continue 'Loop;
                                    }
                                    if Prog_Inst::last(ip) == 0 {
                                        *stk.offset(nstk as isize) = NFA_AddState {
                                            id: id.wrapping_add(1),
                                            t: std::ptr::null_mut::<NFA_Thread>(),
                                        };
                                        nstk = nstk.wrapping_add(1);
                                    }
                                    j = Prog_Inst::cap(ip);
                                    if j < (*this).ncapture_ {
                                        // Push a dummy whose only job is to restore t0
                                        // once we finish exploring this possibility.
                                        *stk.offset(nstk as isize) = NFA_AddState { id: 0, t: t0 };
                                        nstk = nstk.wrapping_add(1);
                                        // Record capture.
                                        t = Self::AllocThread(this);
                                        Self::CopyCapture(this, (*t).capture, (*t0).capture);
                                        *(*t).capture.offset(j as isize) = p;
                                        t0 = t;
                                    }
                                    a = NFA_AddState { id: Prog_Inst::out(ip), t: std::ptr::null_mut::<NFA_Thread>() };
                                    continue 'Loop;
                                }
                                if !Prog_Inst::Matches(ip, c) {
                                    break 'Next;
                                }
                                // Save state; will pick up at next byte.
                                t = Self::Incref(this, t0);
                                *tp = t;
                                if ExtraDebug {
                                    {
                                        rt::temp!(t_3, string);
                                        FPrintF_i32_string(
                                            *stderr.p(),
                                            &FormatSpecTemplate_655355_524292::new(c" + %d%s\n".as_ptr()),
                                            &raw const id,
                                            {
                                                Self::FormatCapture(t_3.p(), this, (*t0).capture);
                                                t_3.live()
                                            },
                                        )
                                    };
                                }
                                if Prog_Inst::hint(ip) == 0 {
                                    break 'switch;
                                }
                                a = NFA_AddState {
                                    id: id.wrapping_add(Prog_Inst::hint(ip)),
                                    t: std::ptr::null_mut::<NFA_Thread>(),
                                };
                                continue 'Loop;
                            }
                            t = Self::Incref(this, t0);
                            *tp = t;
                            if ExtraDebug {
                                {
                                    rt::temp!(t_4, string);
                                    FPrintF_i32_string(
                                        *stderr.p(),
                                        &FormatSpecTemplate_655355_524292::new(c" ! %d%s\n".as_ptr()),
                                        &raw const id,
                                        {
                                            Self::FormatCapture(t_4.p(), this, (*t0).capture);
                                            t_4.live()
                                        },
                                    )
                                };
                            }
                        }
                        if Prog_Inst::last(ip) != 0 {
                            break 'switch;
                        }
                        a = NFA_AddState { id: id.wrapping_add(1), t: std::ptr::null_mut::<NFA_Thread>() };
                        continue 'Loop;
                    }
                    if Prog_Inst::last(ip) == 0 {
                        *stk.offset(nstk as isize) =
                            NFA_AddState { id: id.wrapping_add(1), t: std::ptr::null_mut::<NFA_Thread>() };
                        nstk = nstk.wrapping_add(1);
                    }
                    // Continue on if we have all the right flag bits.
                    if (Prog_Inst::empty(ip) & !Prog::EmptyFlags(context, p)) != 0 {
                        break 'switch;
                    }
                    a = NFA_AddState { id: Prog_Inst::out(ip), t: std::ptr::null_mut::<NFA_Thread>() };
                    continue 'Loop;
                }
                break;
            }
        }
    }

    // Run runq on byte c, appending new states to nextq.
    // Updates matched_ and match_ as new, better matches are found.
    // context is used (with p) for evaluating empty-width specials.
    // p is the position of byte c in the input string for AddToThreadq;
    // p-1 will be used when processing Match instructions.
    // Frees all the threads on runq.
    // If there is a shortcut to the end, returns that shortcut.
    pub unsafe fn Step(
        this: *mut Self,
        runq: *mut SparseArray_Thread_ptr,
        nextq: *mut SparseArray_Thread_ptr,
        c: i32,
        context: string_view,
        p: *const i8,
    ) -> i32 {
        SparseArray_Thread_ptr::clear(nextq);
        let mut i = SparseArray_Thread_ptr::begin(runq);
        while i != SparseArray_Thread_ptr::end(runq) {
            'next: {
                let t = *SparseArray_Thread_ptr_IndexValue::value(i);
                if t.is_null() {
                    break 'next;
                }
                if (*this).longest_ {
                    // Can skip any threads started after our current best match.
                    if (*this).matched_ && *(*this).match_.add(0) < *(*t).capture.add(0) {
                        Self::Decref(this, t);
                        break 'next;
                    }
                }
                let id: i32 = (*i).index();
                let ip = Prog::inst((*this).prog_, id);
                match Prog_Inst::opcode(ip) {
                    kInstByteRange => {
                        Self::AddToThreadq(this, nextq, Prog_Inst::out(ip), c, context, p, t);
                    }
                    kInstAltMatch => 'switch: {
                        if i != SparseArray_Thread_ptr::begin(runq) {
                            break 'switch;
                        }
                        // The match is ours if we want it.
                        if Prog_Inst::greedy(ip, (*this).prog_) || (*this).longest_ {
                            Self::CopyCapture(this, (*this).match_, (*t).capture);
                            (*this).matched_ = true;
                            Self::Decref(this, t);
                            i = i.add(1);
                            while i != SparseArray_Thread_ptr::end(runq) {
                                if !(*SparseArray_Thread_ptr_IndexValue::value(i)).is_null() {
                                    Self::Decref(this, *SparseArray_Thread_ptr_IndexValue::value(i));
                                }
                                i = i.add(1);
                            }
                            SparseArray_Thread_ptr::clear(runq);
                            if Prog_Inst::greedy(ip, (*this).prog_) {
                                return Prog_Inst::out1(ip);
                            }
                            return Prog_Inst::out(ip);
                        }
                    }
                    kInstMatch => 'switch: {
                        // Avoid invoking undefined behavior (arithmetic on a null pointer)
                        // by storing p instead of p-1. (What would the latter even mean?!)
                        // This complements the special case in NFA::Search().
                        if p.is_null() {
                            Self::CopyCapture(this, (*this).match_, (*t).capture);
                            *(*this).match_.add(1) = p;
                            (*this).matched_ = true;
                            break 'switch;
                        }
                        if (*this).endmatch_ && p.sub(1) != (*this).etext_ {
                            break 'switch;
                        }
                        if (*this).longest_ {
                            // Leftmost-longest mode: save this match only if
                            // it is either farther to the left or at the same
                            // point but longer than an existing match.
                            if !(*this).matched_
                                || *(*t).capture.add(0) < *(*this).match_.add(0)
                                || (*(*t).capture.add(0) == *(*this).match_.add(0) && p.sub(1) > *(*this).match_.add(1))
                            {
                                Self::CopyCapture(this, (*this).match_, (*t).capture);
                                *(*this).match_.add(1) = p.sub(1);
                                (*this).matched_ = true;
                            }
                        } else {
                            // Leftmost-biased mode: this match is by definition
                            // better than what we've already found (see next line).
                            Self::CopyCapture(this, (*this).match_, (*t).capture);
                            *(*this).match_.add(1) = p.sub(1);
                            (*this).matched_ = true;
                            // Cut off the threads that can only find matches
                            // worse than the one we just found: don't run the
                            // rest of the current Threadq.
                            Self::Decref(this, t);
                            i = i.add(1);
                            while i != SparseArray_Thread_ptr::end(runq) {
                                if !(*SparseArray_Thread_ptr_IndexValue::value(i)).is_null() {
                                    Self::Decref(this, *SparseArray_Thread_ptr_IndexValue::value(i));
                                }
                                i = i.add(1);
                            }
                            SparseArray_Thread_ptr::clear(runq);
                            return 0;
                        }
                    }
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                            355,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_9(
                            LogMessage::op_shl_InstOp(
                                LogMessage::op_shl_11(
                                    LogMessage::InternalStream(t_1.live()),
                                    c"Unhandled ".as_ptr() as *const [i8; 11],
                                ),
                                &Prog_Inst::opcode(ip),
                            ),
                            c" in step".as_ptr() as *const [i8; 9],
                        ));
                    }
                }
                Self::Decref(this, t);
            }
            i = i.add(1);
        }
        SparseArray_Thread_ptr::clear(runq);
        0
    }

    pub unsafe fn FormatCapture(ret: *mut string, this: *mut Self, capture: *mut *const i8) {
        string::ctor(ret);
        let _s = rt::guard(ret);
        let mut i: i32 = 0;
        while i < (*this).ncapture_ {
            if (*capture.offset(i as isize)).is_null() {
                string::op_add_assign_i8_ptr(ret, c"(?,?)".as_ptr());
            } else if (*capture.offset(i.wrapping_add(1) as isize)).is_null() {
                {
                    let mut t_2 = rt::room!(FormatSpecTemplate_655355);
                    let mut t_3 = rt::room!(isize);
                    rt::temp!(t_1, string);
                    StrFormat_isize(
                        t_1.p(),
                        {
                            t_2 = FormatSpecTemplate_655355::new(c"(%d,?)".as_ptr());
                            &raw const t_2
                        },
                        {
                            t_3 = rt::ptr_diff(*capture.offset(i as isize), (*this).btext_);
                            &raw const t_3
                        },
                    );
                    string::op_add_assign_string_ref(ret, t_1.live())
                };
            } else {
                {
                    let mut t_5 = rt::room!(FormatSpecTemplate_655355_655355);
                    let mut t_6 = rt::room!(isize);
                    let mut t_7 = rt::room!(isize);
                    rt::temp!(t_4, string);
                    StrFormat_isize_isize(
                        t_4.p(),
                        {
                            t_5 = FormatSpecTemplate_655355_655355::new(c"(%d,%d)".as_ptr());
                            &raw const t_5
                        },
                        {
                            t_6 = rt::ptr_diff(*capture.offset(i as isize), (*this).btext_);
                            &raw const t_6
                        },
                        {
                            t_7 = rt::ptr_diff(*capture.offset(i.wrapping_add(1) as isize), (*this).btext_);
                            &raw const t_7
                        },
                    );
                    string::op_add_assign_string_ref(ret, t_4.live())
                };
            }
            i = i.wrapping_add(2);
        }
        _s.forget();
    }

    pub unsafe fn Search(
        this: *mut Self,
        text: string_view,
        mut context: string_view,
        mut anchored: bool,
        mut longest: bool,
        submatch: *mut string_view,
        nsubmatch: i32,
    ) -> bool {
        if (*this).start_ == 0 {
            return false;
        }
        if context.__Cr_data_const_6cc5d().is_null() {
            context = text;
        }
        // Sanity check: make sure that text lies within context.
        if BeginPtr(text) < BeginPtr(context) || EndPtr(text) > EndPtr(context) {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    460,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_30(
                    LogMessage::InternalStream(t_1.live()),
                    c"context does not contain text".as_ptr() as *const [i8; 30],
                ));
            }
            return false;
        }
        if Prog::anchor_start((*this).prog_) && BeginPtr(context) != BeginPtr(text) {
            return false;
        }
        if Prog::anchor_end((*this).prog_) && EndPtr(context) != EndPtr(text) {
            return false;
        }
        anchored |= Prog::anchor_start((*this).prog_);
        if Prog::anchor_end((*this).prog_) {
            longest = true;
            (*this).endmatch_ = true;
        }
        if nsubmatch < 0 {
            {
                rt::temp!(t_2, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_2.p(),
                    c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                    475,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i32(
                    LogMessage::op_shl_21(
                        LogMessage::InternalStream(t_2.live()),
                        c"Bad args: nsubmatch=".as_ptr() as *const [i8; 21],
                    ),
                    nsubmatch,
                ));
            }
            return false;
        }
        // Save search parameters.
        (*this).ncapture_ = 2i32.wrapping_mul(nsubmatch);
        (*this).longest_ = longest;
        if nsubmatch == 0 {
            // We need to maintain match[0], both to distinguish the
            // longest match (if longest is true) and also to tell
            // whether we've seen any matches at all.
            (*this).ncapture_ = 2;
        }
        (*this).match_ = rt::operator_new(rt::array_size::<*const i8>((*this).ncapture_ as usize, 0)) as *mut *const i8;
        rt::memset(
            (*this).match_ as *mut rt::c_void,
            0i32,
            ((*this).ncapture_ as usize).wrapping_mul(size_of::<*const i8>()),
        );
        (*this).matched_ = false;
        // For debugging prints.
        (*this).btext_ = context.__Cr_data_const_6cc5d();
        // For convenience.
        (*this).etext_ = text.__Cr_data_const_6cc5d().add(text.__Cr_size_const_ed89c());
        if ExtraDebug {
            FPrintF_string_view_f70d(
                *stderr.p(),
                &FormatSpecTemplate_524292_524292_655355_655355::new(
                    c"NFA::Search %s (context: %s) anchored=%d longest=%d\n".as_ptr(),
                ),
                &raw const text,
                &raw const context,
                &raw const anchored,
                &raw const longest,
            );
        }
        // Set up search.
        let mut runq: *mut SparseArray_Thread_ptr = &raw mut (*this).q0_;
        let mut nextq: *mut SparseArray_Thread_ptr = &raw mut (*this).q1_;
        SparseArray_Thread_ptr::clear(runq);
        SparseArray_Thread_ptr::clear(nextq);
        // Loop over the text, stepping the machine.
        let mut p: *const i8 = text.__Cr_data_const_6cc5d();
        loop {
            if ExtraDebug {
                let mut c: i32 = 0;
                if p == (*this).btext_ {
                    c = b'^' as i32;
                } else if p > (*this).etext_ {
                    c = b'$' as i32;
                } else if p < (*this).etext_ {
                    c = *p.add(0) as i32 & 0xFF;
                }
                FPrintF_i32(*stderr.p(), &FormatSpecTemplate_655355::new(c"%c:".as_ptr()), &raw const c);
                let mut i = SparseArray_Thread_ptr::begin(runq);
                while i != SparseArray_Thread_ptr::end(runq) {
                    'next: {
                        let t = *SparseArray_Thread_ptr_IndexValue::value(i);
                        if t.is_null() {
                            break 'next;
                        }
                        {
                            rt::temp!(t_4, string);
                            FPrintF_i32_string(
                                *stderr.p(),
                                &FormatSpecTemplate_655355_524292::new(c" %d%s".as_ptr()),
                                &(*i).index(),
                                {
                                    Self::FormatCapture(t_4.p(), this, (*t).capture);
                                    t_4.live()
                                },
                            )
                        };
                    }
                    i = i.add(1);
                }
                FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"\n".as_ptr()));
            }
            // This is a no-op the first time around the loop because runq is empty.
            let mut id = Self::Step(
                this,
                runq,
                nextq,
                if p < (*this).etext_ { *p.add(0) as i32 & 0xFF } else { -1 },
                context,
                p,
            );
            swap_SparseArray_Thread_ptr_ptr(&raw mut nextq, &raw mut runq);
            SparseArray_Thread_ptr::clear(nextq);
            if id != 0 {
                // We're done: full match ahead.
                p = (*this).etext_;
                loop {
                    let ip = Prog::inst((*this).prog_, id);
                    match Prog_Inst::opcode(ip) {
                        kInstCapture => {
                            if Prog_Inst::cap(ip) < (*this).ncapture_ {
                                *(*this).match_.offset(Prog_Inst::cap(ip) as isize) = p;
                            }
                            id = Prog_Inst::out(ip);
                            continue;
                        }
                        kInstNop => {
                            id = Prog_Inst::out(ip);
                            continue;
                        }
                        kInstMatch => {
                            *(*this).match_.add(1) = p;
                            (*this).matched_ = true;
                        }
                        _ => {
                            rt::temp!(t_5, LogMessage);
                            ctor_i8_ptr_i32_LogSeverity(
                                t_5.p(),
                                c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                                543,
                                kLogDebugFatal,
                            );
                            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_InstOp(
                                LogMessage::op_shl_37(
                                    LogMessage::InternalStream(t_5.live()),
                                    c"Unexpected opcode in short circuit: ".as_ptr() as *const [i8; 37],
                                ),
                                &Prog_Inst::opcode(ip),
                            ));
                        }
                    }
                    break;
                }
                break;
            }
            if p > (*this).etext_ {
                break;
            }
            // Start a new thread if there have not been any matches.
            // (No point in starting a new thread if there have been
            // matches, since it would be to the right of the match
            // we already found.)
            if !(*this).matched_ && (!anchored || p == text.__Cr_data_const_6cc5d()) {
                // Try to use prefix accel (e.g. memchr) to skip ahead.
                // The search must be unanchored and there must be zero
                // possible matches already.
                if !anchored
                    && SparseArray_Thread_ptr::size(runq) == 0
                    && p < (*this).etext_
                    && Prog::can_prefix_accel((*this).prog_)
                {
                    p = Prog::PrefixAccel(
                        (*this).prog_,
                        p as *const rt::c_void,
                        rt::ptr_diff((*this).etext_, p) as usize,
                    ) as *const i8;
                    if p.is_null() {
                        p = (*this).etext_;
                    }
                }
                let t = Self::AllocThread(this);
                Self::CopyCapture(this, (*t).capture, (*this).match_);
                *(*t).capture.add(0) = p;
                Self::AddToThreadq(
                    this,
                    runq,
                    (*this).start_,
                    if p < (*this).etext_ { *p.add(0) as i32 & 0xFF } else { -1 },
                    context,
                    p,
                    t,
                );
                Self::Decref(this, t);
            }
            // If all the threads have died, stop early.
            if SparseArray_Thread_ptr::size(runq) == 0 {
                if ExtraDebug {
                    FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"dead\n".as_ptr()));
                }
                break;
            }
            // Avoid invoking undefined behavior (arithmetic on a null pointer)
            // by simply not continuing the loop.
            // This complements the special case in NFA::Step().
            if p.is_null() {
                Self::Step(this, runq, nextq, -1, context, p);
                swap_SparseArray_Thread_ptr_ptr(&raw mut nextq, &raw mut runq);
                SparseArray_Thread_ptr::clear(nextq);
                break;
            }
            p = p.add(1);
        }
        let mut i = SparseArray_Thread_ptr::begin(runq);
        while i != SparseArray_Thread_ptr::end(runq) {
            if !(*SparseArray_Thread_ptr_IndexValue::value(i)).is_null() {
                Self::Decref(this, *SparseArray_Thread_ptr_IndexValue::value(i));
            }
            i = i.add(1);
        }
        if (*this).matched_ {
            for i in 0..nsubmatch {
                *submatch.offset(i as isize) = string_view::new_i8_ptr_usize(
                    *(*this).match_.offset(2i32.wrapping_mul(i) as isize),
                    rt::ptr_diff(
                        *(*this).match_.offset(2i32.wrapping_mul(i).wrapping_add(1) as isize),
                        *(*this).match_.offset(2i32.wrapping_mul(i) as isize),
                    ) as usize,
                );
            }
            if ExtraDebug {
                FPrintF_isize_isize(
                    *stderr.p(),
                    &FormatSpecTemplate_655355_655355::new(c"match (%d,%d)\n".as_ptr()),
                    &rt::ptr_diff(*(*this).match_.add(0), (*this).btext_),
                    &rt::ptr_diff(*(*this).match_.add(1), (*this).btext_),
                );
            }
            return true;
        }
        false
    }
}

impl Prog {
    pub unsafe fn SearchNFA(
        this: *mut Self,
        text: string_view,
        context: string_view,
        mut anchor: Prog_Anchor,
        kind: Prog_MatchKind,
        mut match_: *mut string_view,
        mut nmatch: i32,
    ) -> bool {
        if ExtraDebug {
            {
                rt::temp!(t_1, string);
                Self::Dump(t_1.p(), this);
                t_1.live()
            };
        }
        rt::large!(nfa, NFA);
        NFA::ctor(nfa, this);
        let _nfa = rt::guard(nfa);
        let mut sp = string_view::__Cr_new_41bb1();
        if kind as i32 == Self::kFullMatch as i32 {
            anchor = Self::kAnchored;
            if nmatch == 0 {
                match_ = &raw mut sp;
                nmatch = 1;
            }
        }
        if !NFA::Search(
            nfa,
            text,
            context,
            anchor as i32 == Self::kAnchored as i32,
            kind as i32 != Self::kFirstMatch as i32,
            match_,
            nmatch,
        ) {
            return false;
        }
        if kind as i32 == Self::kFullMatch as i32 && EndPtr(*match_.add(0)) != EndPtr(text) {
            return false;
        }
        true
    }

    // For each instruction i in the program reachable from the start, compute the
    // number of instructions reachable from i by following only empty transitions
    // and record that count as fanout[i].
    //
    // fanout holds the results and is also the work queue for the outer iteration.
    // reachable holds the reached nodes for the inner iteration.
    pub unsafe fn Fanout(this: *mut Self, fanout: *mut SparseArray_i32) {
        let mut reachable = SparseSet::new(Self::size(this));
        let _reachable = rt::guard(&raw mut reachable);
        SparseArray_i32::clear(fanout);
        SparseArray_i32::set_new(fanout, Self::start(this), &0);
        let mut i = SparseArray_i32::begin(fanout);
        while i != SparseArray_i32::end(fanout) {
            let count = SparseArray_i32_IndexValue::value(i);
            SparseSet::clear(&raw mut reachable);
            SparseSet::insert(&raw mut reachable, (*i).index());
            let mut j = SparseSet::begin(&raw mut reachable);
            while j != SparseSet::end(&raw mut reachable) {
                let id = *j;
                let ip = Self::inst(this, id);
                match Prog_Inst::opcode(ip) {
                    kInstByteRange => {
                        if Prog_Inst::last(ip) == 0 {
                            SparseSet::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                        *count = (*count).wrapping_add(1);
                        if !SparseArray_i32::has_index(fanout, Prog_Inst::out(ip)) {
                            SparseArray_i32::set_new(fanout, Prog_Inst::out(ip), &0);
                        }
                    }
                    kInstAltMatch => {
                        SparseSet::insert(&raw mut reachable, id.wrapping_add(1));
                    }
                    kInstCapture | kInstEmptyWidth | kInstNop => {
                        if Prog_Inst::last(ip) == 0 {
                            SparseSet::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                        SparseSet::insert(&raw mut reachable, Prog_Inst::out(ip));
                    }
                    kInstMatch => {
                        if Prog_Inst::last(ip) == 0 {
                            SparseSet::insert(&raw mut reachable, id.wrapping_add(1));
                        }
                    }
                    kInstFail => {}
                    _ => {
                        rt::temp!(t_1, LogMessage);
                        ctor_i8_ptr_i32_LogSeverity(
                            t_1.p(),
                            c"../../third_party/re2/src/re2/nfa.cc".as_ptr(),
                            674,
                            kLogDebugFatal,
                        );
                        rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_19(
                            LogMessage::op_shl_InstOp(
                                LogMessage::op_shl_11(
                                    LogMessage::InternalStream(t_1.live()),
                                    c"unhandled ".as_ptr() as *const [i8; 11],
                                ),
                                &Prog_Inst::opcode(ip),
                            ),
                            c" in Prog::Fanout()".as_ptr() as *const [i8; 19],
                        ));
                    }
                }
                j = j.add(1);
            }
            i = i.add(1);
        }
    }
}

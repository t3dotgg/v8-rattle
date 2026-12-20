// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/onepass.cc

use crate::imports::{ctor_i8_ptr_i32_ErrorTag, ctor_i8_ptr_i32_LogSeverity, op_shl};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::map::map_i32_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::base::log_severity::kLogDebugFatal;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_655355_655355_655355, FormatSpecTemplate_655355_655355_655355_655355,
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_9b98b,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StrFormat_i32, StrFormat_i32_i32, StrFormat_i32_i32_u32, StrFormat_i32_u32_u32_i32,
};
use crate::third_party::abseil_cpp::absl::container::fixed_array::FixedArray;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_u8_2048;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    BeginPtr, EndPtr, Prog, Prog_Anchor, Prog_Inst, Prog_MatchKind, kEmptyAllFlags, kEmptyNonWordBoundary,
    kEmptyWordBoundary, kInstAltMatch, kInstByteRange, kInstCapture, kInstEmptyWidth, kInstFail, kInstMatch, kInstNop,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;

// Tested by search_test.cc.
//
// Prog::SearchOnePass is an efficient implementation of
// regular expression search with submatch tracking for
// what I call "one-pass regular expressions".  (An alternate
// name might be "backtracking-free regular expressions".)
//
// One-pass regular expressions have the property that
// at each input byte during an anchored match, there may be
// multiple alternatives but only one can proceed for any
// given input byte.
//
// For example, the regexp /x*yx*/ is one-pass: you read
// x's until a y, then you read the y, then you keep reading x's.
// At no point do you have to guess what to do or back up
// and try a different guess.
//
// On the other hand, /x*x/ is not one-pass: when you're
// looking at an input "x", it's not clear whether you should
// use it to extend the x* or as the final x.
//
// More examples: /([^ ]*) (.*)/ is one-pass; /(.*) (.*)/ is not.
// /(\d+)-(\d+)/ is one-pass; /(\d+).(\d+)/ is not.
//
// A simple intuition for identifying one-pass regular expressions
// is that it's always immediately obvious when a repetition ends.
// It must also be immediately obvious which branch of an | to take:
//
// /x(y|z)/ is one-pass, but /(xy|xz)/ is not.
//
// The NFA-based search in nfa.cc does some bookkeeping to
// avoid the need for backtracking and its associated exponential blowup.
// But if we have a one-pass regular expression, there is no
// possibility of backtracking, so there is no need for the
// extra bookkeeping.  Hence, this code.
//
// On a one-pass regular expression, the NFA code in nfa.cc
// runs at about 1/20 of the backtracking-based PCRE speed.
// In contrast, the code in this file runs at about the same
// speed as PCRE.
//
// One-pass regular expressions get used a lot when RE is
// used for parsing simple strings, so it pays off to
// notice them and handle them efficiently.
//
// See also Anne Brüggemann-Klein and Derick Wood,
// "One-unambiguous regular languages", Information and Computation 142(2).

// Silence "zero-sized array in struct/union" warning for OneState::action.

pub const ExtraDebug: bool = false;

// The key insight behind this implementation is that the
// non-determinism in an NFA for a one-pass regular expression
// is contained.  To explain what that means, first a
// refresher about what regular expression programs look like
// and how the usual NFA execution runs.
//
// In a regular expression program, only the kInstByteRange
// instruction processes an input byte c and moves on to the
// next byte in the string (it does so if c is in the given range).
// The kInstByteRange instructions correspond to literal characters
// and character classes in the regular expression.
//
// The kInstAlt instructions are used as wiring to connect the
// kInstByteRange instructions together in interesting ways when
// implementing | + and *.
// The kInstAlt instruction forks execution, like a goto that
// jumps to ip->out() and ip->out1() in parallel.  Each of the
// resulting computation paths is called a thread.
//
// The other instructions -- kInstEmptyWidth, kInstMatch, kInstCapture --
// are interesting in their own right but like kInstAlt they don't
// advance the input pointer.  Only kInstByteRange does.
//
// The automaton execution in nfa.cc runs all the possible
// threads of execution in lock-step over the input.  To process
// a particular byte, each thread gets run until it either dies
// or finds a kInstByteRange instruction matching the byte.
// If the latter happens, the thread stops just past the
// kInstByteRange instruction (at ip->out()) and waits for
// the other threads to finish processing the input byte.
// Then, once all the threads have processed that input byte,
// the whole process repeats.  The kInstAlt state instruction
// might create new threads during input processing, but no
// matter what, all the threads stop after a kInstByteRange
// and wait for the other threads to "catch up".
// Running in lock step like this ensures that the NFA reads
// the input string only once.
//
// Each thread maintains its own set of capture registers
// (the string positions at which it executed the kInstCapture
// instructions corresponding to capturing parentheses in the
// regular expression).  Repeated copying of the capture registers
// is the main performance bottleneck in the NFA implementation.
//
// A regular expression program is "one-pass" if, no matter what
// the input string, there is only one thread that makes it
// past a kInstByteRange instruction at each input byte.  This means
// that there is in some sense only one active thread throughout
// the execution.  Other threads might be created during the
// processing of an input byte, but they are ephemeral: only one
// thread is left to start processing the next input byte.
// This is what I meant above when I said the non-determinism
// was "contained".
//
// To execute a one-pass regular expression program, we can build
// a DFA (no non-determinism) that has at most as many states as
// the NFA (compare this to the possibly exponential number of states
// in the general case).  Each state records, for each possible
// input byte, the next state along with the conditions required
// before entering that state -- empty-width flags that must be true
// and capture operations that must be performed.  It also records
// whether a set of conditions required to finish a match at that
// point in the input rather than process the next byte.

/// A state in the one-pass NFA - just an array of actions indexed
/// by the bytemap_[] of the next input byte.  (The bytemap
/// maps next input bytes into equivalence classes, to reduce
/// the memory footprint.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneState {
    /// conditions to match right now.
    pub matchcond: u32,
    pub action: [u32; 0],
}

// The uint32_t conditions in the action are a combination of
// condition and capture bits and the next state.  The bottom 16 bits
// are the condition and capture bits, and the top 16 are the index of
// the next state.
//
// Bits 0-5 are the empty-width flags from prog.h.
// Bit 6 is kMatchWins, which means the match takes
// priority over moving to next in a first-match search.
// The remaining bits mark capture registers that should
// be set to the current input position.  The capture bits
// start at index 2, since the search loop can take care of
// cap[0], cap[1] (the overall match position).
// That means we can handle up to 5 capturing parens: $1 through $4, plus $0.
// No input position can satisfy both kEmptyWordBoundary
// and kEmptyNonWordBoundary, so we can use that as a sentinel
// instead of needing an extra bit.

/// number of bits below index
pub const kIndexShift: i32 = 16;

/// number of empty flags in prog.h
pub const kEmptyShift: i32 = 6;

pub const kRealCapShift: i32 = kEmptyShift + 1;

pub const kRealMaxCap: i32 = (kIndexShift - kRealCapShift) / 2 * 2;

/// Parameters used to skip over cap[0], cap[1].
pub const kCapShift: i32 = kRealCapShift - 2;

pub const kMaxCap: i32 = kRealMaxCap + 2;

pub const kMatchWins: u32 = (1i32 << kEmptyShift) as u32;

pub const kCapMask: u32 = (((1i32 << kRealMaxCap) - 1) << kRealCapShift) as u32;

pub const kImpossible: u32 = kEmptyWordBoundary | kEmptyNonWordBoundary;

/// Check, at compile time, that prog.h agrees with math above.
/// This function is never called.
pub unsafe fn OnePass_Checks() {
    const { assert!((1 << kEmptyShift) - 1 == kEmptyAllFlags as i32, "kEmptyShift disagrees with kEmptyAllFlags") };
    // kMaxCap counts pointers, kMaxOnePassCapture counts pairs.
    const { assert!(kMaxCap == Prog::kMaxOnePassCapture * 2, "kMaxCap disagrees with kMaxOnePassCapture") };
}

pub unsafe fn Satisfy(cond: u32, context: basic_string_view<i8, char_traits_i8>, p: *const i8) -> bool {
    let satisfied = Prog::EmptyFlags(context, p);
    if (cond & kEmptyAllFlags & !satisfied) != 0 {
        return false;
    }
    true
}

/// Apply the capture bits in cond, saving p to the appropriate
/// locations in cap[].
pub unsafe fn ApplyCaptures(cond: u32, p: *const i8, cap: *mut *const i8, ncap: i32) {
    for i in 2..ncap {
        if (cond & (1i32 << kCapShift).wrapping_shl(i as u32) as u32) != 0 {
            *cap.offset(i as isize) = p;
        }
    }
}

/// Computes the OneState* for the given nodeindex.
#[inline]
pub unsafe fn IndexToNode(nodes: *mut u8, statesize: i32, nodeindex: i32) -> *mut OneState {
    nodes.offset(statesize.wrapping_mul(nodeindex) as isize) as *mut OneState
}

impl Prog {
    pub unsafe fn SearchOnePass(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
        mut context: basic_string_view<i8, char_traits_i8>,
        anchor: Prog_Anchor,
        mut kind: Prog_MatchKind,
        match_: *mut basic_string_view<i8, char_traits_i8>,
        nmatch: i32,
    ) -> bool {
        if anchor != Self::kAnchored && kind != Self::kFullMatch {
            {
                rt::temp!(t_1, LogMessage);
                ctor_i8_ptr_i32_LogSeverity(
                    t_1.p(),
                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                    220,
                    kLogDebugFatal,
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<49>(
                    LogMessage::InternalStream(t_1.live()),
                    c"Cannot use SearchOnePass for unanchored matches.".as_ptr() as *const [i8; 49],
                ));
            }
            return false;
        }
        // Make sure we have at least cap[1],
        // because we use it to tell if we matched.
        let mut ncap: i32 = 2i32.wrapping_mul(nmatch);
        if ncap < 2 {
            ncap = 2;
        }
        rt::local!(cap, [*const i8; kMaxCap as usize]);
        for i in 0..ncap {
            *(cap as *mut *const i8).offset(i as isize) = std::ptr::null::<i8>();
        }
        rt::local!(matchcap, [*const i8; kMaxCap as usize]);
        for i in 0..ncap {
            *(matchcap as *mut *const i8).offset(i as isize) = std::ptr::null::<i8>();
        }
        if context.data().is_null() {
            context = text;
        }
        if Self::anchor_start(this) && BeginPtr(context) != BeginPtr(text) {
            return false;
        }
        if Self::anchor_end(this) && EndPtr(context) != EndPtr(text) {
            return false;
        }
        if Self::anchor_end(this) {
            kind = Self::kFullMatch;
        }
        let nodes = (*this).onepass_nodes_.data();
        let statesize = size_of::<OneState>()
            .wrapping_add((Self::bytemap_range(this) as usize).wrapping_mul(size_of::<u32>()))
            as i32;
        // start() is always mapped to the zeroth OneState.
        let mut state = IndexToNode(nodes, statesize, 0);
        let bytemap = &raw mut (*this).bytemap_ as *mut u8;
        let bp = text.data();
        let ep = text.data().add(text.size());
        let mut p = std::ptr::null::<i8>();
        let mut matched = false;
        (*matchcap)[0] = bp;
        (*cap)[0] = bp;
        let mut nextmatchcond = (*state).matchcond;
        'done: {
            p = bp;
            while p < ep {
                let c = *bytemap.offset((*p as i32 & 0xFF) as isize) as i32;
                let matchcond = nextmatchcond;
                let cond = *(&raw mut (*state).action as *mut u32).offset(c as isize);
                // Determine whether we can reach act->next.
                // If so, advance state and nextmatchcond.
                if (cond & kEmptyAllFlags) == 0 || Satisfy(cond, context, p) {
                    let nextindex = cond.wrapping_shr(kIndexShift as u32);
                    state = IndexToNode(nodes, statesize, nextindex as i32);
                    nextmatchcond = (*state).matchcond;
                } else {
                    state = std::ptr::null_mut::<OneState>();
                    nextmatchcond = kImpossible;
                }
                'skipmatch: {
                    // This code section is carefully tuned.
                    // The goto sequence is about 10% faster than the
                    // obvious rewrite as a large if statement in the
                    // ASCIIMatchRE2 and DotMatchRE2 benchmarks.

                    // Saving the match capture registers is expensive.
                    // Is this intermediate match worth thinking about?

                    // Not if we want a full match.
                    if kind == Self::kFullMatch {
                        break 'skipmatch;
                    }
                    // Not if it's impossible.
                    if matchcond == kImpossible {
                        break 'skipmatch;
                    }
                    // Not if the possible match is beaten by the certain
                    // match at the next byte.  When this test is useless
                    // (e.g., HTTPPartialMatchRE2) it slows the loop by
                    // about 10%, but when it avoids work (e.g., DotMatchRE2),
                    // it cuts the loop execution by about 45%.
                    if (cond & kMatchWins) == 0 && (nextmatchcond & kEmptyAllFlags) == 0 {
                        break 'skipmatch;
                    }
                    // Finally, the match conditions must be satisfied.
                    if (matchcond & kEmptyAllFlags) == 0 || Satisfy(matchcond, context, p) {
                        for i in 2..2i32.wrapping_mul(nmatch) {
                            *(matchcap as *mut *const i8).offset(i as isize) =
                                *(cap as *mut *const i8).offset(i as isize);
                        }
                        if nmatch > 1 && (matchcond & kCapMask) != 0 {
                            ApplyCaptures(matchcond, p, matchcap as *mut *const i8, ncap);
                        }
                        (*matchcap)[1] = p;
                        matched = true;
                        // If we're in longest match mode, we have to keep
                        // going and see if we find a longer match.
                        // In first match mode, we can stop if the match
                        // takes priority over the next state for this input byte.
                        // That bit is per-input byte and thus in cond, not matchcond.
                        if kind == Self::kFirstMatch && (cond & kMatchWins) != 0 {
                            break 'done;
                        }
                    }
                }
                if state.is_null() {
                    break 'done;
                }
                if (cond & kCapMask) != 0 && nmatch > 1 {
                    ApplyCaptures(cond, p, cap as *mut *const i8, ncap);
                }
                p = p.add(1);
            }
            // Look for match at end of input.
            let matchcond = (*state).matchcond;
            if matchcond != kImpossible && ((matchcond & kEmptyAllFlags) == 0 || Satisfy(matchcond, context, p)) {
                if nmatch > 1 && (matchcond & kCapMask) != 0 {
                    ApplyCaptures(matchcond, p, cap as *mut *const i8, ncap);
                }
                for i in 2..ncap {
                    *(matchcap as *mut *const i8).offset(i as isize) = *(cap as *mut *const i8).offset(i as isize);
                }
                (*matchcap)[1] = p;
                matched = true;
            }
        }
        if !matched {
            return false;
        }
        for i in 0..nmatch {
            *match_.offset(i as isize) = basic_string_view::<i8, char_traits_i8>::new_T(
                *(matchcap as *mut *const i8).offset(2i32.wrapping_mul(i) as isize),
                rt::ptr_diff(
                    *(matchcap as *mut *const i8).offset(2i32.wrapping_mul(i).wrapping_add(1) as isize),
                    *(matchcap as *mut *const i8).offset(2i32.wrapping_mul(i) as isize),
                ) as usize,
            );
        }
        true
    }
}

pub unsafe fn AddQ(q: *mut SparseSet, id: i32) -> bool {
    if id == 0 {
        return true;
    }
    if SparseSet::contains(q, id) {
        return false;
    }
    SparseSet::insert(q, id);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstCond {
    pub id: i32,
    pub cond: u32,
}

impl Prog {
    /// One-pass NFA: only correct if IsOnePass() is true,
    /// but much faster than NFA (competitive with PCRE)
    /// for those expressions.
    /// Returns whether this is a one-pass program; that is,
    /// returns whether it is safe to use SearchOnePass on this program.
    /// These conditions must be true for any instruction ip:
    ///
    ///   (1) for any other Inst nip, there is at most one input-free
    ///       path from ip to nip.
    ///   (2) there is at most one kInstByte instruction reachable from
    ///       ip that matches any particular byte c.
    ///   (3) there is at most one input-free path from ip to a kInstMatch
    ///       instruction.
    ///
    /// This is actually just a conservative approximation: it might
    /// return false when the answer is true, when kInstEmptyWidth
    /// instructions are involved.
    /// Constructs and saves corresponding one-pass NFA on success.
    pub unsafe fn IsOnePass(this: *mut Self) -> bool {
        if (*this).did_onepass_ {
            return !(*this).onepass_nodes_.data().is_null();
        }
        (*this).did_onepass_ = true;
        // no match
        if Self::start(this) == 0 {
            return false;
        }
        // Steal memory for the one-pass NFA from the overall DFA budget.
        // Willing to use at most 1/4 of the DFA budget (heuristic).
        // Limit max node count to 65000 as a conservative estimate to
        // avoid overflowing 16-bit node index in encoding.
        let maxnodes: i32 = 2i32.wrapping_add(Self::inst_count(this, kInstByteRange));
        let statesize = size_of::<OneState>()
            .wrapping_add((Self::bytemap_range(this) as usize).wrapping_mul(size_of::<u32>()))
            as i32;
        if maxnodes >= 65000 || rt::div((*this).dfa_mem_ / 4, statesize as isize) < maxnodes as isize {
            return false;
        }
        // Flood the graph starting at the start state, and check
        // that in each reachable state, each possible byte leads
        // to a unique next state.
        let stacksize = Self::inst_count(this, kInstCapture)
            .wrapping_add(Self::inst_count(this, kInstEmptyWidth))
            .wrapping_add(Self::inst_count(this, kInstNop))
            .wrapping_add(1); // + 1 for start inst
        rt::local!(stack_storage, FixedArray<InstCond, 64>);
        <FixedArray<InstCond, 64>>::ctor(stack_storage, stacksize as usize, rt::zeroed!(allocator<InstCond>));
        let _stack_storage = rt::guard(stack_storage);
        let stack = <FixedArray<InstCond, 64>>::data(stack_storage);
        let size = Self::size(this);
        rt::local!(nodebyid_storage, FixedArray<i32>);
        <FixedArray<i32>>::ctor_i32_ref(nodebyid_storage, size as usize, &-1, rt::zeroed!(allocator<i32>));
        let _nodebyid_storage = rt::guard(nodebyid_storage); // indexed by ip
        let nodebyid = <FixedArray<i32>>::data(nodebyid_storage);
        // Originally, nodes was a uint8_t[maxnodes*statesize], but that was
        // unnecessarily optimistic: why allocate a large amount of memory
        // upfront for a large program when it is unlikely to be one-pass?
        rt::local!(nodes, InlinedVector_u8_2048);
        InlinedVector_u8_2048::ctor(nodes);
        let _nodes = rt::guard(nodes);
        let mut tovisit = SparseSet::new(size);
        let _tovisit = rt::guard(&raw mut tovisit);
        let mut workq = SparseSet::new(size);
        let _workq = rt::guard(&raw mut workq);
        AddQ(&raw mut tovisit, Self::start(this));
        *nodebyid.offset(Self::start(this) as isize) = 0;
        let mut nalloc: i32 = 1;
        InlinedVector_u8_2048::insert(nodes, InlinedVector_u8_2048::end(nodes), statesize as usize, &0);
        'fail: {
            let mut it = SparseSet::begin(&raw mut tovisit);
            while it != SparseSet::end(&raw mut tovisit) {
                let mut id = *it;
                let nodeindex = *nodebyid.offset(id as isize);
                let mut node = IndexToNode(InlinedVector_u8_2048::absl_data_95da2(nodes), statesize, nodeindex);
                // Flood graph using manual stack, filling in actions as found.
                // Default is none.
                let mut b: i32 = 0;
                while b < (*this).bytemap_range_ {
                    *(&raw mut (*node).action as *mut u32).offset(b as isize) = kImpossible;
                    b = b.wrapping_add(1);
                }
                (*node).matchcond = kImpossible;
                SparseSet::clear(&raw mut workq);
                let mut matched = false;
                let mut nstack: i32 = 0;
                (*stack.offset(nstack as isize)).id = id;
                let v_1 = nstack;
                nstack = v_1.wrapping_add(1);
                (*stack.offset(v_1 as isize)).cond = 0;
                while nstack > 0 {
                    nstack = nstack.wrapping_sub(1);
                    let mut id = (*stack.offset(nstack as isize)).id;
                    let mut cond = (*stack.offset(nstack as isize)).cond;
                    'Loop: loop {
                        let ip = Self::inst(this, id);
                        match Prog_Inst::opcode(ip) {
                            kInstAltMatch => {
                                // TODO(rsc): Ignoring kInstAltMatch optimization.
                                // Should implement it in this engine, but it's subtle.
                                // If already on work queue, (1) is violated: bail out.
                                if !AddQ(&raw mut workq, id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue;
                            }
                            kInstByteRange => 'switch: {
                                let mut nextindex = *nodebyid.offset(Prog_Inst::out(ip) as isize);
                                if nextindex == -1 {
                                    if nalloc >= maxnodes {
                                        if ExtraDebug {
                                            {
                                                rt::temp!(t_3, LogMessage);
                                                let mut t_5 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                                                rt::temp!(t_4, basic_string<i8>);
                                                ctor_i8_ptr_i32_ErrorTag(
                                                    t_3.p(),
                                                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                    465,
                                                );
                                                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                                                    LogMessage::InternalStream(t_3.live()),
                                                    {
                                                        StrFormat_i32_i32(
                                                            t_4.p(),
                                                            {
                                                                t_5 = str_format_internal_FormatSpecTemplate_9b98b::<
                                                                    655355,
                                                                    655355,
                                                                >::new(
                                                                    c"Not OnePass: hit node limit %d >= %d".as_ptr(),
                                                                );
                                                                &raw const t_5
                                                            },
                                                            &raw const nalloc,
                                                            &raw const maxnodes,
                                                        );
                                                        t_4.live()
                                                    },
                                                ));
                                            }
                                        }
                                        break 'fail;
                                    }
                                    nextindex = nalloc;
                                    AddQ(&raw mut tovisit, Prog_Inst::out(ip));
                                    *nodebyid.offset(Prog_Inst::out(ip) as isize) = nalloc;
                                    nalloc = nalloc.wrapping_add(1);
                                    InlinedVector_u8_2048::insert(
                                        nodes,
                                        InlinedVector_u8_2048::end(nodes),
                                        statesize as usize,
                                        &0,
                                    );
                                    // Update node because it might have been invalidated.
                                    node = IndexToNode(
                                        InlinedVector_u8_2048::absl_data_95da2(nodes),
                                        statesize,
                                        nodeindex,
                                    );
                                }
                                let mut c = Prog_Inst::lo(ip);
                                while c <= Prog_Inst::hi(ip) {
                                    let mut b = *(&raw mut (*this).bytemap_ as *mut u8).offset(c as isize) as i32;
                                    // Skip any bytes immediately after c that are also in b.
                                    while c < 256 - 1
                                        && *(&raw mut (*this).bytemap_ as *mut u8).offset(c.wrapping_add(1) as isize)
                                            as i32
                                            == b
                                    {
                                        c = c.wrapping_add(1);
                                    }
                                    let act = *(&raw mut (*node).action as *mut u32).offset(b as isize);
                                    let mut newact = nextindex.wrapping_shl(kIndexShift as u32) as u32 | cond;
                                    if matched {
                                        newact |= kMatchWins;
                                    }
                                    if (act & kImpossible) == kImpossible {
                                        *(&raw mut (*node).action as *mut u32).offset(b as isize) = newact;
                                    } else if act != newact {
                                        if ExtraDebug {
                                            {
                                                rt::temp!(t_6, LogMessage);
                                                let mut t_8 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                                                rt::temp!(t_7, basic_string<i8>);
                                                ctor_i8_ptr_i32_ErrorTag(
                                                    t_6.p(),
                                                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                    490,
                                                );
                                                rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                                                    LogMessage::InternalStream(t_6.live()),
                                                    {
                                                        StrFormat_i32_i32(
                                                            t_7.p(),
                                                            {
                                                                t_8 = str_format_internal_FormatSpecTemplate_9b98b::<
                                                                    655355,
                                                                    655355,
                                                                >::new(
                                                                    c"Not OnePass: conflict on byte %#x at state %d"
                                                                        .as_ptr(),
                                                                );
                                                                &raw const t_8
                                                            },
                                                            &raw const c,
                                                            it,
                                                        );
                                                        t_7.live()
                                                    },
                                                ));
                                            }
                                        }
                                        break 'fail;
                                    }
                                    c = c.wrapping_add(1);
                                }
                                if Prog_Inst::foldcase(ip) != 0 {
                                    let lo = Prog_Inst::lo(ip)
                                        .max(b'a' as i32)
                                        .wrapping_add(b'A' as i32)
                                        .wrapping_sub(b'a' as i32);
                                    let hi = Prog_Inst::hi(ip)
                                        .min(b'z' as i32)
                                        .wrapping_add(b'A' as i32)
                                        .wrapping_sub(b'a' as i32);
                                    let mut c = lo;
                                    while c <= hi {
                                        let mut b = *(&raw mut (*this).bytemap_ as *mut u8).offset(c as isize) as i32;
                                        // Skip any bytes immediately after c that are also in b.
                                        while c < 256 - 1
                                            && *(&raw mut (*this).bytemap_ as *mut u8)
                                                .offset(c.wrapping_add(1) as isize)
                                                as i32
                                                == b
                                        {
                                            c = c.wrapping_add(1);
                                        }
                                        let act = *(&raw mut (*node).action as *mut u32).offset(b as isize);
                                        let mut newact = nextindex.wrapping_shl(kIndexShift as u32) as u32 | cond;
                                        if matched {
                                            newact |= kMatchWins;
                                        }
                                        if (act & kImpossible) == kImpossible {
                                            *(&raw mut (*node).action as *mut u32).offset(b as isize) = newact;
                                        } else if act != newact {
                                            if ExtraDebug {
                                                {
                                                    rt::temp!(t_9, LogMessage);
                                                    let mut t_11 = rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                                                    rt::temp!(t_10, basic_string<i8>);
                                                    ctor_i8_ptr_i32_ErrorTag(
                                                        t_9.p(),
                                                        c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                        511,
                                                    );
                                                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::InternalStream(t_9.live()), {
                                                        StrFormat_i32_i32(t_10.p(), {
                                                            t_11 = str_format_internal_FormatSpecTemplate_9b98b::<655355, 655355>::new(c"Not OnePass: conflict on byte %#x at state %d".as_ptr());
                                                            &raw const t_11
                                                        }, &raw const c, it);
                                                        t_10.live()
                                                    }));
                                                }
                                            }
                                            break 'fail;
                                        }
                                        c = c.wrapping_add(1);
                                    }
                                }
                                if Prog_Inst::last(ip) != 0 {
                                    break 'switch;
                                }
                                // If already on work queue, (1) is violated: bail out.
                                if !AddQ(&raw mut workq, id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue 'Loop;
                            }
                            kInstCapture | kInstEmptyWidth | kInstNop => {
                                if Prog_Inst::last(ip) == 0 {
                                    // If already on work queue, (1) is violated: bail out.
                                    if !AddQ(&raw mut workq, id.wrapping_add(1)) {
                                        break 'fail;
                                    }
                                    (*stack.offset(nstack as isize)).id = id.wrapping_add(1);
                                    let v_12 = nstack;
                                    nstack = v_12.wrapping_add(1);
                                    (*stack.offset(v_12 as isize)).cond = cond;
                                }
                                if Prog_Inst::opcode(ip) == kInstCapture && Prog_Inst::cap(ip) < kMaxCap {
                                    cond |= (1i32 << kCapShift).wrapping_shl(Prog_Inst::cap(ip) as u32) as u32;
                                }
                                if Prog_Inst::opcode(ip) == kInstEmptyWidth {
                                    cond |= Prog_Inst::empty(ip);
                                }
                                // kInstCapture and kInstNop always proceed to ip->out().
                                // kInstEmptyWidth only sometimes proceeds to ip->out(),
                                // but as a conservative approximation we assume it always does.
                                // We could be a little more precise by looking at what c
                                // is, but that seems like overkill.

                                // If already on work queue, (1) is violated: bail out.
                                if !AddQ(&raw mut workq, Prog_Inst::out(ip)) {
                                    if ExtraDebug {
                                        {
                                            rt::temp!(t_13, LogMessage);
                                            let mut t_15 =
                                                rt::room!(str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>);
                                            let mut t_16 = rt::room!(i32);
                                            rt::temp!(t_14, basic_string<i8>);
                                            ctor_i8_ptr_i32_ErrorTag(
                                                t_13.p(),
                                                c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                552,
                                            );
                                            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                                                LogMessage::InternalStream(t_13.live()),
                                                {
                                                    StrFormat_i32_i32(
                                                        t_14.p(),
                                                        {
                                                            t_15 = str_format_internal_FormatSpecTemplate_9b98b::<
                                                                655355,
                                                                655355,
                                                            >::new(
                                                                c"Not OnePass: multiple paths %d -> %d".as_ptr()
                                                            );
                                                            &raw const t_15
                                                        },
                                                        it,
                                                        {
                                                            t_16 = Prog_Inst::out(ip);
                                                            &raw const t_16
                                                        },
                                                    );
                                                    t_14.live()
                                                },
                                            ));
                                        }
                                    }
                                    break 'fail;
                                }
                                id = Prog_Inst::out(ip);
                                continue;
                            }
                            kInstMatch => 'switch: {
                                if matched {
                                    // (3) is violated
                                    if ExtraDebug {
                                        {
                                            rt::temp!(t_17, LogMessage);
                                            let mut t_19 =
                                                rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
                                            rt::temp!(t_18, basic_string<i8>);
                                            ctor_i8_ptr_i32_ErrorTag(
                                                t_17.p(),
                                                c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                563,
                                            );
                                            rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(LogMessage::InternalStream(t_17.live()), {
                                                StrFormat_i32(t_18.p(), {
                                                    t_19 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"Not OnePass: multiple matches from %d".as_ptr());
                                                    &raw const t_19
                                                }, it);
                                                t_18.live()
                                            }));
                                        }
                                    }
                                    break 'fail;
                                }
                                matched = true;
                                (*node).matchcond = cond;
                                if Prog_Inst::last(ip) != 0 {
                                    break 'switch;
                                }
                                // If already on work queue, (1) is violated: bail out.
                                if !AddQ(&raw mut workq, id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue 'Loop;
                            }
                            kInstFail => {}
                            _ => {
                                rt::temp!(t_2, LogMessage);
                                ctor_i8_ptr_i32_LogSeverity(
                                    t_2.p(),
                                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                    447,
                                    kLogDebugFatal,
                                );
                                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_T(
                                    LogMessage::op_shl_i8_array_ref::<19>(
                                        LogMessage::InternalStream(t_2.live()),
                                        c"unhandled opcode: ".as_ptr() as *const [i8; 19],
                                    ),
                                    &Prog_Inst::opcode(ip),
                                ));
                            }
                        }
                        break;
                    }
                }
                it = it.add(1);
            }
            if ExtraDebug {
                // For debugging, dump one-pass NFA to ABSL_LOG(ERROR).
                {
                    rt::temp!(t_20, LogMessage);
                    rt::temp!(t_21, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_20.p(), c"../../third_party/re2/src/re2/onepass.cc".as_ptr(), 585);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<10>(
                            LogMessage::InternalStream(t_20.live()),
                            c"bytemap:\n".as_ptr() as *const [i8; 10],
                        ),
                        {
                            Self::DumpByteMap(t_21.p(), this);
                            t_21.live()
                        },
                    ));
                }
                {
                    rt::temp!(t_22, LogMessage);
                    rt::temp!(t_23, basic_string<i8>);
                    ctor_i8_ptr_i32_ErrorTag(t_22.p(), c"../../third_party/re2/src/re2/onepass.cc".as_ptr(), 586);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<7>(
                            LogMessage::InternalStream(t_22.live()),
                            c"prog:\n".as_ptr() as *const [i8; 7],
                        ),
                        {
                            Self::Dump(t_23.p(), this);
                            t_23.live()
                        },
                    ));
                }
                rt::local!(idmap, map_i32_i32);
                map_i32_i32::ctor(idmap);
                let _idmap = rt::guard(idmap);
                for i in 0..size {
                    if *nodebyid.offset(i as isize) != -1 {
                        *map_i32_i32::__Cr_op_index_i32_ref_5e3bc(idmap, nodebyid.offset(i as isize)) = i;
                    }
                }
                rt::local!(dump, basic_string<i8>);
                <basic_string<i8>>::ctor(dump);
                let _dump = rt::guard(dump);
                let mut it = SparseSet::begin(&raw mut tovisit);
                while it != SparseSet::end(&raw mut tovisit) {
                    'next: {
                        let mut id = *it;
                        let nodeindex = *nodebyid.offset(id as isize);
                        if nodeindex == -1 {
                            break 'next;
                        }
                        let mut node = IndexToNode(InlinedVector_u8_2048::absl_data_95da2(nodes), statesize, nodeindex);
                        {
                            let mut t_25 = rt::room!(FormatSpecTemplate_655355_655355_655355);
                            rt::temp!(t_24, basic_string<i8>);
                            StrFormat_i32_i32_u32(
                                t_24.p(),
                                {
                                    t_25 = FormatSpecTemplate_655355_655355_655355::new(
                                        c"node %d id=%d: matchcond=%#x\n".as_ptr(),
                                    );
                                    &raw const t_25
                                },
                                &raw const nodeindex,
                                &raw const id,
                                &raw const (*node).matchcond,
                            );
                            <basic_string<i8>>::op_add_assign_string_ref(dump, t_24.live());
                        }
                        let mut i: i32 = 0;
                        while i < (*this).bytemap_range_ {
                            'next2: {
                                if (*(&raw mut (*node).action as *mut u32).offset(i as isize) & kImpossible)
                                    == kImpossible
                                {
                                    break 'next2;
                                }
                                {
                                    let mut t_27 = rt::room!(FormatSpecTemplate_655355_655355_655355_655355);
                                    let mut t_28 = rt::room!(u32);
                                    let mut t_29 = rt::room!(u32);
                                    let mut t_30 = rt::room!(i32);
                                    rt::temp!(t_26, basic_string<i8>);
                                    StrFormat_i32_u32_u32_i32(
                                        t_26.p(),
                                        {
                                            t_27 = FormatSpecTemplate_655355_655355_655355_655355::new(
                                                c"  %d cond %#x -> %d id=%d\n".as_ptr(),
                                            );
                                            &raw const t_27
                                        },
                                        &raw const i,
                                        {
                                            t_28 = *(&raw mut (*node).action as *mut u32).offset(i as isize) & 0xFFFF;
                                            &raw const t_28
                                        },
                                        {
                                            t_29 = (*(&raw mut (*node).action as *mut u32).offset(i as isize))
                                                .wrapping_shr(kIndexShift as u32);
                                            &raw const t_29
                                        },
                                        map_i32_i32::__Cr_op_index_i32_ref_9c362(idmap, {
                                            t_30 = (*(&raw mut (*node).action as *mut u32).offset(i as isize))
                                                .wrapping_shr(kIndexShift as u32)
                                                as i32;
                                            &raw mut t_30
                                        }),
                                    );
                                    <basic_string<i8>>::op_add_assign_string_ref(dump, t_26.live());
                                }
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    it = it.add(1);
                }
                {
                    rt::temp!(t_31, LogMessage);
                    ctor_i8_ptr_i32_ErrorTag(t_31.p(), c"../../third_party/re2/src/re2/onepass.cc".as_ptr(), 611);
                    rt::zeroed!(Voidify).op_land_LogMessage_ref(op_shl(
                        LogMessage::op_shl_i8_array_ref::<8>(
                            LogMessage::InternalStream(t_31.live()),
                            c"nodes:\n".as_ptr() as *const [i8; 8],
                        ),
                        dump,
                    ));
                }
            }
            (*this).dfa_mem_ = (*this).dfa_mem_.wrapping_sub(nalloc.wrapping_mul(statesize) as isize);
            PODArray::<u8>::op_assign(
                &raw mut (*this).onepass_nodes_,
                &mut rt::scoped(PODArray::<u8>::new_i32(nalloc.wrapping_mul(statesize))).0,
            );
            rt::memmove(
                (*this).onepass_nodes_.data() as *mut rt::c_void,
                InlinedVector_u8_2048::absl_data_95da2(nodes) as *const rt::c_void,
                nalloc.wrapping_mul(statesize) as usize,
            );
            return true;
        }
        false
    }
}

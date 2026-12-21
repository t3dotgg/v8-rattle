// Copyright 2008 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/onepass.cc

use crate::imports::{construct_with_file_and_error_tag, construct_with_file_and_severity, shl};
use crate::lib::absl::base::log_severity::LOG_DEBUG_FATAL;
use crate::lib::absl::log::internal::log_message::LogMessage;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate4,
};
use crate::lib::absl::strings::str_format::{
    str_format_i32, str_format_with_2_args, str_format_with_4_args, str_format_with_arg,
};
use crate::lib::map::MapI32I32Allocator;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::StorageDataU8;
use crate::third_party::abseil_cpp::absl::container::fixed_array::FixedArray;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector;
use crate::third_party::re2::src::re2::pod_array::PODArray;
use crate::third_party::re2::src::re2::prog::{
    EMPTY_ALL_FLAGS, EMPTY_NON_WORD_BOUNDARY, EMPTY_WORD_BOUNDARY, InstOp, Prog, ProgAnchor, ProgMatchKind, begin_ptr,
    end_ptr,
};
use crate::third_party::re2::src::re2::sparse_set::SparseSet;
use rt::{Place as _, Ptr, Text as _};

// Tested by search_test.cc.
//
// Prog::search_one_pass is an efficient implementation of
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

pub const EXTRA_DEBUG: bool = false;

// The key insight behind this implementation is that the
// non-determinism in an NFA for a one-pass regular expression
// is contained.  To explain what that means, first a
// refresher about what regular expression programs look like
// and how the usual NFA execution runs.
//
// In a regular expression program, only the InstByteRange
// instruction processes an input byte c and moves on to the
// next byte in the string (it does so if c is in the given range).
// The InstByteRange instructions correspond to literal characters
// and character classes in the regular expression.
//
// The InstAlt instructions are used as wiring to connect the
// InstByteRange instructions together in interesting ways when
// implementing | + and *.
// The InstAlt instruction forks execution, like a goto that
// jumps to ip->out() and ip->out1() in parallel.  Each of the
// resulting computation paths is called a thread.
//
// The other instructions -- InstEmptyWidth, InstMatch, InstCapture --
// are interesting in their own right but like InstAlt they don't
// advance the input pointer.  Only InstByteRange does.
//
// The automaton execution in nfa.cc runs all the possible
// threads of execution in lock-step over the input.  To process
// a particular byte, each thread gets run until it either dies
// or finds a InstByteRange instruction matching the byte.
// If the latter happens, the thread stops just past the
// InstByteRange instruction (at ip->out()) and waits for
// the other threads to finish processing the input byte.
// Then, once all the threads have processed that input byte,
// the whole process repeats.  The InstAlt state instruction
// might create new threads during input processing, but no
// matter what, all the threads stop after a InstByteRange
// and wait for the other threads to "catch up".
// Running in lock step like this ensures that the NFA reads
// the input string only once.
//
// Each thread maintains its own set of capture registers
// (the string positions at which it executed the InstCapture
// instructions corresponding to capturing parentheses in the
// regular expression).  Repeated copying of the capture registers
// is the main performance bottleneck in the NFA implementation.
//
// A regular expression program is "one-pass" if, no matter what
// the input string, there is only one thread that makes it
// past a InstByteRange instruction at each input byte.  This means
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
/// by the bytemap[] of the next input byte.  (The bytemap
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
// Bit 6 is MATCH_WINS, which means the match takes
// priority over moving to next in a first-match search.
// The remaining bits mark capture registers that should
// be set to the current input position.  The capture bits
// start at index 2, since the search loop can take care of
// cap[0], cap[1] (the overall match position).
// That means we can handle up to 5 capturing parens: $1 through $4, plus $0.
// No input position can satisfy both EMPTY_WORD_BOUNDARY
// and EMPTY_NON_WORD_BOUNDARY, so we can use that as a sentinel
// instead of needing an extra bit.

/// number of bits below index
pub const INDEX_SHIFT: i32 = 16;

/// number of empty flags in prog.h
pub const EMPTY_SHIFT: i32 = 6;

pub const REAL_CAP_SHIFT: i32 = EMPTY_SHIFT + 1;

pub const REAL_MAX_CAP: i32 = (INDEX_SHIFT - REAL_CAP_SHIFT) / 2 * 2;

/// Parameters used to skip over cap[0], cap[1].
pub const CAP_SHIFT: i32 = REAL_CAP_SHIFT - 2;

pub const MAX_CAP: i32 = REAL_MAX_CAP + 2;

pub const MATCH_WINS: u32 = (1i32 << EMPTY_SHIFT) as u32;

pub const CAP_MASK: u32 = (((1i32 << REAL_MAX_CAP) - 1) << REAL_CAP_SHIFT) as u32;

pub const IMPOSSIBLE: u32 = EMPTY_WORD_BOUNDARY | EMPTY_NON_WORD_BOUNDARY;

/// Check, at compile time, that prog.h agrees with math above.
/// This function is never called.
pub unsafe fn one_pass_checks() {
    const { assert!((1 << EMPTY_SHIFT) - 1 == EMPTY_ALL_FLAGS as i32, "kEmptyShift disagrees with kEmptyAllFlags") };
    // MAX_CAP counts pointers, MAX_ONE_PASS_CAPTURE counts pairs.
    const { assert!(MAX_CAP == Prog::MAX_ONE_PASS_CAPTURE * 2, "kMaxCap disagrees with kMaxOnePassCapture") };
}

pub unsafe fn satisfy(cond: u32, context: string_view, p: Ptr<i8>) -> bool {
    let satisfied = Prog::empty_flags(context, p);
    if (cond & EMPTY_ALL_FLAGS & !satisfied) != 0 {
        return false;
    }
    true
}

/// Apply the capture bits in cond, saving p to the appropriate
/// locations in cap[].
pub unsafe fn apply_captures(cond: u32, p: Ptr<i8>, cap: Ptr<Ptr<i8>>, ncap: i32) {
    for i in 2..ncap {
        if (cond & (1i32 << CAP_SHIFT).wrapping_shl(i as u32) as u32) != 0 {
            *cap.offset(i as isize).m() = p;
        }
    }
}

/// Computes the OneState* for the given nodeindex.
#[inline]
pub unsafe fn index_to_node(nodes: Ptr<u8>, statesize: i32, nodeindex: i32) -> Ptr<OneState> {
    nodes.offset(statesize.wrapping_mul(nodeindex) as isize).cast()
}

impl Prog {
    pub unsafe fn search_one_pass(
        &self,
        text: string_view,
        mut context: string_view,
        anchor: ProgAnchor,
        mut kind: ProgMatchKind,
        match_: Ptr<string_view>,
        nmatch: i32,
    ) -> bool {
        if !matches!(anchor, ProgAnchor::Anchored) && !matches!(kind, ProgMatchKind::FullMatch) {
            {
                rt::temp!(t, LogMessage);
                construct_with_file_and_severity(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                    220,
                    LOG_DEBUG_FATAL,
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<49>(Ptr::new(rt::literal(b"Cannot use SearchOnePass for unanchored matches.\0"))),
                );
            }
            return false;
        }
        // Make sure we have at least cap[1],
        // because we use it to tell if we matched.
        let mut ncap: i32 = 2i32.wrapping_mul(nmatch);
        if ncap < 2 {
            ncap = 2;
        }
        rt::local!(cap, [Ptr<i8>; MAX_CAP as usize]);
        for i in 0..ncap {
            *cap.cast::<Ptr<i8>>().offset(i as isize).m() = Ptr::null();
        }
        rt::local!(matchcap, [Ptr<i8>; MAX_CAP as usize]);
        for i in 0..ncap {
            *matchcap.cast::<Ptr<i8>>().offset(i as isize).m() = Ptr::null();
        }
        if context.data().is_null() {
            context = text;
        }
        if self.anchor_start() && begin_ptr(context) != begin_ptr(text) {
            return false;
        }
        if self.anchor_end() && end_ptr(context) != end_ptr(text) {
            return false;
        }
        if self.anchor_end() {
            kind = ProgMatchKind::FullMatch;
        }
        let nodes = self.onepass_nodes.data();
        let statesize =
            size_of::<OneState>().wrapping_add((self.bytemap_range() as usize).wrapping_mul(size_of::<u32>())) as i32;
        // start() is always mapped to the zeroth OneState.
        let mut state = index_to_node(nodes, statesize, 0);
        let bytemap = self.bytemap.p().cast::<u8>();
        let bp = text.data();
        let ep = text.data().add(text.size());
        let mut p = Ptr::<i8>::null();
        let mut matched = false;
        matchcap.m()[0] = bp;
        cap.m()[0] = bp;
        let mut nextmatchcond = state.matchcond;
        'done: {
            p = bp;
            while p < ep {
                let c = *bytemap.offset((*p as i32 & 0xFF) as isize) as i32;
                let matchcond = nextmatchcond;
                let cond = *state.action.p().cast::<u32>().offset(c as isize);
                // Determine whether we can reach act->next.
                // If so, advance state and nextmatchcond.
                if (cond & EMPTY_ALL_FLAGS) == 0 || satisfy(cond, context, p) {
                    let nextindex = cond >> INDEX_SHIFT;
                    state = index_to_node(nodes, statesize, nextindex as i32);
                    nextmatchcond = state.matchcond;
                } else {
                    state = Ptr::null();
                    nextmatchcond = IMPOSSIBLE;
                }
                'skipmatch: {
                    // This code section is carefully tuned.
                    // The goto sequence is about 10% faster than the
                    // obvious rewrite as a large if statement in the
                    // ASCIIMatchRE2 and DotMatchRE2 benchmarks.

                    // Saving the match capture registers is expensive.
                    // Is this intermediate match worth thinking about?

                    // Not if we want a full match.
                    if matches!(kind, ProgMatchKind::FullMatch) {
                        break 'skipmatch;
                    }
                    // Not if it's impossible.
                    if matchcond == IMPOSSIBLE {
                        break 'skipmatch;
                    }
                    // Not if the possible match is beaten by the certain
                    // match at the next byte.  When this test is useless
                    // (e.g., HTTPPartialMatchRE2) it slows the loop by
                    // about 10%, but when it avoids work (e.g., DotMatchRE2),
                    // it cuts the loop execution by about 45%.
                    if (cond & MATCH_WINS) == 0 && (nextmatchcond & EMPTY_ALL_FLAGS) == 0 {
                        break 'skipmatch;
                    }
                    // Finally, the match conditions must be satisfied.
                    if (matchcond & EMPTY_ALL_FLAGS) == 0 || satisfy(matchcond, context, p) {
                        for i in 2..2i32.wrapping_mul(nmatch) {
                            *matchcap.cast::<Ptr<i8>>().offset(i as isize).m() =
                                *cap.cast::<Ptr<i8>>().offset(i as isize);
                        }
                        if nmatch > 1 && (matchcond & CAP_MASK) != 0 {
                            apply_captures(matchcond, p, matchcap.cast(), ncap);
                        }
                        matchcap.m()[1] = p;
                        matched = true;
                        // If we're in longest match mode, we have to keep
                        // going and see if we find a longer match.
                        // In first match mode, we can stop if the match
                        // takes priority over the next state for this input byte.
                        // That bit is per-input byte and thus in cond, not matchcond.
                        if matches!(kind, ProgMatchKind::FirstMatch) && (cond & MATCH_WINS) != 0 {
                            break 'done;
                        }
                    }
                }
                if state.is_null() {
                    break 'done;
                }
                if (cond & CAP_MASK) != 0 && nmatch > 1 {
                    apply_captures(cond, p, cap.cast(), ncap);
                }
                p = p.add(1);
            }
            // Look for match at end of input.
            let matchcond = state.matchcond;
            if matchcond != IMPOSSIBLE && ((matchcond & EMPTY_ALL_FLAGS) == 0 || satisfy(matchcond, context, p)) {
                if nmatch > 1 && (matchcond & CAP_MASK) != 0 {
                    apply_captures(matchcond, p, cap.cast(), ncap);
                }
                for i in 2..ncap {
                    *matchcap.cast::<Ptr<i8>>().offset(i as isize).m() = *cap.cast::<Ptr<i8>>().offset(i as isize);
                }
                matchcap.m()[1] = p;
                matched = true;
            }
        }
        if !matched {
            return false;
        }
        for i in 0..nmatch {
            *match_.offset(i as isize).m() = string_view::with_value(
                *matchcap.cast::<Ptr<i8>>().offset(2i32.wrapping_mul(i) as isize),
                rt::ptr_diff(
                    *matchcap.cast::<Ptr<i8>>().offset(2i32.wrapping_mul(i).wrapping_add(1) as isize),
                    *matchcap.cast::<Ptr<i8>>().offset(2i32.wrapping_mul(i) as isize),
                ) as usize,
            );
        }
        true
    }
}

pub unsafe fn add_q(q: Ptr<SparseSet>, id: i32) -> bool {
    if id == 0 {
        return true;
    }
    if q.contains(id) {
        return false;
    }
    q.insert(id);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstCond {
    pub id: i32,
    pub cond: u32,
}

impl Prog {
    /// One-pass NFA: only correct if is_one_pass() is true,
    /// but much faster than NFA (competitive with PCRE)
    /// for those expressions.
    /// Returns whether this is a one-pass program; that is,
    /// returns whether it is safe to use search_one_pass on this program.
    /// These conditions must be true for any instruction ip:
    ///
    ///   (1) for any other Inst nip, there is at most one input-free
    ///       path from ip to nip.
    ///   (2) there is at most one kInstByte instruction reachable from
    ///       ip that matches any particular byte c.
    ///   (3) there is at most one input-free path from ip to a InstMatch
    ///       instruction.
    ///
    /// This is actually just a conservative approximation: it might
    /// return false when the answer is true, when InstEmptyWidth
    /// instructions are involved.
    /// Constructs and saves corresponding one-pass NFA on success.
    pub unsafe fn is_one_pass(&self) -> bool {
        if self.did_onepass {
            return !self.onepass_nodes.data().is_null();
        }
        self.m().did_onepass = true;
        // no match
        if self.start() == 0 {
            return false;
        }
        // Steal memory for the one-pass NFA from the overall DFA budget.
        // Willing to use at most 1/4 of the DFA budget (heuristic).
        // Limit max node count to 65000 as a conservative estimate to
        // avoid overflowing 16-bit node index in encoding.
        let maxnodes: i32 = 2i32.wrapping_add(self.inst_count(InstOp::InstByteRange));
        let statesize =
            size_of::<OneState>().wrapping_add((self.bytemap_range() as usize).wrapping_mul(size_of::<u32>())) as i32;
        if maxnodes >= 65000 || rt::div(self.dfa_mem / 4, statesize as isize) < maxnodes as isize {
            return false;
        }
        // Flood the graph starting at the start state, and check
        // that in each reachable state, each possible byte leads
        // to a unique next state.
        let stacksize = self
            .inst_count(InstOp::InstCapture)
            .wrapping_add(self.inst_count(InstOp::InstEmptyWidth))
            .wrapping_add(self.inst_count(InstOp::InstNop))
            .wrapping_add(1); // + 1 for start inst
        rt::object!(FixedArray<InstCond, 64>, stack_storage = FixedArray::<InstCond, 64>::construct::<{ FixedArray::<InstCond, 64>::INLINE_ELEMENTS }, false>(stacksize as usize, rt::zeroed!(allocator<InstCond>)));
        let stack = stack_storage.data();
        let size = self.size();
        rt::object!(
            nodebyid_storage = FixedArray::<i32, 128>::construct_with_val(
                size as usize,
                Ptr::to(&mut -1),
                rt::zeroed!(allocator<i32>)
            )
        ); // indexed by ip
        let nodebyid = nodebyid_storage.data();
        // Originally, nodes was a uint8_t[maxnodes*statesize], but that was
        // unnecessarily optimistic: why allocate a large amount of memory
        // upfront for a large program when it is unlikely to be one-pass?
        rt::object!(nodes = InlinedVector::<u8, 2048, StorageDataU8>::construct());
        rt::scoped!(SparseSet, tovisit = SparseSet::new(size));
        rt::scoped!(SparseSet, workq = SparseSet::new(size));
        add_q(tovisit.p(), self.start());
        *nodebyid.offset(self.start() as isize).m() = 0;
        let mut nalloc: i32 = 1;
        nodes.insert(nodes.end_mut(), statesize as usize, Ptr::to(&mut 0));
        'fail: {
            let mut it = tovisit.begin();
            while it != tovisit.end() {
                let mut id = *it;
                let nodeindex = *nodebyid.offset(id as isize);
                let mut node = index_to_node(nodes.data_mut(), statesize, nodeindex);
                // Flood graph using manual stack, filling in actions as found.
                // Default is none.
                let mut b: i32 = 0;
                while b < self.bytemap_range {
                    *node.action.p().cast::<u32>().offset(b as isize).m() = IMPOSSIBLE;
                    b = b.wrapping_add(1);
                }
                node.m().matchcond = IMPOSSIBLE;
                workq.clear();
                let mut matched = false;
                let mut nstack: i32 = 0;
                stack.offset(nstack as isize).m().id = id;
                let v = nstack;
                nstack = v.wrapping_add(1);
                stack.offset(v as isize).m().cond = 0;
                while nstack > 0 {
                    nstack = nstack.wrapping_sub(1);
                    let mut id = stack.offset(nstack as isize).id;
                    let mut cond = stack.offset(nstack as isize).cond;
                    'loop_: loop {
                        let ip = self.inst(id);
                        match ip.opcode() {
                            InstOp::InstAltMatch => {
                                // TODO(rsc): Ignoring InstAltMatch optimization.
                                // Should implement it in this engine, but it's subtle.
                                // If already on work queue, (1) is violated: bail out.
                                if !add_q(workq.p(), id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue;
                            }
                            InstOp::InstByteRange => 'switch: {
                                let mut nextindex = *nodebyid.offset(ip.out() as isize);
                                if nextindex == -1 {
                                    if nalloc >= maxnodes {
                                        if EXTRA_DEBUG {
                                            rt::temp!(t, LogMessage);
                                            construct_with_file_and_error_tag(
                                                t.p().raw(),
                                                c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                465,
                                            );
                                            let a_2 = t.live().internal_stream().raw();
                                            let mut t_2 = FormatSpecTemplate2::<655355, 655355>::new(
                                                c"Not OnePass: hit node limit %d >= %d".p(),
                                            );
                                            rt::object!(
                                                string,
                                                t_3 = str_format_with_2_args::<i32, i32, 655355, 655355>(
                                                    t_2.p(),
                                                    nalloc.p(),
                                                    maxnodes.p()
                                                )
                                            );
                                            rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_3.raw())));
                                        }
                                        break 'fail;
                                    }
                                    nextindex = nalloc;
                                    add_q(tovisit.p(), ip.out());
                                    *nodebyid.offset(ip.out() as isize).m() = nalloc;
                                    nalloc = nalloc.wrapping_add(1);
                                    nodes.insert(nodes.end_mut(), statesize as usize, Ptr::to(&mut 0));
                                    // Update node because it might have been invalidated.
                                    node = index_to_node(nodes.data_mut(), statesize, nodeindex);
                                }
                                let mut c = ip.lo();
                                while c <= ip.hi() {
                                    let mut b = *self.bytemap.p().cast::<u8>().offset(c as isize) as i32;
                                    // Skip any bytes immediately after c that are also in b.
                                    while c < 256 - 1
                                        && *self.bytemap.p().cast::<u8>().offset(c.wrapping_add(1) as isize) as i32 == b
                                    {
                                        c = c.wrapping_add(1);
                                    }
                                    let act = *node.action.p().cast::<u32>().offset(b as isize);
                                    let mut newact = (nextindex << INDEX_SHIFT) as u32 | cond;
                                    if matched {
                                        newact |= MATCH_WINS;
                                    }
                                    if (act & IMPOSSIBLE) == IMPOSSIBLE {
                                        *node.action.p().cast::<u32>().offset(b as isize).m() = newact;
                                    } else if act != newact {
                                        if EXTRA_DEBUG {
                                            rt::temp!(t, LogMessage);
                                            construct_with_file_and_error_tag(
                                                t.p().raw(),
                                                c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                490,
                                            );
                                            let a_2 = t.live().internal_stream().raw();
                                            let mut t_2 = FormatSpecTemplate2::<655355, 655355>::new(
                                                c"Not OnePass: conflict on byte %#x at state %d".p(),
                                            );
                                            rt::object!(
                                                string,
                                                t_3 = str_format_with_2_args::<i32, i32, 655355, 655355>(
                                                    t_2.p(),
                                                    c.p(),
                                                    it
                                                )
                                            );
                                            rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_3.raw())));
                                        }
                                        break 'fail;
                                    }
                                    c = c.wrapping_add(1);
                                }
                                if ip.foldcase() != 0 {
                                    let lo =
                                        ip.lo().max(b'a' as i32).wrapping_add(b'A' as i32).wrapping_sub(b'a' as i32);
                                    let hi =
                                        ip.hi().min(b'z' as i32).wrapping_add(b'A' as i32).wrapping_sub(b'a' as i32);
                                    let mut c = lo;
                                    while c <= hi {
                                        let mut b = *self.bytemap.p().cast::<u8>().offset(c as isize) as i32;
                                        // Skip any bytes immediately after c that are also in b.
                                        while c < 256 - 1
                                            && *self.bytemap.p().cast::<u8>().offset(c.wrapping_add(1) as isize) as i32
                                                == b
                                        {
                                            c = c.wrapping_add(1);
                                        }
                                        let act = *node.action.p().cast::<u32>().offset(b as isize);
                                        let mut newact = (nextindex << INDEX_SHIFT) as u32 | cond;
                                        if matched {
                                            newact |= MATCH_WINS;
                                        }
                                        if (act & IMPOSSIBLE) == IMPOSSIBLE {
                                            *node.action.p().cast::<u32>().offset(b as isize).m() = newact;
                                        } else if act != newact {
                                            if EXTRA_DEBUG {
                                                rt::temp!(t, LogMessage);
                                                construct_with_file_and_error_tag(
                                                    t.p().raw(),
                                                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                                    511,
                                                );
                                                let a_2 = t.live().internal_stream().raw();
                                                let mut t_2 = FormatSpecTemplate2::<655355, 655355>::new(
                                                    c"Not OnePass: conflict on byte %#x at state %d".p(),
                                                );
                                                rt::object!(
                                                    string,
                                                    t_3 = str_format_with_2_args::<i32, i32, 655355, 655355>(
                                                        t_2.p(),
                                                        c.p(),
                                                        it
                                                    )
                                                );
                                                rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_3.raw())));
                                            }
                                            break 'fail;
                                        }
                                        c = c.wrapping_add(1);
                                    }
                                }
                                if ip.last() != 0 {
                                    break 'switch;
                                }
                                // If already on work queue, (1) is violated: bail out.
                                if !add_q(workq.p(), id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue 'loop_;
                            }
                            InstOp::InstCapture | InstOp::InstEmptyWidth | InstOp::InstNop => {
                                if ip.last() == 0 {
                                    // If already on work queue, (1) is violated: bail out.
                                    if !add_q(workq.p(), id.wrapping_add(1)) {
                                        break 'fail;
                                    }
                                    stack.offset(nstack as isize).m().id = id.wrapping_add(1);
                                    let v_2 = nstack;
                                    nstack = v_2.wrapping_add(1);
                                    stack.offset(v_2 as isize).m().cond = cond;
                                }
                                if matches!(ip.opcode(), InstOp::InstCapture) && ip.cap() < MAX_CAP {
                                    cond |= (1i32 << CAP_SHIFT).wrapping_shl(ip.cap() as u32) as u32;
                                }
                                if matches!(ip.opcode(), InstOp::InstEmptyWidth) {
                                    cond |= ip.empty();
                                }
                                // InstCapture and InstNop always proceed to ip->out().
                                // InstEmptyWidth only sometimes proceeds to ip->out(),
                                // but as a conservative approximation we assume it always does.
                                // We could be a little more precise by looking at what c
                                // is, but that seems like overkill.

                                // If already on work queue, (1) is violated: bail out.
                                if !add_q(workq.p(), ip.out()) {
                                    if EXTRA_DEBUG {
                                        rt::temp!(t, LogMessage);
                                        let mut t_2 = rt::room!(i32);
                                        construct_with_file_and_error_tag(
                                            t.p().raw(),
                                            c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                            552,
                                        );
                                        let a_2 = t.live().internal_stream().raw();
                                        let mut t_3 = FormatSpecTemplate2::<655355, 655355>::new(
                                            c"Not OnePass: multiple paths %d -> %d".p(),
                                        );
                                        rt::object!(
                                            string,
                                            t_4 = str_format_with_2_args::<i32, i32, 655355, 655355>(t_3.p(), it, {
                                                t_2 = ip.out();
                                                t_2.p()
                                            })
                                        );
                                        rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_4.raw())));
                                    }
                                    break 'fail;
                                }
                                id = ip.out();
                                continue;
                            }
                            InstOp::InstMatch => 'switch: {
                                if matched {
                                    // (3) is violated
                                    if EXTRA_DEBUG {
                                        rt::temp!(t, LogMessage);
                                        construct_with_file_and_error_tag(
                                            t.p().raw(),
                                            c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                            563,
                                        );
                                        let a_2 = t.live().internal_stream().raw();
                                        let mut t_2 = FormatSpecTemplate::<655355>::new(
                                            c"Not OnePass: multiple matches from %d".p(),
                                        );
                                        rt::object!(string, t_3 = str_format_with_arg::<i32, 655355>(t_2.p(), it));
                                        rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_3.raw())));
                                    }
                                    break 'fail;
                                }
                                matched = true;
                                node.m().matchcond = cond;
                                if ip.last() != 0 {
                                    break 'switch;
                                }
                                // If already on work queue, (1) is violated: bail out.
                                if !add_q(workq.p(), id.wrapping_add(1)) {
                                    break 'fail;
                                }
                                id = id.wrapping_add(1);
                                continue 'loop_;
                            }
                            InstOp::InstFail => {}
                            _ => {
                                rt::temp!(t_2, LogMessage);
                                construct_with_file_and_severity(
                                    t_2.p().raw(),
                                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                                    447,
                                    LOG_DEBUG_FATAL,
                                );
                                rt::zeroed!(Voidify).and(
                                    t_2.live()
                                        .internal_stream()
                                        .shl_i8::<19>(Ptr::new(rt::literal(b"unhandled opcode: \0")))
                                        .shl_value_inst_op(Ptr::to(&mut ip.opcode())),
                                );
                            }
                        }
                        break;
                    }
                }
                it = it.add(1);
            }
            if EXTRA_DEBUG {
                // For debugging, dump one-pass NFA to ABSL_LOG(ERROR).
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                        585,
                    );
                    let a_2 = t.live().internal_stream().shl_i8::<10>(Ptr::new(rt::literal(b"bytemap:\n\0"))).raw();
                    rt::object!(string, t_2 = self.dump_byte_map());
                    rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_2.raw())));
                }
                {
                    rt::temp!(t, LogMessage);
                    construct_with_file_and_error_tag(
                        t.p().raw(),
                        c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                        586,
                    );
                    let a_2 = t.live().internal_stream().shl_i8::<7>(Ptr::new(rt::literal(b"prog:\n\0"))).raw();
                    rt::object!(string, t_2 = self.dump());
                    rt::zeroed!(Voidify).and(Ptr::new(shl(a_2, t_2.raw())));
                }
                rt::object!(idmap = MapI32I32Allocator::construct());
                for i in 0..size {
                    if *nodebyid.offset(i as isize) != -1 {
                        *idmap.index_copy_2(nodebyid.offset(i as isize)).m() = i;
                    }
                }
                rt::scoped!(string, dump = string::new());
                let mut it = tovisit.begin();
                while it != tovisit.end() {
                    'next: {
                        let mut id = *it;
                        let nodeindex = *nodebyid.offset(id as isize);
                        if nodeindex == -1 {
                            break 'next;
                        }
                        let mut node = index_to_node(nodes.data_mut(), statesize, nodeindex);
                        {
                            let mut t = FormatSpecTemplate3::<655355, 655355, 655355>::new(
                                c"node %d id=%d: matchcond=%#x\n".p(),
                            );
                            rt::object!(
                                string,
                                t_2 = str_format_i32::<u32>(t.p(), nodeindex.p(), id.p(), node.matchcond.p())
                            );
                            dump.add_assign(t_2);
                        }
                        let mut i: i32 = 0;
                        while i < self.bytemap_range {
                            'next2: {
                                if (*node.action.p().cast::<u32>().offset(i as isize) & IMPOSSIBLE) == IMPOSSIBLE {
                                    break 'next2;
                                }
                                let mut t = rt::room!(i32);
                                let mut t_2 = FormatSpecTemplate4::<655355, 655355, 655355>::new(
                                    c"  %d cond %#x -> %d id=%d\n".p(),
                                );
                                let mut t_3 = *node.action.p().cast::<u32>().offset(i as isize) & 0xFFFF;
                                let mut t_4 = *node.action.p().cast::<u32>().offset(i as isize) >> INDEX_SHIFT;
                                rt::object!(
                                    string,
                                    t_5 = str_format_with_4_args::<i32, u32, 655355>(
                                        t_2.p(),
                                        i.p(),
                                        t_3.p(),
                                        t_4.p(),
                                        idmap.index_4({
                                            t = (*node.action.p().cast::<u32>().offset(i as isize) >> INDEX_SHIFT)
                                                as i32;
                                            t.p()
                                        })
                                    )
                                );
                                dump.add_assign(t_5);
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    it = it.add(1);
                }
                rt::temp!(t, LogMessage);
                construct_with_file_and_error_tag(
                    t.p().raw(),
                    c"../../third_party/re2/src/re2/onepass.cc".as_ptr(),
                    611,
                );
                rt::zeroed!(Voidify).and(Ptr::new(shl(
                    t.live().internal_stream().shl_i8::<8>(Ptr::new(rt::literal(b"nodes:\n\0"))).raw(),
                    dump.p().raw(),
                )));
            }
            self.m().dfa_mem = self.dfa_mem.wrapping_sub(nalloc.wrapping_mul(statesize) as isize);
            self.onepass_nodes
                .assign_move(Ptr::to(&mut rt::scoped(PODArray::<u8>::with_len(nalloc.wrapping_mul(statesize))).0));
            rt::memmove(
                self.onepass_nodes.data().cast::<rt::c_void>(),
                nodes.data_mut().cast::<rt::c_void>(),
                nalloc.wrapping_mul(statesize) as usize,
            );
            return true;
        }
        false
    }
}

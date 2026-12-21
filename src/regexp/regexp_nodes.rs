// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-nodes.h

use std::ptr;
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::Flags;
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::codegen::label::Label;
use crate::src::common::globals::MIN_INT;
use crate::src::execution::isolate::Isolate;
use crate::src::regexp::regexp_ast::{Capture, ClassRanges, TextElement};
use crate::src::regexp::regexp_compiler::{BoyerMooreLookahead, Compiler, QuickCheckDetails, Trace};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub bits: u8,
}

impl NodeInfo {
    #[inline(always)]
    pub unsafe fn being_analyzed(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_being_analyzed(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn been_analyzed(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_been_analyzed(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    /// These bits are set of this node has to know what the preceding
    /// character was.
    #[inline(always)]
    pub unsafe fn follows_word_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_word_interest(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn follows_newline_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_newline_interest(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn follows_start_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_start_interest(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn at_end(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_at_end(&self, value: bool) { rt::bits_set((&raw const self.bits).cast_mut(), 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn visited(&self) -> bool { rt::bits_get(&raw const self.bits, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_visited(&self, value: bool) { rt::bits_set((&raw const self.bits).cast_mut(), 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn replacement_calculated(&self) -> bool { rt::bits_get(&raw const self.bits, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_replacement_calculated(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 7, 1, value as u8)
    }
}

impl NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    /// Sets the interests of this node to include the interests of the
    /// following node.
    #[inline]
    pub unsafe fn add_from_following(&self, that: Ptr<Self>) {
        self.set_follows_word_interest(self.follows_word_interest() | that.follows_word_interest());
        self.set_follows_newline_interest(self.follows_newline_interest() | that.follows_newline_interest());
        self.set_follows_start_interest(self.follows_start_interest() | that.follows_start_interest());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EatsAtLeastInfo {
    /// Any successful match starting from the current node will consume at least
    /// this many characters. This does not necessarily mean that there is a
    /// possible match with exactly this many characters, but we generally try to
    /// get this number as high as possible to allow for early exit on failure.
    pub from_possibly_start: u8,
    /// Like from_possibly_start, but with the additional assumption
    /// that start-of-string assertions (^) can't match. This value is greater than
    /// or equal to from_possibly_start.
    pub from_not_start: u8,
}

impl EatsAtLeastInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_eats(0) }

    #[inline]
    pub unsafe fn with_eats(eats: u8) -> Self { Self { from_possibly_start: eats, from_not_start: eats } }

    #[inline]
    pub unsafe fn set_min(&self, other: Ptr<Self>) {
        self.m().from_possibly_start = self.from_possibly_start.min(other.from_possibly_start);
        self.m().from_not_start = self.from_not_start.min(other.from_not_start);
    }

    #[inline]
    pub unsafe fn set_max(&self, other: i32) {
        let max = saturated_cast::<
            u8,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<u8, i32>,
            DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
        >(other);
        self.m().from_possibly_start = self.from_possibly_start.max(max);
        self.m().from_not_start = self.from_not_start.max(max);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitResult {
    pub result: EmitResultResult,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmitResultResult {
    Success,
    Error,
}

impl EmitResult {
    #[inline]
    pub unsafe fn success() -> Self { Self::new(EmitResultResult::Success) }

    #[inline]
    pub unsafe fn error() -> Self { Self::new(EmitResultResult::Error) }

    #[inline]
    pub unsafe fn is_error(self) -> bool { matches!(self.result, EmitResultResult::Error) }

    #[inline]
    pub unsafe fn new(result: EmitResultResult) -> Self { Self { result } }
}

macro_rules! return_if_error {
    ($stmt:expr) => {
        let r = $stmt;
        if r.is_error() {
            return r;
        }
    };
}
pub(crate) use return_if_error;

// Terminology shared by the three drain-optimization enums below (DrainMode,
// AtomicLoopKind, ParkedGrant).
//
// Greedy loop: a `*` or `+` quantifier that grabs as many characters as it can
//   up front.  The position it stops at, after consuming that maximal run, is
//   the loop's "greedy extent".
//
// Continuation: whatever the pattern requires after the greedy loop.
//
// Drain (drain epilogue): the machinery that runs when the continuation fails.
//   The loop hands back one iteration at a time, retrying the continuation at
//   each earlier iteration boundary, and finally restores the position to the
//   loop entry.  One walk-back over a run of length n is O(n); the cost matters
//   because the enclosing search loop repeats it at every start position, so a
//   run the search keeps re-scanning turns the whole match O(n^2).  The
//   optimizations here prove parts of the drain can never succeed and skip
//   them.
//
// Loop-exit backtrack: the backtrack the loop takes once the drain is
//   exhausted -- every retry has failed and it unwinds out of the loop.  Its
//   destination, the "loop-exit backtrack target", is trace->backtrack() (a
//   sibling alternative, or the outer backtrack handler).  It is distinct from
//   the interior backtracks the drain itself takes to retry the continuation at
//   an earlier position (those target the loop body, not trace->backtrack()).
//   A match never backtracks, so the loop-exit backtrack is always a failure.
//
// Parked position: normally a failed attempt must rewind the input position to
//   where it started.  "Parking" instead leaves it at the greedy extent -- but
//   only when the loop-exit backtrack target does not care where the position
//   is (it rescans forward from wherever it lands, or simply fails).  A
//   ParkedGrant on the trace records that this is allowed.
//
// Implicit search loop: an unanchored, non-sticky pattern like /\s+$/ must be
//   tried at every start position.  V8 implements this by wrapping the whole
//   pattern in an outer loop that either matches here or advances one character
//   and retries (a prepended `.*?`; see the search-loop LoopChoiceNode).  This
//   loop is not written by the user, hence "implicit"; the parking below is
//   what stops it re-scanning characters an inner loop already consumed.
//
// Prefix (only relevant inside that implicit search loop): the fixed run of
//   characters the trace still must consume on its way to the trailing inner
//   loop it is about to enter.  For example the body of the search loop for
//   /\s+$/ is `\s+`, which compiles to `\s\s*`, so the mandatory leading `\s`
//   is the prefix and `\s*` is the trailing loop.  A "uniform" prefix draws
//   only from that trailing loop's own character source (its class or literal
//   character), so restarting the match partway into the prefix cannot behave
//   any differently.

/// How much of the drain epilogue ChoiceNode::emit_fixed_length_loop emits for a
/// fixed-length greedy loop.  The drain does two independent jobs: it retries
/// the continuation at each earlier iteration boundary, and it restores the
/// input position to the loop entry once fully unwound.
///
/// RetryAtEntry and RestoreOnly reach the loop-exit backtrack in the same
/// state a fully-unwound kFull drain would (position restored to the loop
/// entry), so they are valid regardless of the exit target; only kOmit needs a
/// grant.  See choose_fixed_length_loop_drain_mode for which mode each loop kind
/// gets.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DrainMode {
    /// Emit the standard char-by-char drain (retries and restore).
    Full,
    /// Interior retries are provably futile but the entry retry is not
    /// (AtomicLoopKind::Boundary): on continuation failure, restore straight
    /// to the entry marker for a single retry there.
    RetryAtEntry,
    /// Every retry is futile, entry included (AtomicLoopKind::Disjoint); only
    /// the drain's restore job remains: on continuation failure, restore to
    /// the entry marker and take the loop-exit backtrack.
    RestoreOnly,
    /// Every retry is futile and the loop-exit backtrack target tolerates the
    /// parked position (see Trace::parked_grant): skip the marker and the entire
    /// epilogue; continuation failure dispatches directly to the outer
    /// backtrack handler.
    Omit,
}

/// Classification of `<fixed-length-loop><retreat-insensitive-continuation>`
/// shapes, used by Trace::flush to skip the per-flush saved-position frame
/// and by ChoiceNode::Emit to reduce or omit the drain epilogue (see
/// DrainMode).  Computed and cached by LoopChoiceNode::atomic_loop_kind.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AtomicLoopKind {
    None,
    /// Continuation is AT_END + ACCEPT; every retry futile.
    AtEnd,
    /// Continuation always succeeds at the greedy extent (a
    /// nullable-to-ACCEPT chain, e.g. the trailing `;?` of /\w+;?/ or
    /// the `\D*` continuation of the `\d*` loop in /(\d*)(\D*)/), so
    /// the continuation never fails and the drain is 100% dead.
    /// Strictly stronger than AtEnd (which can fail off the end);
    /// gated identically.
    Total,
    /// Continuation starts with \b over a word-character body;
    /// interior retries futile, the entry retry only with a word
    /// character proven immediately before the entry.
    Boundary,
    /// Continuation's first character set is disjoint from the
    /// body's; every retry futile.
    Disjoint,
}

/// What a drain-omitted atomic loop's (see AtomicLoopKind) loop-exit backtrack
/// target is known to tolerate.  Carried on the Trace; see Trace::parked_grant
/// for the full contract.
///
/// The levels are ordered from weakest to strongest permission: each one keeps
/// the previous guarantee and proves one more thing, so a stronger grant lets
/// more of the drain be omitted.  A gate accepts any level at or above the one
/// it needs.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParkedGrant {
    /// No permission: the exit target treats the current position as the failed
    /// attempt's start, so the loop-exit backtrack must restore it.
    None,
    /// The exit target tolerates any position -- it is the implicit search loop's
    /// advance-and-retry alternative, which rescans forward or fails -- so the
    /// loop may leave the position parked at the greedy extent.  Valid only with
    /// no pending prefix advance (cp_offset == 0), i.e. a bare `*` trailing loop:
    /// parking otherwise also skips restoring a mandatory prefix, and restart
    /// positions inside that prefix are ones this grant cannot prove futile
    /// (ParkedUniformPrefix can).
    Parked,
    /// As Parked, but also valid with a mandatory prefix before the trailing loop
    /// -- notably a `+` loop like /\s+$/, whose leading `\s` would otherwise force
    /// the O(n^2) restore.  Sound because the prefix is uniform (see terminology):
    /// a restart skipped inside the run re-runs it and fails at the same
    /// character, and a restart on the run's terminator fails the prefix outright.
    /// See LoopChoiceNode::compute_search_body_parked_grant.
    ParkedUniformPrefix,
    /// As ParkedUniformPrefix, and the prefix's last character has actually been
    /// consumed just before the loop entry (Trace::flush materialized the pending
    /// advance).  The character left of the entry is then a known body-source
    /// character; when the body is word characters (AtomicLoopKind::Boundary),
    /// that lets a trailing `\b` prove its own entry retry futile too -- unlocking
    /// kOmit for /\w+\b/-shaped loops.  See choose_fixed_length_loop_drain_mode's
    /// Boundary case.
    ParkedNonEmptyUniformPrefix,
}

impl ParkedGrant {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ParkedNonEmptyUniformPrefix as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub vptr: Ptr<rt::Table>,
    pub replacement: Ptr<Node>,
    pub label: Label,
    pub flags: Flags<i32, i32, i32>,
    pub on_work_list: bool,
    pub info: NodeInfo,
    /// Saved values for eats_at_least results, to avoid recomputation. Filled in
    /// during analysis (valid if info.been_analyzed is true).
    pub eats_at_least: EatsAtLeastInfo,
    /// This variable keeps track of how many times code has been generated for
    /// this node (in different traces).  We don't keep track of where the
    /// generated code is located unless the code is generated at the start of
    /// a trace, in which case it is generic and can be reused by flushing the
    /// deferred operations in the current trace and generating a goto.
    pub trace_count: i32,
    pub bm_info: [Ptr<BoyerMooreLookahead>; 2],
    pub zone: Ptr<Zone>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LimitResult {
    DONE,
    CONTINUE,
    FAILED,
}

impl Node {
    #[inline]
    pub unsafe fn construct(&self, flags: Flags<i32, i32, i32>, zone: Ptr<Zone>) {
        self.m().vptr = Ptr::new(rt::table!(NODE_VTABLE));
        self.m().replacement = Ptr::null();
        self.m().label = Label::new();
        self.m().flags = flags;
        self.m().on_work_list = false;
        self.m().info = NodeInfo::new();
        self.m().eats_at_least = EatsAtLeastInfo::new();
        self.m().trace_count = 0;
        self.m().zone = zone;
        self.m().bm_info[1] = Ptr::null();
        self.m().bm_info[0] = Ptr::null();
    }

    #[inline(always)]
    pub unsafe fn accept(&self, visitor: Ptr<NodeVisitor>) {
        ((*self.p().cast::<Ptr<NodeVtable>>()).accept)(self.p().raw(), visitor.raw())
    }

    /// Generates a goto to this node or actually generates the code at this point.
    #[inline(always)]
    pub unsafe fn emit(&self, compiler: Ptr<Compiler>, trace: Ptr<Trace>) -> EmitResult {
        ((*self.p().cast::<Ptr<NodeVtable>>()).emit)(self.p().raw(), compiler.raw(), trace.raw())
    }

    pub const LARGE_EATS_AT_LEAST_VALUE: u32 = 255;

    /// For a given number of characters this returns a mask and a value.  The
    /// next n characters are anded with the mask and compared with the value.
    /// A comparison failure indicates the node cannot match the next n characters.
    /// A comparison success indicates the node may match.
    /// TODO(pthier): Cache QuickCheckDetails to avoid recomputation.
    #[inline(always)]
    pub unsafe fn get_quick_check_details(
        &self,
        details: Ptr<QuickCheckDetails>,
        compiler: Ptr<Compiler>,
        characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        ((*self.p().cast::<Ptr<NodeVtable>>()).get_quick_check_details)(
            self.p().raw(),
            details.raw(),
            compiler.raw(),
            characters_filled_in,
            not_at_start,
            budget,
        )
    }

    pub const NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS: i32 = MIN_INT;

    #[inline(always)]
    pub unsafe fn dyn_fixed_length_loop_length(&self) -> i32 {
        ((*self.p().cast::<Ptr<NodeVtable>>()).fixed_length_loop_length)(self.p().raw())
    }

    #[inline]
    pub unsafe fn fixed_length_loop_length(&self) -> i32 { Self::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS }

    #[inline(always)]
    pub unsafe fn dyn_get_successor_of_omnivorous_text_node(&self, compiler: Ptr<Compiler>) -> Ptr<Self> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).get_successor_of_omnivorous_text_node)(
            self.p().raw(),
            compiler.raw(),
        ))
    }

    /// Only returns the successor for a text node of length 1 that matches any
    /// character and that has no guards on it.
    #[inline]
    pub unsafe fn get_successor_of_omnivorous_text_node(&self, compiler: Ptr<Compiler>) -> Ptr<Self> { Ptr::null() }

    /// Collects information on the possible code units (mod 128) that can match if
    /// we look forward.  This is used for a Boyer-Moore-like string searching
    /// implementation.  TODO(erikcorry):  This should share more code with
    /// eats_at_least, get_quick_check_details.  The budget argument is used to limit
    /// the number of nodes we are willing to look at in order to create this data.
    pub const RECURSION_BUDGET: i32 = 200;

    #[inline(always)]
    pub unsafe fn dyn_fill_in_bm_info(
        &self,
        isolate: Ptr<Isolate>,
        offset: i32,
        budget: i32,
        bm: Ptr<BoyerMooreLookahead>,
        not_at_start: bool,
    ) {
        ((*self.p().cast::<Ptr<NodeVtable>>()).fill_in_bm_info)(
            self.p().raw(),
            isolate.raw(),
            offset,
            budget,
            bm.raw(),
            not_at_start,
        )
    }

    #[inline]
    pub unsafe fn fill_in_bm_info(
        &self,
        isolate: Ptr<Isolate>,
        offset: i32,
        budget: i32,
        bm: Ptr<BoyerMooreLookahead>,
        not_at_start: bool,
    ) {
    }

    /// We want to avoid recalculating the lookahead info, so we store it on the
    /// node.  Only info that is for this node is stored.  We can tell that the
    /// info is for this node when offset == 0, so the information is calculated
    /// relative to this node.
    #[inline]
    pub unsafe fn save_bm_info(&self, bm: Ptr<BoyerMooreLookahead>, not_at_start: bool, offset: i32) {
        if offset == 0 {
            self.set_bm_info(not_at_start, bm);
        }
    }

    #[inline]
    pub unsafe fn label(&self) -> Ptr<Label> { self.label.p() }

    /// If non-generic code is generated for a node (i.e. the node is not at the
    /// start of the trace) then it cannot be reused.  This variable sets a limit
    /// on how often we allow that to happen before we insist on starting a new
    /// trace and generating generic code for a node that can be reused by flushing
    /// the deferred actions in the current trace and generating a goto.
    pub const MAX_COPIES_CODE_GENERATED: i32 = 10;

    #[inline]
    pub unsafe fn on_work_list(&self) -> bool { self.on_work_list }

    #[inline]
    pub unsafe fn set_on_work_list(&self, value: bool) { self.m().on_work_list = value; }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<NodeInfo> { self.info.p() }

    #[inline]
    pub unsafe fn eats_at_least_info(&self) -> Ptr<EatsAtLeastInfo> { self.eats_at_least.p() }

    #[inline]
    pub unsafe fn set_eats_at_least_info(&self, eats_at_least: EatsAtLeastInfo) {
        self.m().eats_at_least = eats_at_least;
    }

    /// TODO(v8:10441): This is a hacky way to avoid exponential code size growth
    /// for very large choice nodes that can be generated by unicode property
    /// escapes. In order to avoid inlining (i.e. trace recursion), we pretend to
    /// have generated the maximum count of code copies already.
    /// We should instead fix this properly, e.g. by using the code size budget
    /// (flush_budget) or by generating property escape matches as calls to a C
    /// function.
    #[inline]
    pub unsafe fn set_do_not_inline(&self) { self.m().trace_count = Self::MAX_COPIES_CODE_GENERATED; }

    #[inline]
    pub unsafe fn bm_info(&self, not_at_start: bool) -> Ptr<BoyerMooreLookahead> {
        *self.bm_info.p().cast::<Ptr<BoyerMooreLookahead>>().offset(if not_at_start { 1i32 } else { 0i32 } as isize)
    }

    #[inline(always)]
    pub unsafe fn dyn_as_action_node(&self) -> Ptr<ActionNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_action_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_action_node(&self) -> Ptr<ActionNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_assertion_node(&self) -> Ptr<AssertionNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_assertion_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_assertion_node(&self) -> Ptr<AssertionNode> { Ptr::null() }

    #[inline]
    pub unsafe fn as_back_reference_node(&self) -> Ptr<BackReferenceNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_choice_node(&self) -> Ptr<ChoiceNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_choice_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_choice_node(&self) -> Ptr<ChoiceNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_end_node(&self) -> Ptr<EndNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_end_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_end_node(&self) -> Ptr<EndNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_loop_choice_node(&self) -> Ptr<LoopChoiceNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_loop_choice_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_loop_choice_node(&self) -> Ptr<LoopChoiceNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_negative_lookaround_choice_node(&self) -> Ptr<NegativeLookaroundChoiceNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_negative_lookaround_choice_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_negative_lookaround_choice_node(&self) -> Ptr<NegativeLookaroundChoiceNode> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_text_node(&self) -> Ptr<TextNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_text_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_text_node(&self) -> Ptr<TextNode> { Ptr::null() }

    #[inline]
    pub unsafe fn as_unanchored_advance_node(&self) -> Ptr<UnanchoredAdvanceNode> { Ptr::null() }

    #[inline]
    pub unsafe fn as_negative_submatch_success(&self) -> Ptr<NegativeSubmatchSuccess> { Ptr::null() }

    #[inline(always)]
    pub unsafe fn dyn_as_seq_node(&self) -> Ptr<SeqNode> {
        Ptr::new(((*self.p().cast::<Ptr<NodeVtable>>()).as_seq_node)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn as_seq_node(&self) -> Ptr<SeqNode> { Ptr::null() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<i32, i32, i32> { self.flags }

    #[inline(always)]
    pub unsafe fn dyn_is_backtrack(&self) -> bool {
        ((*self.p().cast::<Ptr<NodeVtable>>()).is_backtrack)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_backtrack(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVtable {
    pub destroy: unsafe fn(*mut Node),
    pub delete: unsafe fn(*mut Node),
    pub accept: unsafe fn(*mut Node, *mut NodeVisitor),
    pub emit: unsafe fn(*mut Node, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut Node, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut Node) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut Node, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut Node, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut Node) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut Node) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut Node) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut Node) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut Node) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut Node) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut Node) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut Node) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut Node) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut Node) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut Node) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const Node) -> bool,
}

pub static NODE_VTABLE: rt::Const<(rt::VTable<NodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<Node>());
        },
        accept: |p0, p1| rt::pure_virtual(),
        emit: |p0, p1, p2| rt::pure_virtual(),
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        fixed_length_loop_length: |p0| unsafe { (*p0).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = (*p0).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = (*p0).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = (*p0).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = (*p0).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = (*p0).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = (*p0).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = (*p0).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = (*p0).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = (*p0).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = (*p0).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = (*p0).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = (*p0).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { (*p0).is_backtrack() },
    },
},));

rt::derives!(Node as ZoneObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqNode {
    pub base: Node,
    pub on_success: Ptr<Node>,
}

rt::derives!(SeqNode, base: Node);

impl SeqNode {
    #[inline]
    pub unsafe fn destroy(&self) { Node::destroy(self); }

    #[inline]
    pub unsafe fn new(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Self {
        let mut this = Self { base: rt::room!(Node), on_success: Ptr::null() };
        Node::construct(&this, flags, on_success.zone());
        this.vptr = Ptr::new(rt::table!(SEQ_NODE_VTABLE));
        this.on_success = on_success;
        this
    }

    #[inline]
    pub unsafe fn on_success(&self) -> Ptr<Node> { self.on_success }

    #[inline]
    pub unsafe fn fill_in_bm_info(
        &self,
        isolate: Ptr<Isolate>,
        offset: i32,
        budget: i32,
        bm: Ptr<BoyerMooreLookahead>,
        not_at_start: bool,
    ) {
        self.on_success.dyn_fill_in_bm_info(isolate, offset, budget.wrapping_sub(1), bm, not_at_start);
        if offset == 0 {
            self.set_bm_info(not_at_start, bm);
        }
    }

    #[inline]
    pub unsafe fn as_seq_node(&self) -> Ptr<Self> { self.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqNodeVtable {
    pub destroy: unsafe fn(*mut SeqNode),
    pub delete: unsafe fn(*mut SeqNode),
    pub accept: unsafe fn(*mut SeqNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut SeqNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut SeqNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut SeqNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut SeqNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut SeqNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut SeqNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut SeqNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut SeqNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut SeqNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut SeqNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut SeqNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut SeqNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut SeqNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut SeqNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut SeqNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut SeqNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const SeqNode) -> bool,
}

pub static SEQ_NODE_VTABLE: rt::Const<(rt::VTable<SeqNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SeqNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<SeqNode>());
        },
        accept: |p0, p1| rt::pure_virtual(),
        emit: |p0, p1, p2| rt::pure_virtual(),
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = (*p0).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode {
    pub base: SeqNode,
    pub data: ActionNodeUnion,
    pub action_type: ActionType,
}

rt::derives!(ActionNode, base: SeqNode);

impl ActionNode {
    #[inline]
    pub unsafe fn destroy(&self) { SeqNode::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    SET_REGISTER_FOR_LOOP,
    INCREMENT_REGISTER,
    STORE_POSITION,
    RESTORE_POSITION,
    BEGIN_POSITIVE_SUBMATCH,
    BEGIN_NEGATIVE_SUBMATCH,
    POSITIVE_SUBMATCH_SUCCESS,
    EMPTY_MATCH_CHECK,
    CLEAR_CAPTURES,
    EATS_AT_LEAST,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeUnion {
    pub u_submatch: ActionNodeUnionStruct_4,
}

impl ActionNodeUnion {
    #[inline(always)]
    pub unsafe fn u_simple(&self) -> Ptr<ActionNodeUnionStruct> {
        Ptr::new(&raw const self.u_submatch as *mut ActionNodeUnionStruct)
    }

    #[inline(always)]
    pub unsafe fn u_empty_match_check(&self) -> Ptr<ActionNodeUnionStruct_2> {
        Ptr::new(&raw const self.u_submatch as *mut ActionNodeUnionStruct_2)
    }

    #[inline(always)]
    pub unsafe fn u_eats_at_least(&self) -> Ptr<ActionNodeUnionStruct_3> {
        Ptr::new(&raw const self.u_submatch as *mut ActionNodeUnionStruct_3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeUnionStruct {
    pub register_from: i32,
    pub register_to: i32,
    pub value: i32,
    /// Only used for STORE_POSITION; null for implicit capture 0.
    pub capture: Ptr<Capture>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeUnionStruct_4 {
    pub stack_pointer_register: i32,
    pub current_position_register: i32,
    pub clear_register_count: i32,
    pub clear_register_from: i32,
    /// Only used for positive submatch.
    pub success_node: Ptr<ActionNode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeUnionStruct_2 {
    pub start_register: i32,
    pub repetition_register: i32,
    pub repetition_limit: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeUnionStruct_3 {
    pub characters: i32,
}

impl ActionNode {
    #[inline]
    pub unsafe fn as_action_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn action_type(&self) -> ActionType { self.action_type }

    /// TODO(erikcorry): We should allow some action nodes in fixed length loops.
    #[inline]
    pub unsafe fn fixed_length_loop_length(&self) -> i32 { Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS }

    #[inline]
    // DCHECK_EQ(action_type(), BEGIN_POSITIVE_SUBMATCH);
    pub unsafe fn success_node(&self) -> Ptr<Self> { self.data.u_submatch.success_node }

    #[inline]
    // DCHECK_EQ(action_type(), EATS_AT_LEAST);
    pub unsafe fn stored_eats_at_least(&self) -> i32 { self.data.u_eats_at_least().characters }

    #[inline]
    pub unsafe fn mentions(&self, reg: i32) -> bool { is_in_range(reg, self.register_from(), self.register_to()) }

    #[inline]
    // DCHECK(action_type() == SET_REGISTER_FOR_LOOP);
    pub unsafe fn value(&self) -> i32 { self.data.u_simple().value }

    #[inline]
    pub unsafe fn is_simple_action(&self) -> bool {
        matches!(self.action_type(), ActionType::STORE_POSITION)
            || matches!(self.action_type(), ActionType::RESTORE_POSITION)
            || matches!(self.action_type(), ActionType::INCREMENT_REGISTER)
            || matches!(self.action_type(), ActionType::SET_REGISTER_FOR_LOOP)
            || matches!(self.action_type(), ActionType::CLEAR_CAPTURES)
    }

    /// Register/capture updates only: no input consumed, no repositioning, no
    /// flag changes.
    #[inline]
    pub unsafe fn is_register_only_action(&self) -> bool {
        matches!(self.action_type(), ActionType::EATS_AT_LEAST)
            || matches!(self.action_type(), ActionType::STORE_POSITION)
            || matches!(self.action_type(), ActionType::INCREMENT_REGISTER)
            || matches!(self.action_type(), ActionType::SET_REGISTER_FOR_LOOP)
            || matches!(self.action_type(), ActionType::CLEAR_CAPTURES)
    }

    #[inline]
    // DCHECK(is_simple_action());
    pub unsafe fn register_from(&self) -> i32 { self.data.u_simple().register_from }

    #[inline]
    pub unsafe fn register_to(&self) -> i32 { self.data.u_simple().register_to }

    #[inline]
    pub unsafe fn new(action_type: ActionType, on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), data: rt::room!(ActionNodeUnion), action_type };
        this.vptr = Ptr::new(rt::table!(ACTION_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        action_type: ActionType,
        on_success: Ptr<Node>,
        flags: Flags<i32, i32, i32>,
        from: i32,
        to: i32,
        value: i32,
    ) {
        *self.p().cast::<SeqNode>().m() = SeqNode::new(on_success, flags);
        self.m().vptr = Ptr::new(rt::table!(ACTION_NODE_VTABLE));
        self.m().action_type = action_type;
        self.data.u_simple().m().register_from = from;
        self.data.u_simple().m().register_to = if to == -1 { from } else { to };
        self.data.u_simple().m().value = value;
        rt::dcheck!(self.is_simple_action());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNodeVtable {
    pub destroy: unsafe fn(*mut ActionNode),
    pub delete: unsafe fn(*mut ActionNode),
    pub accept: unsafe fn(*mut ActionNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut ActionNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut ActionNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut ActionNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut ActionNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut ActionNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut ActionNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut ActionNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut ActionNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut ActionNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut ActionNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut ActionNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut ActionNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut ActionNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut ActionNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut ActionNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut ActionNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const ActionNode) -> bool,
}

pub static ACTION_NODE_VTABLE: rt::Const<(rt::VTable<ActionNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActionNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ActionNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { (*p0).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = (*p0).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut SeqNode).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextNode {
    pub base: SeqNode,
    pub elms: Ptr<ZoneList<TextElement>>,
    pub read_backward: bool,
}

rt::derives!(TextNode, base: SeqNode);

impl TextNode {
    #[inline]
    pub unsafe fn destroy(&self) { SeqNode::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextEmitPassType {
    /// Check for characters that can never match.
    NON_LATIN1_MATCH,
    /// Case-dependent single character check.
    SIMPLE_CHARACTER_MATCH,
    /// Check characters that have no case equivs.
    NON_LETTER_CHARACTER_MATCH,
    /// Case-independent single character check.
    CASE_CHARACTER_MATCH,
    /// Character class.
    CHARACTER_CLASS_MATCH,
}

impl TextNode {
    #[inline]
    pub unsafe fn new(
        elms: Ptr<ZoneList<TextElement>>,
        read_backward: bool,
        on_success: Ptr<Node>,
        flags: Flags<i32, i32, i32>,
    ) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), elms, read_backward };
        this.vptr = Ptr::new(rt::table!(TEXT_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        that: Ptr<ClassRanges>,
        read_backward: bool,
        on_success: Ptr<Node>,
        flags: Flags<i32, i32, i32>,
    ) {
        *self.p().cast::<SeqNode>().m() = SeqNode::new(on_success, flags);
        self.m().vptr = Ptr::new(rt::table!(TEXT_NODE_VTABLE));
        self.m().elms = self.zone().make(ZoneList::<TextElement>::new(1, self.zone()));
        self.m().read_backward = read_backward;
        (*self.elms).add(Ptr::to(&mut TextElement::from_class_ranges(that)), self.zone());
    }

    #[inline]
    pub unsafe fn as_text_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<ZoneList<TextElement>> { self.elms }

    #[inline]
    pub unsafe fn read_backward(&self) -> bool { self.read_backward }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextNodeVtable {
    pub destroy: unsafe fn(*mut TextNode),
    pub delete: unsafe fn(*mut TextNode),
    pub accept: unsafe fn(*mut TextNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut TextNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut TextNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut TextNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut TextNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut TextNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut TextNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut TextNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut TextNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut TextNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut TextNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut TextNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut TextNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut TextNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut TextNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut TextNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut TextNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const TextNode) -> bool,
}

pub static TEXT_NODE_VTABLE: rt::Const<(rt::VTable<TextNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TextNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<TextNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { (*p0).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = (*p0).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = (*p0).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut SeqNode).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionNode {
    pub base: SeqNode,
    pub assertion_type: AssertionNodeAssertionType,
}

rt::derives!(AssertionNode, base: SeqNode);

impl AssertionNode {
    #[inline]
    pub unsafe fn destroy(&self) { SeqNode::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssertionNodeAssertionType {
    AT_END,
    AT_START,
    AT_BOUNDARY,
    AT_NON_BOUNDARY,
    AFTER_NEWLINE,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IfPrevious {
    IsNonWord,
    IsWord,
}

impl AssertionNode {
    #[inline]
    pub unsafe fn at_end(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Ptr<Self> {
        on_success.zone().make(Self::new(AssertionNodeAssertionType::AT_END, on_success, flags))
    }

    #[inline]
    pub unsafe fn at_start(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Ptr<Self> {
        on_success.zone().make(Self::new(AssertionNodeAssertionType::AT_START, on_success, flags))
    }

    #[inline]
    pub unsafe fn at_boundary(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Ptr<Self> {
        on_success.zone().make(Self::new(AssertionNodeAssertionType::AT_BOUNDARY, on_success, flags))
    }

    #[inline]
    pub unsafe fn at_non_boundary(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Ptr<Self> {
        on_success.zone().make(Self::new(AssertionNodeAssertionType::AT_NON_BOUNDARY, on_success, flags))
    }

    #[inline]
    pub unsafe fn after_newline(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Ptr<Self> {
        on_success.zone().make(Self::new(AssertionNodeAssertionType::AFTER_NEWLINE, on_success, flags))
    }

    #[inline]
    pub unsafe fn as_assertion_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn assertion_type(&self) -> AssertionNodeAssertionType { self.assertion_type }

    #[inline]
    pub unsafe fn new(t: AssertionNodeAssertionType, on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), assertion_type: t };
        this.vptr = Ptr::new(rt::table!(ASSERTION_NODE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionNodeVtable {
    pub destroy: unsafe fn(*mut AssertionNode),
    pub delete: unsafe fn(*mut AssertionNode),
    pub accept: unsafe fn(*mut AssertionNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut AssertionNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut AssertionNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut AssertionNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut AssertionNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut AssertionNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut AssertionNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut AssertionNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut AssertionNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut AssertionNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut AssertionNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut AssertionNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut AssertionNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut AssertionNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut AssertionNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut AssertionNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut AssertionNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const AssertionNode) -> bool,
}

pub static ASSERTION_NODE_VTABLE: rt::Const<(rt::VTable<AssertionNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssertionNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AssertionNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = (*p0).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut SeqNode).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReferenceNode {
    pub base: SeqNode,
    pub start_reg: i32,
    pub end_reg: i32,
    pub read_backward: bool,
}

rt::derives!(BackReferenceNode, base: SeqNode);

impl BackReferenceNode {
    #[inline]
    pub unsafe fn destroy(&self) { SeqNode::destroy(self); }

    #[inline]
    pub unsafe fn new(
        start_reg: i32,
        end_reg: i32,
        read_backward: bool,
        on_success: Ptr<Node>,
        flags: Flags<i32, i32, i32>,
    ) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), start_reg, end_reg, read_backward };
        this.vptr = Ptr::new(rt::table!(BACK_REFERENCE_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn as_back_reference_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn read_backward(&self) -> bool { self.read_backward }

    #[inline]
    pub unsafe fn get_quick_check_details(
        &self,
        details: Ptr<QuickCheckDetails>,
        compiler: Ptr<Compiler>,
        characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReferenceNodeVtable {
    pub destroy: unsafe fn(*mut BackReferenceNode),
    pub delete: unsafe fn(*mut BackReferenceNode),
    pub accept: unsafe fn(*mut BackReferenceNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut BackReferenceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details:
        unsafe fn(*mut BackReferenceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut BackReferenceNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut BackReferenceNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut BackReferenceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut BackReferenceNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut BackReferenceNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut BackReferenceNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut BackReferenceNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut BackReferenceNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut BackReferenceNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut BackReferenceNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut BackReferenceNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut BackReferenceNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut BackReferenceNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut BackReferenceNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const BackReferenceNode) -> bool,
}

pub static BACK_REFERENCE_NODE_VTABLE: rt::Const<(rt::VTable<BackReferenceNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackReferenceNodeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BackReferenceNode>());
            },
            accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
            emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
            get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
            get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
                p_.raw()
            },
            fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            as_end_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_end_node();
                p_.raw()
            },
            as_action_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_action_node();
                p_.raw()
            },
            as_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
                p_.raw()
            },
            as_loop_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
                p_.raw()
            },
            as_negative_lookaround_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
                p_.raw()
            },
            as_back_reference_node: |p0| unsafe {
                let p_ = (*p0).as_back_reference_node();
                p_.raw()
            },
            as_assertion_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
                p_.raw()
            },
            as_text_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_text_node();
                p_.raw()
            },
            as_unanchored_advance_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
                p_.raw()
            },
            as_negative_submatch_success: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
                p_.raw()
            },
            as_seq_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut SeqNode).as_seq_node();
                p_.raw()
            },
            is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnanchoredAdvanceNode {
    pub base: SeqNode,
}

rt::derives!(UnanchoredAdvanceNode, base: SeqNode);

impl UnanchoredAdvanceNode {
    #[inline]
    pub unsafe fn destroy(&self) { SeqNode::destroy(self); }

    #[inline]
    pub unsafe fn new(on_success: Ptr<Node>, flags: Flags<i32, i32, i32>) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags) };
        this.vptr = Ptr::new(rt::table!(UNANCHORED_ADVANCE_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn as_unanchored_advance_node(&self) -> Ptr<Self> { self.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnanchoredAdvanceNodeVtable {
    pub destroy: unsafe fn(*mut UnanchoredAdvanceNode),
    pub delete: unsafe fn(*mut UnanchoredAdvanceNode),
    pub accept: unsafe fn(*mut UnanchoredAdvanceNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut UnanchoredAdvanceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details:
        unsafe fn(*mut UnanchoredAdvanceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut UnanchoredAdvanceNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut UnanchoredAdvanceNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut UnanchoredAdvanceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const UnanchoredAdvanceNode) -> bool,
}

pub static UNANCHORED_ADVANCE_NODE_VTABLE: rt::Const<(rt::VTable<UnanchoredAdvanceNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnanchoredAdvanceNodeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<UnanchoredAdvanceNode>());
            },
            accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
            emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
            get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
            get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
                p_.raw()
            },
            fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            as_end_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_end_node();
                p_.raw()
            },
            as_action_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_action_node();
                p_.raw()
            },
            as_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
                p_.raw()
            },
            as_loop_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
                p_.raw()
            },
            as_negative_lookaround_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
                p_.raw()
            },
            as_back_reference_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
                p_.raw()
            },
            as_assertion_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
                p_.raw()
            },
            as_text_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_text_node();
                p_.raw()
            },
            as_unanchored_advance_node: |p0| unsafe {
                let p_ = (*p0).as_unanchored_advance_node();
                p_.raw()
            },
            as_negative_submatch_success: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
                p_.raw()
            },
            as_seq_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut SeqNode).as_seq_node();
                p_.raw()
            },
            is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndNode {
    pub base: Node,
    pub action: EndNodeAction,
}

rt::derives!(EndNode, base: Node);

impl EndNode {
    #[inline]
    pub unsafe fn destroy(&self) { Node::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EndNodeAction {
    ACCEPT,
    BACKTRACK,
    NEGATIVE_SUBMATCH_SUCCESS,
}

impl EndNode {
    #[inline]
    pub unsafe fn construct(&self, action: EndNodeAction, flags: Flags<i32, i32, i32>, zone: Ptr<Zone>) {
        Node::construct(self, flags, zone);
        self.m().vptr = Ptr::new(rt::table!(END_NODE_VTABLE));
        self.m().action = action;
        let large = EatsAtLeastInfo::with_eats(Node::LARGE_EATS_AT_LEAST_VALUE as u8);
        if matches!(action, EndNodeAction::BACKTRACK) {
            self.set_eats_at_least_info(large);
        }
    }

    #[inline]
    pub unsafe fn as_end_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn fill_in_bm_info(
        &self,
        isolate: Ptr<Isolate>,
        offset: i32,
        budget: i32,
        bm: Ptr<BoyerMooreLookahead>,
        not_at_start: bool,
    ) {
    }

    #[inline]
    pub unsafe fn action(&self) -> EndNodeAction { self.action }

    #[inline]
    pub unsafe fn is_backtrack(&self) -> bool { matches!(self.action, EndNodeAction::BACKTRACK) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndNodeVtable {
    pub destroy: unsafe fn(*mut EndNode),
    pub delete: unsafe fn(*mut EndNode),
    pub accept: unsafe fn(*mut EndNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut EndNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut EndNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut EndNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut EndNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut EndNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut EndNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut EndNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut EndNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut EndNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut EndNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut EndNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut EndNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut EndNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut EndNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut EndNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut EndNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const EndNode) -> bool,
}

pub static END_NODE_VTABLE: rt::Const<(rt::VTable<EndNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = (*p0).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { (*p0).is_backtrack() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeSubmatchSuccess {
    pub base: Node,
    pub action: EndNodeAction,
    pub stack_pointer_register: i32,
    pub current_position_register: i32,
    pub clear_capture_count: i32,
    pub clear_capture_start: i32,
}

rt::derives!(NegativeSubmatchSuccess, base: Node);

impl NegativeSubmatchSuccess {
    #[inline]
    pub unsafe fn destroy(&self) { self.p().cast::<EndNode>().destroy(); }

    #[inline]
    pub unsafe fn new(
        stack_pointer_reg: i32,
        position_reg: i32,
        clear_capture_count: i32,
        clear_capture_start: i32,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(Node),
            action: EndNodeAction::ACCEPT,
            stack_pointer_register: 0,
            current_position_register: 0,
            clear_capture_count: 0,
            clear_capture_start: 0,
        };
        this.p().cast::<EndNode>().construct(EndNodeAction::NEGATIVE_SUBMATCH_SUCCESS, flags, zone);
        this.vptr = Ptr::new(rt::table!(NEGATIVE_SUBMATCH_SUCCESS_VTABLE));
        this.stack_pointer_register = stack_pointer_reg;
        this.current_position_register = position_reg;
        this.clear_capture_count = clear_capture_count;
        this.clear_capture_start = clear_capture_start;
        this
    }

    #[inline]
    pub unsafe fn as_negative_submatch_success(&self) -> Ptr<Self> { self.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeSubmatchSuccessVtable {
    pub destroy: unsafe fn(*mut NegativeSubmatchSuccess),
    pub delete: unsafe fn(*mut NegativeSubmatchSuccess),
    pub accept: unsafe fn(*mut NegativeSubmatchSuccess, *mut NodeVisitor),
    pub emit: unsafe fn(*mut NegativeSubmatchSuccess, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details:
        unsafe fn(*mut NegativeSubmatchSuccess, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut NegativeSubmatchSuccess) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut NegativeSubmatchSuccess, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info:
        unsafe fn(*mut NegativeSubmatchSuccess, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node:
        unsafe fn(*mut NegativeSubmatchSuccess) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const NegativeSubmatchSuccess) -> bool,
}

pub static NEGATIVE_SUBMATCH_SUCCESS_VTABLE: rt::Const<(rt::VTable<NegativeSubmatchSuccessVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NegativeSubmatchSuccessVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<NegativeSubmatchSuccess>());
            },
            accept: |p0, p1| unsafe { Ptr::new(p0 as *mut EndNode).accept(Ptr::new(p1)) },
            emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
            get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut EndNode).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
            get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
                p_.raw()
            },
            fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut EndNode).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            as_end_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut EndNode).as_end_node();
                p_.raw()
            },
            as_action_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_action_node();
                p_.raw()
            },
            as_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_choice_node();
                p_.raw()
            },
            as_loop_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
                p_.raw()
            },
            as_negative_lookaround_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
                p_.raw()
            },
            as_back_reference_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
                p_.raw()
            },
            as_assertion_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
                p_.raw()
            },
            as_text_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_text_node();
                p_.raw()
            },
            as_unanchored_advance_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
                p_.raw()
            },
            as_negative_submatch_success: |p0| unsafe {
                let p_ = (*p0).as_negative_submatch_success();
                p_.raw()
            },
            as_seq_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_seq_node();
                p_.raw()
            },
            is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut EndNode).is_backtrack() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guard {
    pub reg: i32,
    pub op: GuardRelation,
    pub value: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GuardRelation {
    LT,
    GEQ,
}

impl Guard {
    #[inline]
    pub unsafe fn new(reg: i32, op: GuardRelation, value: i32) -> Self { Self { reg, op, value } }

    #[inline]
    pub unsafe fn reg(self) -> i32 { self.reg }

    #[inline]
    pub unsafe fn op(self) -> GuardRelation { self.op }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardedAlternative {
    pub node: Ptr<Node>,
    /// TODO(pthier): There are currently no uses of multiple guards. Consider
    /// removing the ZoneList.
    pub guards: Ptr<ZoneList<Ptr<Guard>>>,
}

impl GuardedAlternative {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node, guards: Ptr::null() } }

    #[inline]
    pub unsafe fn node(self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn guards(self) -> Ptr<ZoneList<Ptr<Guard>>> { self.guards }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChoiceNode {
    pub base: Node,
    pub alternatives: Ptr<ZoneList<GuardedAlternative>>,
    /// If true, this node is never checked at the start of the input.
    /// Allows a new trace to start with at_start() set to false.
    pub not_at_start: bool,
    pub being_calculated: bool,
}

rt::derives!(ChoiceNode, base: Node);

impl ChoiceNode {
    #[inline]
    pub unsafe fn destroy(&self) { Node::destroy(self); }

    #[inline]
    pub unsafe fn new(expected_size: i32, flags: Flags<i32, i32, i32>, zone: Ptr<Zone>) -> Self {
        let mut this =
            Self { base: rt::room!(Node), alternatives: Ptr::null(), not_at_start: false, being_calculated: false };
        Node::construct(&this, flags, zone);
        this.vptr = Ptr::new(rt::table!(CHOICE_NODE_VTABLE));
        this.alternatives = zone.make(ZoneList::<GuardedAlternative>::new(expected_size, zone));
        this.not_at_start = false;
        this.being_calculated = false;
        this
    }

    #[inline]
    pub unsafe fn as_choice_node(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn add_alternative(&self, node: GuardedAlternative) {
        (*self.alternatives()).add(node.p(), self.zone());
    }

    #[inline]
    pub unsafe fn alternatives(&self) -> Ptr<ZoneList<GuardedAlternative>> { self.alternatives }

    #[inline]
    pub unsafe fn not_at_start(&self) -> bool { self.not_at_start }

    #[inline]
    pub unsafe fn set_not_at_start(&self) { self.m().not_at_start = true; }

    #[inline(always)]
    pub unsafe fn dyn_try_to_emit_quick_check_for_alternative(&self, is_first: bool) -> bool {
        ((*self.p().cast::<Ptr<ChoiceNodeVtable>>()).try_to_emit_quick_check_for_alternative)(self.p().raw(), is_first)
    }

    #[inline]
    pub unsafe fn try_to_emit_quick_check_for_alternative(&self, is_first: bool) -> bool { true }

    #[inline(always)]
    pub unsafe fn dyn_read_backward(&self) -> bool {
        ((*self.p().cast::<Ptr<ChoiceNodeVtable>>()).read_backward)(self.p().raw())
    }

    #[inline]
    pub unsafe fn read_backward(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChoiceNodeVtable {
    pub destroy: unsafe fn(*mut ChoiceNode),
    pub delete: unsafe fn(*mut ChoiceNode),
    pub accept: unsafe fn(*mut ChoiceNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut ChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut ChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut ChoiceNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut ChoiceNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut ChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut ChoiceNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut ChoiceNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut ChoiceNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut ChoiceNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut ChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut ChoiceNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut ChoiceNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut ChoiceNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut ChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut ChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut ChoiceNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const ChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut ChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const ChoiceNode) -> bool,
}

pub static CHOICE_NODE_VTABLE: rt::Const<(rt::VTable<ChoiceNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ChoiceNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ChoiceNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = (*p0).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
        try_to_emit_quick_check_for_alternative: |p0, p1| unsafe { (*p0).try_to_emit_quick_check_for_alternative(p1) },
        read_backward: |p0| unsafe { (*p0).read_backward() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeLookaroundChoiceNode {
    pub base: ChoiceNode,
}

rt::derives!(NegativeLookaroundChoiceNode, base: ChoiceNode);

impl NegativeLookaroundChoiceNode {
    #[inline]
    pub unsafe fn destroy(&self) { ChoiceNode::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        this_must_fail: GuardedAlternative,
        then_do_this: GuardedAlternative,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) {
        let made = ChoiceNode::new(2, flags, zone);
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(ChoiceNode, being_calculated) + size_of::<bool>(),
        );
        self.m().vptr = Ptr::new(rt::table!(NEGATIVE_LOOKAROUND_CHOICE_NODE_VTABLE));
        self.add_alternative(this_must_fail);
        self.add_alternative(then_do_this);
    }

    #[inline]
    pub unsafe fn fill_in_bm_info(
        &self,
        isolate: Ptr<Isolate>,
        offset: i32,
        budget: i32,
        bm: Ptr<BoyerMooreLookahead>,
        not_at_start: bool,
    ) {
        self.continue_node().dyn_fill_in_bm_info(isolate, offset, budget.wrapping_sub(1), bm, not_at_start);
        if offset == 0 {
            self.set_bm_info(not_at_start, bm);
        }
    }

    pub const LOOKAROUND_INDEX: i32 = 0;

    pub const CONTINUE_INDEX: i32 = 1;

    #[inline]
    pub unsafe fn lookaround_node(&self) -> Ptr<Node> { self.alternatives().at(Self::LOOKAROUND_INDEX).node() }

    #[inline]
    pub unsafe fn continue_node(&self) -> Ptr<Node> { self.alternatives().at(Self::CONTINUE_INDEX).node() }

    /// For a negative lookahead we don't emit the quick check for the
    /// alternative that is expected to fail.  This is because quick check code
    /// starts by loading enough characters for the alternative that takes fewest
    /// characters, but on a negative lookahead the negative branch did not take
    /// part in that calculation (eats_at_least) so the assumptions don't hold.
    #[inline]
    pub unsafe fn try_to_emit_quick_check_for_alternative(&self, is_first: bool) -> bool { !is_first }

    #[inline]
    pub unsafe fn as_negative_lookaround_choice_node(&self) -> Ptr<Self> { self.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeLookaroundChoiceNodeVtable {
    pub destroy: unsafe fn(*mut NegativeLookaroundChoiceNode),
    pub delete: unsafe fn(*mut NegativeLookaroundChoiceNode),
    pub accept: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details:
        unsafe fn(*mut NegativeLookaroundChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut NegativeLookaroundChoiceNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info:
        unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node:
        unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const NegativeLookaroundChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut NegativeLookaroundChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const NegativeLookaroundChoiceNode) -> bool,
}

pub static NEGATIVE_LOOKAROUND_CHOICE_NODE_VTABLE: rt::Const<(rt::VTable<NegativeLookaroundChoiceNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NegativeLookaroundChoiceNodeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<NegativeLookaroundChoiceNode>());
            },
            accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
            emit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ChoiceNode).emit(Ptr::new(p1), Ptr::new(p2)) },
            get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
            get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
                p_.raw()
            },
            fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
            },
            as_end_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_end_node();
                p_.raw()
            },
            as_action_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_action_node();
                p_.raw()
            },
            as_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut ChoiceNode).as_choice_node();
                p_.raw()
            },
            as_loop_choice_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_loop_choice_node();
                p_.raw()
            },
            as_negative_lookaround_choice_node: |p0| unsafe {
                let p_ = (*p0).as_negative_lookaround_choice_node();
                p_.raw()
            },
            as_back_reference_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
                p_.raw()
            },
            as_assertion_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
                p_.raw()
            },
            as_text_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_text_node();
                p_.raw()
            },
            as_unanchored_advance_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
                p_.raw()
            },
            as_negative_submatch_success: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
                p_.raw()
            },
            as_seq_node: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Node).as_seq_node();
                p_.raw()
            },
            is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
            try_to_emit_quick_check_for_alternative: |p0, p1| unsafe {
                (*p0).try_to_emit_quick_check_for_alternative(p1)
            },
            read_backward: |p0| unsafe { Ptr::new(p0 as *mut ChoiceNode).read_backward() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopChoiceNode {
    pub base: ChoiceNode,
    pub loop_node: Ptr<Node>,
    pub continue_node: Ptr<Node>,
    pub body_can_be_zero_length: bool,
    pub read_backward: bool,
    /// Memo for atomic_loop_kind.
    pub atomic_loop_kind_valid: bool,
    pub atomic_loop_kind: AtomicLoopKind,
}

rt::derives!(LoopChoiceNode, base: ChoiceNode);

impl LoopChoiceNode {
    #[inline]
    pub unsafe fn destroy(&self) { ChoiceNode::destroy(self); }

    #[inline]
    pub unsafe fn new(
        body_can_be_zero_length: bool,
        read_backward: bool,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) -> Self {
        let mut this = Self {
            base: ChoiceNode::new(2, flags, zone),
            loop_node: Ptr::null(),
            continue_node: Ptr::null(),
            body_can_be_zero_length,
            read_backward,
            atomic_loop_kind_valid: false,
            atomic_loop_kind: AtomicLoopKind::None,
        };
        this.vptr = Ptr::new(rt::table!(LOOP_CHOICE_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn loop_node(&self) -> Ptr<Node> { self.loop_node }

    #[inline]
    pub unsafe fn continue_node(&self) -> Ptr<Node> { self.continue_node }

    #[inline]
    pub unsafe fn read_backward(&self) -> bool { self.read_backward }

    #[inline]
    pub unsafe fn as_loop_choice_node(&self) -> Ptr<Self> { self.p() }

    /// The fixed match length of one body iteration, or
    /// NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS.  Meaningful when atomic_loop_kind()
    /// is not kNone (the body is then a fixed-length chain).
    #[inline]
    pub unsafe fn fixed_length_body_iteration_length(&self) -> i32 {
        self.fixed_length_loop_length_for_alternative(self.alternatives().at(0))
    }

    /// add_alternative is made private for loop nodes because alternatives
    /// should not be added freely, we need to keep track of which node
    /// goes back to the node itself.
    #[inline]
    pub unsafe fn add_alternative(&self, node: GuardedAlternative) { ChoiceNode::add_alternative(self, node); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopChoiceNodeVtable {
    pub destroy: unsafe fn(*mut LoopChoiceNode),
    pub delete: unsafe fn(*mut LoopChoiceNode),
    pub accept: unsafe fn(*mut LoopChoiceNode, *mut NodeVisitor),
    pub emit: unsafe fn(*mut LoopChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub get_quick_check_details: unsafe fn(*mut LoopChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub fixed_length_loop_length: unsafe fn(*mut LoopChoiceNode) -> i32,
    pub get_successor_of_omnivorous_text_node: unsafe fn(*mut LoopChoiceNode, *mut Compiler) -> *mut Node,
    pub fill_in_bm_info: unsafe fn(*mut LoopChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub as_end_node: unsafe fn(*mut LoopChoiceNode) -> *mut EndNode,
    pub as_action_node: unsafe fn(*mut LoopChoiceNode) -> *mut ActionNode,
    pub as_choice_node: unsafe fn(*mut LoopChoiceNode) -> *mut ChoiceNode,
    pub as_loop_choice_node: unsafe fn(*mut LoopChoiceNode) -> *mut LoopChoiceNode,
    pub as_negative_lookaround_choice_node: unsafe fn(*mut LoopChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub as_back_reference_node: unsafe fn(*mut LoopChoiceNode) -> *mut BackReferenceNode,
    pub as_assertion_node: unsafe fn(*mut LoopChoiceNode) -> *mut AssertionNode,
    pub as_text_node: unsafe fn(*mut LoopChoiceNode) -> *mut TextNode,
    pub as_unanchored_advance_node: unsafe fn(*mut LoopChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub as_negative_submatch_success: unsafe fn(*mut LoopChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub as_seq_node: unsafe fn(*mut LoopChoiceNode) -> *mut SeqNode,
    pub is_backtrack: unsafe fn(*const LoopChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut LoopChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const LoopChoiceNode) -> bool,
}

pub static LOOP_CHOICE_NODE_VTABLE: rt::Const<(rt::VTable<LoopChoiceNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopChoiceNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopChoiceNode>());
        },
        accept: |p0, p1| unsafe { (*p0).accept(Ptr::new(p1)) },
        emit: |p0, p1, p2| unsafe { (*p0).emit(Ptr::new(p1), Ptr::new(p2)) },
        get_quick_check_details: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).get_quick_check_details(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
        },
        fixed_length_loop_length: |p0| unsafe { Ptr::new(p0 as *mut Node).fixed_length_loop_length() },
        get_successor_of_omnivorous_text_node: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).get_successor_of_omnivorous_text_node(Ptr::new(p1));
            p_.raw()
        },
        fill_in_bm_info: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).fill_in_bm_info(Ptr::new(p1), p2, p3, Ptr::new(p4), p5)
        },
        as_end_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_end_node();
            p_.raw()
        },
        as_action_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_action_node();
            p_.raw()
        },
        as_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ChoiceNode).as_choice_node();
            p_.raw()
        },
        as_loop_choice_node: |p0| unsafe {
            let p_ = (*p0).as_loop_choice_node();
            p_.raw()
        },
        as_negative_lookaround_choice_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_lookaround_choice_node();
            p_.raw()
        },
        as_back_reference_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_back_reference_node();
            p_.raw()
        },
        as_assertion_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_assertion_node();
            p_.raw()
        },
        as_text_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_text_node();
            p_.raw()
        },
        as_unanchored_advance_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_unanchored_advance_node();
            p_.raw()
        },
        as_negative_submatch_success: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_negative_submatch_success();
            p_.raw()
        },
        as_seq_node: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Node).as_seq_node();
            p_.raw()
        },
        is_backtrack: |p0| unsafe { Ptr::new(p0 as *mut Node).is_backtrack() },
        try_to_emit_quick_check_for_alternative: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ChoiceNode).try_to_emit_quick_check_for_alternative(p1)
        },
        read_backward: |p0| unsafe { (*p0).read_backward() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl NodeVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(NODE_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVisitorVtable {
    pub destroy: unsafe fn(*mut NodeVisitor),
    pub delete: unsafe fn(*mut NodeVisitor),
    pub visit_end: unsafe fn(*mut NodeVisitor, *mut EndNode),
    pub visit_action: unsafe fn(*mut NodeVisitor, *mut ActionNode),
    pub visit_choice: unsafe fn(*mut NodeVisitor, *mut ChoiceNode),
    pub visit_loop_choice: unsafe fn(*mut NodeVisitor, *mut LoopChoiceNode),
    pub visit_negative_lookaround_choice: unsafe fn(*mut NodeVisitor, *mut NegativeLookaroundChoiceNode),
    pub visit_back_reference: unsafe fn(*mut NodeVisitor, *mut BackReferenceNode),
    pub visit_assertion: unsafe fn(*mut NodeVisitor, *mut AssertionNode),
    pub visit_text: unsafe fn(*mut NodeVisitor, *mut TextNode),
    pub visit_unanchored_advance: unsafe fn(*mut NodeVisitor, *mut UnanchoredAdvanceNode),
}

pub static NODE_VISITOR_VTABLE: rt::Const<(rt::VTable<NodeVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NodeVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_end: |p0, p1| rt::pure_virtual(),
        visit_action: |p0, p1| rt::pure_virtual(),
        visit_choice: |p0, p1| rt::pure_virtual(),
        visit_loop_choice: |p0, p1| rt::pure_virtual(),
        visit_negative_lookaround_choice: |p0, p1| rt::pure_virtual(),
        visit_back_reference: |p0, p1| rt::pure_virtual(),
        visit_assertion: |p0, p1| rt::pure_virtual(),
        visit_text: |p0, p1| rt::pure_virtual(),
        visit_unanchored_advance: |p0, p1| rt::pure_virtual(),
    },
},));

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-nodes.h

use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::flags::Flags;
use crate::src::base::numerics::safe_conversions::saturated_cast_u8_SaturationDefaultLimits_i32;
use crate::src::codegen::label::Label;
use crate::src::common::globals::kMinInt;
use crate::src::execution::isolate::Isolate;
use crate::src::regexp::regexp_ast::{Capture, ClassRanges, TextElement};
use crate::src::regexp::regexp_compiler::{BoyerMooreLookahead, Compiler, QuickCheckDetails, Trace};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub bits: u8,
}

impl NodeInfo {
    #[inline(always)]
    pub unsafe fn being_analyzed(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_being_analyzed(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn been_analyzed(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_been_analyzed(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    /// These bits are set of this node has to know what the preceding
    /// character was.
    #[inline(always)]
    pub unsafe fn follows_word_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_word_interest(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn follows_newline_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_newline_interest(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn follows_start_interest(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_follows_start_interest(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn at_end(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_at_end(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn visited(&self) -> bool { rt::bits_get(&raw const self.bits, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_visited(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn replacement_calculated(&self) -> bool { rt::bits_get(&raw const self.bits, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_replacement_calculated(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 7, 1, value as u8)
    }
}

impl NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    /// Sets the interests of this node to include the interests of the
    /// following node.
    #[inline]
    pub unsafe fn AddFromFollowing(this: *mut Self, that: *mut Self) {
        (*this).set_follows_word_interest((*this).follows_word_interest() | (*that).follows_word_interest());
        (*this).set_follows_newline_interest((*this).follows_newline_interest() | (*that).follows_newline_interest());
        (*this).set_follows_start_interest((*this).follows_start_interest() | (*that).follows_start_interest());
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
    pub unsafe fn new() -> Self { Self::new_u8(0) }

    #[inline]
    pub unsafe fn new_u8(eats: u8) -> Self { Self { from_possibly_start: eats, from_not_start: eats } }

    #[inline]
    pub unsafe fn SetMin(this: *mut Self, other: *const Self) {
        (*this).from_possibly_start = (*this).from_possibly_start.min((*other).from_possibly_start);
        (*this).from_not_start = (*this).from_not_start.min((*other).from_not_start);
    }

    #[inline]
    pub unsafe fn SetMax(this: *mut Self, other: i32) {
        let max = saturated_cast_u8_SaturationDefaultLimits_i32(other);
        (*this).from_possibly_start = (*this).from_possibly_start.max(max);
        (*this).from_not_start = (*this).from_not_start.max(max);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitResult {
    pub result_: EmitResult_Result_,
}

impl EmitResult {
    #[inline]
    pub unsafe fn Success() -> Self { Self::new(Self::kSuccess) }

    #[inline]
    pub unsafe fn Error() -> Self { Self::new(Self::kError) }

    #[inline]
    pub unsafe fn IsError(self) -> bool { self.result_ == Self::kError }
}

pub type EmitResult_Result_ = u32;
impl EmitResult {
    pub const kSuccess: EmitResult_Result_ = 0;
    pub const kError: EmitResult_Result_ = 1;

    #[inline]
    pub unsafe fn new(result: EmitResult_Result_) -> Self { Self { result_: result } }
}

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

/// How much of the drain epilogue ChoiceNode::EmitFixedLengthLoop emits for a
/// fixed-length greedy loop.  The drain does two independent jobs: it retries
/// the continuation at each earlier iteration boundary, and it restores the
/// input position to the loop entry once fully unwound.
///
/// kRetryAtEntry and kRestoreOnly reach the loop-exit backtrack in the same
/// state a fully-unwound kFull drain would (position restored to the loop
/// entry), so they are valid regardless of the exit target; only kOmit needs a
/// grant.  See ChooseFixedLengthLoopDrainMode for which mode each loop kind
/// gets.
pub type DrainMode = u8;
pub mod drain_mode {
    /// Emit the standard char-by-char drain (retries and restore).
    pub const kFull: u8 = 0;
    /// Interior retries are provably futile but the entry retry is not
    /// (AtomicLoopKind::kBoundary): on continuation failure, restore straight
    /// to the entry marker for a single retry there.
    pub const kRetryAtEntry: u8 = 1;
    /// Every retry is futile, entry included (AtomicLoopKind::kDisjoint); only
    /// the drain's restore job remains: on continuation failure, restore to
    /// the entry marker and take the loop-exit backtrack.
    pub const kRestoreOnly: u8 = 2;
    /// Every retry is futile and the loop-exit backtrack target tolerates the
    /// parked position (see Trace::parked_grant): skip the marker and the entire
    /// epilogue; continuation failure dispatches directly to the outer
    /// backtrack handler.
    pub const kOmit: u8 = 3;
}

/// Classification of `<fixed-length-loop><retreat-insensitive-continuation>`
/// shapes, used by Trace::Flush to skip the per-flush saved-position frame
/// and by ChoiceNode::Emit to reduce or omit the drain epilogue (see
/// DrainMode).  Computed and cached by LoopChoiceNode::atomic_loop_kind.
pub type AtomicLoopKind = u8;
pub mod atomic_loop_kind {
    pub const kNone: u8 = 0;
    /// Continuation is AT_END + ACCEPT; every retry futile.
    pub const kAtEnd: u8 = 1;
    /// Continuation always succeeds at the greedy extent (a
    /// nullable-to-ACCEPT chain, e.g. the trailing `;?` of /\w+;?/ or
    /// the `\D*` continuation of the `\d*` loop in /(\d*)(\D*)/), so
    /// the continuation never fails and the drain is 100% dead.
    /// Strictly stronger than kAtEnd (which can fail off the end);
    /// gated identically.
    pub const kTotal: u8 = 2;
    /// Continuation starts with \b over a word-character body;
    /// interior retries futile, the entry retry only with a word
    /// character proven immediately before the entry.
    pub const kBoundary: u8 = 3;
    /// Continuation's first character set is disjoint from the
    /// body's; every retry futile.
    pub const kDisjoint: u8 = 4;
}

/// What a drain-omitted atomic loop's (see AtomicLoopKind) loop-exit backtrack
/// target is known to tolerate.  Carried on the Trace; see Trace::parked_grant
/// for the full contract.
///
/// The levels are ordered from weakest to strongest permission: each one keeps
/// the previous guarantee and proves one more thing, so a stronger grant lets
/// more of the drain be omitted.  A gate accepts any level at or above the one
/// it needs.
pub type ParkedGrant = u8;
pub mod parked_grant {
    /// No permission: the exit target treats the current position as the failed
    /// attempt's start, so the loop-exit backtrack must restore it.
    pub const kNone: u8 = 0;
    /// The exit target tolerates any position -- it is the implicit search loop's
    /// advance-and-retry alternative, which rescans forward or fails -- so the
    /// loop may leave the position parked at the greedy extent.  Valid only with
    /// no pending prefix advance (cp_offset == 0), i.e. a bare `*` trailing loop:
    /// parking otherwise also skips restoring a mandatory prefix, and restart
    /// positions inside that prefix are ones this grant cannot prove futile
    /// (kParkedUniformPrefix can).
    pub const kParked: u8 = 1;
    /// As kParked, but also valid with a mandatory prefix before the trailing loop
    /// -- notably a `+` loop like /\s+$/, whose leading `\s` would otherwise force
    /// the O(n^2) restore.  Sound because the prefix is uniform (see terminology):
    /// a restart skipped inside the run re-runs it and fails at the same
    /// character, and a restart on the run's terminator fails the prefix outright.
    /// See LoopChoiceNode::ComputeSearchBodyParkedGrant.
    pub const kParkedUniformPrefix: u8 = 2;
    /// As kParkedUniformPrefix, and the prefix's last character has actually been
    /// consumed just before the loop entry (Trace::Flush materialized the pending
    /// advance).  The character left of the entry is then a known body-source
    /// character; when the body is word characters (AtomicLoopKind::kBoundary),
    /// that lets a trailing `\b` prove its own entry retry futile too -- unlocking
    /// kOmit for /\w+\b/-shaped loops.  See ChooseFixedLengthLoopDrainMode's
    /// kBoundary case.
    pub const kParkedNonEmptyUniformPrefix: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_vtable {
    pub destroy: unsafe fn(*mut Node),
    pub delete: unsafe fn(*mut Node),
    pub Accept: unsafe fn(*mut Node, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut Node, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut Node, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut Node) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut Node, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut Node, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut Node) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut Node) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut Node) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut Node) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut Node) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut Node) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut Node) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut Node) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut Node) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut Node) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut Node) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const Node) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub vptr: *const rt::Table,
    pub replacement_: *mut Node,
    pub label_: Label,
    pub flags_: Flags<i32>,
    pub on_work_list_: bool,
    pub info_: NodeInfo,
    /// Saved values for EatsAtLeast results, to avoid recomputation. Filled in
    /// during analysis (valid if info_.been_analyzed is true).
    pub eats_at_least_: EatsAtLeastInfo,
    /// This variable keeps track of how many times code has been generated for
    /// this node (in different traces).  We don't keep track of where the
    /// generated code is located unless the code is generated at the start of
    /// a trace, in which case it is generic and can be reused by flushing the
    /// deferred operations in the current trace and generating a goto.
    pub trace_count_: i32,
    pub bm_info_: [*mut BoyerMooreLookahead; 2],
    pub zone_: *mut Zone,
}

pub static Node_VTABLE: rt::Const<(rt::VTable<Node_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Node_vtable {
        destroy: Node::dtor,
        delete: |p0| unsafe {
            Node::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<Node>());
        },
        Accept: |p0, p1| rt::pure_virtual(),
        Emit: |p0, p1, p2| rt::pure_virtual(),
        GetQuickCheckDetails: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        FixedLengthLoopLength: Node::FixedLengthLoopLength,
        GetSuccessorOfOmnivorousTextNode: Node::GetSuccessorOfOmnivorousTextNode,
        FillInBMInfo: Node::FillInBMInfo,
        AsEndNode: Node::AsEndNode,
        AsActionNode: Node::AsActionNode,
        AsChoiceNode: Node::AsChoiceNode,
        AsLoopChoiceNode: Node::AsLoopChoiceNode,
        AsNegativeLookaroundChoiceNode: Node::AsNegativeLookaroundChoiceNode,
        AsBackReferenceNode: Node::AsBackReferenceNode,
        AsAssertionNode: Node::AsAssertionNode,
        AsTextNode: Node::AsTextNode,
        AsUnanchoredAdvanceNode: Node::AsUnanchoredAdvanceNode,
        AsNegativeSubmatchSuccess: Node::AsNegativeSubmatchSuccess,
        AsSeqNode: Node::AsSeqNode,
        IsBacktrack: Node::IsBacktrack,
    },
},));

impl Node {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flags: Flags<i32>, zone: *mut Zone) {
        (*this).vptr = &raw const Node_VTABLE.0.0.slots as *const rt::Table;
        (*this).replacement_ = std::ptr::null_mut::<Self>();
        (*this).label_ = Label::new();
        (*this).flags_ = flags;
        (*this).on_work_list_ = false;
        (*this).info_ = NodeInfo::new();
        (*this).eats_at_least_ = EatsAtLeastInfo::new();
        (*this).trace_count_ = 0;
        (*this).zone_ = zone;
        (*this).bm_info_[1] = std::ptr::null_mut::<BoyerMooreLookahead>();
        (*this).bm_info_[0] = std::ptr::null_mut::<BoyerMooreLookahead>();
    }

    pub const kLargeEatsAtLeastValue: u32 = 255;

    pub const kNodeIsTooComplexForFixedLengthLoops: i32 = kMinInt;

    #[inline]
    pub unsafe fn FixedLengthLoopLength(this: *mut Self) -> i32 { Self::kNodeIsTooComplexForFixedLengthLoops }

    /// Only returns the successor for a text node of length 1 that matches any
    /// character and that has no guards on it.
    #[inline]
    pub unsafe fn GetSuccessorOfOmnivorousTextNode(this: *mut Self, compiler: *mut Compiler) -> *mut Self {
        std::ptr::null_mut::<Self>()
    }

    /// Collects information on the possible code units (mod 128) that can match if
    /// we look forward.  This is used for a Boyer-Moore-like string searching
    /// implementation.  TODO(erikcorry):  This should share more code with
    /// EatsAtLeast, GetQuickCheckDetails.  The budget argument is used to limit
    /// the number of nodes we are willing to look at in order to create this data.
    pub const kRecursionBudget: i32 = 200;

    #[inline]
    pub unsafe fn FillInBMInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
    }

    /// We want to avoid recalculating the lookahead info, so we store it on the
    /// node.  Only info that is for this node is stored.  We can tell that the
    /// info is for this node when offset == 0, so the information is calculated
    /// relative to this node.
    #[inline]
    pub unsafe fn SaveBMInfo(this: *mut Self, bm: *mut BoyerMooreLookahead, not_at_start: bool, offset: i32) {
        if offset == 0 {
            Self::set_bm_info(this, not_at_start, bm);
        }
    }

    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label_ }

    /// If non-generic code is generated for a node (i.e. the node is not at the
    /// start of the trace) then it cannot be reused.  This variable sets a limit
    /// on how often we allow that to happen before we insist on starting a new
    /// trace and generating generic code for a node that can be reused by flushing
    /// the deferred actions in the current trace and generating a goto.
    pub const kMaxCopiesCodeGenerated: i32 = 10;

    #[inline]
    pub unsafe fn on_work_list(this: *mut Self) -> bool { (*this).on_work_list_ }

    #[inline]
    pub unsafe fn set_on_work_list(this: *mut Self, value: bool) { (*this).on_work_list_ = value; }

    #[inline]
    pub unsafe fn info(this: *mut Self) -> *mut NodeInfo { &raw mut (*this).info_ }

    #[inline]
    pub unsafe fn eats_at_least_info(this: *const Self) -> *const EatsAtLeastInfo { &raw const (*this).eats_at_least_ }

    #[inline]
    pub unsafe fn set_eats_at_least_info(this: *mut Self, eats_at_least: EatsAtLeastInfo) {
        (*this).eats_at_least_ = eats_at_least;
    }

    /// TODO(v8:10441): This is a hacky way to avoid exponential code size growth
    /// for very large choice nodes that can be generated by unicode property
    /// escapes. In order to avoid inlining (i.e. trace recursion), we pretend to
    /// have generated the maximum count of code copies already.
    /// We should instead fix this properly, e.g. by using the code size budget
    /// (flush_budget) or by generating property escape matches as calls to a C
    /// function.
    #[inline]
    pub unsafe fn SetDoNotInline(this: *mut Self) { (*this).trace_count_ = Self::kMaxCopiesCodeGenerated; }

    #[inline]
    pub unsafe fn bm_info(this: *mut Self, not_at_start: bool) -> *mut BoyerMooreLookahead {
        *(&raw mut (*this).bm_info_ as *mut *mut BoyerMooreLookahead)
            .offset(if not_at_start { 1i32 } else { 0i32 } as isize)
    }

    #[inline]
    pub unsafe fn AsActionNode(this: *mut Self) -> *mut ActionNode { std::ptr::null_mut::<ActionNode>() }

    #[inline]
    pub unsafe fn AsAssertionNode(this: *mut Self) -> *mut AssertionNode { std::ptr::null_mut::<AssertionNode>() }

    #[inline]
    pub unsafe fn AsBackReferenceNode(this: *mut Self) -> *mut BackReferenceNode {
        std::ptr::null_mut::<BackReferenceNode>()
    }

    #[inline]
    pub unsafe fn AsChoiceNode(this: *mut Self) -> *mut ChoiceNode { std::ptr::null_mut::<ChoiceNode>() }

    #[inline]
    pub unsafe fn AsEndNode(this: *mut Self) -> *mut EndNode { std::ptr::null_mut::<EndNode>() }

    #[inline]
    pub unsafe fn AsLoopChoiceNode(this: *mut Self) -> *mut LoopChoiceNode { std::ptr::null_mut::<LoopChoiceNode>() }

    #[inline]
    pub unsafe fn AsNegativeLookaroundChoiceNode(this: *mut Self) -> *mut NegativeLookaroundChoiceNode {
        std::ptr::null_mut::<NegativeLookaroundChoiceNode>()
    }

    #[inline]
    pub unsafe fn AsTextNode(this: *mut Self) -> *mut TextNode { std::ptr::null_mut::<TextNode>() }

    #[inline]
    pub unsafe fn AsUnanchoredAdvanceNode(this: *mut Self) -> *mut UnanchoredAdvanceNode {
        std::ptr::null_mut::<UnanchoredAdvanceNode>()
    }

    #[inline]
    pub unsafe fn AsNegativeSubmatchSuccess(this: *mut Self) -> *mut NegativeSubmatchSuccess {
        std::ptr::null_mut::<NegativeSubmatchSuccess>()
    }

    #[inline]
    pub unsafe fn AsSeqNode(this: *mut Self) -> *mut SeqNode { std::ptr::null_mut::<SeqNode>() }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32> { (*this).flags_ }

    #[inline]
    pub unsafe fn IsBacktrack(this: *const Self) -> bool { false }
}

pub type Node_LimitResult = u32;
impl Node {
    pub const DONE: Node_LimitResult = 0;
    pub const CONTINUE: Node_LimitResult = 1;
    pub const FAILED: Node_LimitResult = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqNode {
    pub base: Node,
    pub on_success_: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqNode_vtable {
    pub destroy: unsafe fn(*mut SeqNode),
    pub delete: unsafe fn(*mut SeqNode),
    pub Accept: unsafe fn(*mut SeqNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut SeqNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut SeqNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut SeqNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut SeqNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut SeqNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut SeqNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut SeqNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut SeqNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut SeqNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut SeqNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut SeqNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut SeqNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut SeqNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut SeqNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut SeqNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut SeqNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const SeqNode) -> bool,
}

pub static SeqNode_VTABLE: rt::Const<(rt::VTable<SeqNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SeqNode_vtable {
        destroy: SeqNode::dtor,
        delete: |p0| unsafe {
            SeqNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<SeqNode>());
        },
        Accept: |p0, p1| rt::pure_virtual(),
        Emit: |p0, p1, p2| rt::pure_virtual(),
        GetQuickCheckDetails: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: SeqNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: SeqNode::AsSeqNode,
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
    },
},));

impl SeqNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Node::dtor(this as *mut Node); }

    #[inline]
    pub unsafe fn new(on_success: *mut Node, flags: Flags<i32>) -> Self {
        let mut this = Self { base: rt::room!(Node), on_success_: std::ptr::null_mut::<Node>() };
        Node::ctor(&raw mut this as *mut Node, flags, Node::zone(on_success));
        this.base.vptr = &raw const SeqNode_VTABLE.0.0.slots as *const rt::Table;
        this.on_success_ = on_success;
        this
    }

    #[inline]
    pub unsafe fn on_success(this: *const Self) -> *mut Node { (*this).on_success_ }

    #[inline]
    pub unsafe fn FillInBMInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        ((**((*this).on_success_ as *const *const Node_vtable)).FillInBMInfo)(
            (*this).on_success_,
            isolate,
            offset,
            budget.wrapping_sub(1),
            bm,
            not_at_start,
        );
        if offset == 0 {
            Node::set_bm_info(this as *mut Node, not_at_start, bm);
        }
    }

    #[inline]
    pub unsafe fn AsSeqNode(this: *mut Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode {
    pub base: SeqNode,
    pub data_: ActionNode_Union,
    pub action_type_: ActionNode_ActionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_vtable {
    pub destroy: unsafe fn(*mut ActionNode),
    pub delete: unsafe fn(*mut ActionNode),
    pub Accept: unsafe fn(*mut ActionNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut ActionNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut ActionNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut ActionNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut ActionNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut ActionNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut ActionNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut ActionNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut ActionNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut ActionNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut ActionNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut ActionNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut ActionNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut ActionNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut ActionNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut ActionNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut ActionNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const ActionNode) -> bool,
}

pub static ActionNode_VTABLE: rt::Const<(rt::VTable<ActionNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActionNode_vtable {
        destroy: ActionNode::dtor,
        delete: |p0| unsafe {
            ActionNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ActionNode>());
        },
        Accept: ActionNode::Accept,
        Emit: ActionNode::Emit,
        GetQuickCheckDetails: ActionNode::GetQuickCheckDetails,
        FixedLengthLoopLength: ActionNode::FixedLengthLoopLength,
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: ActionNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: ActionNode::AsActionNode,
        AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { SeqNode::AsSeqNode(p0 as *mut SeqNode) },
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
    },
},));

impl ActionNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SeqNode::dtor(this as *mut SeqNode); }
}

pub type ActionNode_ActionType = u32;
impl ActionNode {
    pub const SET_REGISTER_FOR_LOOP: ActionNode_ActionType = 0;
    pub const INCREMENT_REGISTER: ActionNode_ActionType = 1;
    pub const STORE_POSITION: ActionNode_ActionType = 2;
    pub const RESTORE_POSITION: ActionNode_ActionType = 3;
    pub const BEGIN_POSITIVE_SUBMATCH: ActionNode_ActionType = 4;
    pub const BEGIN_NEGATIVE_SUBMATCH: ActionNode_ActionType = 5;
    pub const POSITIVE_SUBMATCH_SUCCESS: ActionNode_ActionType = 6;
    pub const EMPTY_MATCH_CHECK: ActionNode_ActionType = 7;
    pub const CLEAR_CAPTURES: ActionNode_ActionType = 8;
    pub const EATS_AT_LEAST: ActionNode_ActionType = 9;

    #[inline]
    pub unsafe fn AsActionNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn action_type(this: *const Self) -> ActionNode_ActionType { (*this).action_type_ }

    /// TODO(erikcorry): We should allow some action nodes in fixed length loops.
    #[inline]
    pub unsafe fn FixedLengthLoopLength(this: *mut Self) -> i32 { Node::kNodeIsTooComplexForFixedLengthLoops }

    #[inline]
    pub unsafe fn success_node(this: *const Self) -> *mut Self { (*this).data_.u_submatch.success_node }

    #[inline]
    pub unsafe fn stored_eats_at_least(this: *mut Self) -> i32 { (*(*this).data_.u_eats_at_least()).characters }

    #[inline]
    pub unsafe fn Mentions(this: *const Self, reg: i32) -> bool {
        base_IsInRange_T_T_T_20_45e13(reg, Self::register_from(this), Self::register_to(this))
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> i32 { (*(*this).data_.u_simple()).value }

    #[inline]
    pub unsafe fn IsSimpleAction(this: *const Self) -> bool {
        Self::action_type(this) == Self::STORE_POSITION
            || Self::action_type(this) == Self::RESTORE_POSITION
            || Self::action_type(this) == Self::INCREMENT_REGISTER
            || Self::action_type(this) == Self::SET_REGISTER_FOR_LOOP
            || Self::action_type(this) == Self::CLEAR_CAPTURES
    }

    /// Register/capture updates only: no input consumed, no repositioning, no
    /// flag changes.
    #[inline]
    pub unsafe fn IsRegisterOnlyAction(this: *const Self) -> bool {
        Self::action_type(this) == Self::EATS_AT_LEAST
            || Self::action_type(this) == Self::STORE_POSITION
            || Self::action_type(this) == Self::INCREMENT_REGISTER
            || Self::action_type(this) == Self::SET_REGISTER_FOR_LOOP
            || Self::action_type(this) == Self::CLEAR_CAPTURES
    }

    #[inline]
    pub unsafe fn register_from(this: *const Self) -> i32 { (*(*this).data_.u_simple()).register_from }

    #[inline]
    pub unsafe fn register_to(this: *const Self) -> i32 { (*(*this).data_.u_simple()).register_to }

    #[inline]
    pub unsafe fn new(action_type: ActionNode_ActionType, on_success: *mut Node, flags: Flags<i32>) -> Self {
        let mut this = Self {
            base: SeqNode::new(on_success, flags),
            data_: rt::room!(ActionNode_Union),
            action_type_: action_type,
        };
        this.base.base.vptr = &raw const ActionNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        action_type: ActionNode_ActionType,
        on_success: *mut Node,
        flags: Flags<i32>,
        from: i32,
        to: i32,
        value: i32,
    ) {
        *(this as *mut SeqNode) = SeqNode::new(on_success, flags);
        (*this).base.base.vptr = &raw const ActionNode_VTABLE.0.0.slots as *const rt::Table;
        (*this).action_type_ = action_type;
        (*(*this).data_.u_simple()).register_from = from;
        (*(*this).data_.u_simple()).register_to = if to == -1 { from } else { to };
        (*(*this).data_.u_simple()).value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_Union {
    pub u_submatch: ActionNode_Union_Struct_572,
}

impl ActionNode_Union {
    #[inline(always)]
    pub unsafe fn u_simple(&self) -> *mut ActionNode_Union_Struct_565 {
        &raw const self.u_submatch as *mut ActionNode_Union_Struct_565
    }

    #[inline(always)]
    pub unsafe fn u_empty_match_check(&self) -> *mut ActionNode_Union_Struct_579 {
        &raw const self.u_submatch as *mut ActionNode_Union_Struct_579
    }

    #[inline(always)]
    pub unsafe fn u_eats_at_least(&self) -> *mut ActionNode_Union_Struct_584 {
        &raw const self.u_submatch as *mut ActionNode_Union_Struct_584
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_Union_Struct_565 {
    pub register_from: i32,
    pub register_to: i32,
    pub value: i32,
    /// Only used for STORE_POSITION; null for implicit capture 0.
    pub capture: *const Capture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_Union_Struct_572 {
    pub stack_pointer_register: i32,
    pub current_position_register: i32,
    pub clear_register_count: i32,
    pub clear_register_from: i32,
    /// Only used for positive submatch.
    pub success_node: *mut ActionNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_Union_Struct_579 {
    pub start_register: i32,
    pub repetition_register: i32,
    pub repetition_limit: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionNode_Union_Struct_584 {
    pub characters: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextNode {
    pub base: SeqNode,
    pub elms_: *mut ZoneList<TextElement>,
    pub read_backward_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextNode_vtable {
    pub destroy: unsafe fn(*mut TextNode),
    pub delete: unsafe fn(*mut TextNode),
    pub Accept: unsafe fn(*mut TextNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut TextNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut TextNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut TextNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut TextNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut TextNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut TextNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut TextNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut TextNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut TextNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut TextNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut TextNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut TextNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut TextNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut TextNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut TextNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut TextNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const TextNode) -> bool,
}

pub static TextNode_VTABLE: rt::Const<(rt::VTable<TextNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TextNode_vtable {
        destroy: TextNode::dtor,
        delete: |p0| unsafe {
            TextNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<TextNode>());
        },
        Accept: TextNode::Accept,
        Emit: TextNode::Emit,
        GetQuickCheckDetails: TextNode::GetQuickCheckDetails,
        FixedLengthLoopLength: TextNode::FixedLengthLoopLength,
        GetSuccessorOfOmnivorousTextNode: TextNode::GetSuccessorOfOmnivorousTextNode,
        FillInBMInfo: TextNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: TextNode::AsTextNode,
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { SeqNode::AsSeqNode(p0 as *mut SeqNode) },
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
    },
},));

impl TextNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SeqNode::dtor(this as *mut SeqNode); }

    #[inline]
    pub unsafe fn new(
        elms: *mut ZoneList<TextElement>,
        read_backward: bool,
        on_success: *mut Node,
        flags: Flags<i32>,
    ) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), elms_: elms, read_backward_: read_backward };
        this.base.base.vptr = &raw const TextNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        that: *mut ClassRanges,
        read_backward: bool,
        on_success: *mut Node,
        flags: Flags<i32>,
    ) {
        *(this as *mut SeqNode) = SeqNode::new(on_success, flags);
        (*this).base.base.vptr = &raw const TextNode_VTABLE.0.0.slots as *const rt::Table;
        (*this).elms_ = Zone::internal_New_T_102_41a51::<ZoneList<TextElement>>(
            Node::zone(this as *const Node),
            ZoneList::<TextElement>::internal_new_i32_Zone_ptr_73e29(1, Node::zone(this as *const Node)),
        );
        (*this).read_backward_ = read_backward;
        ZoneList::<TextElement>::internal_Add_T_Zone_ptr_a1ac3(
            (*this).elms_,
            &TextElement::FromClassRanges(that),
            Node::zone(this as *const Node),
        );
    }

    #[inline]
    pub unsafe fn AsTextNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut ZoneList<TextElement> { (*this).elms_ }

    #[inline]
    pub unsafe fn read_backward(this: *const Self) -> bool { (*this).read_backward_ }
}

pub type TextNode_TextEmitPassType = u32;
impl TextNode {
    /// Check for characters that can never match.
    pub const NON_LATIN1_MATCH: TextNode_TextEmitPassType = 0;
    /// Case-dependent single character check.
    pub const SIMPLE_CHARACTER_MATCH: TextNode_TextEmitPassType = 1;
    /// Check characters that have no case equivs.
    pub const NON_LETTER_CHARACTER_MATCH: TextNode_TextEmitPassType = 2;
    /// Case-independent single character check.
    pub const CASE_CHARACTER_MATCH: TextNode_TextEmitPassType = 3;
    /// Character class.
    pub const CHARACTER_CLASS_MATCH: TextNode_TextEmitPassType = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionNode {
    pub base: SeqNode,
    pub assertion_type_: AssertionNode_AssertionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionNode_vtable {
    pub destroy: unsafe fn(*mut AssertionNode),
    pub delete: unsafe fn(*mut AssertionNode),
    pub Accept: unsafe fn(*mut AssertionNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut AssertionNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut AssertionNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut AssertionNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut AssertionNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut AssertionNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut AssertionNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut AssertionNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut AssertionNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut AssertionNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut AssertionNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut AssertionNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut AssertionNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut AssertionNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut AssertionNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut AssertionNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut AssertionNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const AssertionNode) -> bool,
}

pub static AssertionNode_VTABLE: rt::Const<(rt::VTable<AssertionNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssertionNode_vtable {
        destroy: AssertionNode::dtor,
        delete: |p0| unsafe {
            AssertionNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<AssertionNode>());
        },
        Accept: AssertionNode::Accept,
        Emit: AssertionNode::Emit,
        GetQuickCheckDetails: AssertionNode::GetQuickCheckDetails,
        FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: AssertionNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: AssertionNode::AsAssertionNode,
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { SeqNode::AsSeqNode(p0 as *mut SeqNode) },
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
    },
},));

impl AssertionNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SeqNode::dtor(this as *mut SeqNode); }
}

pub type AssertionNode_AssertionType = u32;
impl AssertionNode {
    pub const AT_END: AssertionNode_AssertionType = 0;
    pub const AT_START: AssertionNode_AssertionType = 1;
    pub const AT_BOUNDARY: AssertionNode_AssertionType = 2;
    pub const AT_NON_BOUNDARY: AssertionNode_AssertionType = 3;
    pub const AFTER_NEWLINE: AssertionNode_AssertionType = 4;

    #[inline]
    pub unsafe fn AtEnd(on_success: *mut Node, flags: Flags<i32>) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(Node::zone(on_success), Self::new(Self::AT_END, on_success, flags))
    }

    #[inline]
    pub unsafe fn AtStart(on_success: *mut Node, flags: Flags<i32>) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(Node::zone(on_success), Self::new(Self::AT_START, on_success, flags))
    }

    #[inline]
    pub unsafe fn AtBoundary(on_success: *mut Node, flags: Flags<i32>) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(Node::zone(on_success), Self::new(Self::AT_BOUNDARY, on_success, flags))
    }

    #[inline]
    pub unsafe fn AtNonBoundary(on_success: *mut Node, flags: Flags<i32>) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(
            Node::zone(on_success),
            Self::new(Self::AT_NON_BOUNDARY, on_success, flags),
        )
    }

    #[inline]
    pub unsafe fn AfterNewline(on_success: *mut Node, flags: Flags<i32>) -> *mut Self {
        Zone::internal_New_T_102_41a51::<Self>(
            Node::zone(on_success),
            Self::new(Self::AFTER_NEWLINE, on_success, flags),
        )
    }

    #[inline]
    pub unsafe fn AsAssertionNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn assertion_type(this: *const Self) -> AssertionNode_AssertionType { (*this).assertion_type_ }
}

pub type AssertionNode_IfPrevious = u32;
impl AssertionNode {
    pub const kIsNonWord: AssertionNode_IfPrevious = 0;
    pub const kIsWord: AssertionNode_IfPrevious = 1;

    #[inline]
    pub unsafe fn new(t: AssertionNode_AssertionType, on_success: *mut Node, flags: Flags<i32>) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags), assertion_type_: t };
        this.base.base.vptr = &raw const AssertionNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReferenceNode {
    pub base: SeqNode,
    pub start_reg_: i32,
    pub end_reg_: i32,
    pub read_backward_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackReferenceNode_vtable {
    pub destroy: unsafe fn(*mut BackReferenceNode),
    pub delete: unsafe fn(*mut BackReferenceNode),
    pub Accept: unsafe fn(*mut BackReferenceNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut BackReferenceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut BackReferenceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut BackReferenceNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut BackReferenceNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut BackReferenceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut BackReferenceNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut BackReferenceNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut BackReferenceNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut BackReferenceNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut BackReferenceNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut BackReferenceNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut BackReferenceNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut BackReferenceNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut BackReferenceNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut BackReferenceNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut BackReferenceNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const BackReferenceNode) -> bool,
}

pub static BackReferenceNode_VTABLE: rt::Const<(rt::VTable<BackReferenceNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackReferenceNode_vtable {
            destroy: BackReferenceNode::dtor,
            delete: |p0| unsafe {
                BackReferenceNode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BackReferenceNode>());
            },
            Accept: BackReferenceNode::Accept,
            Emit: BackReferenceNode::Emit,
            GetQuickCheckDetails: BackReferenceNode::GetQuickCheckDetails,
            FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
            GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
                Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
            },
            FillInBMInfo: BackReferenceNode::FillInBMInfo,
            AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
            AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
            AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
            AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
            AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
            AsBackReferenceNode: BackReferenceNode::AsBackReferenceNode,
            AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
            AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
            AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
            AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
            AsSeqNode: |p0| unsafe { SeqNode::AsSeqNode(p0 as *mut SeqNode) },
            IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
        },
    },));

impl BackReferenceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SeqNode::dtor(this as *mut SeqNode); }

    #[inline]
    pub unsafe fn new(
        start_reg: i32,
        end_reg: i32,
        read_backward: bool,
        on_success: *mut Node,
        flags: Flags<i32>,
    ) -> Self {
        let mut this = Self {
            base: SeqNode::new(on_success, flags),
            start_reg_: start_reg,
            end_reg_: end_reg,
            read_backward_: read_backward,
        };
        this.base.base.vptr = &raw const BackReferenceNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AsBackReferenceNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn read_backward(this: *const Self) -> bool { (*this).read_backward_ }

    #[inline]
    pub unsafe fn GetQuickCheckDetails(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnanchoredAdvanceNode {
    pub base: SeqNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnanchoredAdvanceNode_vtable {
    pub destroy: unsafe fn(*mut UnanchoredAdvanceNode),
    pub delete: unsafe fn(*mut UnanchoredAdvanceNode),
    pub Accept: unsafe fn(*mut UnanchoredAdvanceNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut UnanchoredAdvanceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails:
        unsafe fn(*mut UnanchoredAdvanceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut UnanchoredAdvanceNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut UnanchoredAdvanceNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut UnanchoredAdvanceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut UnanchoredAdvanceNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const UnanchoredAdvanceNode) -> bool,
}

pub static UnanchoredAdvanceNode_VTABLE: rt::Const<(rt::VTable<UnanchoredAdvanceNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnanchoredAdvanceNode_vtable {
            destroy: UnanchoredAdvanceNode::dtor,
            delete: |p0| unsafe {
                UnanchoredAdvanceNode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<UnanchoredAdvanceNode>());
            },
            Accept: UnanchoredAdvanceNode::Accept,
            Emit: UnanchoredAdvanceNode::Emit,
            GetQuickCheckDetails: UnanchoredAdvanceNode::GetQuickCheckDetails,
            FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
            GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
                Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
            },
            FillInBMInfo: UnanchoredAdvanceNode::FillInBMInfo,
            AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
            AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
            AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
            AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
            AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
            AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
            AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
            AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
            AsUnanchoredAdvanceNode: UnanchoredAdvanceNode::AsUnanchoredAdvanceNode,
            AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
            AsSeqNode: |p0| unsafe { SeqNode::AsSeqNode(p0 as *mut SeqNode) },
            IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
        },
    },));

impl UnanchoredAdvanceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SeqNode::dtor(this as *mut SeqNode); }

    #[inline]
    pub unsafe fn new(on_success: *mut Node, flags: Flags<i32>) -> Self {
        let mut this = Self { base: SeqNode::new(on_success, flags) };
        this.base.base.vptr = &raw const UnanchoredAdvanceNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AsUnanchoredAdvanceNode(this: *mut Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndNode {
    pub base: Node,
    pub action_: EndNode_Action,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndNode_vtable {
    pub destroy: unsafe fn(*mut EndNode),
    pub delete: unsafe fn(*mut EndNode),
    pub Accept: unsafe fn(*mut EndNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut EndNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut EndNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut EndNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut EndNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut EndNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut EndNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut EndNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut EndNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut EndNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut EndNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut EndNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut EndNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut EndNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut EndNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut EndNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut EndNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const EndNode) -> bool,
}

pub static EndNode_VTABLE: rt::Const<(rt::VTable<EndNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndNode_vtable {
        destroy: EndNode::dtor,
        delete: |p0| unsafe {
            EndNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<EndNode>());
        },
        Accept: EndNode::Accept,
        Emit: EndNode::Emit,
        GetQuickCheckDetails: EndNode::GetQuickCheckDetails,
        FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: EndNode::FillInBMInfo,
        AsEndNode: EndNode::AsEndNode,
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { Node::AsSeqNode(p0 as *mut Node) },
        IsBacktrack: EndNode::IsBacktrack,
    },
},));

impl EndNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Node::dtor(this as *mut Node); }
}

pub type EndNode_Action = u32;
impl EndNode {
    pub const ACCEPT: EndNode_Action = 0;
    pub const BACKTRACK: EndNode_Action = 1;
    pub const NEGATIVE_SUBMATCH_SUCCESS: EndNode_Action = 2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, action: EndNode_Action, flags: Flags<i32>, zone: *mut Zone) {
        Node::ctor(this as *mut Node, flags, zone);
        (*this).base.vptr = &raw const EndNode_VTABLE.0.0.slots as *const rt::Table;
        (*this).action_ = action;
        let large = EatsAtLeastInfo::new_u8(Node::kLargeEatsAtLeastValue as u8);
        if action == Self::BACKTRACK {
            Node::set_eats_at_least_info(this as *mut Node, large);
        }
    }

    #[inline]
    pub unsafe fn AsEndNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn FillInBMInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
    }

    #[inline]
    pub unsafe fn action(this: *const Self) -> EndNode_Action { (*this).action_ }

    #[inline]
    pub unsafe fn IsBacktrack(this: *const Self) -> bool { (*this).action_ == Self::BACKTRACK }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeSubmatchSuccess {
    pub base: Node,
    pub action_: EndNode_Action,
    pub stack_pointer_register_: i32,
    pub current_position_register_: i32,
    pub clear_capture_count_: i32,
    pub clear_capture_start_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeSubmatchSuccess_vtable {
    pub destroy: unsafe fn(*mut NegativeSubmatchSuccess),
    pub delete: unsafe fn(*mut NegativeSubmatchSuccess),
    pub Accept: unsafe fn(*mut NegativeSubmatchSuccess, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut NegativeSubmatchSuccess, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails:
        unsafe fn(*mut NegativeSubmatchSuccess, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut NegativeSubmatchSuccess) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut NegativeSubmatchSuccess, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut NegativeSubmatchSuccess, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut NegativeSubmatchSuccess) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const NegativeSubmatchSuccess) -> bool,
}

pub static NegativeSubmatchSuccess_VTABLE: rt::Const<(rt::VTable<NegativeSubmatchSuccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NegativeSubmatchSuccess_vtable {
            destroy: NegativeSubmatchSuccess::dtor,
            delete: |p0| unsafe {
                NegativeSubmatchSuccess::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<NegativeSubmatchSuccess>());
            },
            Accept: |p0, p1| unsafe { EndNode::Accept(p0 as *mut EndNode, p1) },
            Emit: NegativeSubmatchSuccess::Emit,
            GetQuickCheckDetails: |p0, p1, p2, p3, p4, p5| unsafe {
                EndNode::GetQuickCheckDetails(p0 as *mut EndNode, p1, p2, p3, p4, p5)
            },
            FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
            GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
                Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
            },
            FillInBMInfo: |p0, p1, p2, p3, p4, p5| unsafe {
                EndNode::FillInBMInfo(p0 as *mut EndNode, p1, p2, p3, p4, p5)
            },
            AsEndNode: |p0| unsafe { EndNode::AsEndNode(p0 as *mut EndNode) },
            AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
            AsChoiceNode: |p0| unsafe { Node::AsChoiceNode(p0 as *mut Node) },
            AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
            AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
            AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
            AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
            AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
            AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
            AsNegativeSubmatchSuccess: NegativeSubmatchSuccess::AsNegativeSubmatchSuccess,
            AsSeqNode: |p0| unsafe { Node::AsSeqNode(p0 as *mut Node) },
            IsBacktrack: |p0| unsafe { EndNode::IsBacktrack(p0 as *const EndNode) },
        },
    },));

impl NegativeSubmatchSuccess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EndNode::dtor(this as *mut EndNode); }

    #[inline]
    pub unsafe fn new(
        stack_pointer_reg: i32,
        position_reg: i32,
        clear_capture_count: i32,
        clear_capture_start: i32,
        flags: Flags<i32>,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            base: rt::room!(Node),
            action_: 0,
            stack_pointer_register_: 0,
            current_position_register_: 0,
            clear_capture_count_: 0,
            clear_capture_start_: 0,
        };
        EndNode::ctor(&raw mut this as *mut EndNode, EndNode::NEGATIVE_SUBMATCH_SUCCESS, flags, zone);
        this.base.vptr = &raw const NegativeSubmatchSuccess_VTABLE.0.0.slots as *const rt::Table;
        this.stack_pointer_register_ = stack_pointer_reg;
        this.current_position_register_ = position_reg;
        this.clear_capture_count_ = clear_capture_count;
        this.clear_capture_start_ = clear_capture_start;
        this
    }

    #[inline]
    pub unsafe fn AsNegativeSubmatchSuccess(this: *mut Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Guard {
    pub reg_: i32,
    pub op_: Guard_Relation,
    pub value_: i32,
}

pub type Guard_Relation = u32;
impl Guard {
    pub const LT: Guard_Relation = 0;
    pub const GEQ: Guard_Relation = 1;

    #[inline]
    pub unsafe fn new(reg: i32, op: Guard_Relation, value: i32) -> Self { Self { reg_: reg, op_: op, value_: value } }

    #[inline]
    pub unsafe fn reg(self) -> i32 { self.reg_ }

    #[inline]
    pub unsafe fn op(self) -> Guard_Relation { self.op_ }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardedAlternative {
    pub node_: *mut Node,
    /// TODO(pthier): There are currently no uses of multiple guards. Consider
    /// removing the ZoneList.
    pub guards_: *mut ZoneList<*mut Guard>,
}

impl GuardedAlternative {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { node_: node, guards_: std::ptr::null_mut::<ZoneList<*mut Guard>>() }
    }

    #[inline]
    pub unsafe fn node(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn guards(self) -> *const ZoneList<*mut Guard> { self.guards_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChoiceNode {
    pub base: Node,
    pub alternatives_: *mut ZoneList<GuardedAlternative>,
    /// If true, this node is never checked at the start of the input.
    /// Allows a new trace to start with at_start() set to false.
    pub not_at_start_: bool,
    pub being_calculated_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChoiceNode_vtable {
    pub destroy: unsafe fn(*mut ChoiceNode),
    pub delete: unsafe fn(*mut ChoiceNode),
    pub Accept: unsafe fn(*mut ChoiceNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut ChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut ChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut ChoiceNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut ChoiceNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut ChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut ChoiceNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut ChoiceNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut ChoiceNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut ChoiceNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut ChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut ChoiceNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut ChoiceNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut ChoiceNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut ChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut ChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut ChoiceNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const ChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut ChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const ChoiceNode) -> bool,
}

pub static ChoiceNode_VTABLE: rt::Const<(rt::VTable<ChoiceNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChoiceNode_vtable {
        destroy: ChoiceNode::dtor,
        delete: |p0| unsafe {
            ChoiceNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ChoiceNode>());
        },
        Accept: ChoiceNode::Accept,
        Emit: ChoiceNode::Emit,
        GetQuickCheckDetails: ChoiceNode::GetQuickCheckDetails,
        FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: ChoiceNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: ChoiceNode::AsChoiceNode,
        AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { Node::AsSeqNode(p0 as *mut Node) },
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
        try_to_emit_quick_check_for_alternative: ChoiceNode::try_to_emit_quick_check_for_alternative,
        read_backward: ChoiceNode::read_backward,
    },
},));

impl ChoiceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Node::dtor(this as *mut Node); }

    #[inline]
    pub unsafe fn new(expected_size: i32, flags: Flags<i32>, zone: *mut Zone) -> Self {
        let mut this = Self {
            base: rt::room!(Node),
            alternatives_: std::ptr::null_mut::<ZoneList<GuardedAlternative>>(),
            not_at_start_: false,
            being_calculated_: false,
        };
        Node::ctor(&raw mut this as *mut Node, flags, zone);
        this.base.vptr = &raw const ChoiceNode_VTABLE.0.0.slots as *const rt::Table;
        this.alternatives_ = Zone::internal_New_T_102_41a51::<ZoneList<GuardedAlternative>>(
            zone,
            ZoneList::<GuardedAlternative>::internal_new_i32_Zone_ptr_73e29(expected_size, zone),
        );
        this.not_at_start_ = false;
        this.being_calculated_ = false;
        this
    }

    #[inline]
    pub unsafe fn AsChoiceNode(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn AddAlternative(this: *mut Self, node: GuardedAlternative) {
        ZoneList::<GuardedAlternative>::internal_Add_T_Zone_ptr_a1ac3(
            Self::alternatives(this),
            &raw const node,
            Node::zone(this as *const Node),
        );
    }

    #[inline]
    pub unsafe fn alternatives(this: *mut Self) -> *mut ZoneList<GuardedAlternative> { (*this).alternatives_ }

    #[inline]
    pub unsafe fn not_at_start(this: *const Self) -> bool { (*this).not_at_start_ }

    #[inline]
    pub unsafe fn set_not_at_start(this: *mut Self) { (*this).not_at_start_ = true; }

    #[inline]
    pub unsafe fn try_to_emit_quick_check_for_alternative(this: *mut Self, is_first: bool) -> bool { true }

    #[inline]
    pub unsafe fn read_backward(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeLookaroundChoiceNode {
    pub base: ChoiceNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegativeLookaroundChoiceNode_vtable {
    pub destroy: unsafe fn(*mut NegativeLookaroundChoiceNode),
    pub delete: unsafe fn(*mut NegativeLookaroundChoiceNode),
    pub Accept: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails:
        unsafe fn(*mut NegativeLookaroundChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut NegativeLookaroundChoiceNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo:
        unsafe fn(*mut NegativeLookaroundChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode:
        unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut NegativeLookaroundChoiceNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const NegativeLookaroundChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut NegativeLookaroundChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const NegativeLookaroundChoiceNode) -> bool,
}

pub static NegativeLookaroundChoiceNode_VTABLE: rt::Const<(rt::VTable<NegativeLookaroundChoiceNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NegativeLookaroundChoiceNode_vtable {
            destroy: NegativeLookaroundChoiceNode::dtor,
            delete: |p0| unsafe {
                NegativeLookaroundChoiceNode::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<NegativeLookaroundChoiceNode>());
            },
            Accept: NegativeLookaroundChoiceNode::Accept,
            Emit: |p0, p1, p2| unsafe { ChoiceNode::Emit(p0 as *mut ChoiceNode, p1, p2) },
            GetQuickCheckDetails: NegativeLookaroundChoiceNode::GetQuickCheckDetails,
            FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
            GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
                Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
            },
            FillInBMInfo: NegativeLookaroundChoiceNode::FillInBMInfo,
            AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
            AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
            AsChoiceNode: |p0| unsafe { ChoiceNode::AsChoiceNode(p0 as *mut ChoiceNode) },
            AsLoopChoiceNode: |p0| unsafe { Node::AsLoopChoiceNode(p0 as *mut Node) },
            AsNegativeLookaroundChoiceNode: NegativeLookaroundChoiceNode::AsNegativeLookaroundChoiceNode,
            AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
            AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
            AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
            AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
            AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
            AsSeqNode: |p0| unsafe { Node::AsSeqNode(p0 as *mut Node) },
            IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
            try_to_emit_quick_check_for_alternative:
                NegativeLookaroundChoiceNode::try_to_emit_quick_check_for_alternative,
            read_backward: |p0| unsafe { ChoiceNode::read_backward(p0 as *const ChoiceNode) },
        },
    },));

impl NegativeLookaroundChoiceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ChoiceNode::dtor(this as *mut ChoiceNode); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        this_must_fail: GuardedAlternative,
        then_do_this: GuardedAlternative,
        flags: Flags<i32>,
        zone: *mut Zone,
    ) {
        let made_1 = ChoiceNode::new(2, flags, zone);
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(ChoiceNode, being_calculated_) + size_of::<bool>(),
        );
        (*this).base.base.vptr = &raw const NegativeLookaroundChoiceNode_VTABLE.0.0.slots as *const rt::Table;
        ChoiceNode::AddAlternative(this as *mut ChoiceNode, this_must_fail);
        ChoiceNode::AddAlternative(this as *mut ChoiceNode, then_do_this);
    }

    #[inline]
    pub unsafe fn FillInBMInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        let this_1 = Self::continue_node(this);
        ((**(this_1 as *const *const Node_vtable)).FillInBMInfo)(
            this_1,
            isolate,
            offset,
            budget.wrapping_sub(1),
            bm,
            not_at_start,
        );
        if offset == 0 {
            Node::set_bm_info(this as *mut Node, not_at_start, bm);
        }
    }

    pub const kLookaroundIndex: i32 = 0;

    pub const kContinueIndex: i32 = 1;

    #[inline]
    pub unsafe fn lookaround_node(this: *mut Self) -> *mut Node {
        (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(this as *mut ChoiceNode), Self::kLookaroundIndex))
            .node()
    }

    #[inline]
    pub unsafe fn continue_node(this: *mut Self) -> *mut Node {
        (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(this as *mut ChoiceNode), Self::kContinueIndex))
            .node()
    }

    /// For a negative lookahead we don't emit the quick check for the
    /// alternative that is expected to fail.  This is because quick check code
    /// starts by loading enough characters for the alternative that takes fewest
    /// characters, but on a negative lookahead the negative branch did not take
    /// part in that calculation (EatsAtLeast) so the assumptions don't hold.
    #[inline]
    pub unsafe fn try_to_emit_quick_check_for_alternative(this: *mut Self, is_first: bool) -> bool { !is_first }

    #[inline]
    pub unsafe fn AsNegativeLookaroundChoiceNode(this: *mut Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopChoiceNode {
    pub base: ChoiceNode,
    pub loop_node_: *mut Node,
    pub continue_node_: *mut Node,
    pub body_can_be_zero_length_: bool,
    pub read_backward_: bool,
    /// Memo for atomic_loop_kind.
    pub atomic_loop_kind_valid_: bool,
    pub atomic_loop_kind_: AtomicLoopKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopChoiceNode_vtable {
    pub destroy: unsafe fn(*mut LoopChoiceNode),
    pub delete: unsafe fn(*mut LoopChoiceNode),
    pub Accept: unsafe fn(*mut LoopChoiceNode, *mut NodeVisitor),
    pub Emit: unsafe fn(*mut LoopChoiceNode, *mut Compiler, *mut Trace) -> EmitResult,
    pub GetQuickCheckDetails: unsafe fn(*mut LoopChoiceNode, *mut QuickCheckDetails, *mut Compiler, i32, bool, i32),
    pub FixedLengthLoopLength: unsafe fn(*mut LoopChoiceNode) -> i32,
    pub GetSuccessorOfOmnivorousTextNode: unsafe fn(*mut LoopChoiceNode, *mut Compiler) -> *mut Node,
    pub FillInBMInfo: unsafe fn(*mut LoopChoiceNode, *mut Isolate, i32, i32, *mut BoyerMooreLookahead, bool),
    pub AsEndNode: unsafe fn(*mut LoopChoiceNode) -> *mut EndNode,
    pub AsActionNode: unsafe fn(*mut LoopChoiceNode) -> *mut ActionNode,
    pub AsChoiceNode: unsafe fn(*mut LoopChoiceNode) -> *mut ChoiceNode,
    pub AsLoopChoiceNode: unsafe fn(*mut LoopChoiceNode) -> *mut LoopChoiceNode,
    pub AsNegativeLookaroundChoiceNode: unsafe fn(*mut LoopChoiceNode) -> *mut NegativeLookaroundChoiceNode,
    pub AsBackReferenceNode: unsafe fn(*mut LoopChoiceNode) -> *mut BackReferenceNode,
    pub AsAssertionNode: unsafe fn(*mut LoopChoiceNode) -> *mut AssertionNode,
    pub AsTextNode: unsafe fn(*mut LoopChoiceNode) -> *mut TextNode,
    pub AsUnanchoredAdvanceNode: unsafe fn(*mut LoopChoiceNode) -> *mut UnanchoredAdvanceNode,
    pub AsNegativeSubmatchSuccess: unsafe fn(*mut LoopChoiceNode) -> *mut NegativeSubmatchSuccess,
    pub AsSeqNode: unsafe fn(*mut LoopChoiceNode) -> *mut SeqNode,
    pub IsBacktrack: unsafe fn(*const LoopChoiceNode) -> bool,
    pub try_to_emit_quick_check_for_alternative: unsafe fn(*mut LoopChoiceNode, bool) -> bool,
    pub read_backward: unsafe fn(*const LoopChoiceNode) -> bool,
}

pub static LoopChoiceNode_VTABLE: rt::Const<(rt::VTable<LoopChoiceNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopChoiceNode_vtable {
        destroy: LoopChoiceNode::dtor,
        delete: |p0| unsafe {
            LoopChoiceNode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<LoopChoiceNode>());
        },
        Accept: LoopChoiceNode::Accept,
        Emit: LoopChoiceNode::Emit,
        GetQuickCheckDetails: LoopChoiceNode::GetQuickCheckDetails,
        FixedLengthLoopLength: |p0| unsafe { Node::FixedLengthLoopLength(p0 as *mut Node) },
        GetSuccessorOfOmnivorousTextNode: |p0, p1| unsafe {
            Node::GetSuccessorOfOmnivorousTextNode(p0 as *mut Node, p1)
        },
        FillInBMInfo: LoopChoiceNode::FillInBMInfo,
        AsEndNode: |p0| unsafe { Node::AsEndNode(p0 as *mut Node) },
        AsActionNode: |p0| unsafe { Node::AsActionNode(p0 as *mut Node) },
        AsChoiceNode: |p0| unsafe { ChoiceNode::AsChoiceNode(p0 as *mut ChoiceNode) },
        AsLoopChoiceNode: LoopChoiceNode::AsLoopChoiceNode,
        AsNegativeLookaroundChoiceNode: |p0| unsafe { Node::AsNegativeLookaroundChoiceNode(p0 as *mut Node) },
        AsBackReferenceNode: |p0| unsafe { Node::AsBackReferenceNode(p0 as *mut Node) },
        AsAssertionNode: |p0| unsafe { Node::AsAssertionNode(p0 as *mut Node) },
        AsTextNode: |p0| unsafe { Node::AsTextNode(p0 as *mut Node) },
        AsUnanchoredAdvanceNode: |p0| unsafe { Node::AsUnanchoredAdvanceNode(p0 as *mut Node) },
        AsNegativeSubmatchSuccess: |p0| unsafe { Node::AsNegativeSubmatchSuccess(p0 as *mut Node) },
        AsSeqNode: |p0| unsafe { Node::AsSeqNode(p0 as *mut Node) },
        IsBacktrack: |p0| unsafe { Node::IsBacktrack(p0 as *const Node) },
        try_to_emit_quick_check_for_alternative: |p0, p1| unsafe {
            ChoiceNode::try_to_emit_quick_check_for_alternative(p0 as *mut ChoiceNode, p1)
        },
        read_backward: LoopChoiceNode::read_backward,
    },
},));

impl LoopChoiceNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ChoiceNode::dtor(this as *mut ChoiceNode); }

    #[inline]
    pub unsafe fn new(body_can_be_zero_length: bool, read_backward: bool, flags: Flags<i32>, zone: *mut Zone) -> Self {
        let mut this = Self {
            base: ChoiceNode::new(2, flags, zone),
            loop_node_: std::ptr::null_mut::<Node>(),
            continue_node_: std::ptr::null_mut::<Node>(),
            body_can_be_zero_length_: body_can_be_zero_length,
            read_backward_: read_backward,
            atomic_loop_kind_valid_: false,
            atomic_loop_kind_: atomic_loop_kind::kNone,
        };
        this.base.base.vptr = &raw const LoopChoiceNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn loop_node(this: *const Self) -> *mut Node { (*this).loop_node_ }

    #[inline]
    pub unsafe fn continue_node(this: *const Self) -> *mut Node { (*this).continue_node_ }

    #[inline]
    pub unsafe fn read_backward(this: *const Self) -> bool { (*this).read_backward_ }

    #[inline]
    pub unsafe fn AsLoopChoiceNode(this: *mut Self) -> *mut Self { this }

    /// The fixed match length of one body iteration, or
    /// kNodeIsTooComplexForFixedLengthLoops.  Meaningful when atomic_loop_kind()
    /// is not kNone (the body is then a fixed-length chain).
    #[inline]
    pub unsafe fn FixedLengthBodyIterationLength(this: *mut Self) -> i32 {
        ChoiceNode::FixedLengthLoopLengthForAlternative(
            this as *mut ChoiceNode,
            ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(this as *mut ChoiceNode), 0),
        )
    }

    /// AddAlternative is made private for loop nodes because alternatives
    /// should not be added freely, we need to keep track of which node
    /// goes back to the node itself.
    #[inline]
    pub unsafe fn AddAlternative(this: *mut Self, node: GuardedAlternative) {
        ChoiceNode::AddAlternative(this as *mut ChoiceNode, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVisitor_vtable {
    pub destroy: unsafe fn(*mut NodeVisitor),
    pub delete: unsafe fn(*mut NodeVisitor),
    pub VisitEnd: unsafe fn(*mut NodeVisitor, *mut EndNode),
    pub VisitAction: unsafe fn(*mut NodeVisitor, *mut ActionNode),
    pub VisitChoice: unsafe fn(*mut NodeVisitor, *mut ChoiceNode),
    pub VisitLoopChoice: unsafe fn(*mut NodeVisitor, *mut LoopChoiceNode),
    pub VisitNegativeLookaroundChoice: unsafe fn(*mut NodeVisitor, *mut NegativeLookaroundChoiceNode),
    pub VisitBackReference: unsafe fn(*mut NodeVisitor, *mut BackReferenceNode),
    pub VisitAssertion: unsafe fn(*mut NodeVisitor, *mut AssertionNode),
    pub VisitText: unsafe fn(*mut NodeVisitor, *mut TextNode),
    pub VisitUnanchoredAdvance: unsafe fn(*mut NodeVisitor, *mut UnanchoredAdvanceNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeVisitor {
    pub vptr: *const rt::Table,
}

pub static NodeVisitor_VTABLE: rt::Const<(rt::VTable<NodeVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeVisitor_vtable {
        destroy: NodeVisitor::dtor,
        delete: |p0| unsafe {
            NodeVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitEnd: |p0, p1| rt::pure_virtual(),
        VisitAction: |p0, p1| rt::pure_virtual(),
        VisitChoice: |p0, p1| rt::pure_virtual(),
        VisitLoopChoice: |p0, p1| rt::pure_virtual(),
        VisitNegativeLookaroundChoice: |p0, p1| rt::pure_virtual(),
        VisitBackReference: |p0, p1| rt::pure_virtual(),
        VisitAssertion: |p0, p1| rt::pure_virtual(),
        VisitText: |p0, p1| rt::pure_virtual(),
        VisitUnanchoredAdvance: |p0, p1| rt::pure_virtual(),
    },
},));

impl NodeVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const NodeVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

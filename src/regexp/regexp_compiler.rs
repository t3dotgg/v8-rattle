// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-compiler.cc, src/regexp/regexp-compiler.h

use crate::imports::{add, construct_4, get_range_count, get_range_end, get_range_start};
use crate::lib::bitset::{Bitset128, __bitset, bitand};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::utility::pair;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitFieldBool2U32, BitFieldParkedGrant, BitFieldTriBool};
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::{FlagsFooEnum, FlagsPropertyHandlerFlags};
use crate::src::base::logging::{check, check_implies, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of;
use crate::src::codegen::label::Label;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BITS_PER_BYTE, INT64_SIZE, MIN_INT};
use crate::src::copies::base::bits::{count_leading_zeros_u32, count_population_u32, count_trailing_zeros_u32};
use crate::src::copies::base::logging::{cmp_eq_impl_end_node_action, cmp_ne_impl_mutrtcvoid};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_regexp::{JSRegExp, RegExpData};
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::CompileData;
use crate::src::regexp::regexp_ast::{
    Atom, Capture, CharacterRange, ClassRanges, Interval, Quantifier, StandardCharacterSet, Text, TextElement,
    TextType, Tree, TreeVtable, standard_character_set,
};
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_flags::{
    is_either_unicode, is_ignore_case, is_multiline, is_sticky, should_optionally_step_back_to_lead_surrogate,
};
use crate::src::regexp::regexp_macro_assembler::{
    LEAD_SURROGATE_END, LEAD_SURROGATE_START, RegExpMacroAssembler, RegExpMacroAssemblerVtable,
    SkipUntilOneOfMasked3Args, StackCheckFlag, TRAIL_SURROGATE_END, TRAIL_SURROGATE_START,
};
use crate::src::regexp::regexp_nodes::{
    ActionNode, ActionType, AssertionNode, AssertionNodeAssertionType, AtomicLoopKind, BackReferenceNode, ChoiceNode,
    ChoiceNodeVtable, DrainMode, EatsAtLeastInfo, EmitResult, EndNode, EndNodeAction, Guard, GuardRelation,
    GuardedAlternative, IfPrevious, LimitResult, LoopChoiceNode, NODE_VTABLE, NegativeLookaroundChoiceNode,
    NegativeSubmatchSuccess, Node, NodeInfo, NodeVisitor, NodeVtable, ParkedGrant, SeqNode, TextEmitPassType, TextNode,
    UnanchoredAdvanceNode, return_if_error,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAssertingLabel {
    pub base: Label,
    pub compiler: *mut Compiler,
}

impl NonAssertingLabel {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler) -> Self { Self { base: Label::new(), compiler } }
}

impl rt::Destroy for NonAssertingLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut NonAssertingLabel) { NonAssertingLabel::destroy(this) }
}

/// The '2' variant is has inclusive from and exclusive to.
/// This covers \s as defined in ECMA-262 5.1, 15.10.2.12,
/// which include white_space (7.2) or LineTerminator (7.3) values.
pub const RANGE_END_MARKER: u32 = 0x110000;

pub static SPACE_RANGES: rt::Const<[i32; 21]> = rt::Const::new([
    9,
    13 + 1,
    b' ' as i32,
    b' ' as i32 + 1,
    0x00A0,
    0x00A1,
    0x1680,
    0x1681,
    0x2000,
    0x200B,
    0x2028,
    0x202A,
    0x202F,
    0x2030,
    0x205F,
    0x2060,
    0x3000,
    0x3001,
    0xFEFF,
    0xFF00,
    RANGE_END_MARKER as i32,
]);

pub const SPACE_RANGE_COUNT: i32 = rt::len(SPACE_RANGES.p()) as i32;

pub static WORD_RANGES: rt::Const<[i32; 9]> = rt::Const::new([
    b'0' as i32,
    b'9' as i32 + 1,
    b'A' as i32,
    b'Z' as i32 + 1,
    b'_' as i32,
    b'_' as i32 + 1,
    b'a' as i32,
    b'z' as i32 + 1,
    RANGE_END_MARKER as i32,
]);

pub const WORD_RANGE_COUNT: i32 = rt::len(WORD_RANGES.p()) as i32;

pub static DIGIT_RANGES: rt::Const<[i32; 3]> = rt::Const::new([b'0' as i32, b'9' as i32 + 1, RANGE_END_MARKER as i32]);

pub const DIGIT_RANGE_COUNT: i32 = rt::len(DIGIT_RANGES.p()) as i32;

pub static LINE_TERMINATOR_RANGES: rt::Const<[i32; 7]> =
    rt::Const::new([0x000A, 0x000B, 0x000D, 0x000E, 0x2028, 0x202A, RANGE_END_MARKER as i32]);

pub const LINE_TERMINATOR_RANGE_COUNT: i32 = rt::len(LINE_TERMINATOR_RANGES.p()) as i32;

/// More makes code generation slower, less makes V8 benchmark score lower.
pub const MAX_LOOKAHEAD_FOR_BOYER_MOORE: u32 = 8;

/// In a 3-character pattern you can maximally step forwards 3 characters
/// at a time, which is not always enough to pay for the extra logic.
pub const PATTERN_TOO_SHORT_FOR_BOYER_MOORE: u32 = 2;

#[inline]
pub unsafe fn needs_unicode_case_equivalents(flags: FlagsPropertyHandlerFlags) -> bool {
    // Both unicode (or unicode sets) and ignore_case flags are set. We need to
    // use ICU to find the closure over case equivalents.
    is_either_unicode(flags) && is_ignore_case(flags)
}

/// Details of a quick mask-compare check that can look ahead in the
/// input stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuickCheckDetails {
    /// How many characters do we have quick check information from.  This is
    /// the same for all branches of a choice node.
    pub characters: i32,
    pub positions: [QuickCheckDetailsPosition; QuickCheckDetails::MAX_POSITIONS as usize],
    /// These values are the condensate of the above array after rationalize().
    pub mask: u32,
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuickCheckDetailsPosition {
    pub mask: u32,
    pub value: u32,
    pub determines_perfectly: bool,
    pub cannot_match: bool,
}

impl QuickCheckDetailsPosition {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, value: 0, determines_perfectly: false, cannot_match: false } }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).mask = 0;
        (*this).value = 0;
        (*this).determines_perfectly = false;
        (*this).cannot_match = false;
    }
}

impl QuickCheckDetails {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            characters: 0,
            positions: {
                let mut v = rt::room!([QuickCheckDetailsPosition; 4]);
                rt::construct_array(&raw mut v as *mut QuickCheckDetailsPosition, rt::len(&raw const v), |e_2| {
                    *e_2 = QuickCheckDetailsPosition::new()
                });
                v
            },
            mask: 0,
            value: 0,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, characters: i32) {
        (*this).characters = characters;
        rt::construct_array(
            &raw mut (*this).positions as *mut QuickCheckDetailsPosition,
            rt::len(&raw const (*this).positions),
            |e_1| *e_1 = QuickCheckDetailsPosition::new(),
        );
        (*this).mask = 0;
        (*this).value = 0;
    }

    #[inline]
    pub unsafe fn cannot_match(this: *const Self) -> bool {
        for i in 0..Self::characters(this) {
            if (*(&raw const (*this).positions as *const QuickCheckDetailsPosition).offset(i as isize)).cannot_match {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn set_cannot_match_from(this: *mut Self, index: i32) {
        let mut i = index;
        while i < Self::characters(this) {
            (*(&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(i as isize)).cannot_match = true;
            i += 1;
        }
    }
}

impl QuickCheckDetailsPosition {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).mask = (*p1).mask;
        (*this).value = (*p1).value;
        (*this).determines_perfectly = (*p1).determines_perfectly;
        (*this).cannot_match = (*p1).cannot_match;
        this
    }
}

impl QuickCheckDetails {
    #[inline]
    pub unsafe fn characters(this: *const Self) -> i32 { (*this).characters }

    #[inline]
    pub unsafe fn set_characters(this: *mut Self, characters: i32) { (*this).characters = characters; }

    #[inline]
    pub unsafe fn positions(this: *mut Self, index: i32) -> *mut QuickCheckDetailsPosition {
        (&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(index as isize)
    }

    #[inline]
    pub unsafe fn positions_const(this: *const Self, index: i32) -> *const QuickCheckDetailsPosition {
        (&raw const (*this).positions as *const QuickCheckDetailsPosition).offset(index as isize)
    }

    #[inline]
    pub unsafe fn mask(this: *const Self) -> u32 { (*this).mask }

    #[inline]
    pub unsafe fn value(this: *const Self) -> u32 { (*this).value }

    #[inline]
    pub unsafe fn set_mask(this: *mut Self, mask: u32) { (*this).mask = mask; }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: u32) { (*this).value = value; }

    pub const MAX_POSITIONS: i32 = 4;
}

/// Improve the speed that we scan for an initial point where a non-anchored
/// regexp can match by using a Boyer-Moore-like table. This is done by
/// identifying non-greedy non-capturing loops in the nodes that eat any
/// character one at a time.  For example in the middle of the regexp
/// /foo[\s\S]*?bar/ we find such a loop.  There is also such a loop implicitly
/// inserted at the start of any non-anchored regexp.
///
/// When we have found such a loop we look ahead in the nodes to find the set of
/// characters that can come at given distances. For example for the regexp
/// /.?foo/ we know that there are at least 3 characters ahead of us, and the
/// sets of characters that can occur are [any, [f, o], [o]]. We find a range in
/// the lookahead info where the set of characters is reasonably constrained. In
/// our example this is from index 1 to 2 (0 is not constrained). We can now
/// look 3 characters ahead and if we don't find one of [f, o] (the union of
/// [f, o] and [o]) then we can skip forwards by the range size (in this case 2).
///
/// For Unicode input strings we do the same, but modulo 128.
///
/// We also look at the first string fed to the regexp and use that to get a hint
/// of the character frequencies in the inputs. This affects the assessment of
/// whether the set of characters is 'reasonably constrained'.
///
/// We also have another lookahead mechanism (called quick check in the code),
/// which uses a wide load of multiple characters followed by a mask and compare
/// to determine whether a match is possible at this point.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContainedInLattice {
    NotYet = 0,
    LatticeIn = 1,
    LatticeOut = 2,
    /// Can also mean both in and out.
    LatticeUnknown = 3,
}

impl ContainedInLattice {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn contained_in_lattice(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn combine(a: ContainedInLattice, b: ContainedInLattice) -> ContainedInLattice {
    ContainedInLattice::contained_in_lattice((a as i32 | b as i32) as u32)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoyerMoorePositionInfo {
    pub map: Bitset128,
    /// Number of set bits in the map.
    pub map_count: i32,
    /// The \w character class.
    pub w: ContainedInLattice,
}

impl BoyerMoorePositionInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { map: Bitset128::new(), map_count: 0, w: ContainedInLattice::NotYet } }

    pub const MAP_SIZE: i32 = 128;

    pub const MASK: i32 = Self::MAP_SIZE - 1;

    #[inline]
    pub unsafe fn map_count(this: *const Self) -> i32 { (*this).map_count }

    #[inline]
    pub unsafe fn is_non_word(this: *mut Self) -> bool { matches!((*this).w, ContainedInLattice::LatticeOut) }

    #[inline]
    pub unsafe fn is_word(this: *mut Self) -> bool { matches!((*this).w, ContainedInLattice::LatticeIn) }

    #[inline]
    pub unsafe fn raw_bitset(this: *const Self) -> Bitset128 { (*this).map }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoyerMooreLookahead {
    /// This is the value obtained by eats_at_least.  If we do not have at least this
    /// many characters left in the sample string then the match is bound to fail.
    /// Therefore it is OK to read a character this far ahead of the current match
    /// point.
    pub length: i32,
    pub compiler: *mut Compiler,
    /// 0xff for Latin1, 0xffff for UTF-16.
    pub max_char: i32,
    pub bitmaps: *mut ZoneList<*mut BoyerMoorePositionInfo>,
    pub caches_node_info: bool,
}

impl BoyerMooreLookahead {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn max_char(this: *mut Self) -> i32 { (*this).max_char }

    #[inline]
    pub unsafe fn compiler(this: *mut Self) -> *mut Compiler { (*this).compiler }

    #[inline]
    pub unsafe fn count(this: *mut Self, map_number: i32) -> i32 {
        BoyerMoorePositionInfo::map_count(*ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, map_number))
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, i: i32) -> *mut BoyerMoorePositionInfo {
        *ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, i)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, map_number: i32, character: i32) {
        if character > (*this).max_char {
            return;
        }
        let info = *ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, map_number);
        BoyerMoorePositionInfo::set(info, character);
    }

    #[inline]
    pub unsafe fn set_interval(this: *mut Self, map_number: i32, interval: *const Interval) {
        if (*interval).from() > (*this).max_char {
            return;
        }
        let info = *ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, map_number);
        if (*interval).to() > (*this).max_char {
            BoyerMoorePositionInfo::set_interval(info, &Interval::with_from((*interval).from(), (*this).max_char));
        } else {
            BoyerMoorePositionInfo::set_interval(info, interval);
        }
    }

    #[inline]
    pub unsafe fn set_all(this: *mut Self, map_number: i32) {
        BoyerMoorePositionInfo::set_all(*ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, map_number));
    }

    #[inline]
    pub unsafe fn set_rest(this: *mut Self, from_map: i32) {
        let mut i = from_map;
        while i < (*this).length {
            Self::set_all(this, i);
            i += 1;
        }
    }

    /// Transient probes opt out so they don't clobber the shared bm_info (see
    /// Node::set_bm_info).
    #[inline]
    pub unsafe fn caches_node_info(this: *const Self) -> bool { (*this).caches_node_info }

    #[inline]
    pub unsafe fn set_caches_node_info(this: *mut Self, value: bool) { (*this).caches_node_info = value; }
}

/// There are many ways to generate code for a node.  This class encapsulates
/// the current way we should be generating.  In other words it encapsulates
/// the current state of the code generator.  The effect of this is that we
/// generate code for paths that the matcher can take through the regular
/// expression.  A given node in the regexp can be code-generated several times
/// as it can be part of several traces.  For example for the regexp:
/// /foo(bar|ip)baz/ the code to match baz will be generated twice, once as part
/// of the foo-bar-baz trace and once as part of the foo-ip-baz trace.  The code
/// to match foo is generated only once (the traces have a common prefix).  The
/// code to store the capture is deferred and generated (twice) after the places
/// where baz has been matched.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trace {
    pub cp_offset: i32,
    pub flush_budget: u16,
    pub flags: u32,
    pub action: *mut ActionNode,
    pub backtrack: *mut Label,
    pub special_loop_state: *mut SpecialLoopState,
    pub characters_preloaded: i32,
    pub bound_checked_up_to: i32,
    pub quick_check_performed: QuickCheckDetails,
    pub next: *const Trace,
}

/// A value for a property that is either known to be true, known to be false,
/// or not known.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TriBool {
    FALSE_VALUE = 0,
    TRUE_VALUE = 1,
    UNKNOWN = 2,
}

/// End the trace.  This involves flushing the deferred actions in the trace
/// and pushing a backtrack location onto the backtrack stack.  Once this is
/// done we can start a new trace or go to one that has already been
/// generated.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlushMode {
    /// Normal flush of the deferred actions, generates code for backtracking.
    FlushFull,
    /// Matching has succeeded, so current position and backtrack stack will be
    /// ignored and need not be written.
    FlushSuccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConstIterator {
    pub trace: *const Trace,
}

impl TraceConstIterator {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).trace = Trace::next((*this).trace);
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.trace == other.trace }

    #[inline]
    pub unsafe fn deref(self) -> *const Trace { self.trace }

    #[inline]
    pub unsafe fn new(trace: *const Trace) -> Self { Self { trace } }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeferredActionUndoType {
    IGNORE,
    RESTORE,
    CLEAR,
}

/// For a given register, records the actions recorded in the trace.
/// See scan_deferred_actions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFlushInfo {
    pub undo_action: DeferredActionUndoType,
    pub value: i32,
    /// Set register to value.
    pub absolute: bool,
    /// Clear register (set to zero):
    pub clear: bool,
    /// Store current position plus value to register.
    pub store_position: i32,
}

impl TriBool {
    #[inline(always)]
    pub const fn tri_bool(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Trace {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cp_offset: 0,
            flush_budget: 100,
            flags: BitFieldTriBool::encode_tri_bool(TriBool::UNKNOWN)
                | BitFieldBool2U32::encode_bool::<{ BIT_FIELD_SHIFT_2 }>(false)
                | BitFieldParkedGrant::encode_parked_grant(ParkedGrant::None),
            action: std::ptr::null_mut::<ActionNode>(),
            backtrack: std::ptr::null_mut::<Label>(),
            special_loop_state: std::ptr::null_mut::<SpecialLoopState>(),
            characters_preloaded: 0,
            bound_checked_up_to: 0,
            quick_check_performed: QuickCheckDetails::new(),
            next: std::ptr::null::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            cp_offset: (*other).cp_offset,
            flush_budget: (*other).flush_budget,
            flags: (*other).flags,
            action: std::ptr::null_mut::<ActionNode>(),
            backtrack: (*other).backtrack,
            special_loop_state: (*other).special_loop_state,
            characters_preloaded: (*other).characters_preloaded,
            bound_checked_up_to: (*other).bound_checked_up_to,
            quick_check_performed: (*other).quick_check_performed,
            next: other,
        }
    }

    /// Some callers add/subtract 1 from cp_offset, assuming that the result is
    /// still valid. That's obviously not the case when our `cp_offset` is only
    /// checked against kMinCPOffset/kMaxCPOffset, so we need to apply the some
    /// slack.
    /// TODO(jgruber): It would be better if all callers checked against limits
    /// themselves when doing so; but unfortunately not all callers have
    /// abort-compilation mechanisms.
    pub const CP_OFFSET_SLACK: i32 = 1;

    #[inline]
    pub unsafe fn cp_offset(this: *const Self) -> i32 { (*this).cp_offset }

    /// Does any trace in the chain have an action?
    #[inline]
    pub unsafe fn has_any_actions(this: *const Self) -> bool {
        BitFieldBool2U32::decode::<{ BitFieldBool2U32::MASK_BOOL }>((*this).flags)
    }

    /// Does this particular trace object have an action?
    #[inline]
    pub unsafe fn has_action(this: *const Self) -> bool { !(*this).action.is_null() }

    #[inline]
    pub unsafe fn action(this: *const Self) -> *mut ActionNode { (*this).action }

    /// A trivial trace is one that has no deferred actions or other state that
    /// affects the assumptions used when generating code.  There is no recorded
    /// backtrack location in a trivial trace, so with a trivial trace we will
    /// generate code that, on a failure to match, gets the backtrack location
    /// from the backtrack stack rather than using a direct jump instruction.  We
    /// always start code generation with a trivial trace and non-trivial traces
    /// are created as we emit code for nodes or add to the list of deferred
    /// actions in the trace.  The location of the code generated for a node using
    /// a trivial trace is recorded in a label in the node so that gotos can be
    /// generated to that code.
    #[inline]
    pub unsafe fn is_trivial(this: *const Self) -> bool {
        (*this).backtrack.is_null()
            && !Self::has_any_actions(this)
            && (*this).cp_offset == 0
            && (*this).characters_preloaded == 0
            && (*this).bound_checked_up_to == 0
            && QuickCheckDetails::characters(&raw const (*this).quick_check_performed) == 0
            && matches!(Self::at_start(this), TriBool::UNKNOWN)
    }

    #[inline]
    pub unsafe fn at_start(this: *const Self) -> TriBool { BitFieldTriBool::decode_tri_bool((*this).flags) }

    #[inline]
    pub unsafe fn set_at_start(this: *mut Self, at_start: TriBool) {
        (*this).flags = BitFieldTriBool::update::<{ BitFieldTriBool::MASK_TRI_BOOL }, 0, 0>((*this).flags, at_start);
    }

    #[inline]
    pub unsafe fn backtrack(this: *const Self) -> *mut Label { (*this).backtrack }

    /// What the loop-exit backtrack target tolerates when a drain-omitted loop
    /// unwinds to it with the input position parked at the loop's greedy extent
    /// (see ParkedGrant for the levels, and the terminology block in
    /// regexp-nodes.h for "loop-exit backtrack").  The parked position can be
    /// anywhere in [trace position, subject end] -- including the end itself, so
    /// the search-retry re-entry reloads with a bounds check.
    ///
    /// The grant is issued only at emission sites where the target's behavior is
    /// known by construction, and is revoked automatically whenever the backtrack
    /// target changes (see set_backtrack).  Crossing a choice into an alternative
    /// additionally requires that no sibling can match at a skipped position
    /// (see ChoiceNode::emit_choices).
    #[inline]
    pub unsafe fn parked_grant(this: *const Self) -> ParkedGrant {
        BitFieldParkedGrant::decode_parked_grant((*this).flags)
    }

    #[inline]
    pub unsafe fn special_loop_state(this: *const Self) -> *mut SpecialLoopState { (*this).special_loop_state }

    #[inline]
    pub unsafe fn characters_preloaded(this: *const Self) -> i32 { (*this).characters_preloaded }

    #[inline]
    pub unsafe fn bound_checked_up_to(this: *const Self) -> i32 { (*this).bound_checked_up_to }

    #[inline]
    pub unsafe fn flush_budget(this: *const Self) -> i32 { (*this).flush_budget as i32 }

    #[inline]
    pub unsafe fn quick_check_performed(this: *mut Self) -> *mut QuickCheckDetails {
        &raw mut (*this).quick_check_performed
    }

    /// Clears any inherited parked-position grant; see parked_grant() for when
    /// an alternative must do this.
    #[inline]
    pub unsafe fn reset_parked_grant(this: *mut Self) {
        (*this).flags = BitFieldParkedGrant::update::<{ BitFieldParkedGrant::MASK_PARKED_GRANT }, 0, 0>(
            (*this).flags,
            ParkedGrant::None,
        );
    }

    #[inline]
    pub unsafe fn set_backtrack(this: *mut Self, backtrack: *mut Label) {
        (*this).backtrack = backtrack;
        // A parked-position grant is tied to the specific target it was issued
        // for; a new target must obtain its own.
        Self::reset_parked_grant(this);
    }

    #[inline]
    pub unsafe fn set_parked_grant(this: *mut Self, grant: ParkedGrant) {
        (*this).flags =
            BitFieldParkedGrant::update::<{ BitFieldParkedGrant::MASK_PARKED_GRANT }, 0, 0>((*this).flags, grant);
    }

    #[inline]
    pub unsafe fn set_special_loop_state(this: *mut Self, state: *mut SpecialLoopState) {
        (*this).special_loop_state = state;
    }

    #[inline]
    pub unsafe fn set_characters_preloaded(this: *mut Self, count: i32) { (*this).characters_preloaded = count; }

    #[inline]
    pub unsafe fn set_bound_checked_up_to(this: *mut Self, to: i32) { (*this).bound_checked_up_to = to; }

    #[inline]
    pub unsafe fn set_flush_budget(this: *mut Self, to: i32) { (*this).flush_budget = to as u16; }

    #[inline]
    pub unsafe fn set_quick_check_performed(this: *mut Self, d: *mut QuickCheckDetails) {
        (*this).quick_check_performed = *d;
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *const Self { (*this).next }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> TraceConstIterator { TraceConstIterator::new(this) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> TraceConstIterator { TraceConstIterator::new(std::ptr::null::<Self>()) }

    pub const NO_STORE: i32 = MIN_INT;
}

impl RegisterFlushInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            undo_action: DeferredActionUndoType::IGNORE,
            value: 0,
            absolute: false,
            clear: false,
            store_position: Trace::NO_STORE,
        }
    }
}

/// Used for fixed length greedy loops (counted loops like .*) and for
/// omnivorous non-greedy loops (the initial loop ahead of a non-anchored
/// regexp).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialLoopState {
    /// Step backwards (fixed length greed loop) or forwards (non-greedy
    /// omnivourous loop.
    pub step_label: NonAssertingLabel,
    pub loop_top_label: NonAssertingLabel,
    pub loop_choice_node: *mut ChoiceNode,
    pub backtrack_trace: Trace,
}

impl SpecialLoopState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NonAssertingLabel::destroy(&raw mut (*this).loop_top_label);
        NonAssertingLabel::destroy(&raw mut (*this).step_label);
    }

    #[inline]
    pub unsafe fn loop_choice_node(this: *const Self) -> *mut ChoiceNode { (*this).loop_choice_node }

    #[inline]
    pub unsafe fn backtrack_trace(this: *mut Self) -> *mut Trace { &raw mut (*this).backtrack_trace }
}

impl rt::Destroy for SpecialLoopState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecialLoopState) { SpecialLoopState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreloadState {
    pub preload_is_current: bool,
    pub preload_has_checked_bounds: bool,
    pub preload_characters: i32,
    pub eats_at_least: i32,
}

impl PreloadState {
    pub const EATS_AT_LEAST_NOT_YET_INITIALIZED: i32 = -1;

    #[inline]
    pub unsafe fn init(this: *mut Self) { (*this).eats_at_least = Self::EATS_AT_LEAST_NOT_YET_INITIALIZED; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrequencyCollator {
    pub frequencies: [CharacterFrequency; RegExpMacroAssembler::TABLE_SIZE as usize],
    pub total_samples: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterFrequency {
    pub counter: i32,
    pub character: i32,
}

impl CharacterFrequency {
    #[inline]
    pub unsafe fn new() -> Self { Self { counter: 0, character: -1 } }

    #[inline]
    pub unsafe fn with_character(character: i32) -> Self { Self { counter: 0, character } }

    #[inline]
    pub unsafe fn increment(this: *mut Self) { (*this).counter = (*this).counter.wrapping_add(1); }

    #[inline]
    pub unsafe fn counter(this: *mut Self) -> i32 { (*this).counter }
}

impl FrequencyCollator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).frequencies as *mut CharacterFrequency,
            rt::len(&raw const (*this).frequencies),
            |e_1| *e_1 = CharacterFrequency::new(),
        );
        (*this).total_samples = 0;
        for i in 0..RegExpMacroAssembler::TABLE_SIZE {
            *(&raw mut (*this).frequencies as *mut CharacterFrequency).offset(i as isize) =
                CharacterFrequency::with_character(i);
        }
    }

    #[inline]
    pub unsafe fn count_character(this: *mut Self, character: i32) {
        let index = character & RegExpMacroAssembler::TABLE_MASK;
        CharacterFrequency::increment((&raw mut (*this).frequencies as *mut CharacterFrequency).offset(index as isize));
        (*this).total_samples = (*this).total_samples.wrapping_add(1);
    }

    /// Does not measure in percent, but rather per-128 (the table size from the
    /// regexp macro assembler).
    #[inline]
    pub unsafe fn frequency(this: *mut Self, in_character: i32) -> i32 {
        if (*this).total_samples < 1 {
            // Division by zero.
            return 1;
        }
        let freq_in_per128: i32 = rt::div(
            CharacterFrequency::counter(
                (&raw mut (*this).frequencies as *mut CharacterFrequency).offset(in_character as isize),
            )
            .wrapping_mul(128),
            (*this).total_samples,
        );
        freq_in_per128
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Compiler {
    pub accept: *mut EndNode,
    pub next_register: i32,
    pub unicode_lookaround_stack_register: i32,
    pub unicode_lookaround_position_register: i32,
    pub work_list: *mut ZoneVector<WorkItem>,
    pub recursion_depth: i32,
    pub flags: FlagsPropertyHandlerFlags,
    pub macro_assembler: *mut RegExpMacroAssembler,
    pub one_byte: bool,
    pub reg_exp_too_big: bool,
    pub limiting_recursion: bool,
    pub to_node_overflow_check_ticks: i32,
    pub optimize: bool,
    pub read_backward: bool,
    /// Set by preprocess_regexp when it prepends the `.*?` search loop.
    pub has_search_prefix: bool,
    pub current_expansion_factor: i32,
    pub frequency_collator: FrequencyCollator,
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerCompilationResult {
    pub error: Error,
    pub code: DirectHandle<Object>,
    pub num_registers: i32,
}

impl CompilerCompilationResult {
    #[inline]
    pub unsafe fn new(err: Error) -> Self { Self { error: err, code: DirectHandle::<Object>::new(), num_registers: 0 } }

    #[inline]
    pub unsafe fn with_code(code: DirectHandle<Object>, registers: i32) -> Self {
        Self { error: Error::None, code, num_registers: registers }
    }

    #[inline]
    pub unsafe fn regexp_too_big() -> Self { Self::new(Error::TooLarge) }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> bool { matches!((*this).error, Error::None) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkItem {
    pub node: *mut Node,
}

impl Compiler {
    #[inline]
    pub unsafe fn allocate_register(this: *mut Self) -> i32 {
        if (*this).next_register >= RegExpMacroAssembler::MAX_REGISTER {
            (*this).reg_exp_too_big = true;
            return (*this).next_register;
        }
        let v = (*this).next_register;
        (*this).next_register = v.wrapping_add(1);
        v
    }

    /// Lookarounds to match lone surrogates for unicode character class matches
    /// are never nested. We can therefore reuse registers.
    #[inline]
    pub unsafe fn unicode_lookaround_stack_register(this: *mut Self) -> i32 {
        if (*this).unicode_lookaround_stack_register == Self::NO_REGISTER {
            (*this).unicode_lookaround_stack_register = Self::allocate_register(this);
        }
        (*this).unicode_lookaround_stack_register
    }

    #[inline]
    pub unsafe fn unicode_lookaround_position_register(this: *mut Self) -> i32 {
        if (*this).unicode_lookaround_position_register == Self::NO_REGISTER {
            (*this).unicode_lookaround_position_register = Self::allocate_register(this);
        }
        (*this).unicode_lookaround_position_register
    }

    #[inline]
    pub unsafe fn add_work(this: *mut Self, node: *mut Node) {
        if !Node::on_work_list(node) && !(*Node::label(node)).is_bound() {
            Node::set_on_work_list(node, true);
            ZoneVector::<WorkItem>::push_back_move((*this).work_list, &mut WorkItem { node });
        }
    }

    #[inline]
    pub unsafe fn macro_assembler(this: *mut Self) -> *mut RegExpMacroAssembler { (*this).macro_assembler }

    #[inline]
    pub unsafe fn accept(this: *mut Self) -> *mut EndNode { (*this).accept }

    pub const MAX_RECURSION: i32 = 100;

    #[inline]
    pub unsafe fn recursion_depth(this: *mut Self) -> i32 { (*this).recursion_depth }

    #[inline]
    pub unsafe fn increment_recursion_depth(this: *mut Self) {
        (*this).recursion_depth = (*this).recursion_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn decrement_recursion_depth(this: *mut Self) {
        (*this).recursion_depth = (*this).recursion_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FlagsPropertyHandlerFlags { (*this).flags }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: FlagsPropertyHandlerFlags) { (*this).flags = flags; }

    #[inline]
    pub unsafe fn set_regexp_too_big(this: *mut Self) { (*this).reg_exp_too_big = true; }

    #[inline]
    pub unsafe fn is_regexp_too_big(this: *const Self) -> bool { (*this).reg_exp_too_big }

    #[inline]
    pub unsafe fn one_byte(this: *mut Self) -> bool { (*this).one_byte }

    #[inline]
    pub unsafe fn optimize(this: *mut Self) -> bool { (*this).optimize }

    #[inline]
    pub unsafe fn set_optimize(this: *mut Self, value: bool) { (*this).optimize = value; }

    #[inline]
    pub unsafe fn limiting_recursion(this: *mut Self) -> bool { (*this).limiting_recursion }

    #[inline]
    pub unsafe fn set_limiting_recursion(this: *mut Self, value: bool) { (*this).limiting_recursion = value; }

    #[inline]
    pub unsafe fn read_backward(this: *mut Self) -> bool { (*this).read_backward }

    #[inline]
    pub unsafe fn set_read_backward(this: *mut Self, value: bool) { (*this).read_backward = value; }

    #[inline]
    pub unsafe fn has_search_prefix(this: *const Self) -> bool { (*this).has_search_prefix }

    #[inline]
    pub unsafe fn frequency_collator(this: *mut Self) -> *mut FrequencyCollator { &raw mut (*this).frequency_collator }

    #[inline]
    pub unsafe fn current_expansion_factor(this: *mut Self) -> i32 { (*this).current_expansion_factor }

    #[inline]
    pub unsafe fn set_current_expansion_factor(this: *mut Self, value: i32) {
        (*this).current_expansion_factor = value;
    }

    /// The recursive nature of to_node node generation means we may run into stack
    /// overflow issues. We introduce periodic checks to detect these, and the
    /// tick counter helps limit overhead of these checks.
    /// TODO(jgruber): This is super hacky and should be replaced by an abort
    /// mechanism or iterative node generation.
    #[inline]
    pub unsafe fn to_node_maybe_check_for_stack_overflow(this: *mut Self) {
        let v = (*this).to_node_overflow_check_ticks;
        (*this).to_node_overflow_check_ticks = v.wrapping_add(1);
        if v % 64 == 0 {
            Self::to_node_check_for_stack_overflow(this);
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    pub const NO_REGISTER: i32 = -1;
}

/// Categorizes character ranges into BMP, non-BMP, lead, and trail surrogates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnicodeRangeSplitter {
    pub bmp: SmallVector<CharacterRange, 8>,
    pub lead_surrogates: SmallVector<CharacterRange, 8>,
    pub trail_surrogates: SmallVector<CharacterRange, 8>,
    pub non_bmp: SmallVector<CharacterRange, 8>,
}

impl UnicodeRangeSplitter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<CharacterRange, 8>>::destroy(&raw mut (*this).non_bmp);
        <SmallVector<CharacterRange, 8>>::destroy(&raw mut (*this).trail_surrogates);
        <SmallVector<CharacterRange, 8>>::destroy(&raw mut (*this).lead_surrogates);
        <SmallVector<CharacterRange, 8>>::destroy(&raw mut (*this).bmp);
    }

    #[inline]
    pub unsafe fn bmp(this: *const Self) -> *const SmallVector<CharacterRange, 8> { &raw const (*this).bmp }

    #[inline]
    pub unsafe fn lead_surrogates(this: *const Self) -> *const SmallVector<CharacterRange, 8> {
        &raw const (*this).lead_surrogates
    }

    #[inline]
    pub unsafe fn trail_surrogates(this: *const Self) -> *const SmallVector<CharacterRange, 8> {
        &raw const (*this).trail_surrogates
    }

    #[inline]
    pub unsafe fn non_bmp(this: *const Self) -> *const SmallVector<CharacterRange, 8> { &raw const (*this).non_bmp }
}

impl rt::Destroy for UnicodeRangeSplitter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnicodeRangeSplitter) { UnicodeRangeSplitter::destroy(this) }
}

impl NonAssertingLabel {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).compiler.is_null() && Compiler::is_regexp_too_big((*this).compiler) {
            Label::unuse_near(this as *mut Label);
            Label::unuse(this as *mut Label);
        }
    }
}

// -------------------------------------------------------------------
// Implementation of the Irregexp regular expression engine.
//
// The Irregexp regular expression engine is intended to be a complete
// implementation of ECMA_SCRIPT regular expressions.  It generates either
// bytecodes or native code.

//   The Irregexp regexp engine is structured in three steps.
//   1) The parser generates an abstract syntax tree.  See ast.cc.
//   2) From the AST a node network is created.  The nodes are all
//      subclasses of Node.  The nodes represent states when
//      executing a regular expression.  Several optimizations are
//      performed on the node network.
//   3) From the nodes we generate either byte codes or native code
//      that can actually execute the regular expression (perform
//      the search).  The code generation step is described in more
//      detail below.

// Code generation.
//
//   The nodes are divided into four main categories.
//   * Choice nodes
//        These represent places where the regular expression can
//        match in more than one way.  For example on entry to an
//        alternation (foo|bar) or a repetition (*, +, ? or {}).
//   * Action nodes
//        These represent places where some action should be
//        performed.  Examples include recording the current position
//        in the input string to a register (in order to implement
//        captures) or other actions on register for example in order
//        to implement the counters needed for {} repetitions.
//   * Matching nodes
//        These attempt to match some element part of the input string.
//        Examples of elements include character classes, plain strings
//        or back references.
//   * End nodes
//        These are used to implement the actions required on finding
//        a successful match or failing to find a match.
//
//   The code generated (whether as byte codes or native code) maintains
//   some state as it runs.  This consists of the following elements:
//
//   * The capture registers.  Used for string captures.
//   * Other registers.  Used for counters etc.
//   * The current position.
//   * The stack of backtracking information.  Used when a matching node
//     fails to find a match and needs to try an alternative.
//
// Conceptual regular expression execution model:
//
//   There is a simple conceptual model of regular expression execution
//   which will be presented first.  The actual code generated is a more
//   efficient simulation of the simple conceptual model:
//
//   * Choice nodes are implemented as follows:
//     For each choice except the last {
//       push current position
//       push backtrack code location
//       <generate code to test for choice>
//       backtrack code location:
//       pop current position
//     }
//     <generate code to test for last choice>
//
//   * Actions nodes are generated as follows
//     <push affected registers on backtrack stack>
//     <generate code to perform action>
//     push backtrack code location
//     <generate code to test for following nodes>
//     backtrack code location:
//     <pop affected registers to restore their state>
//     <pop backtrack location from stack and go to it>
//
//   * Matching nodes are generated as follows:
//     if input string matches at current position
//       update current position
//       <generate code to test for following nodes>
//     else
//       <pop backtrack location from stack and go to it>
//
//   Thus it can be seen that the current position is saved and restored
//   by the choice nodes, whereas the registers are saved and restored by
//   by the action nodes that manipulate them.
//
//   The other interesting aspect of this model is that nodes are generated
//   at the point where they are needed by a recursive call to Emit().  If
//   the node has already been code generated then the Emit() call will
//   generate a jump to the previously generated code instead.  In order to
//   limit recursion it is possible for the Emit() function to put the node
//   on a work list for later generation and instead generate a jump.  The
//   destination of the jump is resolved later when the code is generated.
//
// Actual regular expression code generation.
//
//   Code generation is actually more complicated than the above.  In order to
//   improve the efficiency of the generated code some optimizations are
//   performed
//
//   * Choice nodes have 1-character lookahead.
//     A choice node looks at the following character and eliminates some of
//     the choices immediately based on that character.  This is not yet
//     implemented.
//   * Simple greedy loops store reduced backtracking information.  We call
//     these fixed length loops
//     A quantifier like /.*foo/m will greedily match the whole input.  It will
//     then need to backtrack to a point where it can match "foo".  The naive
//     implementation of this would push each character position onto the
//     backtracking stack, then pop them off one by one.  This would use space
//     proportional to the length of the input string.  However since the "."
//     can only match in one way and always has a constant length (in this case
//     of 1) it suffices to store the current position on the top of the stack
//     once.  Matching now becomes merely incrementing the current position and
//     backtracking becomes decrementing the current position and checking the
//     result against the stored current position.  This is faster and saves
//     space.
//   * The current state is virtualized.
//     This is used to defer expensive operations until it is clear that they
//     are needed and to generate code for a node more than once, allowing
//     specialized an efficient versions of the code to be created. This is
//     explained in the section below.
//
// Execution state virtualization.
//
//   Instead of emitting code, nodes that manipulate the state can record their
//   manipulation in an object called the Trace.  The Trace object can record a
//   current position offset, an optional backtrack code location on the top of
//   the virtualized backtrack stack and some register changes.  When a node is
//   to be emitted it can flush the Trace or update it.  Flushing the Trace
//   will emit code to bring the actual state into line with the virtual state.
//   Avoiding flushing the state can postpone some work (e.g. updates of capture
//   registers).  Postponing work can save time when executing the regular
//   expression since it may be found that the work never has to be done as a
//   failure to match can occur.  In addition it is much faster to jump to a
//   known backtrack code location than it is to pop an unknown backtrack
//   location from the stack and jump there.
//
//   The virtual state found in the Trace affects code generation.  For example
//   the virtual state contains the difference between the actual current
//   position and the virtual current position, and matching code needs to use
//   this offset to attempt a match in the correct location of the input
//   string.  Therefore code generated for a non-trivial trace is specialized
//   to that trace.  The code generator therefore has the ability to generate
//   code for each node several times.  In order to limit the size of the
//   generated code there is an arbitrary limit on how many specialized sets of
//   code may be generated for a given node.  If the limit is reached, the
//   trace is flushed and a generic version of the code for a node is emitted.
//   This is subsequently used for that node.  The code emitted for non-generic
//   trace is not recorded in the node and so it cannot currently be reused in
//   the event that code generation is requested for an identical trace.

#[inline]
pub unsafe fn max_code_unit(one_byte: bool) -> u32 {
    const { assert!(String::MAX_ONE_BYTE_CHAR_CODE_U <= u16::MAX as u32) };
    const { assert!(String::MAX_UTF16_CODE_UNIT_U <= u16::MAX as u32) };
    if one_byte { String::MAX_ONE_BYTE_CHAR_CODE_U } else { String::MAX_UTF16_CODE_UNIT_U }
}

#[inline]
pub unsafe fn char_mask(one_byte: bool) -> u32 { max_code_unit(one_byte) }

impl Tree {
    pub unsafe fn append_to_text(this: *mut Self, text: *mut Text, zone: *mut Zone) { unreachable!() }
}

impl Atom {
    pub unsafe fn append_to_text(this: *mut Self, text: *mut Text, zone: *mut Zone) {
        Text::add_element(text, TextElement::from_atom(this), zone);
    }
}

impl ClassRanges {
    pub unsafe fn append_to_text(this: *mut Self, text: *mut Text, zone: *mut Zone) {
        Text::add_element(text, TextElement::from_class_ranges(this), zone);
    }
}

impl Text {
    pub unsafe fn append_to_text(this: *mut Self, text: *mut Self, zone: *mut Zone) {
        let mut i: i32 = 0;
        while i < ZoneList::<TextElement>::length(Self::elements(this)) {
            Self::add_element(text, *ZoneList::<TextElement>::at(Self::elements(this), i), zone);
            i += 1;
        }
    }
}

impl TextElement {
    pub unsafe fn from_atom(atom: *mut Atom) -> Self { Self::new(TextType::ATOM, atom as *mut Tree) }

    pub unsafe fn from_class_ranges(class_ranges: *mut ClassRanges) -> Self {
        Self::new(TextType::CLASS_RANGES, class_ranges as *mut Tree)
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        match (*this).text_type() {
            TextType::ATOM => Atom::length((*this).atom()),
            TextType::CLASS_RANGES => 1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionCheck {
    pub compiler: *mut Compiler,
}

impl RecursionCheck {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler) -> Self {
        let this = Self { compiler };
        Compiler::increment_recursion_depth(compiler);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Compiler::decrement_recursion_depth((*this).compiler); }
}

impl rt::Destroy for RecursionCheck {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionCheck) { RecursionCheck::destroy(this) }
}

impl Compiler {
    /// Attempts to compile the regexp using an Irregexp code generator.  Returns
    /// a fixed array or a null handle depending on whether it succeeded.
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        capture_count: i32,
        flags: FlagsPropertyHandlerFlags,
        one_byte: bool,
    ) {
        (*this).next_register = JSRegExp::registers_for_capture_count(capture_count);
        (*this).unicode_lookaround_stack_register = Self::NO_REGISTER;
        (*this).unicode_lookaround_position_register = Self::NO_REGISTER;
        (*this).work_list = std::ptr::null_mut::<ZoneVector<WorkItem>>();
        (*this).recursion_depth = 0;
        (*this).flags = flags;
        (*this).macro_assembler = std::ptr::null_mut::<RegExpMacroAssembler>();
        (*this).one_byte = one_byte;
        (*this).reg_exp_too_big = false;
        (*this).limiting_recursion = false;
        (*this).to_node_overflow_check_ticks = 0;
        (*this).optimize = (*V8_FLAGS.p()).regexp_optimization.to_bool();
        (*this).read_backward = false;
        (*this).has_search_prefix = false;
        (*this).current_expansion_factor = 1;
        FrequencyCollator::construct(&raw mut (*this).frequency_collator);
        (*this).isolate = isolate;
        (*this).zone = zone;
        (*this).accept = Zone::make_end_node(zone, EndNodeAction::ACCEPT, flags, zone);
    }

    pub unsafe fn assemble(
        this: *mut Self,
        isolate: *mut Isolate,
        macro_assembler: *mut RegExpMacroAssembler,
        start: *mut Node,
        capture_count: i32,
        re_data: DirectHandle<RegExpData>,
    ) -> CompilerCompilationResult {
        (*this).macro_assembler = macro_assembler;
        let report_error = AssembleClosure { this_: this };
        let mut work_list = ZoneVector::<WorkItem>::new(Self::zone(this));
        (*this).work_list = &raw mut work_list;
        rt::scoped!(NonAssertingLabel, fail = NonAssertingLabel::new(this));
        RegExpMacroAssembler::set_fail_label((*this).macro_assembler, &raw mut fail as *mut Label);
        if !((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).prologue_pushes_fail_label)(
            (*this).macro_assembler,
        ) {
            // The fail label sits at the bottom of the backtrack stack: exhausting all
            // real backtracks pops it and falls through to Fail below. We push it here,
            // before the body is emitted. Assemblers that can elide the backtrack stack
            // defer the push to their prologue instead: backtrack_stack_used() is only
            // final once the whole body is emitted, so only there can they observe that
            // the pattern never backtracks and drop the push (and the stack) entirely.
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).push_backtrack)(
                (*this).macro_assembler,
                &raw mut fail as *mut Label,
            );
        }
        let may_step_back = !Self::one_byte(this) && should_optionally_step_back_to_lead_surrogate(Self::flags(this));
        rt::scoped!(NonAssertingLabel, check_lead_surrogate = NonAssertingLabel::new(this));
        let mut not_in_surrogate_pair = Label::new();
        if may_step_back {
            // Normalize the starting position before matching.
            RegExpMacroAssembler::load_current_character(
                (*this).macro_assembler,
                0,
                &raw mut not_in_surrogate_pair,
                true,
                1,
                RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
            );
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(
                (*this).macro_assembler,
                TRAIL_SURROGATE_START as u16,
                TRAIL_SURROGATE_END as u16,
                &raw mut check_lead_surrogate as *mut Label,
            );
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                (*this).macro_assembler,
                &raw mut not_in_surrogate_pair,
            );
        }
        let mut new_trace = Trace::new();
        if ((**(start as *const *const NodeVtable)).emit)(start, this, &raw mut new_trace).is_error() {
            (*this).work_list = std::ptr::null_mut::<ZoneVector<WorkItem>>();
            return AssembleClosure::call(&raw const report_error);
        }
        ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(
            (*this).macro_assembler,
            &raw mut fail as *mut Label,
        );
        ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).fail)((*this).macro_assembler);
        if may_step_back {
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                (*this).macro_assembler,
                &raw mut check_lead_surrogate as *mut Label,
            );
            RegExpMacroAssembler::load_current_character(
                (*this).macro_assembler,
                -1,
                &raw mut not_in_surrogate_pair,
                true,
                1,
                RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
            );
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range)(
                (*this).macro_assembler,
                LEAD_SURROGATE_START as u16,
                LEAD_SURROGATE_END as u16,
                &raw mut not_in_surrogate_pair,
            );
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
                (*this).macro_assembler,
                -1,
            );
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                (*this).macro_assembler,
                &raw mut not_in_surrogate_pair,
            );
        }
        while !ZoneVector::<WorkItem>::empty(&raw const work_list) {
            let item = *ZoneVector::<WorkItem>::back(&raw mut work_list);
            let node = item.node;
            ZoneVector::<WorkItem>::pop_back(&raw mut work_list);
            Node::set_on_work_list(node, false);
            if !(*Node::label(node)).is_bound() {
                if ((**(node as *const *const NodeVtable)).emit)(node, this, &raw mut new_trace).is_error() {
                    (*this).work_list = std::ptr::null_mut::<ZoneVector<WorkItem>>();
                    return AssembleClosure::call(&raw const report_error);
                }
            }
        }
        // Emit must report every code generation error.
        check!(!Self::is_regexp_too_big(this), c"!IsRegExpTooBig()");
        let code: DirectHandle<HeapObject> =
            ((**((*this).macro_assembler as *const *const RegExpMacroAssemblerVtable)).get_code)(
                (*this).macro_assembler,
                rt::same_bytes(re_data),
                rt::same_bytes((*this).flags),
            );
        (*this).work_list = std::ptr::null_mut::<ZoneVector<WorkItem>>();
        Self::compute_quick_check_filters(this, start, re_data);
        CompilerCompilationResult::with_code(
            DirectHandle::<Object>::from_direct_handle_heap_object(code),
            (*this).next_register,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssembleClosure {
    pub this_: *mut Compiler,
}

impl AssembleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CompilerCompilationResult {
        RegExpMacroAssembler::aborted_code_generation((*(*this).this_).macro_assembler);
        CompilerCompilationResult::regexp_too_big()
    }
}

impl Trace {
    pub unsafe fn mentions_reg(this: *const Self, reg: i32) -> bool {
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while !begin.eq(end) {
            let trace = begin.deref();
            if Self::has_action(trace) && ActionNode::mentions(Self::action(trace), reg) {
                return true;
            }
            TraceConstIterator::inc(&raw mut begin);
        }
        false
    }

    /// Returns true if a deferred position store exists to the specified
    /// register and stores the offset in the out-parameter.  Otherwise
    /// returns false.
    pub unsafe fn get_stored_position(this: *const Self, reg: i32, cp_offset: *mut i32) -> bool {
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while !begin.eq(end) {
            let trace = begin.deref();
            if Self::has_action(trace) && ActionNode::mentions(Self::action(trace), reg) {
                if matches!(ActionNode::action_type((*trace).action), ActionType::STORE_POSITION)
                    || matches!(ActionNode::action_type((*trace).action), ActionType::RESTORE_POSITION)
                {
                    *cp_offset = Self::cp_offset((*trace).next);
                    return true;
                } else {
                    return false;
                }
            }
            TraceConstIterator::inc(&raw mut begin);
        }
        false
    }
}

/// A (dynamically-sized) set of unsigned integers that behaves especially well
/// on small integers (< FIRST_LIMIT). May do zone-allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DynamicBitSet {
    pub first: u32,
    pub remaining: *mut ZoneList<u32>,
}

impl DynamicBitSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { first: 0, remaining: std::ptr::null_mut::<ZoneList<u32>>() } }

    #[inline]
    pub unsafe fn get(self, value: u32) -> bool {
        if value < Self::FIRST_LIMIT {
            (self.first & 1i32.wrapping_shl(value) as u32) != 0
        } else if self.remaining.is_null() {
            false
        } else {
            ZoneList::<u32>::contains(self.remaining, &raw const value)
        }
    }

    /// Destructively set a value in this set.
    #[inline]
    pub unsafe fn set(this: *mut Self, value: u32, zone: *mut Zone) {
        if value < Self::FIRST_LIMIT {
            (*this).first |= 1i32.wrapping_shl(value) as u32;
        } else {
            if (*this).remaining.is_null() {
                (*this).remaining = Zone::make::<ZoneList<u32>>(zone, ZoneList::<u32>::new(1, zone));
            }
            if ZoneList::<u32>::is_empty((*this).remaining)
                || !ZoneList::<u32>::contains((*this).remaining, &raw const value)
            {
                ZoneList::<u32>::add_2((*this).remaining, value, zone);
            }
        }
    }

    pub const FIRST_LIMIT: u32 = 32;
}

impl Trace {
    /// These set methods and advance_current_position_in_trace should be used only on
    /// new traces - the intention is that traces are immutable after creation.
    pub unsafe fn add_action(this: *mut Self, new_action: *mut ActionNode) {
        (*this).action = new_action;
        (*this).flags =
            BitFieldBool2U32::update::<{ BitFieldBool2U32::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>((*this).flags, true);
        // A later search start can change this capture and let a backreference
        // succeed even when the loop reaches the same greedy extent.
        // For /(A+)9\1/ on "AA9A", start 0 captures "AA" and fails; start 1
        // captures "A" and matches. Both loops stop at the same '9'.
        if ActionNode::stores_backreferenced_capture(new_action) {
            Self::reset_parked_grant(this);
        }
    }

    pub unsafe fn find_affected_registers(
        this: *mut Self,
        affected_registers: *mut DynamicBitSet,
        zone: *mut Zone,
    ) -> i32 {
        let mut max_register = Compiler::NO_REGISTER;
        let mut begin = Self::begin(this);
        let end = Self::end(this);
        while !begin.eq(end) {
            let trace = begin.deref();
            let action = (*trace).action;
            if !action.is_null() {
                let to = ActionNode::register_to(action);
                let mut i = ActionNode::register_from(action);
                while i <= to {
                    DynamicBitSet::set(affected_registers, i as u32, zone);
                    i = i.wrapping_add(1);
                }
                if to > max_register {
                    max_register = to;
                }
            }
            TraceConstIterator::inc(&raw mut begin);
        }
        max_register
    }

    pub unsafe fn restore_affected_registers(
        this: *mut Self,
        assembler: *mut RegExpMacroAssembler,
        max_register: i32,
        registers_to_pop: *const DynamicBitSet,
        registers_to_clear: *const DynamicBitSet,
    ) {
        let mut reg = max_register;
        while reg >= 0 {
            if (*registers_to_pop).get(reg as u32) {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).pop_register)(assembler, reg);
            } else if (*registers_to_clear).get(reg as u32) {
                let clear_to = reg;
                while reg > 0 && (*registers_to_clear).get((reg - 1) as u32) {
                    reg -= 1;
                }
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).clear_registers)(assembler, reg, clear_to);
            }
            reg = reg.wrapping_sub(1);
        }
    }

    /// Scans back through the deferred actions to find, for a given register, what
    /// needs to be done to effectuate the deferred actions.  Also tells us what
    /// needs to be undone on backtrack.
    pub unsafe fn scan_deferred_actions(this: *mut Self, top: *mut Self, reg: i32, info: *mut RegisterFlushInfo) {
        // The chronologically first deferred action in the trace
        // is used to infer the action needed to restore a register
        // to its previous state (or not, if it's safe to ignore it).

        // This is a little tricky because we are scanning the actions in reverse
        // historical order (newest first).
        let mut begin = Self::begin(top);
        let end = Self::end(top);
        while !begin.eq(end) {
            'next: {
                let trace = begin.deref();
                let action = (*trace).action;
                if action.is_null() {
                    break 'next;
                }
                if ActionNode::mentions(action, reg) {
                    match ActionNode::action_type(action) {
                        ActionType::SET_REGISTER_FOR_LOOP => {
                            if !(*info).absolute {
                                (*info).value = (*info).value.wrapping_add(ActionNode::value(action));
                                (*info).absolute = true;
                            }
                            // SET_REGISTER_FOR_LOOP is only used for newly introduced loop
                            // counters. They can have a significant previous value if they
                            // occur in a loop. TODO(lrn): Propagate this information, so
                            // we can set undo_action to IGNORE if we know there is no value to
                            // restore.
                            (*info).undo_action = DeferredActionUndoType::RESTORE;
                        }
                        ActionType::INCREMENT_REGISTER => {
                            if !(*info).absolute {
                                (*info).value = (*info).value.wrapping_add(1);
                            }
                            (*info).undo_action = DeferredActionUndoType::RESTORE;
                        }
                        ActionType::STORE_POSITION | ActionType::RESTORE_POSITION => {
                            if !(*info).clear && (*info).store_position == Self::NO_STORE {
                                (*info).store_position = Self::cp_offset(Self::next(trace));
                            }
                            // For captures we know that stores and clears alternate.
                            // Other register, are never cleared, and if the occur
                            // inside a loop, they might be assigned more than once.
                            if reg <= 1 {
                                // Registers zero and one, aka "capture zero", is
                                // always set correctly if we succeed. There is no
                                // need to undo a setting on backtrack, because we
                                // will set it again or fail.
                                (*info).undo_action = DeferredActionUndoType::IGNORE;
                            } else if matches!(ActionNode::action_type(action), ActionType::STORE_POSITION) {
                                (*info).undo_action = DeferredActionUndoType::CLEAR;
                            } else {
                                (*info).undo_action = DeferredActionUndoType::RESTORE;
                            }
                        }
                        ActionType::CLEAR_CAPTURES => {
                            // Since we're scanning in reverse order, if we've already
                            // set the position we have to ignore historically earlier
                            // clearing operations.
                            if (*info).store_position == Self::NO_STORE {
                                (*info).clear = true;
                            }
                            (*info).undo_action = DeferredActionUndoType::RESTORE;
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                }
            }
            TraceConstIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn perform_deferred_actions(
        this: *mut Self,
        assembler: *mut RegExpMacroAssembler,
        max_register: i32,
        affected_registers: *const DynamicBitSet,
        registers_to_pop: *mut DynamicBitSet,
        registers_to_clear: *mut DynamicBitSet,
        zone: *mut Zone,
    ) {
        // Count pushes performed to force a stack limit check occasionally.
        let mut pushes: i32 = 0;
        let mut reg: i32 = 0;
        while reg <= max_register {
            'next: {
                if !(*affected_registers).get(reg as u32) {
                    break 'next;
                }
                let mut info = RegisterFlushInfo::new();
                Self::scan_deferred_actions(this, this, reg, &raw mut info);
                // Prepare for the undo-action (e.g., push if it's going to be popped).
                if matches!(info.undo_action, DeferredActionUndoType::RESTORE) {
                    pushes = pushes.wrapping_add(1);
                    let mut stack_check = StackCheckFlag::NoStackLimitCheck;
                    if pushes == RegExpMacroAssembler::stack_limit_slack_slot_count(assembler) {
                        stack_check = StackCheckFlag::CheckStackLimit;
                        pushes = 0;
                    }
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).push_register)(
                        assembler,
                        reg,
                        stack_check as u8,
                    );
                    DynamicBitSet::set(registers_to_pop, reg as u32, zone);
                } else if matches!(info.undo_action, DeferredActionUndoType::CLEAR) {
                    DynamicBitSet::set(registers_to_clear, reg as u32, zone);
                }
                // Perform the chronologically last action (or accumulated increment)
                // for the register.
                if info.store_position != Self::NO_STORE {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(
                        assembler,
                        reg,
                        info.store_position,
                    );
                } else if info.clear {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).clear_registers)(assembler, reg, reg);
                } else if info.absolute {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).set_register)(
                        assembler, reg, info.value,
                    );
                } else if info.value != 0 {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).advance_register)(
                        assembler, reg, info.value,
                    );
                }
            }
            reg = reg.wrapping_add(1);
        }
    }

    /// This is called as we come into a loop choice node and some other tricky
    /// nodes.  It normalizes the state of the code generator to ensure we can
    /// generate generic code.  If the mode indicates that we are in a success
    /// situation then don't push anything, because the stack is about to be
    /// discarded, and also don't update the current position.
    pub unsafe fn flush(this: *mut Self, compiler: *mut Compiler, successor: *mut Node, mode: FlushMode) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        // Normally we don't need to update the current position register if we are
        // about to stop because we had a successful match, but the global mode
        // requires the current position register to be updated so it can start the
        // next match.  TODO(erikcorry): Perhaps it should use capture register 1
        // instead.
        let update_current_position = (*this).cp_offset != 0
            && (!matches!(mode, FlushMode::FlushSuccess) || RegExpMacroAssembler::global(assembler));
        if !Self::has_any_actions(this) && (Self::backtrack(this).is_null() || matches!(mode, FlushMode::FlushSuccess))
        {
            // Here we just have some deferred cp advances to fix and we are back to
            // a normal situation.  We may also have to forget some information gained
            // through a quick check that was already performed.
            if update_current_position {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
                    assembler,
                    (*this).cp_offset,
                );
            }
            // Create a new trivial state and generate the node with that.
            let mut new_state = Self::new();
            return ((**(successor as *const *const NodeVtable)).emit)(successor, compiler, &raw mut new_state);
        }
        // Generate deferred actions here along with code to undo them again.
        let mut affected_registers = DynamicBitSet::new();
        // Skip the per-flush bt-stack frame when the successor is an atomic
        // LoopChoice (see AtomicLoopKind): retreating before re-entering
        // the outer scan cannot turn a failed continuation into a match, and the
        // standard restore would make the outer retry O(n^2) on long runs.
        //
        // Two levels of skip:
        //   skip_position_save: drop push_current_position + pop_current_position.
        //   skip_undo_frame: additionally drop push_backtrack(&undo) and the undo
        //     body (requires all-IGNORE register undo).  With no frame pushed,
        //     the bt-stack dispatch would pop an outer frame too early, so the
        //     body's failures must go_to the outer backtrack statically.
        //
        // Besides a single-code-unit body this requires a parked-position grant
        // strong enough for the pending cp advance and the loop kind (see the
        // ParkedGrant levels in regexp-nodes.h).  The gate below mirrors that:
        // kAtEnd/kDisjoint skip at cp_offset == 0 under any grant and with a pending
        // prefix only under a uniform-prefix grant; Boundary skips only under a
        // materialized nonempty uniform prefix.
        let mut drain_useless_loop: *mut LoopChoiceNode = std::ptr::null_mut::<LoopChoiceNode>();
        if matches!(mode, FlushMode::FlushFull) && !matches!(Self::parked_grant(this), ParkedGrant::None) {
            // Parking is only sound for a single-code-unit body (see
            // choose_fixed_length_loop_drain_mode); a wider body could skip a matching start
            // position.
            let loop_: *mut LoopChoiceNode =
                ((**(successor as *const *const NodeVtable)).as_loop_choice_node)(successor);
            if !loop_.is_null() && LoopChoiceNode::fixed_length_body_iteration_length(loop_) == 1 {
                let uniform_prefix = matches!(Self::parked_grant(this), ParkedGrant::ParkedUniformPrefix)
                    || matches!(Self::parked_grant(this), ParkedGrant::ParkedNonEmptyUniformPrefix);
                match LoopChoiceNode::atomic_loop_kind(loop_) {
                    AtomicLoopKind::None => {}
                    AtomicLoopKind::AtEnd | AtomicLoopKind::Total | AtomicLoopKind::Disjoint => {
                        if (*this).cp_offset == 0 || ((*this).cp_offset > 0 && uniform_prefix) {
                            drain_useless_loop = loop_;
                        }
                    }
                    AtomicLoopKind::Boundary => {
                        if (*this).cp_offset > 0 && uniform_prefix {
                            drain_useless_loop = loop_;
                        }
                    }
                }
            }
        }
        let skip_position_save = !drain_useless_loop.is_null();
        if !skip_position_save && !Self::backtrack(this).is_null() && !matches!(mode, FlushMode::FlushSuccess) {
            // Here we have a concrete backtrack location.  These are set up by choice
            // nodes and so they indicate that we have a deferred save of the current
            // position which we may need to emit here.
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).push_current_position)(assembler);
        }
        let max_register = Self::find_affected_registers(this, &raw mut affected_registers, Compiler::zone(compiler));
        // Decide whether the entire undo frame can be skipped.  Only IGNORE-only
        // undo qualifies: a RESTORE or CLEAR would need a pop or ClearRegisters in
        // the undo body we are dropping.  keep_recursing gates the inline emit that
        // replaces the add_work+go_to fallback.
        let mut skip_undo_frame = false;
        if !drain_useless_loop.is_null() && Node::keep_recursing(drain_useless_loop as *mut Node, compiler) {
            skip_undo_frame = true;
            let mut reg: i32 = 0;
            'outer: while reg <= max_register {
                'next: {
                    if !affected_registers.get(reg as u32) {
                        break 'next;
                    }
                    let mut info = RegisterFlushInfo::new();
                    Self::scan_deferred_actions(this, this, reg, &raw mut info);
                    if !matches!(info.undo_action, DeferredActionUndoType::IGNORE) {
                        skip_undo_frame = false;
                        break 'outer;
                    }
                }
                reg = reg.wrapping_add(1);
            }
        }
        let mut registers_to_pop = DynamicBitSet::new();
        let mut registers_to_clear = DynamicBitSet::new();
        Self::perform_deferred_actions(
            this,
            assembler,
            max_register,
            &raw const affected_registers,
            &raw mut registers_to_pop,
            &raw mut registers_to_clear,
            Compiler::zone(compiler),
        );
        if update_current_position {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
                assembler,
                (*this).cp_offset,
            );
        }
        if matches!(mode, FlushMode::FlushSuccess) {
            let mut new_state = Self::new();
            return ((**(successor as *const *const NodeVtable)).emit)(successor, compiler, &raw mut new_state);
        }
        if skip_undo_frame {
            // All-IGNORE undo (pre-scanned above), so perform_deferred_actions pushed
            // no registers and the undo body would be empty: skip push_backtrack and
            // the undo body; the body's failures go_to the outer backtrack directly.
            // Call ChoiceNode::Emit to bypass LoopChoiceNode::Emit's
            // non-trivial-trace Flush check (no second frame around this body).
            let mut new_state = Self::new();
            Self::set_backtrack(&raw mut new_state, Self::backtrack(this));
            // Same target, so our grant transfers.  Materializing a nonempty prefix
            // (cp_offset > 0, admitted above only under a uniform-prefix grant)
            // upgrades it to ParkedNonEmptyUniformPrefix; see that enumerator.
            Self::set_parked_grant(
                &raw mut new_state,
                if (*this).cp_offset > 0 { ParkedGrant::ParkedNonEmptyUniformPrefix } else { Self::parked_grant(this) },
            );
            return ChoiceNode::emit(drain_useless_loop as *mut ChoiceNode, compiler, &raw mut new_state);
        }
        // Create a new trivial state and generate the node with that.
        rt::scoped!(NonAssertingLabel, undo = NonAssertingLabel::new(compiler));
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).push_backtrack)(
            assembler,
            &raw mut undo as *mut Label,
        );
        if Node::keep_recursing(successor, compiler) {
            let mut new_state = Self::new();
            let r: EmitResult =
                ((**(successor as *const *const NodeVtable)).emit)(successor, compiler, &raw mut new_state);
            if r.is_error() {
                return r;
            }
        } else {
            Compiler::add_work(compiler, successor);
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, Node::label(successor));
        }
        // On backtrack we need to restore state.
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(
            assembler,
            &raw mut undo as *mut Label,
        );
        Self::restore_affected_registers(
            this,
            assembler,
            max_register,
            &raw const registers_to_pop,
            &raw const registers_to_clear,
        );
        if Self::backtrack(this).is_null() {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).backtrack)(assembler);
        } else {
            if !skip_position_save {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).pop_current_position)(assembler);
            }
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, Self::backtrack(this));
        }
        EmitResult::success()
    }
}

impl NegativeSubmatchSuccess {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        // Omit flushing the trace. We discard the entire stack frame anyway.

        if !(*Node::label(this as *mut Node)).is_bound() {
            // We are completely independent of the trace, since we ignore it,
            // so this code can be used as the generic version.
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                assembler,
                Node::label(this as *mut Node),
            );
        }
        // Throw away everything on the backtrack stack since the start
        // of the negative submatch and restore the character position.
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).read_current_position_from_register)(
            assembler,
            (*this).current_position_register,
        );
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).read_stack_pointer_from_register)(
            assembler,
            (*this).stack_pointer_register,
        );
        if (*this).clear_capture_count > 0 {
            // Clear any captures that might have been performed during the success
            // of the body of the negative look-ahead.
            let clear_capture_end =
                (*this).clear_capture_start.wrapping_add((*this).clear_capture_count).wrapping_sub(1);
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).clear_registers)(
                assembler,
                (*this).clear_capture_start,
                clear_capture_end,
            );
        }
        // Now that we have unwound the stack we find at the top of the stack the
        // backtrack that the begin_negative_submatch node got.
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).backtrack)(assembler);
        EmitResult::success()
    }
}

impl EndNode {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        if matches!((*this).action, EndNodeAction::BACKTRACK) {
            // This node always backtracks, and we can do that immediately without
            // flushing first.  In practice many of these nodes have been eliminated
            // already during the to_node phase, so it should not happen often.
            if Trace::is_trivial(trace) && !(*Node::label(this as *mut Node)).is_bound() {
                // We only need this if the node was pushed on the work list with
                // add_work, which can only happen with a stack overflow (keep_recursing
                // returns false).
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                    assembler,
                    Node::label(this as *mut Node),
                );
            }
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, Trace::backtrack(trace));
            return EmitResult::success();
        }
        // The BACKTRACK case was handled above the NEGATIVE_SUBMATCH_SUCCESS is
        // handled in a different virtual method.
        let _cmp = cmp_eq_impl_end_node_action(EndNodeAction::ACCEPT, (*this).action);
        rt::check!(_cmp, v8_fatal, c"ACCEPT == action_");
        if !Trace::is_trivial(trace) {
            return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushSuccess);
        }
        if !(*Node::label(this as *mut Node)).is_bound() {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                assembler,
                Node::label(this as *mut Node),
            );
        }
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).succeed)(assembler);
        EmitResult::success()
    }
}

impl GuardedAlternative {
    pub unsafe fn add_guard(this: *mut Self, guard: *mut Guard, zone: *mut Zone) {
        if (*this).guards.is_null() {
            (*this).guards = Zone::make::<ZoneList<*mut Guard>>(zone, ZoneList::<*mut Guard>::new(1, zone));
        }
        ZoneList::<*mut Guard>::add_2((*this).guards, guard, zone);
    }
}

impl ActionNode {
    pub unsafe fn set_register_for_loop(
        reg: i32,
        val: i32,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        Zone::make_action_node(
            Node::zone(on_success),
            ActionType::SET_REGISTER_FOR_LOOP,
            on_success,
            flags,
            reg,
            reg,
            val,
        )
    }

    pub unsafe fn increment_register(reg: i32, on_success: *mut Node, flags: FlagsPropertyHandlerFlags) -> *mut Self {
        Zone::make_action_node(Node::zone(on_success), ActionType::INCREMENT_REGISTER, on_success, flags, reg, -1, 0)
    }

    pub unsafe fn store_position(
        reg: i32,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
        capture: *const Capture,
    ) -> *mut Self {
        let node =
            Zone::make_action_node(Node::zone(on_success), ActionType::STORE_POSITION, on_success, flags, reg, -1, 0);
        (*(*node).data.u_simple()).capture = capture;
        node
    }

    pub unsafe fn stores_backreferenced_capture(this: *const Self) -> bool {
        matches!(Self::action_type(this), ActionType::STORE_POSITION)
            && !(*(*this).data.u_simple()).capture.is_null()
            && Capture::is_backreferenced((*(*this).data.u_simple()).capture)
    }

    pub unsafe fn restore_position(reg: i32, on_success: *mut Node, flags: FlagsPropertyHandlerFlags) -> *mut Self {
        Zone::make_action_node(Node::zone(on_success), ActionType::RESTORE_POSITION, on_success, flags, reg, -1, 0)
    }

    pub unsafe fn clear_captures(
        range: Interval,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        Zone::make_action_node(
            Node::zone(on_success),
            ActionType::CLEAR_CAPTURES,
            on_success,
            flags,
            range.from(),
            range.to(),
            0,
        )
    }

    pub unsafe fn begin_positive_submatch(
        stack_reg: i32,
        position_reg: i32,
        body: *mut Node,
        success_node: *mut Self,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let result = Zone::make::<Self>(Node::zone(body), Self::new(ActionType::BEGIN_POSITIVE_SUBMATCH, body, flags));
        (*result).data.u_submatch.stack_pointer_register = stack_reg;
        (*result).data.u_submatch.current_position_register = position_reg;
        (*result).data.u_submatch.success_node = success_node;
        result
    }

    pub unsafe fn begin_negative_submatch(
        stack_reg: i32,
        position_reg: i32,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let result = Zone::make::<Self>(
            Node::zone(on_success),
            Self::new(ActionType::BEGIN_NEGATIVE_SUBMATCH, on_success, flags),
        );
        (*result).data.u_submatch.stack_pointer_register = stack_reg;
        (*result).data.u_submatch.current_position_register = position_reg;
        result
    }

    pub unsafe fn positive_submatch_success(
        stack_reg: i32,
        position_reg: i32,
        clear_register_count: i32,
        clear_register_from: i32,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let result = Zone::make::<Self>(
            Node::zone(on_success),
            Self::new(ActionType::POSITIVE_SUBMATCH_SUCCESS, on_success, flags),
        );
        (*result).data.u_submatch.stack_pointer_register = stack_reg;
        (*result).data.u_submatch.current_position_register = position_reg;
        (*result).data.u_submatch.clear_register_count = clear_register_count;
        (*result).data.u_submatch.clear_register_from = clear_register_from;
        result
    }

    pub unsafe fn empty_match_check(
        start_register: i32,
        repetition_register: i32,
        repetition_limit: i32,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let result =
            Zone::make::<Self>(Node::zone(on_success), Self::new(ActionType::EMPTY_MATCH_CHECK, on_success, flags));
        (*(*result).data.u_empty_match_check()).start_register = start_register;
        (*(*result).data.u_empty_match_check()).repetition_register = repetition_register;
        (*(*result).data.u_empty_match_check()).repetition_limit = repetition_limit;
        result
    }

    pub unsafe fn eats_at_least(characters: i32, on_success: *mut Node, flags: FlagsPropertyHandlerFlags) -> *mut Self {
        let result =
            Zone::make::<Self>(Node::zone(on_success), Self::new(ActionType::EATS_AT_LEAST, on_success, flags));
        (*(*result).data.u_eats_at_least()).characters = characters;
        result
    }

    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_action(visitor as *mut Analysis, this);
    }
}

impl AssertionNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_assertion(visitor as *mut Analysis, this);
    }
}

impl BackReferenceNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_back_reference(visitor as *mut Analysis, this);
    }
}

impl ChoiceNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_choice(visitor as *mut Analysis, this);
    }
}

impl EndNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_end(visitor as *mut Analysis, this);
    }
}

impl LoopChoiceNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_loop_choice(visitor as *mut Analysis, this);
    }
}

impl NegativeLookaroundChoiceNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_negative_lookaround_choice(visitor as *mut Analysis, this);
    }
}

impl TextNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_text(visitor as *mut Analysis, this);
    }
}

impl UnanchoredAdvanceNode {
    pub unsafe fn accept(this: *mut Self, visitor: *mut NodeVisitor) {
        Analysis::visit_unanchored_advance(visitor as *mut Analysis, this);
    }
}

impl ChoiceNode {
    // -------------------------------------------------------------------
    // Emit code.

    pub unsafe fn generate_guard(
        this: *mut Self,
        macro_assembler: *mut RegExpMacroAssembler,
        guard: *mut Guard,
        trace: *mut Trace,
    ) {
        match (*guard).op() {
            GuardRelation::LT => {
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).if_register_ge)(
                    macro_assembler,
                    (*guard).reg(),
                    (*guard).value(),
                    Trace::backtrack(trace),
                );
            }
            GuardRelation::GEQ => {
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).if_register_lt)(
                    macro_assembler,
                    (*guard).reg(),
                    (*guard).value(),
                    Trace::backtrack(trace),
                );
            }
        }
    }
}

pub unsafe fn short_cut_emit_character_pair(
    macro_assembler: *mut RegExpMacroAssembler,
    one_byte: bool,
    c1: u16,
    c2: u16,
    on_failure: *mut Label,
) -> bool {
    let char_mask = self::char_mask(one_byte);
    let exor = c1 ^ c2;
    // Check whether exor has only one bit set.
    if ((exor as i32 - 1) & exor as i32) == 0 {
        // If c1 and c2 differ only by one bit.
        // Ecma262UnCanonicalize always gives the highest number last.
        let mask = char_mask as u16 ^ exor;
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
            macro_assembler,
            c1 as u32,
            mask as u32,
            on_failure,
        );
        return true;
    }
    let diff = c2.wrapping_sub(c1);
    if ((diff as i32 - 1) & diff as i32) == 0 && c1 >= diff {
        // If the characters differ by 2^n but don't differ by one bit then
        // subtract the difference from the found character, then do the or
        // trick.  We avoid the theoretical case where negative numbers are
        // involved in order to simplify code generation.
        let mask = char_mask as u16 ^ diff;
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_minus_and)(
            macro_assembler,
            c1.wrapping_sub(diff),
            diff,
            mask,
            on_failure,
        );
        return true;
    }
    false
}

pub unsafe fn emit_boundary_test(
    masm: *mut RegExpMacroAssembler,
    border: i32,
    fall_through: *mut Label,
    above_or_equal: *mut Label,
    below: *mut Label,
) {
    if below != fall_through {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_lt)(masm, border as u16, below);
        if above_or_equal != fall_through {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).go_to)(masm, above_or_equal);
        }
    } else {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_gt)(
            masm,
            border.wrapping_sub(1) as u16,
            above_or_equal,
        );
    }
}

pub unsafe fn emit_double_boundary_test(
    masm: *mut RegExpMacroAssembler,
    first: i32,
    last: i32,
    fall_through: *mut Label,
    in_range: *mut Label,
    out_of_range: *mut Label,
) {
    if in_range == fall_through {
        if first == last {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
                masm,
                first as u32,
                out_of_range,
            );
        } else {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range)(
                masm,
                first as u16,
                last as u16,
                out_of_range,
            );
        }
    } else {
        if first == last {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character)(masm, first as u32, in_range);
        } else {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(
                masm,
                first as u16,
                last as u16,
                in_range,
            );
        }
        if out_of_range != fall_through {
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).go_to)(masm, out_of_range);
        }
    }
}

/// even_label is for ranges[i] to ranges[i + 1] where i - start_index is even.
/// odd_label is for ranges[i] to ranges[i + 1] where i - start_index is odd.
pub unsafe fn emit_use_lookup_table(
    masm: *mut RegExpMacroAssembler,
    ranges: *mut ZoneList<u32>,
    start_index: u32,
    end_index: u32,
    min_char: u32,
    fall_through: *mut Label,
    even_label: *mut Label,
    odd_label: *mut Label,
) {
    // Assert that everything is on one TABLE_SIZE page.
    rt::local!(templ, [i8; EMIT_USE_LOOKUP_TABLE_SIZE as usize]);
    let on_bit_set: *mut Label;
    let on_bit_clear: *mut Label;
    let mut bit: i32;
    if even_label == fall_through {
        on_bit_set = odd_label;
        on_bit_clear = even_label;
        bit = 1;
    } else {
        on_bit_set = even_label;
        on_bit_clear = odd_label;
        bit = 0;
    }
    let mut i: u32 = 0;
    while i < (*ZoneList::<u32>::at(ranges, start_index as i32) & EMIT_USE_LOOKUP_TABLE_MASK)
        && i < EMIT_USE_LOOKUP_TABLE_SIZE
    {
        *(templ as *mut i8).offset(i as isize) = bit as i8;
        i += 1;
    }
    let mut j: u32 = 0;
    bit ^= 1;
    for i in start_index..end_index {
        j = *ZoneList::<u32>::at(ranges, i as i32) & EMIT_USE_LOOKUP_TABLE_MASK;
        while j < (*ZoneList::<u32>::at(ranges, (i + 1) as i32) & EMIT_USE_LOOKUP_TABLE_MASK) {
            *(templ as *mut i8).offset(j as isize) = bit as i8;
            j += 1;
        }
        bit ^= 1;
    }
    for i in j..EMIT_USE_LOOKUP_TABLE_SIZE {
        *(templ as *mut i8).offset(i as isize) = bit as i8;
    }
    let factory = Isolate::factory(RegExpMacroAssembler::isolate(masm));
    // TODO(erikcorry): Cache these.
    let ba = FactoryBase::<Factory>::new_byte_array(
        factory as *mut FactoryBase<Factory>,
        EMIT_USE_LOOKUP_TABLE_SIZE,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    for i in 0..EMIT_USE_LOOKUP_TABLE_SIZE {
        <PrimitiveArrayBase<ByteArray, u8>>::set(
            ba.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
            i as i32,
            *(templ as *mut i8).offset(i as isize) as u8,
        );
    }
    ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(masm, rt::same_bytes(ba), on_bit_set);
    if on_bit_clear != fall_through {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).go_to)(masm, on_bit_clear);
    }
}

pub const EMIT_USE_LOOKUP_TABLE_SIZE: u32 = RegExpMacroAssembler::TABLE_SIZE as u32;

pub const EMIT_USE_LOOKUP_TABLE_MASK: u32 = RegExpMacroAssembler::TABLE_MASK as u32;

pub unsafe fn cut_out_range(
    masm: *mut RegExpMacroAssembler,
    ranges: *mut ZoneList<u32>,
    start_index: u32,
    end_index: u32,
    cut_index: u32,
    even_label: *mut Label,
    odd_label: *mut Label,
) {
    let odd = (cut_index.wrapping_sub(start_index) & 1) == 1;
    let in_range_label: *mut Label = if odd { odd_label } else { even_label };
    let mut dummy = Label::new();
    emit_double_boundary_test(
        masm,
        *ZoneList::<u32>::at(ranges, cut_index as i32) as i32,
        (*ZoneList::<u32>::at(ranges, cut_index.wrapping_add(1) as i32)).wrapping_sub(1) as i32,
        &raw mut dummy,
        in_range_label,
        &raw mut dummy,
    );
    // Cut out the single range by rewriting the array.  This creates a new
    // range that is a merger of the two ranges on either side of the one we
    // are cutting out.  The oddity of the labels is preserved.
    let mut j = cut_index;
    while j > start_index {
        *ZoneList::<u32>::at(ranges, j as i32) = *ZoneList::<u32>::at(ranges, (j - 1) as i32);
        j -= 1;
    }
    for j in cut_index.wrapping_add(1)..end_index {
        *ZoneList::<u32>::at(ranges, j as i32) = *ZoneList::<u32>::at(ranges, (j + 1) as i32);
    }
}

/// Unicode case.  Split the search space into kSize spaces that are handled
/// with recursion.
pub unsafe fn split_search_space(
    ranges: *mut ZoneList<u32>,
    start_index: u32,
    end_index: u32,
    new_start_index: *mut u32,
    new_end_index: *mut u32,
    border: *mut u32,
) {
    let first = *ZoneList::<u32>::at(ranges, start_index as i32);
    let last = (*ZoneList::<u32>::at(ranges, end_index as i32)).wrapping_sub(1);
    *new_start_index = start_index;
    *border = (*ZoneList::<u32>::at(ranges, start_index as i32) & !SPLIT_SEARCH_SPACE_MASK)
        .wrapping_add(SPLIT_SEARCH_SPACE_SIZE);
    while *new_start_index < end_index {
        if *ZoneList::<u32>::at(ranges, *new_start_index as i32) > *border {
            break;
        }
        *new_start_index = (*new_start_index).wrapping_add(1);
    }
    // new_start_index is the index of the first edge that is beyond the
    // current kSize space.

    // For very large search spaces we do a binary chop search of the non-Latin1
    // space instead of just going to the end of the current kSize space.  The
    // heuristics are complicated a little by the fact that any 128-character
    // encoding space can be quickly tested with a table lookup, so we don't
    // wish to do binary chop search at a smaller granularity than that.  A
    // 128-character space can take up a lot of space in the ranges array if,
    // for example, we only want to match every second character (eg. the lower
    // case characters on some Unicode pages).
    let binary_chop_index = end_index.wrapping_add(start_index) / 2;
    // The first test ensures that we get to the code that handles the Latin1
    // range with a single not-taken branch, speeding up this important
    // character range (even non-Latin1 charset-based text has spaces and
    // punctuation).
    // Latin1 case.
    if (*border).wrapping_sub(1) > String::MAX_ONE_BYTE_CHAR_CODE as u32
        && end_index.wrapping_sub(start_index) > (*new_start_index).wrapping_sub(start_index).wrapping_mul(2)
        && last.wrapping_sub(first) > SPLIT_SEARCH_SPACE_SIZE * 2
        && binary_chop_index > *new_start_index
        && *ZoneList::<u32>::at(ranges, binary_chop_index as i32) >= first.wrapping_add(2 * SPLIT_SEARCH_SPACE_SIZE)
    {
        let mut scan_forward_for_section_border = binary_chop_index;
        let new_border =
            (*ZoneList::<u32>::at(ranges, binary_chop_index as i32) | SPLIT_SEARCH_SPACE_MASK).wrapping_add(1);
        while scan_forward_for_section_border < end_index {
            if *ZoneList::<u32>::at(ranges, scan_forward_for_section_border as i32) > new_border {
                *new_start_index = scan_forward_for_section_border;
                *border = new_border;
                break;
            }
            scan_forward_for_section_border += 1;
        }
    }
    *new_end_index = (*new_start_index).wrapping_sub(1);
    if *ZoneList::<u32>::at(ranges, *new_end_index as i32) == *border {
        *new_end_index = (*new_end_index).wrapping_sub(1);
    }
    if *border >= *ZoneList::<u32>::at(ranges, end_index as i32) {
        *border = *ZoneList::<u32>::at(ranges, end_index as i32);
        *new_start_index = end_index; // Won't be used.
        *new_end_index = end_index.wrapping_sub(1);
    }
}

pub const SPLIT_SEARCH_SPACE_SIZE: u32 = RegExpMacroAssembler::TABLE_SIZE as u32;

pub const SPLIT_SEARCH_SPACE_MASK: u32 = RegExpMacroAssembler::TABLE_MASK as u32;

/// Gets a series of segment boundaries representing a character class.  If the
/// character is in the range between an even and an odd boundary (counting from
/// start_index) then go to even_label, otherwise go to odd_label.  We already
/// know that the character is in the range of min_char to max_char inclusive.
/// Either label can be nullptr indicating backtracking.  Either label can also
/// be equal to the fall_through label.
pub unsafe fn generate_branches(
    masm: *mut RegExpMacroAssembler,
    ranges: *mut ZoneList<u32>,
    start_index: u32,
    end_index: u32,
    min_char: u32,
    max_char: u32,
    fall_through: *mut Label,
    even_label: *mut Label,
    odd_label: *mut Label,
) {
    let first = *ZoneList::<u32>::at(ranges, start_index as i32);
    let last = (*ZoneList::<u32>::at(ranges, end_index as i32)).wrapping_sub(1);
    // Just need to test if the character is before or on-or-after
    // a particular character.
    if start_index == end_index {
        emit_boundary_test(masm, first as i32, fall_through, even_label, odd_label);
        return;
    }
    // Another almost trivial case:  There is one interval in the middle that is
    // different from the end intervals.
    if start_index.wrapping_add(1) == end_index {
        emit_double_boundary_test(masm, first as i32, last as i32, fall_through, even_label, odd_label);
        return;
    }
    // It's not worth using table lookup if there are very few intervals in the
    // character class.
    if end_index.wrapping_sub(start_index) <= 6 {
        // It is faster to test for individual characters, so we look for those
        // first, then try arbitrary ranges in the second round.
        let mut cut = *NO_CUT_INDEX.p();
        for i in start_index..end_index {
            if *ZoneList::<u32>::at(ranges, i as i32) == (*ZoneList::<u32>::at(ranges, (i + 1) as i32)).wrapping_sub(1)
            {
                cut = i;
                break;
            }
        }
        if cut == *NO_CUT_INDEX.p() {
            cut = start_index;
        }
        cut_out_range(masm, ranges, start_index, end_index, cut, even_label, odd_label);
        generate_branches(
            masm,
            ranges,
            start_index.wrapping_add(1),
            end_index.wrapping_sub(1),
            min_char,
            max_char,
            fall_through,
            even_label,
            odd_label,
        );
        return;
    }
    // If there are a lot of intervals in the regexp, then we will use tables to
    // determine whether the character is inside or outside the character class.
    if max_char >> GENERATE_BRANCHES_BITS == min_char >> GENERATE_BRANCHES_BITS {
        emit_use_lookup_table(masm, ranges, start_index, end_index, min_char, fall_through, even_label, odd_label);
        return;
    }
    if min_char >> GENERATE_BRANCHES_BITS != first >> GENERATE_BRANCHES_BITS {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_lt)(masm, first as u16, odd_label);
        generate_branches(
            masm,
            ranges,
            start_index.wrapping_add(1),
            end_index,
            first,
            max_char,
            fall_through,
            odd_label,
            even_label,
        );
        return;
    }
    let mut new_start_index: u32 = 0;
    let mut new_end_index: u32 = 0;
    let mut border: u32 = 0;
    split_search_space(
        ranges,
        start_index,
        end_index,
        &raw mut new_start_index,
        &raw mut new_end_index,
        &raw mut border,
    );
    let mut handle_rest = Label::new();
    let mut above = &raw mut handle_rest;
    if border == last.wrapping_add(1) {
        // We didn't find any section that started after the limit, so everything
        // above the border is one of the terminal labels.
        above = if (end_index & 1) != (start_index & 1) { odd_label } else { even_label };
    }
    ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_character_gt)(
        masm,
        border.wrapping_sub(1) as u16,
        above,
    );
    let mut dummy = Label::new();
    generate_branches(
        masm,
        ranges,
        start_index,
        new_end_index,
        min_char,
        border.wrapping_sub(1),
        &raw mut dummy,
        even_label,
        odd_label,
    );
    if handle_rest.is_linked() {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut handle_rest);
        let flip = (new_start_index & 1) != (start_index & 1);
        generate_branches(
            masm,
            ranges,
            new_start_index,
            end_index,
            border,
            max_char,
            &raw mut dummy,
            if flip { odd_label } else { even_label },
            if flip { even_label } else { odd_label },
        );
    }
}

/// It is faster to test for individual characters, so we look for those
/// first, then try arbitrary ranges in the second round.
pub static NO_CUT_INDEX: rt::Global<u32> = rt::Global::new(u32::MAX);

/// If there are a lot of intervals in the regexp, then we will use tables to
/// determine whether the character is inside or outside the character class.
pub const GENERATE_BRANCHES_BITS: i32 = RegExpMacroAssembler::TABLE_SIZE_BITS;

pub unsafe fn emit_class_ranges(
    compiler: *mut Compiler,
    macro_assembler: *mut RegExpMacroAssembler,
    cr: *mut ClassRanges,
    one_byte: bool,
    on_failure: *mut Label,
    cp_offset: i32,
    check_offset: bool,
    preloaded: bool,
    known: *const QuickCheckDetailsPosition,
    zone: *mut Zone,
) {
    let ranges = ClassRanges::ranges(cr, zone);
    CharacterRange::canonicalize(ranges);
    // Now that all processing (like case-insensitivity) is done, clamp the
    // ranges to the set of ranges that may actually occur in the subject string.
    if one_byte {
        CharacterRange::clamp_to_one_byte(ranges);
    }
    let ranges_length = ZoneList::<CharacterRange>::length(ranges);
    if ranges_length == 0 {
        if !ClassRanges::is_negated(cr) {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(macro_assembler, on_failure);
        }
        if check_offset {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_position)(
                macro_assembler,
                cp_offset,
                on_failure,
            );
        }
        return;
    }
    let max_char = max_code_unit(one_byte);
    if ranges_length == 1 && (*ZoneList::<CharacterRange>::at(ranges, 0)).is_everything(max_char) {
        if ClassRanges::is_negated(cr) {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(macro_assembler, on_failure);
        } else {
            // This is a common case hit by non-anchored expressions.
            if check_offset {
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_position)(
                    macro_assembler,
                    cp_offset,
                    on_failure,
                );
            }
        }
        return;
    }
    if !preloaded {
        RegExpMacroAssembler::load_current_character(
            macro_assembler,
            cp_offset,
            on_failure,
            check_offset,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
    }
    if ClassRanges::is_standard(cr, zone)
        && RegExpMacroAssembler::can_optimize_special_class_ranges(macro_assembler, ClassRanges::standard_type(cr))
    {
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_special_class_ranges)(
            macro_assembler,
            ClassRanges::standard_type(cr),
            on_failure,
        );
        return;
    }
    // A class whose members differ only in a small set of bits, and which
    // exactly cover the mask equation's solutions within their span, is
    // checked with two fused operations -- (x & M) == c and a range check --
    // instead of a branch tree.  The canonical example is the four suits of
    // one card rank, {0xDCA1, 0xDCB1, 0xDCC1, 0xDCD1}: all solutions of
    // (x & 0xFF8F) == 0xDC81 within [0xDCA1, 0xDCD1] are exactly the class
    // members.
    //
    // Ranges are handled by treating the class as the set of its members: the
    // fold's correctness depends only on which values are present, not on how
    // they were spelled, so [a-c] folds like {a, b, c}.  Enumeration below is
    // O(members), so the member count is capped.
    //
    // Unlike the QuickCheck masked compare, which is only a necessary
    // pre-filter (false positives fall through to the full check), this fold
    // replaces the class check outright, so it must be exact.  Hence we walk
    // the submasks of |diff| below and only fold when every solution in the
    // span is a class member.
    'once: {
        let lo = (*ZoneList::<CharacterRange>::at(ranges, 0)).from();
        let hi = (*ZoneList::<CharacterRange>::at(ranges, ranges_length.wrapping_sub(1))).to();
        if hi > 0xffff {
            break 'once;
        }
        // diff = bits that vary across the class members.
        let mut diff: u32 = 0;
        let mut member_count: i32 = 0;
        for i in 0..ranges_length {
            let r = *ZoneList::<CharacterRange>::at(ranges, i);
            let mut ch = r.from();
            while ch <= r.to() {
                member_count = member_count.wrapping_add(1);
                if member_count > MAX_MEMBERS {
                    break;
                }
                diff |= ch ^ lo;
                ch = ch.wrapping_add(1);
            }
        }
        if member_count > MAX_MEMBERS || member_count < MIN_MEMBERS {
            break 'once;
        }
        if count_population_u32(diff) > 4 {
            break 'once;
        }
        // mask pins the non-varying bits to c.
        let mask = char_mask(one_byte) & !diff;
        let c = lo & mask;
        // (x & mask) == c is necessary for membership but not sufficient: some
        // other codepoint in [lo, hi] could satisfy it too. Walk every submask
        // of diff (sub = (sub - diff) & diff enumerates them) and fold only if
        // all solutions in the span are class members.
        let mut solutions: i32 = 0;
        let mut sub: u32 = 0;
        loop {
            let x = c | sub;
            if x >= lo && x <= hi {
                solutions = solutions.wrapping_add(1);
            }
            if sub == diff {
                break;
            }
            sub = sub.wrapping_sub(diff) & diff;
        }
        if solutions != member_count {
            break 'once;
        }
        // A passed quick check may have already established (x & M') == c' for
        // a superset mask M' of M; the mask equation then holds and only the
        // range check remains.
        let mask_known = !known.is_null() && ((*known).mask & mask) == mask && ((*known).value & mask) == c;
        if !ClassRanges::is_negated(cr) {
            if !mask_known {
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
                    macro_assembler,
                    c,
                    mask,
                    on_failure,
                );
            }
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range)(
                macro_assembler,
                lo as u16,
                hi as u16,
                on_failure,
            );
        } else if mask_known {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(
                macro_assembler,
                lo as u16,
                hi as u16,
                on_failure,
            );
        } else {
            let mut ok = Label::new();
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
                macro_assembler,
                c,
                mask,
                &raw mut ok,
            );
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(
                macro_assembler,
                lo as u16,
                hi as u16,
                on_failure,
            );
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(macro_assembler, &raw mut ok);
        }
        return;
    }
    if ranges_length > MAX_RANGES_FOR_INLINE_BRANCH_GENERATION {
        // For large range sets, emit a more compact instruction sequence to avoid
        // a potentially problematic increase in code size.
        // Note the flipped logic below (we check in_range if negated, NotInRange if
        // not negated); this is necessary since the method falls through on
        // failure whereas we want to fall through on success.
        if ClassRanges::is_negated(cr) {
            if ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_in_range_array)(
                macro_assembler,
                ranges,
                on_failure,
            ) {
                return;
            }
        } else if ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range_array)(
            macro_assembler,
            ranges,
            on_failure,
        ) {
            return;
        }
    }
    // Generate a flat list of range boundaries for consumption by
    // generate_branches. See the comment on that function for how the list should
    // be structured
    let range_boundaries = Zone::make::<ZoneList<u32>>(zone, ZoneList::<u32>::new(ranges_length.wrapping_mul(2), zone));
    let mut zeroth_entry_is_failure = !ClassRanges::is_negated(cr);
    for i in 0..ranges_length {
        let range = ZoneList::<CharacterRange>::at(ranges, i);
        if (*range).from() == 0 {
            zeroth_entry_is_failure = !zeroth_entry_is_failure;
        } else {
            ZoneList::<u32>::add_2(range_boundaries, (*range).from(), zone);
        }
        // `+ 1` to convert from inclusive to exclusive `to`.
        // [from, to] == [from, to+1[.
        ZoneList::<u32>::add_2(range_boundaries, (*range).to().wrapping_add(1), zone);
    }
    let mut end_index = ZoneList::<u32>::length(range_boundaries).wrapping_sub(1);
    if *ZoneList::<u32>::at(range_boundaries, end_index) > max_char {
        end_index = end_index.wrapping_sub(1);
    }
    let mut fall_through = Label::new();
    generate_branches(
        macro_assembler,
        range_boundaries,
        /* start_index. */ 0,
        end_index as u32,
        /* min_char. */ 0,
        max_char,
        &raw mut fall_through,
        if zeroth_entry_is_failure { &raw mut fall_through } else { on_failure },
        if zeroth_entry_is_failure { on_failure } else { &raw mut fall_through },
    );
    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(macro_assembler, &raw mut fall_through);
}

pub const MIN_MEMBERS: i32 = 3;

pub const MAX_MEMBERS: i32 = 8;

pub const MAX_RANGES_FOR_INLINE_BRANCH_GENERATION: i32 = 16;

impl TextNode {
    /// Returns the number of characters in the equivalence class, omitting those
    /// that cannot occur in the source string because it is Latin1.
    /// Returns the number of characters in the equivalence class, omitting those
    /// that cannot occur in the source string because it is Latin1.  This is called
    /// both for unicode modes /ui and /vi, and also for legacy case independent
    /// mode /i.  In the case of Unicode modes we handled surrogate pair expansions
    /// earlier so at this point it's all about single-code-unit expansions.
    pub unsafe fn get_case_independent_letters(
        this: *const Self,
        compiler: *mut Compiler,
        character: u16,
        letters: *mut u32,
        letter_length: i32,
    ) -> i32 {
        let one_byte_subject = Compiler::one_byte(compiler);
        let unicode = is_either_unicode(Node::flags(this as *const Node));
        if !unicode && character <= MAX_ASCII {
            // Fast case for common characters.
            let upper = character & !0x20;
            if b'A' as u16 <= upper && upper <= b'Z' as u16 {
                *letters.add(0) = upper as u32;
                *letters.add(1) = (upper | 0x20) as u32;
                return 2;
            }
            *letters.add(0) = character as u32;
            return 1;
        }
        rt::object!(UnicodeSet, set = construct_4());
        add(set, character as i32);
        CaseFolding::close_over(set, if unicode { CaseFoldingMode::Unicode } else { CaseFoldingMode::NonUnicode });
        let range_count = get_range_count(set);
        let mut items: i32 = 0;
        for i in 0..range_count {
            let start = get_range_start(set, i);
            let end = get_range_end(set, i);
            check!(
                end.wrapping_sub(start).wrapping_add(items) <= letter_length,
                c"end - start + items <= letter_length"
            );
            let mut cu = start;
            while cu <= end {
                'next: {
                    if one_byte_subject && cu > String::MAX_ONE_BYTE_CHAR_CODE {
                        break 'next;
                    }
                    let v = items;
                    items = v.wrapping_add(1);
                    *letters.offset(v as isize) = cu as u32;
                }
                cu = cu.wrapping_add(1);
            }
        }
        items
    }
}

pub const MAX_ASCII: u16 = 0x7f;

impl TextNode {
    pub unsafe fn emit_simple_character(
        this: *mut Self,
        compiler: *mut Compiler,
        c: u16,
        on_failure: *mut Label,
        cp_offset: i32,
        check: bool,
        preloaded: bool,
    ) -> bool {
        let assembler = Compiler::macro_assembler(compiler);
        let mut bound_checked = false;
        if !preloaded {
            RegExpMacroAssembler::load_current_character(
                assembler,
                cp_offset,
                on_failure,
                check,
                1,
                RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
            );
            bound_checked = true;
        }
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
            assembler, c as u32, on_failure,
        );
        bound_checked
    }

    /// Only emits non-letters (things that don't have case).  Only used for case
    /// independent matches.
    pub unsafe fn emit_atom_non_letter(
        this: *mut Self,
        compiler: *mut Compiler,
        c: u16,
        on_failure: *mut Label,
        cp_offset: i32,
        check: bool,
        preloaded: bool,
    ) -> bool {
        let macro_assembler = Compiler::macro_assembler(compiler);
        let one_byte = Compiler::one_byte(compiler);
        let mut chars = rt::room!([u32; 4]);
        let length = Self::get_case_independent_letters(this, compiler, c, &raw mut chars as *mut u32, 4);
        if length < 1 {
            // This can't match.  Must be an one-byte subject and a non-one-byte
            // character.  We do not need to do anything since the one-byte pass
            // already handled this.
            check!(one_byte, c"one_byte");
            // Bounds not checked.
            return false;
        }
        let mut checked = false;
        // We handle the length > 1 case in a later pass.
        if length == 1 {
            // get_case_independent_letters promises not to return characters that can't
            // match because of the subject encoding.  This case is already handled by
            // the one-byte pass.
            check_implies!(
                one_byte,
                chars[0] <= String::MAX_ONE_BYTE_CHAR_CODE_U,
                c"one_byte implies chars[0] <= String::kMaxOneByteCharCodeU"
            );
            if !preloaded {
                RegExpMacroAssembler::load_current_character(
                    macro_assembler,
                    cp_offset,
                    on_failure,
                    check,
                    1,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
                checked = check;
            }
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
                macro_assembler,
                chars[0],
                on_failure,
            );
        }
        checked
    }

    /// Only emits letters (things that have case).  Only used for case independent
    /// matches.
    pub unsafe fn emit_atom_letter(
        this: *mut Self,
        compiler: *mut Compiler,
        c: u16,
        on_failure: *mut Label,
        cp_offset: i32,
        check: bool,
        preloaded: bool,
    ) -> bool {
        let macro_assembler = Compiler::macro_assembler(compiler);
        let one_byte = Compiler::one_byte(compiler);
        let mut chars = rt::room!([u32; 4]);
        let length = Self::get_case_independent_letters(this, compiler, c, &raw mut chars as *mut u32, 4);
        // The 0 and 1 case are handled by earlier passes.
        if length <= 1 {
            return false;
        }
        // We may not need to check against the end of the input string
        // if this character lies before a character that matched.
        if !preloaded {
            RegExpMacroAssembler::load_current_character(
                macro_assembler,
                cp_offset,
                on_failure,
                check,
                1,
                RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
            );
        }
        let mut ok = Label::new();
        match length {
            2 => {
                if !short_cut_emit_character_pair(
                    macro_assembler,
                    one_byte,
                    chars[0] as u16,
                    chars[1] as u16,
                    on_failure,
                ) {
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                        macro_assembler,
                        chars[0],
                        &raw mut ok,
                    );
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
                        macro_assembler,
                        chars[1],
                        on_failure,
                    );
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                        macro_assembler,
                        &raw mut ok,
                    );
                }
            }
            4 | 3 => {
                if length == 4 {
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                        macro_assembler,
                        chars[3],
                        &raw mut ok,
                    );
                }
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                    macro_assembler,
                    chars[0],
                    &raw mut ok,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                    macro_assembler,
                    chars[1],
                    &raw mut ok,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
                    macro_assembler,
                    chars[2],
                    on_failure,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(macro_assembler, &raw mut ok);
            }
            _ => {
                unreachable!();
            }
        }
        true
    }
}

impl Node {
    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = &raw const NODE_VTABLE.0.0.slots as *const rt::Table; }

    pub unsafe fn limit_versions(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> LimitResult {
        // If we are generating a fixed length loop then don't stop and don't reuse
        // code.
        if !Trace::special_loop_state(trace).is_null() {
            return LimitResult::CONTINUE;
        }
        let macro_assembler = Compiler::macro_assembler(compiler);
        if Trace::is_trivial(trace) {
            if (*this).label.is_bound() || Self::on_work_list(this) || !Self::keep_recursing(this, compiler) {
                // If a generic version is already scheduled to be generated or we have
                // recursed too deeply then just generate a jump to that code.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut (*this).label,
                );
                // This will queue it up for generation of a generic version if it hasn't
                // already been queued.
                Compiler::add_work(compiler, this);
                return LimitResult::DONE;
            }
            // Generate generic version of the node and bind the label for later use.
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                macro_assembler,
                &raw mut (*this).label,
            );
            return LimitResult::CONTINUE;
        }
        // We are being asked to make a non-generic version.  Keep track of how many
        // non-generic versions we generate so as not to overdo it.
        (*this).trace_count = (*this).trace_count.wrapping_add(1);
        if Self::keep_recursing(this, compiler)
            && Compiler::optimize(compiler)
            && (*this).trace_count < Self::MAX_COPIES_CODE_GENERATED
        {
            return LimitResult::CONTINUE;
        }
        // If we get here code has been generated for this node too many times or
        // recursion is too deep.  Time to switch to a generic version.  The code for
        // generic versions above can handle deep recursion properly.
        let was_limiting = Compiler::limiting_recursion(compiler);
        Compiler::set_limiting_recursion(compiler, true);
        let result = Trace::flush(trace, compiler, this, FlushMode::FlushFull);
        Compiler::set_limiting_recursion(compiler, was_limiting);
        if result.is_error() { LimitResult::FAILED } else { LimitResult::DONE }
    }

    pub unsafe fn keep_recursing(this: *mut Self, compiler: *mut Compiler) -> bool {
        !Compiler::limiting_recursion(compiler) && Compiler::recursion_depth(compiler) <= Compiler::MAX_RECURSION
    }
}

impl ActionNode {
    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        match (*this).action_type {
            ActionType::SET_REGISTER_FOR_LOOP
            | ActionType::INCREMENT_REGISTER
            | ActionType::STORE_POSITION
            | ActionType::RESTORE_POSITION
            | ActionType::BEGIN_NEGATIVE_SUBMATCH
            | ActionType::EMPTY_MATCH_CHECK
            | ActionType::CLEAR_CAPTURES
            | ActionType::EATS_AT_LEAST => {
                let object = SeqNode::on_success(this as *const SeqNode);
                ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
                    object,
                    isolate,
                    offset,
                    budget.wrapping_sub(1),
                    bm,
                    not_at_start,
                );
            }
            ActionType::BEGIN_POSITIVE_SUBMATCH => {
                // We use the node after the lookaround to fill in the eats_at_least info
                // so we have to use the same node to fill in the Boyer-Moore info.
                let object = SeqNode::on_success(Self::success_node(this) as *const SeqNode);
                ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
                    object,
                    isolate,
                    offset,
                    budget.wrapping_sub(1),
                    bm,
                    not_at_start,
                );
            }
            ActionType::POSITIVE_SUBMATCH_SUCCESS => {
                // We don't use the node after a positive submatch success because it
                // rewinds the position. Since we returned 0 as the eats_at_least value
                // for this node, we don't need to fill in any data.
            }
        }
        Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
    }

    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        match Self::action_type(this) {
            ActionType::SET_REGISTER_FOR_LOOP
            | ActionType::INCREMENT_REGISTER
            | ActionType::STORE_POSITION
            | ActionType::RESTORE_POSITION
            | ActionType::BEGIN_NEGATIVE_SUBMATCH
            | ActionType::EMPTY_MATCH_CHECK
            | ActionType::CLEAR_CAPTURES
            | ActionType::EATS_AT_LEAST => {
                let object = SeqNode::on_success(this as *const SeqNode);
                ((**(object as *const *const NodeVtable)).get_quick_check_details)(
                    object,
                    details,
                    compiler,
                    filled_in,
                    not_at_start,
                    budget.wrapping_sub(1),
                );
            }
            ActionType::BEGIN_POSITIVE_SUBMATCH => {
                // We use the node after the lookaround to fill in the eats_at_least info
                // so we have to use the same node to fill in the QuickCheck info.
                let object = SeqNode::on_success(Self::success_node(this) as *const SeqNode);
                ((**(object as *const *const NodeVtable)).get_quick_check_details)(
                    object,
                    details,
                    compiler,
                    filled_in,
                    not_at_start,
                    budget.wrapping_sub(1),
                );
            }
            ActionType::POSITIVE_SUBMATCH_SUCCESS => {
                // We don't use the node after a positive submatch success because it
                // rewinds the position. Since we returned 0 as the eats_at_least value
                // for this node, we don't need to fill in any data.
            }
        }
    }
}

impl AssertionNode {
    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        // Match the behaviour of eats_at_least on this node.
        if matches!(Self::assertion_type(this), AssertionNodeAssertionType::AT_START) && not_at_start {
            return;
        }
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
            object,
            isolate,
            offset,
            budget.wrapping_sub(1),
            bm,
            not_at_start,
        );
        Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
    }
}

impl NegativeLookaroundChoiceNode {
    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        let node = Self::continue_node(this);
        ((**(node as *const *const NodeVtable)).get_quick_check_details)(
            node,
            details,
            compiler,
            filled_in,
            not_at_start,
            budget.wrapping_sub(1),
        );
    }
}

/// Takes the left-most 1-bit and smears it out, setting all bits to its right.
#[inline]
pub unsafe fn smear_bits_right(mut v: u32) -> u32 {
    v |= v >> 1;
    v |= v >> 2;
    v |= v >> 4;
    v |= v >> 8;
    v |= v >> 16;
    v
}

impl QuickCheckDetails {
    pub unsafe fn rationalize(this: *mut Self, asc: bool) -> bool {
        let mut found_useful_op = false;
        let char_mask = self::char_mask(asc);
        (*this).mask = 0;
        (*this).value = 0;
        let mut char_shift: i32 = 0;
        let mut i: i32 = 0;
        while i < (*this).characters {
            let pos = (&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(i as isize);
            if ((*pos).mask & String::MAX_ONE_BYTE_CHAR_CODE as u32) != 0 {
                found_useful_op = true;
            }
            (*this).mask |= ((*pos).mask & char_mask).wrapping_shl(char_shift as u32);
            (*this).value |= ((*pos).value & char_mask).wrapping_shl(char_shift as u32);
            char_shift = char_shift.wrapping_add(if asc { 8 } else { 16 });
            i += 1;
        }
        found_useful_op
    }
}

impl Node {
    /// Caches |bm| as this node's own lookahead, unless |bm| is a transient probe
    /// that opted out of caching (see BoyerMooreLookahead::caches_node_info).
    pub unsafe fn set_bm_info(this: *mut Self, not_at_start: bool, bm: *mut BoyerMooreLookahead) {
        if !BoyerMooreLookahead::caches_node_info(bm) {
            return;
        }
        *(&raw mut (*this).bm_info as *mut *mut BoyerMooreLookahead)
            .offset(if not_at_start { 1i32 } else { 0i32 } as isize) = bm;
    }

    /// How many characters must this node consume at a minimum in order to
    /// succeed.  The not_at_start argument is used to indicate that we know we are
    /// not at the start of the input.  In this case anchored branches will always
    /// fail and can be ignored when determining how many characters are consumed
    /// on success.  If this node has not been analyzed yet, eats_at_least returns 0.
    pub unsafe fn eats_at_least(this: *mut Self, not_at_start: bool) -> u32 {
        (if not_at_start { (*this).eats_at_least.from_not_start } else { (*this).eats_at_least.from_possibly_start })
            as u32
    }
}

/// An approximate single-character quick check (Position::determines_perfectly
/// == false) admits many false positives: a scattered class like [+\-%&|^]
/// rationalizes to a weak common-bits mask, and merging a choice's alternatives
/// weakens it further.  When the node's own first-character set is small, reject
/// non-members exactly with a membership table instead. The table is indexed
/// modulo TABLE_SIZE (see check_bit_in_table), so in two-byte mode it still admits
/// false positives from aliasing; the body's full check backstops it.
///
/// Returns a table whose bit is set for every first character the node can
/// match, or an empty handle when a table is not worthwhile.
///
/// The set is recovered by a fresh position-0 fill_in_bm_info walk of this node.
/// fill_in_bm_info only ever over-approximates, so a nonzero result is a valid
/// superset (false positives allowed, false negatives not). The walk is fresh
/// rather than reading the shared bm_info because that slot holds the union
/// over sibling alternatives, not this node's own set. It runs on a non-caching
/// lookahead (set_caches_node_info) so the transient walk does not overwrite
/// that shared slot.
pub unsafe fn try_build_first_character_table(
    node: *mut Node,
    mask: u32,
    compiler: *mut Compiler,
    not_at_start: bool,
) -> Handle<ByteArray> {
    if Node::eats_at_least(node, not_at_start) < 1 {
        return Handle::new();
    }
    let zone = Node::zone(node);
    let lookahead = Zone::make_boyer_moore_lookahead(zone, 1, compiler, zone);
    BoyerMooreLookahead::set_caches_node_info(lookahead, false);
    ((**(node as *const *const NodeVtable)).fill_in_bm_info)(
        node,
        Compiler::isolate(compiler),
        0,
        Node::RECURSION_BUDGET,
        lookahead,
        not_at_start,
    );
    let count = BoyerMoorePositionInfo::map_count(BoyerMooreLookahead::at(lookahead, 0));
    if count == 0 {
        // First-character set unknown; keep the mask.
        return Handle::new();
    }
    // The mask already rejects everything outside 2^popcount(~mask) characters. A
    // table is only worth its load and heap object when it is strictly more
    // selective than that, so bail when the mask is at least as discriminating.
    //
    // Each table bit stands for (char_mask + 1) / TABLE_SIZE code units (2 in
    // one-byte mode, 512 in two-byte), since map_count() and check_bit_in_table both
    // key on character & kMask, so scale the count into code units before
    // comparing. Without the scale the table looks artificially selective and we
    // emit a strictly worse check: a wider table plus, once we clear the mask
    // below, the loss of the downstream masked-class fold.
    let char_mask = self::char_mask(Compiler::one_byte(compiler));
    let alias_factor = (char_mask.wrapping_add(1) / RegExpMacroAssembler::TABLE_SIZE as u32) as i32;
    let mask_accepts: i32 = 1i32.wrapping_shl(count_population_u32(!mask & char_mask));
    if count.wrapping_mul(alias_factor) >= mask_accepts {
        return Handle::new();
    }
    // A single-position skip table is a membership table: one byte per character,
    // nonzero iff the character can start a match.
    // TODO(jgruber): A node emitted up to MAX_COPIES_CODE_GENERATED times repeats
    // this walk and allocates a byte-identical table each time. Memoizing the
    // table on the node would collapse both (cf. the boundary-test tables).
    let table = FactoryBase::<Factory>::new_byte_array(
        Isolate::factory(Compiler::isolate(compiler)) as *mut FactoryBase<Factory>,
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    BoyerMooreLookahead::get_skip_table(
        lookahead,
        0,
        0,
        DirectHandle::<ByteArray>::from_handle(table),
        DirectHandle::<ByteArray>::new(),
    );
    table
}

impl Node {
    /// Emits some quick code that checks whether the preloaded characters match.
    /// Falls through on certain failure, jumps to the label on possible success.
    /// If the node cannot make a quick check it does nothing and returns false.
    pub unsafe fn emit_quick_check(
        this: *mut Self,
        compiler: *mut Compiler,
        bounds_check_trace: *mut Trace,
        trace: *mut Trace,
        preload_has_checked_bounds: bool,
        on_possible_success: *mut Label,
        details: *mut QuickCheckDetails,
        fall_through_on_failure: bool,
        predecessor: *mut ChoiceNode,
    ) -> bool {
        if QuickCheckDetails::characters(details) == 0 {
            return false;
        }
        ((**(this as *const *const NodeVtable)).get_quick_check_details)(
            this,
            details,
            compiler,
            0,
            matches!(Trace::at_start(trace), TriBool::FALSE_VALUE),
            Self::RECURSION_BUDGET,
        );
        if QuickCheckDetails::cannot_match(details) {
            return false;
        }
        if !QuickCheckDetails::rationalize(details, Compiler::one_byte(compiler)) {
            return false;
        }
        let mut mask = QuickCheckDetails::mask(details);
        let value = QuickCheckDetails::value(details);
        let assembler = Compiler::macro_assembler(compiler);
        if Trace::characters_preloaded(trace) != QuickCheckDetails::characters(details) {
            // The bounds check is performed using the minimum number of characters
            // any choice would eat, so if the bounds check fails, then none of the
            // choices can succeed, so we can just immediately backtrack, rather
            // than go to the next choice. The number of characters preloaded may be
            // less than the number used for the bounds check.
            let eats_at_least = Self::eats_at_least(
                predecessor as *mut Self,
                matches!(Trace::at_start(bounds_check_trace), TriBool::FALSE_VALUE),
            ) as i32;
            let cp_offset = Trace::cp_offset(trace);
            let bounds_check_offset =
                RegExpMacroAssembler::calculate_bounds_check_offset(assembler, cp_offset, eats_at_least);
            RegExpMacroAssembler::load_current_character(
                assembler,
                cp_offset,
                Trace::backtrack(bounds_check_trace),
                !preload_has_checked_bounds,
                QuickCheckDetails::characters(details),
                bounds_check_offset,
            );
        }
        // Approximate single-character check: prefer an exact membership table (see
        // try_build_first_character_table).
        if QuickCheckDetails::characters(details) == 1
            && !(*QuickCheckDetails::positions(details, 0)).determines_perfectly
        {
            let not_at_start = matches!(Trace::at_start(trace), TriBool::FALSE_VALUE);
            let table = try_build_first_character_table(this, mask, compiler, not_at_start);
            if !table.base.is_null() {
                // The table only proved that the character is in the set. It did not
                // prove the mask equation (x & mask) == value, which we never emitted.
                // Downstream code trusts a published mask/value and would skip a compare
                // on that basis, so clear both (on the position and on the rationalize()
                // condensate) to signal that nothing is proven here; the body then
                // re-checks in full (see mask_known in emit_class_ranges).
                // The table also proves the low bits every member shares, which we drop
                // here. Keeping them would let the body skip a compare (the "masked-class
                // fold"), but that fold only helps for tightly-grouped character sets,
                // and the table only fires for scattered ones -- so there is nothing to
                // gain today. Revisit if the table ever starts firing for grouped sets
                // too.
                (*QuickCheckDetails::positions(details, 0)).mask = 0;
                (*QuickCheckDetails::positions(details, 0)).value = 0;
                QuickCheckDetails::set_mask(details, 0);
                QuickCheckDetails::set_value(details, 0);
                if fall_through_on_failure {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
                        assembler,
                        rt::same_bytes(table),
                        on_possible_success,
                    );
                } else {
                    let mut matched = Label::new();
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
                        assembler,
                        rt::same_bytes(table),
                        &raw mut matched,
                    );
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                        assembler,
                        Trace::backtrack(trace),
                    );
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(assembler, &raw mut matched);
                }
                return true;
            }
        }
        let mut need_mask = true;
        if QuickCheckDetails::characters(details) == 1 {
            // If number of characters preloaded is 1 then we used a byte or 16 bit
            // load so the value is already masked down.
            let char_mask = self::char_mask(Compiler::one_byte(compiler));
            if (mask & char_mask) == char_mask {
                need_mask = false;
            }
            mask &= char_mask;
        } else {
            // For 2-character preloads in one-byte mode or 1-character preloads in
            // two-byte mode we also use a 16 bit load with zero extend.
            if QuickCheckDetails::characters(details) == 2 && Compiler::one_byte(compiler) {
                if (mask & TWO_BYTE_MASK) == TWO_BYTE_MASK {
                    need_mask = false;
                }
            } else if QuickCheckDetails::characters(details) == 1 && !Compiler::one_byte(compiler) {
                if (mask & TWO_BYTE_MASK) == TWO_BYTE_MASK {
                    need_mask = false;
                }
            } else if mask == FOUR_BYTE_MASK {
                need_mask = false;
            }
        }
        if fall_through_on_failure {
            if need_mask {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
                    assembler,
                    value,
                    mask,
                    on_possible_success,
                );
            } else {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                    assembler,
                    value,
                    on_possible_success,
                );
            }
        } else if need_mask {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
                assembler,
                value,
                mask,
                Trace::backtrack(trace),
            );
        } else {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
                assembler,
                value,
                Trace::backtrack(trace),
            );
        }
        true
    }
}

/// For 2-character preloads in one-byte mode or 1-character preloads in
/// two-byte mode we also use a 16 bit load with zero extend.
pub const TWO_BYTE_MASK: u32 = 0xFFFF;

pub const FOUR_BYTE_MASK: u32 = 0xFFFFFFFF;

impl TextNode {
    /// Here is the meat of get_quick_check_details (see also the comment on the
    /// super-class in the .h file).
    ///
    /// We iterate along the text object, building up for each character a
    /// mask and value that can be used to test for a quick failure to match.
    /// The masks and values for the positions will be combined into a single
    /// machine word for the current character width in order to be used in
    /// generating a quick check.
    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        mut characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        // Do not collect any quick check details if the text node reads backward,
        // since it reads in the opposite direction than we use for quick checks.
        if Self::read_backward(this) {
            return;
        }
        let characters = QuickCheckDetails::characters(details);
        let char_mask = self::char_mask(Compiler::one_byte(compiler));
        let mut k: i32 = 0;
        while k < ZoneList::<TextElement>::length(Self::elements(this)) {
            let elm = *ZoneList::<TextElement>::at(Self::elements(this), k);
            if matches!(elm.text_type(), TextType::ATOM) {
                let quarks = Atom::data(elm.atom());
                let mut i: i32 = 0;
                while i < characters && i < quarks.length() {
                    let pos = QuickCheckDetails::positions(details, characters_filled_in);
                    let c = *quarks.index(i as usize);
                    if is_ignore_case(Node::flags(this as *const Node)) {
                        let mut chars = rt::room!([u32; 4]);
                        let length =
                            Self::get_case_independent_letters(this, compiler, c, &raw mut chars as *mut u32, 4);
                        if length == 0 {
                            // This can happen because all case variants are non-Latin1, but we
                            // know the input is Latin1.
                            QuickCheckDetails::set_cannot_match_from(details, characters_filled_in);
                            (*pos).determines_perfectly = false;
                            return;
                        }
                        if length == 1 {
                            // This letter has no case equivalents, so it's nice and simple
                            // and the mask-compare will determine definitely whether we have
                            // a match at this character position.
                            (*pos).mask = char_mask;
                            (*pos).value = chars[0];
                            (*pos).determines_perfectly = true;
                        } else {
                            let mut common_bits = char_mask;
                            let mut bits = chars[0];
                            for j in 1..length {
                                let differing_bits =
                                    (*(&raw mut chars as *mut u32).offset(j as isize) & common_bits) ^ bits;
                                common_bits ^= differing_bits;
                                bits &= common_bits;
                            }
                            // If length is 2 and common bits has only one zero in it then
                            // our mask and compare instruction will determine definitely
                            // whether we have a match at this character position.  Otherwise
                            // it can only be an approximate check.
                            let one_zero = common_bits | !char_mask;
                            if length == 2 && (!one_zero & (!one_zero).wrapping_sub(1)) == 0 {
                                (*pos).determines_perfectly = true;
                            }
                            (*pos).mask = common_bits;
                            (*pos).value = bits;
                        }
                    } else {
                        // Don't ignore case.  Nice simple case where the mask-compare will
                        // determine definitely whether we have a match at this character
                        // position.
                        if c as u32 > char_mask {
                            QuickCheckDetails::set_cannot_match_from(details, characters_filled_in);
                            (*pos).determines_perfectly = false;
                            return;
                        }
                        (*pos).mask = char_mask;
                        (*pos).value = c as u32;
                        (*pos).determines_perfectly = true;
                    }
                    characters_filled_in = characters_filled_in.wrapping_add(1);
                    if characters_filled_in == QuickCheckDetails::characters(details) {
                        return;
                    }
                    i += 1;
                }
            } else {
                let pos = QuickCheckDetails::positions(details, characters_filled_in);
                let tree = elm.class_ranges();
                let ranges = ClassRanges::ranges(tree, Node::zone(this as *const Node));
                // Canonicalize ranges to ensure they are disjoint and sorted. This is
                // required for the correctness of the determines_perfectly check below,
                // which computes the total character count by summing the sizes of the
                // ranges.
                CharacterRange::canonicalize(ranges);
                if ClassRanges::is_negated(tree) || ZoneList::<CharacterRange>::is_empty(ranges) {
                    // A quick check uses multi-character mask and compare.  There is no
                    // useful way to incorporate a negative char class into this scheme
                    // so we just conservatively create a mask and value that will always
                    // succeed.
                    // Likewise for empty ranges (empty ranges can occur e.g. when
                    // compiling for one-byte subjects and impossible (non-one-byte) ranges
                    // have been removed).
                    (*pos).mask = 0;
                    (*pos).value = 0;
                } else {
                    let mut first_range: i32 = 0;
                    while (*ZoneList::<CharacterRange>::at(ranges, first_range)).from() > char_mask {
                        first_range = first_range.wrapping_add(1);
                        if first_range == ZoneList::<CharacterRange>::length(ranges) {
                            QuickCheckDetails::set_cannot_match_from(details, characters_filled_in);
                            (*pos).determines_perfectly = false;
                            return;
                        }
                    }
                    let mut total_characters: i32 = 0;
                    let mut range = *ZoneList::<CharacterRange>::at(ranges, first_range);
                    let first_from = range.from();
                    let first_to: u32 = if range.to() > char_mask { char_mask } else { range.to() };
                    total_characters = (total_characters as u32)
                        .wrapping_add(first_to.wrapping_sub(first_from).wrapping_add(1))
                        as i32;
                    let differing_bits = first_from ^ first_to;
                    let mut common_bits = !smear_bits_right(differing_bits);
                    let mut bits = first_from & common_bits;
                    let mut i = first_range.wrapping_add(1);
                    while i < ZoneList::<CharacterRange>::length(ranges) {
                        'next: {
                            range = *ZoneList::<CharacterRange>::at(ranges, i);
                            let from = range.from();
                            if from > char_mask {
                                break 'next;
                            }
                            let to: u32 = if range.to() > char_mask { char_mask } else { range.to() };
                            total_characters =
                                (total_characters as u32).wrapping_add(to.wrapping_sub(from).wrapping_add(1)) as i32;
                            let mut new_common_bits = from ^ to;
                            new_common_bits = !smear_bits_right(new_common_bits);
                            common_bits &= new_common_bits;
                            bits &= new_common_bits;
                            let new_differing_bits = (from & common_bits) ^ bits;
                            common_bits ^= new_differing_bits;
                            bits &= common_bits;
                        }
                        i += 1;
                    }
                    (*pos).mask = common_bits;
                    (*pos).value = bits;
                    // A mask-and-compare check is perfectly precise (no false positives)
                    // iff the number of matching characters in the class equals the number
                    // of combinations allowed by the ignored bits (2^zero_bits).
                    let zero_bits = count_population_u32(!common_bits & char_mask);
                    (*pos).determines_perfectly = total_characters == 1i32.wrapping_shl(zero_bits);
                }
                characters_filled_in = characters_filled_in.wrapping_add(1);
                if characters_filled_in == QuickCheckDetails::characters(details) {
                    return;
                }
            }
            k += 1;
        }
        if !QuickCheckDetails::cannot_match(details) {
            let object = SeqNode::on_success(this as *const SeqNode);
            ((**(object as *const *const NodeVtable)).get_quick_check_details)(
                object,
                details,
                compiler,
                characters_filled_in,
                true,
                budget.wrapping_sub(1),
            );
        }
    }
}

impl QuickCheckDetails {
    pub unsafe fn clear(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).characters {
            QuickCheckDetailsPosition::clear(
                (&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(i as isize),
            );
            i += 1;
        }
        (*this).characters = 0;
    }

    /// Advance the current position by some amount.
    pub unsafe fn advance(this: *mut Self, by: i32, one_byte: bool) {
        if by >= (*this).characters || by < 0 {
            Self::clear(this);
            return;
        }
        let mut i: i32 = 0;
        while i < (*this).characters.wrapping_sub(by) {
            *(&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(i as isize) =
                *(&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(by.wrapping_add(i) as isize);
            i += 1;
        }
        let mut i = (*this).characters.wrapping_sub(by);
        while i < (*this).characters {
            QuickCheckDetailsPosition::clear(
                (&raw mut (*this).positions as *mut QuickCheckDetailsPosition).offset(i as isize),
            );
            i += 1;
        }
        (*this).characters = (*this).characters.wrapping_sub(by);
        // We could change mask and value here but we would never advance unless
        // they had already been used in a check and they won't be used again because
        // it would gain us nothing.  So there's no point.
    }

    /// Merge in the information from another branch of an alternation.
    pub unsafe fn merge(this: *mut Self, other: *mut Self, from_index: i32) {
        let mut i = from_index;
        while i < (*this).characters {
            let pos = Self::positions(this, i);
            let other_pos = Self::positions(other, i);
            if (*pos).cannot_match {
                QuickCheckDetailsPosition::assign(pos, other_pos);
            } else if !(*other_pos).cannot_match {
                if (*pos).mask != (*other_pos).mask
                    || (*pos).value != (*other_pos).value
                    || !(*other_pos).determines_perfectly
                {
                    // Our mask-compare operation will be approximate unless we have the
                    // exact same operation on both sides of the alternation.
                    (*pos).determines_perfectly = false;
                }
                (*pos).mask &= (*other_pos).mask;
                (*pos).value &= (*pos).mask;
                (*other_pos).value &= (*pos).mask;
                let differing_bits = (*pos).value ^ (*other_pos).value;
                (*pos).mask &= !differing_bits;
                (*pos).value &= (*pos).mask;
            }
            i += 1;
        }
    }
}

/// We need to check for the following characters: 0x39C 0x3BC 0x178.
/// TODO(jgruber): Move to CharacterRange.
pub unsafe fn range_contains_latin1_equivalents(range: CharacterRange) -> bool {
    // TODO(dcarney): this could be a lot more efficient.
    range.contains(0x039C) || range.contains(0x03BC) || range.contains(0x0178)
}

pub unsafe fn ranges_contain_latin1_equivalents(ranges: *mut ZoneList<CharacterRange>) -> bool {
    let mut i: i32 = 0;
    while i < ZoneList::<CharacterRange>::length(ranges) {
        // TODO(dcarney): this could be a lot more efficient.
        if range_contains_latin1_equivalents(*ZoneList::<CharacterRange>::at(ranges, i)) {
            return true;
        }
        i += 1;
    }
    false
}

impl TextNode {
    /// Returns false if the text node can't match in one-byte mode.
    pub unsafe fn can_match_latin1(this: *mut Self, compiler: *mut Compiler) -> bool {
        let flags = Node::flags(this as *const Node);
        let element_count = ZoneList::<TextElement>::length(Self::elements(this));
        for i in 0..element_count {
            let elm = *ZoneList::<TextElement>::at(Self::elements(this), i);
            if matches!(elm.text_type(), TextType::ATOM) {
                let quarks = Atom::data(elm.atom());
                let mut j: i32 = 0;
                while j < quarks.length() {
                    let c = *quarks.index(j as usize);
                    if !is_ignore_case(flags) {
                        if c as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                            return false;
                        }
                    } else {
                        let mut chars = rt::room!([u32; 4]);
                        let length =
                            Self::get_case_independent_letters(this, compiler, c, &raw mut chars as *mut u32, 4);
                        if length == 0 || chars[0] > String::MAX_ONE_BYTE_CHAR_CODE as u32 {
                            return false;
                        }
                    }
                    j += 1;
                }
            } else {
                // A character class can also be impossible to match in one-byte mode.
                let cr = elm.class_ranges();
                let ranges = ClassRanges::ranges(cr, Node::zone(this as *const Node));
                CharacterRange::canonicalize(ranges);
                // Now they are in order so we only need to look at the first.
                // If we are in non-Unicode case independent mode then we need
                // to be a bit careful here, because the character classes have
                // not been case-desugared yet, but there are characters and ranges
                // that can become Latin-1 when case is considered.
                let range_count = ZoneList::<CharacterRange>::length(ranges);
                if ClassRanges::is_negated(cr) {
                    if range_count != 0
                        && (*ZoneList::<CharacterRange>::at(ranges, 0)).from() == 0
                        && (*ZoneList::<CharacterRange>::at(ranges, 0)).to() >= String::MAX_ONE_BYTE_CHAR_CODE as u32
                    {
                        let case_complications = !is_either_unicode(flags)
                            && is_ignore_case(flags)
                            && ranges_contain_latin1_equivalents(ranges);
                        if !case_complications {
                            return false;
                        }
                    }
                } else if range_count == 0
                    || (*ZoneList::<CharacterRange>::at(ranges, 0)).from() > String::MAX_ONE_BYTE_CHAR_CODE as u32
                {
                    let case_complications =
                        !is_either_unicode(flags) && is_ignore_case(flags) && ranges_contain_latin1_equivalents(ranges);
                    if !case_complications {
                        return false;
                    }
                }
            }
        }
        // It might match Latin1 input, we can't eliminate this node.
        true
    }
}

impl LoopChoiceNode {
    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        characters_filled_in: i32,
        mut not_at_start: bool,
        budget: i32,
    ) {
        if (*this).body_can_be_zero_length || budget <= 0 {
            return;
        }
        not_at_start = not_at_start || ChoiceNode::not_at_start(this as *const ChoiceNode);
        ChoiceNode::get_quick_check_details(
            this as *mut ChoiceNode,
            details,
            compiler,
            characters_filled_in,
            not_at_start,
            budget,
        );
    }

    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        if (*this).body_can_be_zero_length || budget <= 0 {
            BoyerMooreLookahead::set_rest(bm, offset);
            Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
            return;
        }
        ChoiceNode::fill_in_bm_info(this as *mut ChoiceNode, isolate, offset, budget - 1, bm, not_at_start);
        Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
    }
}

impl ChoiceNode {
    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        characters_filled_in: i32,
        mut not_at_start: bool,
        mut budget: i32,
    ) {
        not_at_start = not_at_start || (*this).not_at_start;
        let choice_count = ZoneList::<GuardedAlternative>::length((*this).alternatives);
        budget = rt::div(budget, choice_count);
        let object = (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).node();
        ((**(object as *const *const NodeVtable)).get_quick_check_details)(
            object,
            details,
            compiler,
            characters_filled_in,
            not_at_start,
            budget,
        );
        for i in 1..choice_count {
            rt::local!(new_details = QuickCheckDetails::construct(QuickCheckDetails::characters(details)));
            let node = (*ZoneList::<GuardedAlternative>::at((*this).alternatives, i)).node();
            ((**(node as *const *const NodeVtable)).get_quick_check_details)(
                node,
                new_details,
                compiler,
                characters_filled_in,
                not_at_start,
                budget,
            );
            // Here we merge the quick match details of the two branches.
            QuickCheckDetails::merge(details, new_details, characters_filled_in);
        }
    }
}

/// Check for [0-9A-Z_a-z].
pub unsafe fn emit_word_check(
    assembler: *mut RegExpMacroAssembler,
    word: *mut Label,
    non_word: *mut Label,
    fall_through_on_word: bool,
) {
    let character_set: StandardCharacterSet =
        if fall_through_on_word { standard_character_set::WORD } else { standard_character_set::NOT_WORD };
    // \w and \W is supported on all platforms.
    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_special_class_ranges)(
        assembler,
        character_set,
        if fall_through_on_word { non_word } else { word },
    );
}

/// Emit the code to check for a ^ in multiline mode (1-character lookbehind
/// that matches newline or the start of input).
pub unsafe fn emit_hat(compiler: *mut Compiler, on_success: *mut Node, trace: *mut Trace) -> EmitResult {
    let assembler = Compiler::macro_assembler(compiler);
    // We will load the previous character into the current character register.
    let mut new_trace = Trace::new_copy(trace);
    Trace::invalidate_current_character(&raw mut new_trace);
    // A positive (> 0) cp_offset means we've already successfully matched a
    // non-empty-width part of the pattern, and thus cannot be at or before the
    // start of the subject string. We can thus skip both at-start and
    // bounds-checks when loading the one-character lookbehind.
    let may_be_at_or_before_subject_string_start = Trace::cp_offset(&raw const new_trace) <= 0;
    let mut ok = Label::new();
    if may_be_at_or_before_subject_string_start {
        // The start of input counts as a newline in this context, so skip to ok if
        // we are at the start.
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_at_start)(
            assembler,
            Trace::cp_offset(&raw const new_trace),
            &raw mut ok,
        );
    }
    // If we've already checked that we are not at the start of input, it's okay
    // to load the previous character without bounds checks.
    let can_skip_bounds_check = !may_be_at_or_before_subject_string_start;
    RegExpMacroAssembler::load_current_character(
        assembler,
        Trace::cp_offset(&raw const new_trace).wrapping_sub(1),
        Trace::backtrack(&raw const new_trace),
        can_skip_bounds_check,
        1,
        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
    );
    // Line Terminator is supported on all platforms.
    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_special_class_ranges)(
        assembler,
        standard_character_set::LINE_TERMINATOR,
        Trace::backtrack(&raw const new_trace),
    );
    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(assembler, &raw mut ok);
    ((**(on_success as *const *const NodeVtable)).emit)(on_success, compiler, &raw mut new_trace)
}

impl AssertionNode {
    /// Emit the code to handle \b and \B (word-boundary or non-word-boundary).
    pub unsafe fn emit_boundary_check(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        let isolate = RegExpMacroAssembler::isolate(assembler);
        let mut next_is_word_character = TriBool::UNKNOWN;
        let not_at_start = matches!(Trace::at_start(trace), TriBool::FALSE_VALUE);
        let lookahead = Node::bm_info(this as *mut Node, not_at_start);
        if lookahead.is_null() {
            let eats_at_least =
                MAX_LOOKAHEAD_FOR_BOYER_MOORE.min(Node::eats_at_least(this as *mut Node, not_at_start)) as i32;
            if eats_at_least >= 1 {
                let bm = Zone::make_boyer_moore_lookahead(
                    Node::zone(this as *const Node),
                    eats_at_least,
                    compiler,
                    Node::zone(this as *const Node),
                );
                Self::fill_in_bm_info(this, isolate, 0, Node::RECURSION_BUDGET, bm, not_at_start);
                if BoyerMoorePositionInfo::is_non_word(BoyerMooreLookahead::at(bm, 0)) {
                    next_is_word_character = TriBool::FALSE_VALUE;
                }
                if BoyerMoorePositionInfo::is_word(BoyerMooreLookahead::at(bm, 0)) {
                    next_is_word_character = TriBool::TRUE_VALUE;
                }
            }
        } else {
            if BoyerMoorePositionInfo::is_non_word(BoyerMooreLookahead::at(lookahead, 0)) {
                next_is_word_character = TriBool::FALSE_VALUE;
            }
            if BoyerMoorePositionInfo::is_word(BoyerMooreLookahead::at(lookahead, 0)) {
                next_is_word_character = TriBool::TRUE_VALUE;
            }
        }
        let at_boundary = matches!((*this).assertion_type, AssertionNodeAssertionType::AT_BOUNDARY);
        if matches!(next_is_word_character, TriBool::UNKNOWN) {
            rt::scoped!(NonAssertingLabel, before_non_word = NonAssertingLabel::new(compiler));
            rt::scoped!(NonAssertingLabel, before_word = NonAssertingLabel::new(compiler));
            if Trace::characters_preloaded(trace) != 1 {
                RegExpMacroAssembler::load_current_character(
                    assembler,
                    Trace::cp_offset(trace),
                    &raw mut before_non_word as *mut Label,
                    true,
                    1,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
            }
            // Fall through on non-word.
            emit_word_check(
                assembler,
                &raw mut before_word as *mut Label,
                &raw mut before_non_word as *mut Label,
                false,
            );
            // Next character is not a word character.
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                assembler,
                &raw mut before_non_word as *mut Label,
            );
            rt::scoped!(NonAssertingLabel, ok = NonAssertingLabel::new(compiler));
            return_if_error!(Self::backtrack_if_previous(
                this,
                compiler,
                trace,
                if at_boundary { IfPrevious::IsNonWord } else { IfPrevious::IsWord }
            ));
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, &raw mut ok as *mut Label);
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                assembler,
                &raw mut before_word as *mut Label,
            );
            return_if_error!(Self::backtrack_if_previous(
                this,
                compiler,
                trace,
                if at_boundary { IfPrevious::IsWord } else { IfPrevious::IsNonWord }
            ));
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(assembler, &raw mut ok as *mut Label);
        } else if matches!(next_is_word_character, TriBool::TRUE_VALUE) {
            return_if_error!(Self::backtrack_if_previous(
                this,
                compiler,
                trace,
                if at_boundary { IfPrevious::IsWord } else { IfPrevious::IsNonWord }
            ));
        } else {
            return_if_error!(Self::backtrack_if_previous(
                this,
                compiler,
                trace,
                if at_boundary { IfPrevious::IsNonWord } else { IfPrevious::IsWord }
            ));
        }
        EmitResult::success()
    }

    pub unsafe fn backtrack_if_previous(
        this: *mut Self,
        compiler: *mut Compiler,
        trace: *mut Trace,
        backtrack_if_previous: IfPrevious,
    ) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        let mut new_trace = Trace::new_copy(trace);
        Trace::invalidate_current_character(&raw mut new_trace);
        let mut fall_through = Label::new();
        let non_word: *mut Label = if matches!(backtrack_if_previous, IfPrevious::IsNonWord) {
            Trace::backtrack(&raw const new_trace)
        } else {
            &raw mut fall_through
        };
        let word: *mut Label = if matches!(backtrack_if_previous, IfPrevious::IsNonWord) {
            &raw mut fall_through
        } else {
            Trace::backtrack(&raw const new_trace)
        };
        // A positive (> 0) cp_offset means we've already successfully matched a
        // non-empty-width part of the pattern, and thus cannot be at or before the
        // start of the subject string. We can thus skip both at-start and
        // bounds-checks when loading the one-character lookbehind.
        let may_be_at_or_before_subject_string_start = Trace::cp_offset(&raw const new_trace) <= 0;
        if may_be_at_or_before_subject_string_start {
            // The start of input counts as a non-word character, so the question is
            // decided if we are at the start.
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_at_start)(
                assembler,
                Trace::cp_offset(&raw const new_trace),
                non_word,
            );
        }
        // If we've already checked that we are not at the start of input, it's okay
        // to load the previous character without bounds checks.
        let can_skip_bounds_check = !may_be_at_or_before_subject_string_start;
        const { assert!(Trace::CP_OFFSET_SLACK == 1) };
        RegExpMacroAssembler::load_current_character(
            assembler,
            Trace::cp_offset(&raw const new_trace).wrapping_sub(1),
            non_word,
            can_skip_bounds_check,
            1,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        emit_word_check(assembler, word, non_word, matches!(backtrack_if_previous, IfPrevious::IsNonWord));
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(assembler, &raw mut fall_through);
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut new_trace)
    }

    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        if matches!((*this).assertion_type, AssertionNodeAssertionType::AT_START) && not_at_start {
            QuickCheckDetails::set_cannot_match_from(details, filled_in);
            return;
        }
        if matches!((*this).assertion_type, AssertionNodeAssertionType::AT_END) {
            QuickCheckDetails::set_cannot_match_from(details, filled_in);
            return;
        }
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).get_quick_check_details)(
            object,
            details,
            compiler,
            filled_in,
            not_at_start,
            budget.wrapping_sub(1),
        );
    }
}

impl EndNode {
    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        QuickCheckDetails::set_cannot_match_from(details, characters_filled_in);
    }
}

impl AssertionNode {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        match (*this).assertion_type {
            AssertionNodeAssertionType::AT_END => {
                let mut ok = Label::new();
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_position)(
                    assembler,
                    Trace::cp_offset(trace),
                    &raw mut ok,
                );
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, Trace::backtrack(trace));
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(assembler, &raw mut ok);
            }
            AssertionNodeAssertionType::AT_START => {
                if matches!(Trace::at_start(trace), TriBool::FALSE_VALUE) {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                        assembler,
                        Trace::backtrack(trace),
                    );
                    return EmitResult::success();
                }
                if matches!(Trace::at_start(trace), TriBool::UNKNOWN) {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_at_start)(
                        assembler,
                        Trace::cp_offset(trace),
                        Trace::backtrack(trace),
                    );
                    let mut at_start_trace = Trace::new_copy(trace);
                    Trace::set_at_start(&raw mut at_start_trace, TriBool::TRUE_VALUE);
                    let object = SeqNode::on_success(this as *const SeqNode);
                    return ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut at_start_trace);
                }
            }
            AssertionNodeAssertionType::AFTER_NEWLINE => {
                return emit_hat(compiler, SeqNode::on_success(this as *const SeqNode), trace);
            }
            AssertionNodeAssertionType::AT_BOUNDARY | AssertionNodeAssertionType::AT_NON_BOUNDARY => {
                return Self::emit_boundary_check(this, compiler, trace);
            }
        }
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace)
    }
}

pub unsafe fn determined_already(quick_check: *const QuickCheckDetails, offset: i32) -> bool {
    if quick_check.is_null() {
        return false;
    }
    if offset >= QuickCheckDetails::characters(quick_check) {
        return false;
    }
    (*QuickCheckDetails::positions_const(quick_check, offset)).determines_perfectly
}

pub unsafe fn update_bounds_check(index: i32, checked_up_to: *mut i32) {
    if index > *checked_up_to {
        *checked_up_to = index;
    }
}

impl TextNode {
    /// We call this repeatedly to generate code for each pass over the text node.
    /// The passes are in increasing order of difficulty because we hope one
    /// of the first passes will fail in which case we are saved the work of the
    /// later passes.  for example for the case independent regexp /%[asdfghjkl]a/
    /// we will check the '%' in the first pass, the case independent 'a' in the
    /// second pass and the character class in the last pass.
    ///
    /// The passes are done from right to left, so for example to test for /bar/
    /// we will first test for an 'r' with offset 2, then an 'a' with offset 1
    /// and then a 'b' with offset 0.  This means we can avoid the end-of-input
    /// bounds check most of the time.  In the example we only need to check for
    /// end-of-input when loading the putative 'r'.
    ///
    /// A slight complication involves the fact that the first character may already
    /// be fetched into a register by the previous node.  In this case we want to
    /// do the test for that character first.  We do this in separate passes.  The
    /// 'preloaded' argument indicates that we are doing such a 'pass'.  If such a
    /// pass has been performed then subsequent passes will have true in
    /// first_element_checked to indicate that that character does not need to be
    /// checked again.
    ///
    /// In addition to all this we are passed a Trace, which can
    /// contain an AlternativeGeneration object.  In this AlternativeGeneration
    /// object we can see details of any quick check that was already passed in
    /// order to get to the code we are now generating.  The quick check can involve
    /// loading characters, which means we do not need to recheck the bounds
    /// up to the limit the quick check already checked.  In addition the quick
    /// check can have involved a mask and compare operation which may simplify
    /// or obviate the need for further checks at some character positions.
    pub unsafe fn text_emit_pass(
        this: *mut Self,
        compiler: *mut Compiler,
        pass: TextEmitPassType,
        preloaded: bool,
        trace: *mut Trace,
        first_element_checked: bool,
        checked_up_to: *mut i32,
    ) {
        let assembler = Compiler::macro_assembler(compiler);
        let one_byte = Compiler::one_byte(compiler);
        let backtrack = Trace::backtrack(trace);
        let quick_check = Trace::quick_check_performed(trace) as *const QuickCheckDetails;
        let element_count = ZoneList::<TextElement>::length(Self::elements(this));
        let backward_offset: i32 = if Self::read_backward(this) { Self::length(this).wrapping_neg() } else { 0 };
        let mut i: i32 = if preloaded { 0 } else { element_count.wrapping_sub(1) };
        while i >= 0 {
            'next: {
                let elm = *ZoneList::<TextElement>::at(Self::elements(this), i);
                let cp_offset = Trace::cp_offset(trace).wrapping_add(elm.cp_offset()).wrapping_add(backward_offset);
                if matches!(elm.text_type(), TextType::ATOM) {
                    let quarks = Atom::data(elm.atom());
                    let mut j: i32 = if preloaded { 0 } else { quarks.length().wrapping_sub(1) };
                    while j >= 0 {
                        'next2: {
                            if first_element_checked && i == 0 && j == 0 {
                                break 'next2;
                            }
                            if determined_already(quick_check, elm.cp_offset().wrapping_add(j)) {
                                break 'next2;
                            }
                            let quark = *quarks.index(j as usize);
                            let needs_bounds_check =
                                *checked_up_to < cp_offset.wrapping_add(j) || Self::read_backward(this);
                            let mut bounds_checked = false;
                            match pass {
                                TextEmitPassType::NON_LATIN1_MATCH => {
                                    if is_ignore_case(Node::flags(this as *const Node)) {
                                        // We are compiling for a one-byte subject, case independent mode.
                                        // We have to check whether any of the case alternatives are in
                                        // the one-byte range.
                                        let mut chars = rt::room!([u32; 4]);
                                        // Only returns characters that are in the one-byte range.
                                        let length = Self::get_case_independent_letters(
                                            this,
                                            compiler,
                                            quark,
                                            &raw mut chars as *mut u32,
                                            4,
                                        );
                                        if length == 0 {
                                            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                                                assembler, backtrack,
                                            );
                                            return;
                                        }
                                    } else {
                                        // Case-dependent mode.
                                        if quark as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                                            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                                                assembler, backtrack,
                                            );
                                            return;
                                        }
                                    }
                                }
                                TextEmitPassType::NON_LETTER_CHARACTER_MATCH => {
                                    bounds_checked = Self::emit_atom_non_letter(
                                        this,
                                        compiler,
                                        quark,
                                        backtrack,
                                        cp_offset.wrapping_add(j),
                                        needs_bounds_check,
                                        preloaded,
                                    );
                                }
                                TextEmitPassType::SIMPLE_CHARACTER_MATCH => {
                                    bounds_checked = Self::emit_simple_character(
                                        this,
                                        compiler,
                                        quark,
                                        backtrack,
                                        cp_offset.wrapping_add(j),
                                        needs_bounds_check,
                                        preloaded,
                                    );
                                }
                                TextEmitPassType::CASE_CHARACTER_MATCH => {
                                    bounds_checked = Self::emit_atom_letter(
                                        this,
                                        compiler,
                                        quark,
                                        backtrack,
                                        cp_offset.wrapping_add(j),
                                        needs_bounds_check,
                                        preloaded,
                                    );
                                }
                                _ => {}
                            }
                            if bounds_checked {
                                update_bounds_check(cp_offset.wrapping_add(j), checked_up_to);
                            }
                        }
                        j -= 1;
                    }
                } else if matches!(pass, TextEmitPassType::CHARACTER_CLASS_MATCH) {
                    if first_element_checked && i == 0 {
                        break 'next;
                    }
                    if determined_already(quick_check, elm.cp_offset()) {
                        break 'next;
                    }
                    let cr = elm.class_ranges();
                    let bounds_check = *checked_up_to < cp_offset || Self::read_backward(this);
                    let known: *const QuickCheckDetailsPosition =
                        if !quick_check.is_null() && elm.cp_offset() < QuickCheckDetails::characters(quick_check) {
                            QuickCheckDetails::positions_const(quick_check, elm.cp_offset())
                        } else {
                            std::ptr::null::<QuickCheckDetailsPosition>()
                        };
                    emit_class_ranges(
                        compiler,
                        assembler,
                        cr,
                        one_byte,
                        backtrack,
                        cp_offset,
                        bounds_check,
                        preloaded,
                        known,
                        Node::zone(this as *const Node),
                    );
                    update_bounds_check(cp_offset, checked_up_to);
                }
            }
            i -= 1;
        }
    }

    pub unsafe fn length(this: *mut Self) -> i32 {
        let elm = *ZoneList::<TextElement>::last(Self::elements(this));
        elm.cp_offset().wrapping_add(TextElement::length(&raw const elm))
    }

    /// Create TextNode for a single character class for the given ranges.
    pub unsafe fn create_for_character_ranges(
        zone: *mut Zone,
        ranges: *mut ZoneList<CharacterRange>,
        read_backward: bool,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        // TODO(jgruber): There's no fundamental need to create this
        // ClassRanges; we could refactor to avoid the allocation.
        Zone::make_text_node(
            zone,
            Zone::make_class_ranges(zone, zone, ranges, FlagsFooEnum::new()),
            read_backward,
            on_success,
            flags,
        )
    }

    /// Create TextNode for a surrogate pair (i.e. match a sequence of two uc16
    /// code unit ranges).
    pub unsafe fn create_for_surrogate_pair(
        zone: *mut Zone,
        lead: CharacterRange,
        trail_ranges: *mut ZoneList<CharacterRange>,
        read_backward: bool,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let elms = Zone::make::<ZoneList<TextElement>>(zone, ZoneList::<TextElement>::new(2, zone));
        if lead.from() == lead.to() {
            let mut lead_surrogate = ZoneList::<u16>::new(1, zone);
            ZoneList::<u16>::add_2(&raw mut lead_surrogate, lead.from() as u16, zone);
            let atom = Zone::make::<Atom>(zone, Atom::new(ZoneList::<u16>::to_const_vector(&raw const lead_surrogate)));
            ZoneList::<TextElement>::add(elms, &TextElement::from_atom(atom), zone);
        } else {
            let lead_ranges = CharacterRange::list(zone, lead);
            ZoneList::<TextElement>::add(
                elms,
                &TextElement::from_class_ranges(Zone::make_class_ranges(zone, zone, lead_ranges, FlagsFooEnum::new())),
                zone,
            );
        }
        ZoneList::<TextElement>::add(
            elms,
            &TextElement::from_class_ranges(Zone::make_class_ranges(zone, zone, trail_ranges, FlagsFooEnum::new())),
            zone,
        );
        Zone::make::<Self>(zone, Self::new(elms, read_backward, on_success, flags))
    }

    pub unsafe fn create_for_surrogate_pair_zone_list(
        zone: *mut Zone,
        lead_ranges: *mut ZoneList<CharacterRange>,
        trail: CharacterRange,
        read_backward: bool,
        on_success: *mut Node,
        flags: FlagsPropertyHandlerFlags,
    ) -> *mut Self {
        let trail_ranges = CharacterRange::list(zone, trail);
        let elms = Zone::make::<ZoneList<TextElement>>(zone, ZoneList::<TextElement>::new(2, zone));
        ZoneList::<TextElement>::add(
            elms,
            &TextElement::from_class_ranges(Zone::make_class_ranges(zone, zone, lead_ranges, FlagsFooEnum::new())),
            zone,
        );
        ZoneList::<TextElement>::add(
            elms,
            &TextElement::from_class_ranges(Zone::make_class_ranges(zone, zone, trail_ranges, FlagsFooEnum::new())),
            zone,
        );
        Zone::make::<Self>(zone, Self::new(elms, read_backward, on_success, flags))
    }

    /// This generates the code to match a text node.  A text node can contain
    /// straight character sequences (possibly to be matched in a case-independent
    /// way) and character classes.  For efficiency we do not do this in a single
    /// pass from left to right.  Instead we pass over the text node several times,
    /// emitting code for some character positions every time.  See the comment on
    /// text_emit_pass for details.
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let limit_result = Node::limit_versions(this as *mut Node, compiler, trace);
        if matches!(limit_result, LimitResult::DONE) {
            return EmitResult::success();
        }
        if matches!(limit_result, LimitResult::FAILED) {
            return EmitResult::error();
        }
        let max_offset: i32 = if Self::read_backward(this) {
            Trace::cp_offset(trace).wrapping_sub(Self::length(this))
        } else {
            Trace::cp_offset(trace).wrapping_add(Self::length(this))
        };
        if !is_in_range(max_offset, RegExpMacroAssembler::MIN_CP_OFFSET, RegExpMacroAssembler::MAX_CP_OFFSET) {
            Compiler::set_regexp_too_big(compiler);
            return EmitResult::error();
        }
        if Compiler::one_byte(compiler) {
            let mut dummy: i32 = 0;
            Self::text_emit_pass(
                this,
                compiler,
                TextEmitPassType::NON_LATIN1_MATCH,
                false,
                trace,
                false,
                &raw mut dummy,
            );
        }
        let mut first_elt_done = false;
        const { assert!(Trace::CP_OFFSET_SLACK == 1) };
        let mut bound_checked_to = Trace::cp_offset(trace).wrapping_sub(1);
        bound_checked_to = bound_checked_to.wrapping_add(Trace::bound_checked_up_to(trace));
        // If a character is preloaded into the current character register then
        // check that first to save reloading it.
        for twice in 0..2i32 {
            let is_preloaded_pass = twice == 0;
            if is_preloaded_pass && Trace::characters_preloaded(trace) != 1 {
                continue;
            }
            if is_ignore_case(Node::flags(this as *const Node)) {
                Self::text_emit_pass(
                    this,
                    compiler,
                    TextEmitPassType::NON_LETTER_CHARACTER_MATCH,
                    is_preloaded_pass,
                    trace,
                    first_elt_done,
                    &raw mut bound_checked_to,
                );
                Self::text_emit_pass(
                    this,
                    compiler,
                    TextEmitPassType::CASE_CHARACTER_MATCH,
                    is_preloaded_pass,
                    trace,
                    first_elt_done,
                    &raw mut bound_checked_to,
                );
            } else {
                Self::text_emit_pass(
                    this,
                    compiler,
                    TextEmitPassType::SIMPLE_CHARACTER_MATCH,
                    is_preloaded_pass,
                    trace,
                    first_elt_done,
                    &raw mut bound_checked_to,
                );
            }
            Self::text_emit_pass(
                this,
                compiler,
                TextEmitPassType::CHARACTER_CLASS_MATCH,
                is_preloaded_pass,
                trace,
                first_elt_done,
                &raw mut bound_checked_to,
            );
            first_elt_done = true;
        }
        let mut successor_trace = Trace::new_copy(trace);
        // If we advance backward, we may end up at the start.
        return_if_error!(Trace::advance_current_position_in_trace(
            &raw mut successor_trace,
            if Self::read_backward(this) { Self::length(this).wrapping_neg() } else { Self::length(this) },
            compiler
        ));
        Trace::set_at_start(
            &raw mut successor_trace,
            if Self::read_backward(this) { TriBool::UNKNOWN } else { TriBool::FALSE_VALUE },
        );
        let _rc = rt::scoped(RecursionCheck::new(compiler));
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut successor_trace)
    }
}

impl Trace {
    pub unsafe fn invalidate_current_character(this: *mut Self) { (*this).characters_preloaded = 0; }

    pub unsafe fn advance_current_position_in_trace(this: *mut Self, by: i32, compiler: *mut Compiler) -> EmitResult {
        // We don't have an instruction for shifting the current character register
        // down or for using a shifted value for anything so lets just forget that
        // we preloaded any characters into it.
        (*this).characters_preloaded = 0;
        // Adjust the offsets of the quick check performed information.  This
        // information is used to find out what we already determined about the
        // characters by means of mask and compare.
        QuickCheckDetails::advance(&raw mut (*this).quick_check_performed, by, Compiler::one_byte(compiler));
        (*this).cp_offset = (*this).cp_offset.wrapping_add(by);
        (*this).bound_checked_up_to = (*this).bound_checked_up_to.wrapping_sub(by).max(0);
        const { assert!(RegExpMacroAssembler::MAX_CP_OFFSET == -RegExpMacroAssembler::MIN_CP_OFFSET) };
        if (*this).cp_offset.wrapping_abs().wrapping_add(Self::CP_OFFSET_SLACK) > RegExpMacroAssembler::MAX_CP_OFFSET {
            Compiler::set_regexp_too_big(compiler);
            (*this).cp_offset = 0;
            return EmitResult::error();
        }
        EmitResult::success()
    }
}

impl TextNode {
    pub unsafe fn make_case_independent(this: *mut Self, isolate: *mut Isolate, is_one_byte: bool) {
        if !is_ignore_case(Node::flags(this as *const Node)) {
            return;
        }
        // This is done in an earlier step when generating the nodes from the AST
        // because we may have to split up into separate nodes.
        if needs_unicode_case_equivalents(Node::flags(this as *const Node)) {
            return;
        }
        let element_count = ZoneList::<TextElement>::length(Self::elements(this));
        for i in 0..element_count {
            let elm = *ZoneList::<TextElement>::at(Self::elements(this), i);
            if matches!(elm.text_type(), TextType::CLASS_RANGES) {
                let cr = elm.class_ranges();
                // None of the standard character classes is different in the case
                // independent case and it slows us down if we don't know that.
                if ClassRanges::is_standard(cr, Node::zone(this as *const Node)) {
                    continue;
                }
                let ranges = ClassRanges::ranges(cr, Node::zone(this as *const Node));
                CharacterRange::add_case_equivalents(isolate, Node::zone(this as *const Node), ranges, is_one_byte);
            }
        }
    }

    pub unsafe fn fixed_length_loop_length(this: *mut Self) -> i32 { Self::length(this) }

    pub unsafe fn get_successor_of_omnivorous_text_node(this: *mut Self, compiler: *mut Compiler) -> *mut Node {
        if Self::read_backward(this) {
            return std::ptr::null_mut::<Node>();
        }
        if ZoneList::<TextElement>::length(Self::elements(this)) != 1 {
            return std::ptr::null_mut::<Node>();
        }
        let elm = *ZoneList::<TextElement>::at(Self::elements(this), 0);
        if !matches!(elm.text_type(), TextType::CLASS_RANGES) {
            return std::ptr::null_mut::<Node>();
        }
        let node = elm.class_ranges();
        let ranges = ClassRanges::ranges(node, Node::zone(this as *const Node));
        CharacterRange::canonicalize(ranges);
        if ClassRanges::is_negated(node) {
            return if ZoneList::<CharacterRange>::length(ranges) == 0 {
                SeqNode::on_success(this as *const SeqNode)
            } else {
                std::ptr::null_mut::<Node>()
            };
        }
        if ZoneList::<CharacterRange>::length(ranges) != 1 {
            return std::ptr::null_mut::<Node>();
        }
        let max_char = max_code_unit(Compiler::one_byte(compiler));
        if (*ZoneList::<CharacterRange>::at(ranges, 0)).is_everything(max_char) {
            SeqNode::on_success(this as *const SeqNode)
        } else {
            std::ptr::null_mut::<Node>()
        }
    }
}

impl ChoiceNode {
    /// Finds the fixed match length of a sequence of nodes that goes from
    /// this alternative and back to this choice node.  If there are variable
    /// length nodes or other complications in the way then return a sentinel
    /// value indicating that a fixed length loop cannot be constructed.
    pub unsafe fn fixed_length_loop_length_for_alternative(
        this: *mut Self,
        alternative: *mut GuardedAlternative,
    ) -> i32 {
        let mut length: i32 = 0;
        let mut node = (*alternative).node();
        // Later we will generate code for all these text nodes using recursion
        // so we have to limit the max number.
        let mut recursion_depth: i32 = 0;
        while node != this as *mut Node {
            let is = recursion_depth > Compiler::MAX_RECURSION;
            recursion_depth = recursion_depth.wrapping_add(1);
            if is {
                return Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS;
            }
            let node_length: i32 = ((**(node as *const *const NodeVtable)).fixed_length_loop_length)(node);
            if node_length == Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS {
                return Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS;
            }
            length = length.wrapping_add(node_length);
            node = SeqNode::on_success(((**(node as *const *const NodeVtable)).as_seq_node)(node));
        }
        if ((**(this as *const *const ChoiceNodeVtable)).read_backward)(this) {
            length = length.wrapping_neg();
        }
        // Check that we can jump by the whole text length. If not, return sentinel
        // to indicate the we can't construct a fixed length loop.
        if length < RegExpMacroAssembler::MIN_CP_OFFSET || length > RegExpMacroAssembler::MAX_CP_OFFSET {
            return Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS;
        }
        length
    }
}

/// Appends the characters |cr| matches to |out| as positive ranges; negated
/// classes are materialized as the complement of their listed ranges.  The
/// result may overapproximate, which only inhibits the optimization, never
/// unsoundly enables it.
pub unsafe fn append_class_ranges_match_set(
    cr: *mut ClassRanges,
    node_zone: *mut Zone,
    zone: *mut Zone,
    out: *mut ZoneList<CharacterRange>,
) {
    let ranges = ClassRanges::ranges(cr, node_zone);
    if !ClassRanges::is_negated(cr) {
        let mut i: i32 = 0;
        while i < ZoneList::<CharacterRange>::length(ranges) {
            ZoneList::<CharacterRange>::add(out, ZoneList::<CharacterRange>::at(ranges, i), zone);
            i += 1;
        }
        return;
    }
    let mut positive = ZoneList::<CharacterRange>::new(ZoneList::<CharacterRange>::length(ranges), zone);
    let mut i: i32 = 0;
    while i < ZoneList::<CharacterRange>::length(ranges) {
        ZoneList::<CharacterRange>::add(&raw mut positive, ZoneList::<CharacterRange>::at(ranges, i), zone);
        i += 1;
    }
    CharacterRange::canonicalize(&raw mut positive);
    let mut negated =
        ZoneList::<CharacterRange>::new(ZoneList::<CharacterRange>::length(&raw const positive).wrapping_add(1), zone);
    CharacterRange::negate(&raw const positive, &raw mut negated, zone);
    let mut i: i32 = 0;
    while i < ZoneList::<CharacterRange>::length(&raw const negated) {
        ZoneList::<CharacterRange>::add(out, ZoneList::<CharacterRange>::at(&raw const negated, i), zone);
        i += 1;
    }
}

/// Collects FIRST(start): a superset of the characters that can begin a match,
/// so a character absent from it can be rejected without running the engine.
///
/// Superset, never subset: a character omitted here is one the filter wrongly
/// rejects, turning a real match into null.  A node we cannot analyze must
/// therefore give up the whole filter by returning false, never add nothing,
/// which reads as "this node matches nothing".  Budget exhaustion likewise.
///
/// try_build_first_character_table computes a similar set, but its Boyer-Moore map
/// indexes 128 entries modulo 128 and widens negated classes to set_all, so
/// latin-1 characters alias.  Harmless there, where the body re-checks in full;
/// fatal here, where nothing does.
///
/// TODO(jgruber): Unify the two by having try_build_first_character_table project
/// this set onto its 128-entry table.  That direction works now that atoms
/// carry their case closure, but needs a benchmark run: the two disagree on
/// when to bail, and the table's selectivity heuristic is tuned against the
/// wider Boyer-Moore sets.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstCharacterSetBuilder {
    pub compiler: *mut Compiler,
    pub zone: *mut Zone,
    pub out: *mut ZoneList<CharacterRange>,
    pub budget: i32,
}

impl FirstCharacterSetBuilder {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, zone: *mut Zone, out: *mut ZoneList<CharacterRange>) -> Self {
        Self { compiler, zone, out, budget: Self::BUDGET }
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, start: *mut Node) -> bool { Self::add_node(this, start, 0) }

    pub const BUDGET: i32 = 500;

    #[inline]
    pub unsafe fn add_node(this: *mut Self, node: *mut Node, depth: i32) -> bool {
        if node.is_null() {
            return false;
        }
        if depth > Compiler::MAX_RECURSION {
            return false;
        }
        (*this).budget = (*this).budget.wrapping_sub(1);
        if (*this).budget < 0 {
            return false;
        }
        let assertion: *mut AssertionNode = ((**(node as *const *const NodeVtable)).as_assertion_node)(node);
        if !assertion.is_null() {
            // Zero-width, so it cannot change which character is consumed first.
            return Self::add_node(this, SeqNode::on_success(assertion as *const SeqNode), depth + 1);
        }
        let action: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
        if !action.is_null() {
            return Self::add_action(this, action, depth);
        }
        let choice: *mut ChoiceNode = ((**(node as *const *const NodeVtable)).as_choice_node)(node);
        if !choice.is_null() {
            return Self::add_choice(this, choice, depth);
        }
        let text: *mut TextNode = ((**(node as *const *const NodeVtable)).as_text_node)(node);
        if !text.is_null() {
            return Self::add_text(this, text);
        }
        let end: *mut EndNode = ((**(node as *const *const NodeVtable)).as_end_node)(node);
        if !end.is_null() {
            // A backtrack always fails, so contributing nothing is exact rather than
            // a guess.  Worth distinguishing: a one-byte compile turns any class
            // that cannot match latin-1 into a backtrack, so giving up here would
            // lose the [abc] filter in /(?=[\u{1F600}])[abc]/u.
            if EndNode::is_backtrack(end) {
                return true;
            }
            // Any other end matches without consuming.
            return false;
        }
        // BackReferenceNode matches previously captured text, unknown at compile
        // time.  UnanchoredAdvance moves the position.
        false
    }

    #[inline]
    pub unsafe fn add_action(this: *mut Self, action: *mut ActionNode, depth: i32) -> bool {
        match ActionNode::action_type(action) {
            // Pure bookkeeping: no effect on the first consumed character.
            ActionType::STORE_POSITION
            | ActionType::CLEAR_CAPTURES
            | ActionType::SET_REGISTER_FOR_LOOP
            | ActionType::INCREMENT_REGISTER
            | ActionType::EATS_AT_LEAST => {
                Self::add_node(this, SeqNode::on_success(action as *const SeqNode), depth.wrapping_add(1))
            }
            // Reached when the body matched without consuming, as in /^(?=a*)b/, so
            // the continuation is what supplies the first character.  on_success()
            // is that continuation.
            ActionType::POSITIVE_SUBMATCH_SUCCESS => {
                Self::add_node(this, SeqNode::on_success(action as *const SeqNode), depth.wrapping_add(1))
            }
            ActionType::BEGIN_POSITIVE_SUBMATCH => {
                // on_success() is the lookaround body, success_node()->on_success()
                // the continuation after it.  A lookahead body has to match at the
                // position, so its set is the tighter answer; a lookbehind body reads
                // leftwards, so that walk gives up and the continuation answers
                // instead, [a-c] in /(?<=x)[a-c]/.  The position is restored either
                // way, so the continuation is what consumes at it.  A failed body walk
                // may have left entries in out, and we keep them: extra entries only
                // widen the set, which weakens the filter rather than breaking it.
                if Self::add_node(this, SeqNode::on_success(action as *const SeqNode), depth.wrapping_add(1)) {
                    return true;
                }
                Self::add_node(
                    this,
                    SeqNode::on_success(ActionNode::success_node(action) as *const SeqNode),
                    depth.wrapping_add(1),
                )
            }
            ActionType::BEGIN_NEGATIVE_SUBMATCH => {
                // The body has to fail, so it contributes nothing and only the
                // continuation constrains: /(?!x)[a-c]/ still starts with [a-c].
                // on_success() is the choice node below, which walks just that.
                Self::add_node(this, SeqNode::on_success(action as *const SeqNode), depth.wrapping_add(1))
            }
            // Both fail or move the position depending on runtime state.
            ActionType::EMPTY_MATCH_CHECK | ActionType::RESTORE_POSITION => false,
        }
    }

    #[inline]
    pub unsafe fn add_choice(this: *mut Self, choice: *mut ChoiceNode, depth: i32) -> bool {
        // A negative lookaround's first alternative must *fail*, so it says nothing
        // about what can start a match; only the continue branch does.
        let negative: *mut NegativeLookaroundChoiceNode =
            ((**(choice as *const *const NodeVtable)).as_negative_lookaround_choice_node)(choice as *mut Node);
        if !negative.is_null() {
            return Self::add_node(this, NegativeLookaroundChoiceNode::continue_node(negative), depth.wrapping_add(1));
        }
        // The match can go down any alternative, so the answer is their union and
        // one that gives up sinks the rest.  Guards decide whether an alternative
        // is taken, not which character it consumes, so guarded ones count too.
        let range = ChoiceNode::alternatives(choice);
        for alt in rt::each(ZoneList::<GuardedAlternative>::begin(range), ZoneList::<GuardedAlternative>::end(range)) {
            if !Self::add_node(this, (*alt).node(), depth.wrapping_add(1)) {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn add_text(this: *mut Self, text: *mut TextNode) -> bool {
        // A backward-matching node consumes to the left of the position, so its
        // characters are not the match's first.
        if TextNode::read_backward(text) {
            return false;
        }
        if ZoneList::<TextElement>::is_empty(TextNode::elements(text)) {
            return false;
        }
        // Only the first element can supply the first character.
        let elm = ZoneList::<TextElement>::at(TextNode::elements(text), 0);
        if matches!((*elm).text_type(), TextType::CLASS_RANGES) {
            // Class ranges have their case equivalents materialized during analysis
            // (TextNode::make_case_independent), so the listed ranges are complete.
            append_class_ranges_match_set(
                (*elm).class_ranges(),
                Node::zone(text as *const Node),
                (*this).zone,
                (*this).out,
            );
            return true;
        }
        let data = Atom::data((*elm).atom());
        if data.empty() {
            return false;
        }
        let c = *data.index(0);
        if !is_ignore_case(Node::flags(text as *const Node)) {
            ZoneList::<CharacterRange>::add((*this).out, &CharacterRange::singleton(c as u32), (*this).zone);
            return true;
        }
        // Atoms keep the character as written and only get their case variants at
        // emission time, so add the same closure emission uses.
        let mut letters = rt::room!([u32; 4]);
        let length = TextNode::get_case_independent_letters(text, (*this).compiler, c, &raw mut letters as *mut u32, 4);
        // Zero variants means none fit the subject encoding.  Unlike a backtrack,
        // that is a gap in our knowledge rather than a proof of no match, so give
        // up instead of contributing the empty set.
        if length == 0 {
            return false;
        }
        for i in 0..length {
            ZoneList::<CharacterRange>::add(
                (*this).out,
                &CharacterRange::singleton(*(&raw mut letters as *mut u32).offset(i as isize)),
                (*this).zone,
            );
        }
        true
    }
}

/// Appends FIRST(start) to |out| and returns true, or returns false if the set
/// is not statically known.  On false |out| may hold a partial set and must not
/// be used.  See FirstCharacterSetBuilder for the soundness contract.
pub unsafe fn compute_first_character_set(
    start: *mut Node,
    compiler: *mut Compiler,
    zone: *mut Zone,
    out: *mut ZoneList<CharacterRange>,
) -> bool {
    let mut builder = FirstCharacterSetBuilder::new(compiler, zone, out);
    if !FirstCharacterSetBuilder::build(&raw mut builder, start) {
        return false;
    }
    CharacterRange::canonicalize(out);
    true
}

impl Compiler {
    /// Computes the filters that let regexp_exec_internal reject a match attempt
    /// without entering the engine. Defined next to the match-set helpers it
    /// shares.
    /// The mask keeps only bits all four candidate characters agree on, so an
    /// alternation over dissimilar characters erodes it; the bitset is exact but
    /// covers one character.  Neither dominates, so store both and let the runtime
    /// chain them.
    ///
    /// Skip for multiline regexps as match attempts are less likely to be rejected
    /// early based on the first few characters.
    pub unsafe fn compute_quick_check_filters(this: *mut Self, start: *mut Node, re_data: DirectHandle<RegExpData>) {
        // Both filters describe the character at the match position, so they say
        // nothing unless the match has to start there.  Otherwise preprocess_regexp
        // prepended the `.*?` search loop and every walk below hits it and returns
        // "anything goes"; answer that up front rather than rediscovering it.
        if Self::has_search_prefix(this) {
            return;
        }
        let possibly_at_start = false;
        let min_chars: i32 = 1;
        let max_chars: i32 = 4;
        let eats_at_least = Node::eats_at_least(start, possibly_at_start) as i32;
        if !Self::one_byte(this) || eats_at_least < min_chars || is_multiline(Self::flags(this)) {
            return;
        }
        let mut has_filter = false;
        // Little-endian only: the mask is compared against four characters loaded as
        // one word, so byte order matters.  The bitset below indexes by character
        // value instead and works everywhere.

        let chars = eats_at_least.min(max_chars);
        rt::local!(quick_check = QuickCheckDetails::construct(chars));
        ((**(start as *const *const NodeVtable)).get_quick_check_details)(
            start,
            quick_check,
            this,
            0,
            possibly_at_start,
            Node::RECURSION_BUDGET,
        );
        if !QuickCheckDetails::cannot_match(quick_check) {
            QuickCheckDetails::rationalize(quick_check, Self::one_byte(this));
            if QuickCheckDetails::mask(quick_check) != 0 {
                RegExpData::set_quick_check_mask(re_data.arrow().arrow().arrow(), QuickCheckDetails::mask(quick_check));
                RegExpData::set_quick_check_value(
                    re_data.arrow().arrow().arrow(),
                    QuickCheckDetails::value(quick_check),
                );
                has_filter = true;
            }
        }
        // Store the inverse of the collected set, since the exec path rejects on a
        // set bit.  A pattern that can start with anything inverts to all zeroes,
        // which rejects nothing and so does not count as a filter.
        let mut first_set = ZoneList::<CharacterRange>::new(2, Self::zone(this));
        if compute_first_character_set(start, this, Self::zone(this), &raw mut first_set) {
            let mut accept: [u32; RegExpData::QUICK_CHECK_BITSET_WORDS as usize] =
                [0; RegExpData::QUICK_CHECK_BITSET_WORDS as usize];
            for range in rt::each(
                ZoneList::<CharacterRange>::begin(&raw mut first_set),
                ZoneList::<CharacterRange>::end(&raw mut first_set),
            ) {
                let to = (*range).to().min((RegExpData::QUICK_CHECK_BITSET_CHARS - 1) as u32);
                let mut c = (*range).from();
                while c <= to {
                    let pair { first: word, second: bit } = RegExpData::quick_check_bitset_bit(c as u8);
                    *(&raw mut accept as *mut u32).offset(word as isize) |= bit;
                    c = c.wrapping_add(1);
                }
            }
            let mut rejects_anything = false;
            for i in 0..RegExpData::QUICK_CHECK_BITSET_WORDS {
                RegExpData::set_quick_check_reject_bitset_word(
                    re_data.arrow().arrow().arrow(),
                    i,
                    !*(&raw mut accept as *mut u32).offset(i as isize),
                );
                rejects_anything |= !*(&raw mut accept as *mut u32).offset(i as isize) != 0;
            }
            has_filter |= rejects_anything;
        }
        if has_filter {
            RegExpData::set_internal_flags(
                re_data.arrow().arrow().arrow(),
                RegExpData::internal_flags(re_data.arrow().arrow().arrow()) | RegExpData::HAS_QUICK_CHECK,
            );
        }
    }
}

/// Returns true iff every character in |ranges| (canonical) is in
/// |special_class|, a [from, to+1) pair table terminated by RANGE_END_MARKER
/// (e.g. WORD_RANGES).  Each range must fit inside a single table entry.
pub unsafe fn ranges_subset_of_special_class(
    ranges: *const ZoneList<CharacterRange>,
    mut special_class: *const i32,
    mut length: i32,
) -> bool {
    length = length.wrapping_sub(1); // Remove final marker.
    let bound = RangesSubsetOfSpecialClassClosure { special_class: &raw mut special_class };
    // |ci| walks the table entries in lockstep with |ranges| (both canonical);
    // it never rewinds because a later range starts no earlier than the current.
    let mut ci: i32 = 0;
    for i in 0..ZoneList::<CharacterRange>::length(ranges) {
        let range = *ZoneList::<CharacterRange>::at(ranges, i);
        while ci < length && RangesSubsetOfSpecialClassClosure::call(&raw const bound, ci + 1) <= range.from() {
            ci = ci.wrapping_add(2);
        }
        if ci >= length
            || range.from() < RangesSubsetOfSpecialClassClosure::call(&raw const bound, ci)
            || range.to() >= RangesSubsetOfSpecialClassClosure::call(&raw const bound, ci + 1)
        {
            return false;
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangesSubsetOfSpecialClassClosure {
    pub special_class: *mut *const i32,
}

impl RangesSubsetOfSpecialClassClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> u32 { *(*(*this).special_class).offset(i as isize) as u32 }
}

/// Facts about a fixed-length loop's body alternative, computed by
/// analyze_atomic_loop_body in one walk of the body chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoopBodyAnalysis {
    /// The body is a fixed-length SeqNode chain returning to the loop, i.e. the
    /// shape the emission gate fixed_length_loop_length_for_alternative accepts (both
    /// test the per-node fixed_length_loop_length). This analysis only narrows a loop
    /// the gate already took, so if the two ever disagreed we would just forgo the
    /// narrowing, never miscompile.
    /// TODO(jgruber): Fold the two walks together so the shape is decided once.
    pub fixed_length_eligible: bool,
    /// |body_set| overapproximates the characters the body can consume.  False
    /// when the set is not statically known: non-text nodes in the chain, or
    /// atoms under ignore-case (their case equivalents are only materialized
    /// at emission time; class ranges get theirs during analysis).
    pub set_known: bool,
}

impl AtomicLoopBodyAnalysis {
    #[inline]
    pub unsafe fn new() -> Self { Self { fixed_length_eligible: false, set_known: true } }
}

/// Appends the characters |elm| matches to |out| (e.g. the atom "ab" appends
/// [a, a] and [b, b]; the class [0-9] appends [0, 9]).  Returns false when the
/// match set is not statically known: class ranges have case equivalents
/// materialized before emission, but atoms only get theirs at emission time,
/// so atoms are rejected under ignore-case.
/// TODO(jgruber): Add the atom case closure instead of giving up; in
/// non-unicode mode this is just add_case_equivalents.
pub unsafe fn append_text_element_match_set(
    elm: *mut TextElement,
    node_zone: *mut Zone,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
    out: *mut ZoneList<CharacterRange>,
) -> bool {
    if matches!((*elm).text_type(), TextType::CLASS_RANGES) {
        append_class_ranges_match_set((*elm).class_ranges(), node_zone, zone, out);
        return true;
    }
    if is_ignore_case(flags) {
        return false;
    }
    let data = Atom::data((*elm).atom());
    let mut j: i32 = 0;
    while j < data.length() {
        ZoneList::<CharacterRange>::add(out, &CharacterRange::singleton(*data.index(j as usize) as u32), zone);
        j += 1;
    }
    true
}

/// Walks the loop body chain, collecting into |body_set| the characters it can
/// consume (see AtomicLoopBodyAnalysis).  This is exactly the set a drain retry
/// position can hold, since every such position was consumed by a body
/// iteration.
pub unsafe fn analyze_atomic_loop_body(
    alt: *mut GuardedAlternative,
    loop_: *mut Node,
    zone: *mut Zone,
    body_set: *mut ZoneList<CharacterRange>,
) -> AtomicLoopBodyAnalysis {
    let mut result = AtomicLoopBodyAnalysis::new();
    let mut node = (*alt).node();
    let mut depth: i32 = 0;
    while depth <= Compiler::MAX_RECURSION {
        if node == loop_ {
            result.fixed_length_eligible = true;
            return result;
        }
        if ((**(node as *const *const NodeVtable)).fixed_length_loop_length)(node)
            == Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS
        {
            return result;
        }
        let seq: *mut SeqNode = ((**(node as *const *const NodeVtable)).as_seq_node)(node);
        if seq.is_null() {
            return result;
        }
        let text: *mut TextNode = ((**(node as *const *const NodeVtable)).as_text_node)(node);
        if text.is_null() || TextNode::read_backward(text) {
            result.set_known = false;
        } else {
            let elms = TextNode::elements(text);
            let mut i: i32 = 0;
            while i < ZoneList::<TextElement>::length(elms) {
                if !append_text_element_match_set(
                    ZoneList::<TextElement>::at(elms, i),
                    Node::zone(text as *const Node),
                    Node::flags(text as *const Node),
                    zone,
                    body_set,
                ) {
                    result.set_known = false;
                }
                i += 1;
            }
        }
        node = SeqNode::on_success(seq);
        depth += 1;
    }
    result
}

/// Node-visit cap for continuation_always_succeeds (see its |budget| comment).
pub const CONTINUATION_ALWAYS_SUCCEEDS_BUDGET: i32 = 1000;

/// Whether |node| has a guaranteed-success path: it reaches EndNode(ACCEPT)
/// consuming zero input and failing no assertion, so at any position it cannot
/// fail.  Then the loop's drain is dead code (see AtomicLoopKind::kTotal).
///
/// |budget| bounds the total node visits: on a false result the walk explores
/// every path, and a re-convergent nullable subtree (/(?:a?|b?)(?:a?|b?).../)
/// is exponential in the number of forks, so it is capped and returns the
/// conservative false when spent.  Real always-succeeds continuations are short
/// nullable chains far under the cap.
pub unsafe fn continuation_always_succeeds(node: *mut Node, depth: i32, budget: *mut i32) -> bool {
    if depth > Compiler::MAX_RECURSION || node.is_null() {
        return false;
    }
    *budget = (*budget).wrapping_sub(1);
    if *budget < 0 {
        return false;
    }
    let action: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
    if !action.is_null() {
        match ActionNode::action_type(action) {
            // These actions emit no failure branch of their own: ActionNode::Emit
            // defers them to the trace or emits a pure state write (register, flag,
            // position restore, or the no-op eats-at-least hint) and then
            // unconditionally emits on_success, so the path's outcome is whatever
            // follows.
            // - POSITIVE_SUBMATCH_SUCCESS commits a matched positive lookahead (a
            //   zero-width position/stackpointer restore); its only backtrack is the
            //   register-clear cleanup, reached solely via on_success's own backtrack
            //   (DCHECK(trace->backtrack() == nullptr) in its Emit).
            // - BEGIN_POSITIVE_SUBMATCH starts a positive lookahead whose on_success
            //   is its body.  The lookahead succeeds iff the body does; recursing
            //   walks the body and reports success only for a body that reaches
            //   ACCEPT infallibly (e.g. the nullable /a*/ of /\w+(?=a*)/), so a body
            //   that can fail (/\w+(?=a)/) correctly returns false.
            ActionType::STORE_POSITION
            | ActionType::CLEAR_CAPTURES
            | ActionType::SET_REGISTER_FOR_LOOP
            | ActionType::INCREMENT_REGISTER
            | ActionType::EATS_AT_LEAST
            | ActionType::RESTORE_POSITION
            | ActionType::POSITIVE_SUBMATCH_SUCCESS
            | ActionType::BEGIN_POSITIVE_SUBMATCH => {
                return continuation_always_succeeds(SeqNode::on_success(action as *const SeqNode), depth + 1, budget);
            }
            // EMPTY_MATCH_CHECK emits a conditional backtrack, so the path can fail.
            // A negative lookaround fails whenever its inner match succeeds, which no
            // walk of a single always-succeeding path can rule out.
            ActionType::EMPTY_MATCH_CHECK | ActionType::BEGIN_NEGATIVE_SUBMATCH => return false,
        }
    }
    let end: *mut EndNode = ((**(node as *const *const NodeVtable)).as_end_node)(node);
    if !end.is_null() {
        return matches!(EndNode::action(end), EndNodeAction::ACCEPT);
    }
    // A LoopChoiceNode is a ChoiceNode too: a `*` / `{0,n}` loop reaches ACCEPT
    // through its unguarded exit (continue) alternative, while a `+` / `{m,}`
    // loop's exit carries a GEQ-min guard and is skipped below, leaving only its
    // consuming body -- correctly not nullable.
    let choice: *mut ChoiceNode = ((**(node as *const *const NodeVtable)).as_choice_node)(node);
    if !choice.is_null() {
        // A negative lookaround is not a plain disjunction (its first alternative
        // must fail); do not treat it as one.
        if !((**(choice as *const *const NodeVtable)).as_negative_lookaround_choice_node)(choice as *mut Node).is_null()
        {
            return false;
        }
        // The disjunction succeeds if any unguarded alternative does: a
        // lower-priority epsilon-accept alternative is still reached as a last
        // resort by the continuation's own backtracking.  Guarded alternatives
        // (e.g. a loop's GEQ-min exit guard) may be blocked, so they are skipped.
        let range = ChoiceNode::alternatives(choice);
        for alt in rt::each(ZoneList::<GuardedAlternative>::begin(range), ZoneList::<GuardedAlternative>::end(range)) {
            if !(*alt).guards().is_null() && ZoneList::<*mut Guard>::length((*alt).guards()) != 0 {
                continue;
            }
            if continuation_always_succeeds((*alt).node(), depth + 1, budget) {
                return true;
            }
        }
        return false;
    }
    // A TextNode consumes; anything else is not provably infallible.
    false
}

/// Facts about a fixed-length loop's continuation alternative, computed by
/// analyze_atomic_loop_continuation in one walk of the continuation chain.
///
/// TODO(jgruber): at_end_accept, always_succeeds, starts_with_boundary and
/// first_set are all functions of the same subtree; a single recursive walk
/// co-computing nullable(C) and a fork-descending FIRST(C) would subsume them
/// and strengthen Disjoint, but it changes landed kDisjoint/kBoundary behavior
/// so it belongs in its own fuzzer-gated refactor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicLoopContinuationAnalysis {
    /// The chain is AssertionNode(AT_END), zero or more position-insensitive
    /// ActionNodes, EndNode(ACCEPT).  Such a continuation fails at every
    /// retreat position (all strictly before the end).  AT_END is the only
    /// retreat-insensitive assertion kind: AT_START becomes true at position
    /// 0, AT_BOUNDARY / AT_NON_BOUNDARY / AFTER_NEWLINE depend on the
    /// surrounding characters.  A bare ACCEPT with no leading AT_END is the
    /// stronger always_succeeds case below, not this one.
    pub at_end_accept: bool,
    /// The continuation cannot fail at the greedy extent (see
    /// continuation_always_succeeds, AtomicLoopKind::Total).
    pub always_succeeds: bool,
    /// The chain starts with a \b assertion.  Over a word-character body,
    /// every *interior* retreat position sits between two body characters
    /// where \b is false, so interior retries fail at the assertion.  The
    /// entry position is not covered (the character preceding the loop is
    /// unknown), hence DrainMode::RetryAtEntry rather than kOmit.  \B is the
    /// opposite -- true between two word characters -- so it stays
    /// retreat-sensitive.
    pub starts_with_boundary: bool,
    /// |first_set| holds FIRST(C): the characters the continuation can accept
    /// as its first input character.  Soundness requires a superset of what
    /// the first character check accepts, so anything whose match set is not
    /// statically known leaves this false rather than underapproximating.
    /// The walk to the first character skips capture bookkeeping (dead on a
    /// failing retry) and assertions (zero-width: a failing assertion fails
    /// the retry, a passing one leads to the first character check).
    pub first_set_known: bool,
}

impl AtomicLoopContinuationAnalysis {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { at_end_accept: false, always_succeeds: false, starts_with_boundary: false, first_set_known: false }
    }
}

pub unsafe fn analyze_atomic_loop_continuation(
    alt: *mut GuardedAlternative,
    zone: *mut Zone,
    first_set: *mut ZoneList<CharacterRange>,
) -> AtomicLoopContinuationAnalysis {
    let mut result = AtomicLoopContinuationAnalysis::new();
    if !(*alt).guards().is_null() && ZoneList::<*mut Guard>::length((*alt).guards()) != 0 {
        return result;
    }
    let mut node = (*alt).node();
    // The always-succeeds fact needs a branch-descending walk (a disjunction
    // succeeds if any alternative does), unlike the single-spine facts below.
    let mut budget = CONTINUATION_ALWAYS_SUCCEEDS_BUDGET;
    result.always_succeeds = continuation_always_succeeds(node, 0, &raw mut budget);
    let head: *mut AssertionNode = ((**(node as *const *const NodeVtable)).as_assertion_node)(node);
    if !head.is_null() {
        result.starts_with_boundary =
            matches!(AssertionNode::assertion_type(head), AssertionNodeAssertionType::AT_BOUNDARY);
    }
    // at_end_accept and first_set are computed over a single walk. Each tracks a
    // flag that its own disqualifying nodes clear while the walk continues for
    // the other: at_end_alive holds while the walk could still reach EndNode
    // ACCEPT with only a leading AT_END, first_alive while no node has yet
    // altered what the continuation's first consumed character can be (so once we
    // reach a TextNode its first element still overapproximates
    // FIRST(continuation)). A bare ACCEPT with no leading AT_END is the stronger
    // always_succeeds case above, not this walk.
    let mut at_end_alive = !((**(node as *const *const NodeVtable)).as_assertion_node)(node).is_null()
        && matches!(
            AssertionNode::assertion_type(((**(node as *const *const NodeVtable)).as_assertion_node)(node)),
            AssertionNodeAssertionType::AT_END
        );
    let mut first_alive = true;
    let mut depth: i32 = 0;
    while depth <= Compiler::MAX_RECURSION {
        'next: {
            let assertion: *mut AssertionNode = ((**(node as *const *const NodeVtable)).as_assertion_node)(node);
            if !assertion.is_null() {
                if depth > 0 {
                    at_end_alive = false; // Only a leading AT_END.
                }
                node = SeqNode::on_success(assertion as *const SeqNode);
                break 'next;
            }
            let action: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
            if !action.is_null() {
                match ActionNode::action_type(action) {
                    ActionType::STORE_POSITION | ActionType::CLEAR_CAPTURES => {}
                    // Position-insensitive for the at-end walk, but carrying
                    // cross-attempt state (counted-loop registers) or changing what
                    // characters match, so the FIRST walk stops.
                    ActionType::SET_REGISTER_FOR_LOOP | ActionType::INCREMENT_REGISTER => {
                        first_alive = false;
                    }
                    // RESTORE_POSITION rewrites the position; submatch actions consume
                    // input; EMPTY_MATCH_CHECK reads a saved position that retreats
                    // invalidate; EATS_AT_LEAST is conservatively excluded.
                    ActionType::RESTORE_POSITION
                    | ActionType::BEGIN_POSITIVE_SUBMATCH
                    | ActionType::BEGIN_NEGATIVE_SUBMATCH
                    | ActionType::POSITIVE_SUBMATCH_SUCCESS
                    | ActionType::EMPTY_MATCH_CHECK
                    | ActionType::EATS_AT_LEAST => return result,
                }
                node = SeqNode::on_success(action as *const SeqNode);
                break 'next;
            }
            let end: *mut EndNode = ((**(node as *const *const NodeVtable)).as_end_node)(node);
            if !end.is_null() {
                result.at_end_accept = at_end_alive && matches!(EndNode::action(end), EndNodeAction::ACCEPT);
                return result;
            }
            // A text (or other) node: the at-end walk requires ACCEPT here; the
            // FIRST walk takes the first element's match set of a forward TextNode.
            if first_alive {
                let text: *mut TextNode = ((**(node as *const *const NodeVtable)).as_text_node)(node);
                if !text.is_null() && !TextNode::read_backward(text) {
                    // Note only the atom's first character enters FIRST (the check under
                    // analysis is the first character check), so the full-element helper
                    // does not apply to atoms here.
                    let elm = ZoneList::<TextElement>::at(TextNode::elements(text), 0);
                    if matches!((*elm).text_type(), TextType::CLASS_RANGES) {
                        append_class_ranges_match_set(
                            (*elm).class_ranges(),
                            Node::zone(text as *const Node),
                            zone,
                            first_set,
                        );
                        result.first_set_known = true;
                    } else if !is_ignore_case(Node::flags(text as *const Node)) {
                        ZoneList::<CharacterRange>::add(
                            first_set,
                            &CharacterRange::singleton(*Atom::data((*elm).atom()).at(0) as u32),
                            zone,
                        );
                        result.first_set_known = true;
                    }
                }
            }
            return result;
        }
        depth += 1;
    }
    result
}

/// Classifies |loop| as an atomic loop: alt 0 a fixed-length greedy body
/// chain back to |loop|, alt 1 a continuation that provably cannot benefit
/// from retreating (per kind; see AtomicLoopKind).
pub unsafe fn classify_atomic_loop(loop_: *mut LoopChoiceNode) -> AtomicLoopKind {
    if ZoneList::<GuardedAlternative>::length(ChoiceNode::alternatives(loop_ as *mut ChoiceNode)) != 2 {
        return AtomicLoopKind::None;
    }
    let body = ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(loop_ as *mut ChoiceNode), 0);
    let continuation = ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(loop_ as *mut ChoiceNode), 1);
    let zone = Node::zone(loop_ as *const Node);
    let mut body_set = ZoneList::<CharacterRange>::new(4, zone);
    let body_info = analyze_atomic_loop_body(body, loop_ as *mut Node, zone, &raw mut body_set);
    if !body_info.fixed_length_eligible {
        return AtomicLoopKind::None;
    }
    let mut first_set = ZoneList::<CharacterRange>::new(2, zone);
    let cont = analyze_atomic_loop_continuation(continuation, zone, &raw mut first_set);
    // Mutually exclusive: a leading AT_END fails the always-succeeds walk (it
    // stops at the assertion), so only one of these fires.
    if cont.at_end_accept {
        return AtomicLoopKind::AtEnd;
    }
    if cont.always_succeeds {
        return AtomicLoopKind::Total;
    }
    if !body_info.set_known {
        return AtomicLoopKind::None;
    }
    CharacterRange::canonicalize(&raw mut body_set);
    // Disjointness before the boundary rule: where both apply (a \b followed
    // by a disjoint character, e.g. /\w+\b=/), Disjoint is strictly stronger
    // -- no entry retry, and it parks under any grant.  Boundary remains for
    // continuations whose first character set overlaps the body (or is not
    // statically known), where only the assertion itself proves interior
    // retries futile.
    if cont.first_set_known {
        CharacterRange::canonicalize(&raw mut first_set);
        if !CharacterRange::intersects(&raw const body_set, &raw const first_set) {
            return AtomicLoopKind::Disjoint;
        }
    }
    // The word characters as \b sees them (see emit_word_check).  A body that
    // folds outside ASCII (e.g. [k] under /iu matching U+212A, a non-word
    // character to \b) fails the subset check.
    if cont.starts_with_boundary
        && ranges_subset_of_special_class(&raw const body_set, WORD_RANGES.p() as *const i32, WORD_RANGE_COUNT)
    {
        return AtomicLoopKind::Boundary;
    }
    AtomicLoopKind::None
}

impl LoopChoiceNode {
    /// The atomic-loop classification of this node (see AtomicLoopKind).
    pub unsafe fn atomic_loop_kind(this: *mut Self) -> AtomicLoopKind {
        if !(*V8_FLAGS.p()).regexp_atomic_loop.to_bool() {
            return AtomicLoopKind::None;
        }
        if !(*this).atomic_loop_kind_valid {
            (*this).atomic_loop_kind = classify_atomic_loop(this);
            (*this).atomic_loop_kind_valid = true;
        }
        (*this).atomic_loop_kind
    }
}

/// Decides how much of the drain epilogue a fixed-length loop needs (see
/// DrainMode), from the strongest analysis that applies.
///
/// RetryAtEntry and RestoreOnly reach the loop-exit backtrack in the same
/// state a fully-unwound kFull drain would (position restored to the loop entry,
/// entry marker popped), so they need no grant.  kOmit instead leaves the
/// position parked at the greedy extent when the loop backtracks out, which each
/// kind licenses separately at its case below.
///
/// kOmit additionally requires a single-code-unit body.  Parking is only sound
/// when every skipped restart re-consumes the same run and stops exactly at the
/// old greedy extent; a wider body lets a misaligned restart run past the extent
/// and stop on a character the continuation accepts, so the park would skip a
/// start position that matches (/(?:aa)+c/ on "aaaaac" must match "aaaac"@1).
/// The restore modes have no such restriction: they restore the position, so
/// they stay valid at any body width.
pub unsafe fn choose_fixed_length_loop_drain_mode(choice: *mut ChoiceNode, trace: *mut Trace) -> DrainMode {
    let loop_: *mut LoopChoiceNode =
        ((**(choice as *const *const NodeVtable)).as_loop_choice_node)(choice as *mut Node);
    if loop_.is_null() {
        return DrainMode::Full;
    }
    let kind = LoopChoiceNode::atomic_loop_kind(loop_);
    // Parking is unsound for a multi-code-unit body (see above); such loops fall
    // back to their widest reduced mode below.
    let parkable =
        !matches!(kind, AtomicLoopKind::None) && LoopChoiceNode::fixed_length_body_iteration_length(loop_) == 1;
    match kind {
        AtomicLoopKind::None => DrainMode::Full,
        AtomicLoopKind::AtEnd | AtomicLoopKind::Total => {
            // Tail position (continuation ends in ACCEPT): the loop-exit backtrack
            // dispatches through the backtrack stack to frames that all restore or
            // ignore the position, so parking is safe with a null exit target, and
            // under any grant with a non-null one (keeps /x(a+$|a)/ siblings
            // correct).  Otherwise every retry is still futile, so restore-only
            // suffices (as for Disjoint); no need for the char-by-char kFull drain.
            // Total takes the same modes: it is strictly stronger (see
            // AtomicLoopKind), so the drain is dead either way.
            if parkable
                && (Trace::backtrack(trace).is_null() || !matches!(Trace::parked_grant(trace), ParkedGrant::None))
            {
                DrainMode::Omit
            } else {
                DrainMode::RestoreOnly
            }
        }
        AtomicLoopKind::Boundary => {
            // A nonempty uniform prefix proves a word character before the loop
            // entry, making even the entry retry futile; without it, retry at entry.
            if parkable
                && !Trace::backtrack(trace).is_null()
                && matches!(Trace::parked_grant(trace), ParkedGrant::ParkedNonEmptyUniformPrefix)
            {
                DrainMode::Omit
            } else {
                DrainMode::RetryAtEntry
            }
        }
        AtomicLoopKind::Disjoint => {
            // Not necessarily tail position (/(?:[abc]*d)+e/ on "abcdabce": an
            // enclosing quantifier would wrongly match at a park), so parking needs a
            // grant.  With a grant and a single-unit body every skipped restart
            // re-consumes the run and stops at the old extent, where the continuation
            // re-fails. Stores to backreferenced captures revoke the grant in
            // Trace::add_action.
            if parkable
                && !Trace::backtrack(trace).is_null()
                && !matches!(Trace::parked_grant(trace), ParkedGrant::None)
            {
                DrainMode::Omit
            } else {
                DrainMode::RestoreOnly
            }
        }
    }
}

impl LoopChoiceNode {
    pub unsafe fn add_loop_alternative(this: *mut Self, alt: GuardedAlternative) {
        Self::add_alternative(this, alt);
        (*this).loop_node = alt.node();
    }

    pub unsafe fn add_continue_alternative(this: *mut Self, alt: GuardedAlternative) {
        Self::add_alternative(this, alt);
        (*this).continue_node = alt.node();
    }

    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let macro_assembler = Compiler::macro_assembler(compiler);
        if !Trace::special_loop_state(trace).is_null()
            && SpecialLoopState::loop_choice_node(Trace::special_loop_state(trace)) == this as *mut ChoiceNode
        {
            // Back edge of fixed length optimized loop node graph.
            let text_length = ChoiceNode::fixed_length_loop_length_for_alternative(
                this as *mut ChoiceNode,
                ZoneList::<GuardedAlternative>::at((*this).base.alternatives, 0),
            );
            // Update the counter-based backtracking info on the stack.  This is an
            // optimization for fixed length loops (see below).
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
                macro_assembler,
                text_length,
            );
            SpecialLoopState::go_to_loop_top_label(Trace::special_loop_state(trace), macro_assembler);
            return EmitResult::success();
        }
        if !Trace::is_trivial(trace) {
            return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
        }
        ChoiceNode::emit(this as *mut ChoiceNode, compiler, trace)
    }
}

impl ChoiceNode {
    pub unsafe fn calculate_preload_characters(this: *mut Self, compiler: *mut Compiler, eats_at_least: i32) -> i32 {
        let mut preload_characters = eats_at_least.min(4);
        if RegExpMacroAssembler::can_read_unaligned(Compiler::macro_assembler(compiler)) {
            let one_byte = Compiler::one_byte(compiler);
            if one_byte {
                // We can't preload 3 characters because there is no machine instruction
                // to do that.  We can't just load 4 because we could be reading
                // beyond the end of the string, which could cause a memory fault.
                if preload_characters == 3 {
                    preload_characters = 2;
                }
            } else if preload_characters > 2 {
                preload_characters = 2;
            }
        } else if preload_characters > 1 {
            preload_characters = 1;
        }
        preload_characters
    }
}

/// This class is used when generating the alternatives in a choice node.  It
/// records the way the alternative is being code generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativeGeneration {
    pub possible_success: NonAssertingLabel,
    pub expects_preload: bool,
    pub after: NonAssertingLabel,
    pub quick_check_details: QuickCheckDetails,
}

impl AlternativeGeneration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NonAssertingLabel::destroy(&raw mut (*this).after);
        NonAssertingLabel::destroy(&raw mut (*this).possible_success);
    }

    #[inline]
    pub unsafe fn new(compiler: *mut Compiler) -> Self {
        Self {
            possible_success: NonAssertingLabel::new(compiler),
            expects_preload: false,
            after: NonAssertingLabel::new(compiler),
            quick_check_details: QuickCheckDetails::new(),
        }
    }
}

/// Creates a list of AlternativeGenerations.  If the list has a reasonable
/// size then it is on the stack, otherwise the excess is on the heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativeGenerationList {
    pub alt_gens: ZoneList<*mut AlternativeGeneration>,
}

impl AlternativeGenerationList {
    #[inline]
    pub unsafe fn new(count: i32, compiler: *mut Compiler) -> Self {
        let mut this = Self { alt_gens: ZoneList::<*mut AlternativeGeneration>::new(count, Compiler::zone(compiler)) };
        let zone = Compiler::zone(compiler);
        for _ in 0..count {
            ZoneList::<*mut AlternativeGeneration>::add_2(
                &raw mut this.alt_gens,
                Zone::make::<AlternativeGeneration>(zone, AlternativeGeneration::new(compiler)),
                zone,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut AlternativeGeneration>::length(&raw const (*this).alt_gens) {
            AlternativeGeneration::destroy(*ZoneList::<*mut AlternativeGeneration>::index(
                &raw const (*this).alt_gens,
                i,
            ));
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, i: i32) -> *mut AlternativeGeneration {
        *ZoneList::<*mut AlternativeGeneration>::index(&raw const (*this).alt_gens, i)
    }
}

impl rt::Destroy for AlternativeGenerationList {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlternativeGenerationList) { AlternativeGenerationList::destroy(this) }
}

impl BoyerMoorePositionInfo {
    pub unsafe fn set(this: *mut Self, character: i32) {
        Self::set_interval(this, &Interval::with_from(character, character));
    }
}

pub unsafe fn add_range(
    containment: ContainedInLattice,
    ranges: *const i32,
    ranges_length: i32,
    new_range: Interval,
) -> ContainedInLattice {
    if matches!(containment, ContainedInLattice::LatticeUnknown) {
        return containment;
    }
    let mut inside = false;
    let mut last: i32 = 0;
    let mut i: i32 = 0;
    while i < ranges_length {
        'next: {
            // Consider the range from last to ranges[i].
            // We haven't got to the new range yet.
            if *ranges.offset(i as isize) <= new_range.from() {
                break 'next;
            }
            // New range is wholly inside last-ranges[i].  Note that new_range.to() is
            // inclusive, but the values in ranges are not.
            if last <= new_range.from() && new_range.to() < *ranges.offset(i as isize) {
                return combine(
                    containment,
                    if inside { ContainedInLattice::LatticeIn } else { ContainedInLattice::LatticeOut },
                );
            }
            return ContainedInLattice::LatticeUnknown;
        }
        inside = !inside;
        last = *ranges.offset(i as isize);
        i += 1;
    }
    containment
}

pub unsafe fn bitset_first_set_bit(bitset: Bitset128) -> i32 {
    const { assert!(BoyerMoorePositionInfo::MAP_SIZE == 2 * INT64_SIZE * BITS_PER_BYTE) };
    // Slight fiddling is needed here, since the bitset is of length 128 while
    // count_trailing_zeros requires an integral type and std::bitset can only
    // convert to unsigned long long. So we handle the most- and least-significant
    // bits separately.

    let masked_bitset = bitand::<128, __bitset<2, 128>, *const Bitset128>(bitset, BITSET_FIRST_SET_BIT_MASK.p());
    const { assert!(INT64_SIZE as usize >= size_of::<u64>()) };
    let lsb = Bitset128::to_ullong(&raw const masked_bitset) as usize;
    if lsb != 0 {
        return count_trailing_zeros(lsb) as i32;
    }
    let masked_bitset = bitset.shr(64);
    let msb = Bitset128::to_ullong(&raw const masked_bitset) as usize;
    if msb != 0 {
        return 64u32.wrapping_add(count_trailing_zeros(msb)) as i32;
    }
    -1
}

pub static BITSET_FIRST_SET_BIT_MASK: rt::Const<Bitset128> =
    rt::Const::new(Bitset128 { base: __bitset::<2, 128> { __first: [usize::MAX, 0] } });

impl BoyerMoorePositionInfo {
    pub unsafe fn set_interval(this: *mut Self, interval: *const Interval) {
        (*this).w = add_range((*this).w, WORD_RANGES.p() as *const i32, WORD_RANGE_COUNT, *interval);
        if (*interval).size() >= Self::MAP_SIZE {
            (*this).map_count = Self::MAP_SIZE;
            Bitset128::set(&raw mut (*this).map);
            return;
        }
        let mut i = (*interval).from();
        while i <= (*interval).to() {
            let mod_character = i & Self::MASK;
            if !Bitset128::index_mut(&raw mut (*this).map, mod_character as usize).to_bool() {
                (*this).map_count = (*this).map_count.wrapping_add(1);
                Bitset128::set_with_pos(&raw mut (*this).map, mod_character as usize, true);
            }
            if (*this).map_count == Self::MAP_SIZE {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn set_all(this: *mut Self) {
        (*this).w = ContainedInLattice::LatticeUnknown;
        if (*this).map_count != Self::MAP_SIZE {
            (*this).map_count = Self::MAP_SIZE;
            Bitset128::set(&raw mut (*this).map);
        }
    }
}

impl BoyerMooreLookahead {
    pub unsafe fn construct(this: *mut Self, length: i32, compiler: *mut Compiler, zone: *mut Zone) {
        (*this).length = length;
        (*this).compiler = compiler;
        (*this).max_char = max_code_unit(Compiler::one_byte(compiler)) as i32;
        (*this).caches_node_info = true;
        (*this).bitmaps = Zone::make::<ZoneList<*mut BoyerMoorePositionInfo>>(
            zone,
            ZoneList::<*mut BoyerMoorePositionInfo>::new(length, zone),
        );
        for _ in 0..length {
            ZoneList::<*mut BoyerMoorePositionInfo>::add_2(
                (*this).bitmaps,
                Zone::make::<BoyerMoorePositionInfo>(zone, BoyerMoorePositionInfo::new()),
                zone,
            );
        }
    }

    /// Find the longest range of lookahead that has the fewest number of different
    /// characters that can occur at a given position.  Since we are optimizing two
    /// different parameters at once this is a tradeoff.
    pub unsafe fn find_worthwhile_interval(this: *mut Self, from: *mut i32, to: *mut i32) -> bool {
        let mut biggest_points: i32 = 0;
        // If more than 32 characters out of 128 can occur it is unlikely that we can
        // be lucky enough to step forwards much of the time.
        let max_max: i32 = 32;
        let mut max_number_of_chars: i32 = 4;
        while max_number_of_chars < max_max {
            biggest_points = Self::find_best_interval(this, max_number_of_chars, biggest_points, from, to);
            max_number_of_chars = max_number_of_chars.wrapping_mul(2);
        }
        if biggest_points == 0 {
            return false;
        }
        true
    }

    /// Find the highest-points range between 0 and length where the character
    /// information is not too vague.  'Too vague' means that there are more than
    /// max_number_of_chars that can occur at this position.  Calculates the number
    /// of points as the product of width-of-the-range and
    /// probability-of-finding-one-of-the-characters, where the probability is
    /// calculated using the frequency distribution of the sample subject string.
    pub unsafe fn find_best_interval(
        this: *mut Self,
        max_number_of_chars: i32,
        old_biggest_points: i32,
        from: *mut i32,
        to: *mut i32,
    ) -> i32 {
        let mut biggest_points = old_biggest_points;
        let mut i: i32 = 0;
        while i < (*this).length {
            while i < (*this).length && Self::count(this, i) > max_number_of_chars {
                i += 1;
            }
            if i == (*this).length {
                break;
            }
            let remembered_from = i;
            let mut union_bitset = Bitset128::new();
            while i < (*this).length && Self::count(this, i) <= max_number_of_chars {
                Bitset128::bitor_assign(
                    &raw mut union_bitset,
                    &BoyerMoorePositionInfo::raw_bitset(*ZoneList::<*mut BoyerMoorePositionInfo>::at(
                        (*this).bitmaps,
                        i,
                    )),
                );
                i += 1;
            }
            let mut frequency: i32 = 0;
            // Iterate only over set bits.
            let mut j: i32 = 0;
            while {
                j = bitset_first_set_bit(union_bitset);
                j
            } != -1
            {
                // Add 1 to the frequency to give a small per-character boost for
                // the cases where our sampling is not good enough and many
                // characters have a frequency of zero.  This means the frequency
                // can theoretically be up to 2*kSize though we treat it mostly as
                // a fraction of kSize.
                frequency = frequency.wrapping_add(
                    FrequencyCollator::frequency(Compiler::frequency_collator((*this).compiler), j).wrapping_add(1),
                );
                Bitset128::reset(&raw mut union_bitset, j as usize);
            }
            // We use the probability of skipping times the distance we are skipping to
            // judge the effectiveness of this.  Actually we have a cut-off:  By
            // dividing by 2 we switch off the skipping if the probability of skipping
            // is less than 50%.  This is because the multibyte mask-and-compare
            // skipping in quickcheck is more likely to do well on this case.
            let in_quickcheck_range = i.wrapping_sub(remembered_from) < 4
                || if Compiler::one_byte((*this).compiler) { remembered_from <= 4 } else { remembered_from <= 2 };
            // Called 'probability' but it is only a rough estimate and can actually
            // be outside the 0-kSize range.
            let probability: i32 =
                (if in_quickcheck_range { FIND_BEST_INTERVAL_SIZE / 2 } else { FIND_BEST_INTERVAL_SIZE })
                    .wrapping_sub(frequency);
            let points = i.wrapping_sub(remembered_from).wrapping_mul(probability);
            if points > biggest_points {
                *from = remembered_from;
                *to = i.wrapping_sub(1);
                biggest_points = points;
            }
        }
        biggest_points
    }
}

pub const FIND_BEST_INTERVAL_SIZE: i32 = RegExpMacroAssembler::TABLE_SIZE;

impl BoyerMooreLookahead {
    /// Fills |boolean_skip_table| (one byte per character, indexed mod TABLE_SIZE)
    /// with 1 for every character in the lookahead maps [min_lookahead,
    /// max_lookahead] and 0 elsewhere, and optionally the SIMD |nibble_table|.
    /// Returns the resulting skip stride. With a single map (min == max) this is
    /// just that position's membership table.
    /// Take all the characters that will not prevent a successful match if they
    /// occur in the subject string in the range between min_lookahead and
    /// max_lookahead (inclusive) measured from the current position.  If the
    /// character at max_lookahead offset is not one of these characters, then we
    /// can safely skip forwards by the number of characters in the range.
    /// For example for the pattern /..abcd.../ our range will be 2-5 inclusive
    /// (four characters) and the characters [abcd] will be in the allow-
    /// match set.  If we find a 'z' at offset 5 we know we can't match at the
    /// current position or at the next three, so we can skip forwards 4 positions.
    ///
    /// nibble_table is only used for SIMD variants and encodes the same information
    /// as boolean_skip_table but in only 128 bits. It contains 16 bytes where the
    /// index into the table represent low nibbles of a character, and the stored
    /// byte is a bitset representing matching high nibbles. E.g. to store the
    /// character 'b' (0x62) in the nibble table, we set the 6th bit in row 2.  We
    /// use it for the case where the range is only one character wide, eg the
    /// regexp /..[a-d]../.  In this case finding a letter in the e-z range means
    /// we can move forward one but we compensate for this by processing 16
    /// characters at a time.
    pub unsafe fn get_skip_table(
        this: *mut Self,
        min_lookahead: i32,
        max_lookahead: i32,
        boolean_skip_table: DirectHandle<ByteArray>,
        nibble_table: DirectHandle<ByteArray>,
    ) -> i32 {
        let skip_array_entry: i32 = 0;
        let dont_skip_array_entry: i32 = 1;
        rt::memset(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                boolean_skip_table.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut rt::c_void,
            skip_array_entry,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                boolean_skip_table.arrow().arrow().arrow() as *const FixedArrayBase,
            )) as usize,
        );
        let fill_nibble_table = !nibble_table.is_null();
        if fill_nibble_table {
            rt::memset(
                <PrimitiveArrayBase<ByteArray, u8>>::begin(
                    nibble_table.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
                ) as *mut rt::c_void,
                0i32,
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    nibble_table.arrow().arrow().arrow() as *const FixedArrayBase,
                )) as usize,
            );
        }
        let mut i = max_lookahead;
        while i >= min_lookahead {
            let mut bitset =
                BoyerMoorePositionInfo::raw_bitset(*ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, i));
            // Iterate only over set bits.
            let mut j: i32 = 0;
            while {
                j = bitset_first_set_bit(bitset);
                j
            } != -1
            {
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    boolean_skip_table.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    j,
                    dont_skip_array_entry as u8,
                );
                if fill_nibble_table {
                    let lo_nibble = j & 0x0f;
                    let hi_nibble = (j >> 4) & 7;
                    let mut row = <PrimitiveArrayBase<ByteArray, u8>>::get(
                        nibble_table.arrow().arrow().arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                        lo_nibble,
                    ) as i32;
                    row |= 1 << hi_nibble;
                    <PrimitiveArrayBase<ByteArray, u8>>::set(
                        nibble_table.arrow().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                        lo_nibble,
                        row as u8,
                    );
                }
                Bitset128::reset(&raw mut bitset, j as usize);
            }
            i = i.wrapping_sub(1);
        }
        let skip = max_lookahead.wrapping_add(1).wrapping_sub(min_lookahead);
        skip
    }

    /// Emits a Boyer-Moore skip-scan prelude for the unanchored search, if
    /// profitable. Returns true iff code that owns the search was emitted: either
    /// a skip-scan, or an unconditional Fail() when some lookahead position can
    /// never match. In both cases the caller must not emit a competing scan over
    /// the same loop. Returns false iff nothing was emitted (PC unchanged) and the
    /// caller should fall back to another strategy.
    /// See comment above on the implementation of get_skip_table.
    pub unsafe fn emit_skip_instructions(this: *mut Self, masm: *mut RegExpMacroAssembler) -> bool {
        let size = RegExpMacroAssembler::TABLE_SIZE;
        let mut min_lookahead: i32 = 0;
        let mut max_lookahead: i32 = 0;
        if !Self::find_worthwhile_interval(this, &raw mut min_lookahead, &raw mut max_lookahead) {
            return false;
        }
        // Check if we only have a single non-empty position info, and that info
        // contains only one or two characters.
        let mut found_single_position = false;
        let no_char: u32 = 0xffffffff;
        let mut char_one = no_char;
        let mut char_two = no_char;
        let mut i = min_lookahead;
        while i <= max_lookahead {
            let map = *ZoneList::<*mut BoyerMoorePositionInfo>::at((*this).bitmaps, i);
            if BoyerMoorePositionInfo::map_count(map) == 0 {
                // No character can match at this position, but another alternative or
                // search position may still match.
                ((**(masm as *const *const RegExpMacroAssemblerVtable)).backtrack)(masm);
                return true;
            }
            if found_single_position || BoyerMoorePositionInfo::map_count(map) > 2 {
                // We found a second position or there were more than two characters that
                // matched at this position.
                found_single_position = false;
                break;
            }
            let mut bitset = BoyerMoorePositionInfo::raw_bitset(map);
            char_one = bitset_first_set_bit(bitset) as u32;
            if BoyerMoorePositionInfo::map_count(map) == 2 {
                Bitset128::reset(&raw mut bitset, char_one as usize);
                char_two = bitset_first_set_bit(bitset) as u32;
            } else {
                char_two = char_one; // Everything below here works for identical chars.
            }
            if count_population_u32(char_one ^ char_two) > 1 {
                // For case independent matches we often find two characters that differ
                // only at one bit positions, but in this case they differed more.  We
                // don't have a great bytecode for two characters that are too different.
                break;
            }
            found_single_position = true;
            i = i.wrapping_add(1);
        }
        if found_single_position && max_lookahead < 3 {
            // The mask-compare can probably handle this better.
            return false;
        }
        // TODO(pthier): Remove condition once all architectures that support SIMD for
        // skip_until_bit_in_table also support skip_until_char_and (RISCV missing).
        let use_char_and_simd =
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and_use_simd)(masm, 1)
                || !((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(masm, 1);
        if found_single_position && use_char_and_simd {
            let mut cont = Label::new();
            let mut mask = RegExpMacroAssembler::TABLE_MASK as u16;
            mask &= !(char_one ^ char_two) as u16; // Mask out the bit where they differ.
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and)(
                masm,
                max_lookahead,
                1,
                char_one & mask as u32,
                mask as u32,
                Self::length(this).wrapping_sub(1),
                &raw mut cont,
                &raw mut cont,
            );
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
            return true;
        }
        let factory = Isolate::factory(RegExpMacroAssembler::isolate(masm));
        let boolean_skip_table = FactoryBase::<Factory>::new_byte_array(
            factory as *mut FactoryBase<Factory>,
            size as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        let mut nibble_table = Handle::<ByteArray>::new();
        let skip_distance = max_lookahead.wrapping_add(1).wrapping_sub(min_lookahead);
        if ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(
            masm,
            skip_distance,
        ) {
            // The current implementation is tailored specifically for 128-bit tables.
            nibble_table = FactoryBase::<Factory>::new_byte_array(
                factory as *mut FactoryBase<Factory>,
                (size / BITS_PER_BYTE) as u32,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            );
        }
        Self::get_skip_table(
            this,
            min_lookahead,
            max_lookahead,
            DirectHandle::<ByteArray>::from_handle(boolean_skip_table),
            DirectHandle::<ByteArray>::from_handle(nibble_table),
        );
        let mut cont = Label::new();
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table)(
            masm,
            max_lookahead,
            rt::same_bytes(boolean_skip_table),
            rt::same_bytes(nibble_table),
            skip_distance,
            Self::length(this).wrapping_sub(1),
            &raw mut cont,
            &raw mut cont,
        );
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
        true
    }

    /// Exposes the BitInTable skip-scan inputs without emitting: picks the most
    /// discriminating lookahead interval and builds the boolean (and SIMD nibble)
    /// table for it. *offset is the lookahead position to test (the skip_until*
    /// cp_offset); *advance_by is the per-iteration stride. Returns false if no
    /// worthwhile interval exists. Used by ChoiceNode::emit_one_of_masked3_search to
    /// build the leading scan of a fused skip_until_one_of_masked3.
    pub unsafe fn build_skip_table(
        this: *mut Self,
        masm: *mut RegExpMacroAssembler,
        offset: *mut i32,
        advance_by: *mut i32,
        table: *mut Handle<ByteArray>,
        nibble_table: *mut Handle<ByteArray>,
    ) -> bool {
        let size = RegExpMacroAssembler::TABLE_SIZE;
        let bits_per_byte: i32 = 8;
        let mut min_lookahead: i32 = 0;
        let mut max_lookahead: i32 = 0;
        if !Self::find_worthwhile_interval(this, &raw mut min_lookahead, &raw mut max_lookahead) {
            return false;
        }
        let factory = Isolate::factory(RegExpMacroAssembler::isolate(masm));
        let boolean_skip_table = FactoryBase::<Factory>::new_byte_array(
            factory as *mut FactoryBase<Factory>,
            size as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        // Always build the SIMD nibble table: the skip_until_one_of_masked3 lowering that
        // consumes this table embeds it unconditionally, so (unlike the standalone
        // skip_until_bit_in_table path) we cannot gate it on skip_until_bit_in_table_use_simd.
        let nibbles = FactoryBase::<Factory>::new_byte_array(
            factory as *mut FactoryBase<Factory>,
            (size / bits_per_byte) as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
        let skip_distance = max_lookahead.wrapping_add(1).wrapping_sub(min_lookahead);
        Self::get_skip_table(
            this,
            min_lookahead,
            max_lookahead,
            DirectHandle::<ByteArray>::from_handle(boolean_skip_table),
            DirectHandle::<ByteArray>::from_handle(nibbles),
        );
        *offset = max_lookahead;
        *advance_by = skip_distance;
        *table = boolean_skip_table;
        *nibble_table = nibbles;
        true
    }
}

impl SpecialLoopState {
    // Code generation for choice nodes.
    //
    // We generate quick checks that do a mask and compare to eliminate a
    // choice.  If the quick check succeeds then it jumps to the continuation to
    // do slow checks and check subsequent nodes.  If it fails (the common case)
    // it falls through to the next choice.
    //
    // Here is the desired flow graph.  Nodes directly below each other imply
    // fallthrough.  Alternatives 1 and 2 have quick checks.  Alternative
    // 3 doesn't have a quick check so we have to call the slow check.
    // Nodes are marked Qn for quick checks and Sn for slow checks.  The entire
    // regexp continuation is generated directly after the Sn node, up to the
    // next go_to if we decide to reuse some already generated code.  Some
    // nodes expect preload_characters to be preloaded into the current
    // character register.  R nodes do this preloading.  Vertices are marked
    // F for failures and S for success (possible success in the case of quick
    // nodes).  L, V, < and > are used as arrow heads.
    //
    // ----------> R
    //            |
    //            V
    //           Q1 -----> S1
    //            |   S   /
    //           F|      /
    //            |    F/
    //            |    /
    //            |   R
    //            |  /
    //            V L
    //           Q2 -----> S2
    //            |   S   /
    //           F|      /
    //            |    F/
    //            |    /
    //            |   R
    //            |  /
    //            V L
    //           S3
    //            |
    //           F|
    //            |
    //            R
    //            |
    // backtrack   V
    // <----------Q4
    //  \    F    |
    //   \        |S
    //    \   F   V
    //     \-----S4
    //
    // For fixed length loops we push the current position, then generate the code
    // that eats the input specially in emit_fixed_length_loop.  The other choice (the
    // continuation) is generated by the normal code in emit_choices, and steps back
    // in the input to the starting position when it fails to match.  The loop code
    // looks like this (U is the unwind code that steps back in the fixed length
    // loop).
    //
    //             _____
    //            /     \
    //            V     |
    // ----------> S1    |
    //           /|     |
    //          / |S    |
    //        F/  \_____/
    //        /
    //       |<-----
    //       |      \
    //       V       |S
    //       Q2 ---> U----->backtrack
    //       |  F   /
    //      S|     /
    //       V  F /
    //       S2--/

    pub unsafe fn construct(
        this: *mut Self,
        compiler: *mut Compiler,
        not_at_start: bool,
        loop_choice_node: *mut ChoiceNode,
    ) {
        (*this).step_label = NonAssertingLabel::new(compiler);
        (*this).loop_top_label = NonAssertingLabel::new(compiler);
        (*this).loop_choice_node = loop_choice_node;
        (*this).backtrack_trace = Trace::new();
        Trace::set_backtrack(&raw mut (*this).backtrack_trace, &raw mut (*this).step_label as *mut Label);
        if not_at_start {
            Trace::set_at_start(&raw mut (*this).backtrack_trace, TriBool::FALSE_VALUE);
        }
    }

    pub unsafe fn bind_step_label(this: *mut Self, macro_assembler: *mut RegExpMacroAssembler) {
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
            macro_assembler,
            &raw mut (*this).step_label as *mut Label,
        );
    }

    pub unsafe fn bind_loop_top_label(this: *mut Self, macro_assembler: *mut RegExpMacroAssembler) {
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
            macro_assembler,
            &raw mut (*this).loop_top_label as *mut Label,
        );
    }

    pub unsafe fn go_to_loop_top_label(this: *mut Self, macro_assembler: *mut RegExpMacroAssembler) {
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
            macro_assembler,
            &raw mut (*this).loop_top_label as *mut Label,
        );
    }
}

impl ChoiceNode {
    pub unsafe fn assert_guards_mention_registers(this: *mut Self, trace: *mut Trace) {}

    pub unsafe fn set_up_pre_load(
        this: *mut Self,
        compiler: *mut Compiler,
        current_trace: *mut Trace,
        state: *mut PreloadState,
    ) {
        if (*state).eats_at_least == PreloadState::EATS_AT_LEAST_NOT_YET_INITIALIZED {
            // Save some time by looking at most one machine word ahead.
            (*state).eats_at_least =
                Node::eats_at_least(this as *mut Node, matches!(Trace::at_start(current_trace), TriBool::FALSE_VALUE))
                    as i32;
        }
        (*state).preload_characters = Self::calculate_preload_characters(this, compiler, (*state).eats_at_least);
        (*state).preload_is_current = Trace::characters_preloaded(current_trace) == (*state).preload_characters;
        (*state).preload_has_checked_bounds = (*state).preload_is_current;
    }

    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, mut trace: *mut Trace) -> EmitResult {
        let choice_count = ZoneList::<GuardedAlternative>::length((*this).alternatives);
        if choice_count == 1 && (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).guards().is_null() {
            let object = (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).node();
            return ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
        }
        Self::assert_guards_mention_registers(this, trace);
        let limit_result = Node::limit_versions(this as *mut Node, compiler, trace);
        if matches!(limit_result, LimitResult::DONE) {
            return EmitResult::success();
        }
        if matches!(limit_result, LimitResult::FAILED) {
            return EmitResult::error();
        }
        // For loop nodes we already flushed (see LoopChoiceNode::Emit), but for
        // other choice nodes we only flush if we are out of code size budget.
        if Trace::flush_budget(trace) == 0 && Trace::has_any_actions(trace) {
            return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
        }
        let _rc = rt::scoped(RecursionCheck::new(compiler));
        let mut preload = rt::room!(PreloadState);
        PreloadState::init(&raw mut preload);
        // This must be outside the 'if' because the trace we use for what
        // comes after the special_loop is inside it and needs the lifetime.
        rt::object!(special_loop_state = SpecialLoopState::construct(compiler, Self::not_at_start(this), this));
        let text_length = Self::fixed_length_loop_length_for_alternative(
            this,
            ZoneList::<GuardedAlternative>::at((*this).alternatives, 0),
        );
        rt::scoped!(AlternativeGenerationList, alt_gens = AlternativeGenerationList::new(choice_count, compiler));
        // Grant the search-loop body its parked-position grant (see
        // compute_search_body_parked_grant, Trace::parked_grant). Computed once here
        // rather than at each of its two consumers below (inline emission in
        // emit_choices and the out-of-line continuation loop).
        let loop_choice: *mut LoopChoiceNode =
            ((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node);
        let body_parked_grant: ParkedGrant = if !loop_choice.is_null() {
            LoopChoiceNode::compute_search_body_parked_grant(loop_choice, compiler)
        } else {
            ParkedGrant::None
        };
        if choice_count > 1 && text_length != Node::NODE_IS_TOO_COMPLEX_FOR_FIXED_LENGTH_LOOPS {
            // If the continuation is provably retreat-insensitive, the drain
            // epilogue can be reduced or omitted entirely; see DrainMode and
            // choose_fixed_length_loop_drain_mode.  Covers /\s+$/, /\w+\b=/, /[abc]*d/.
            let drain_mode = choose_fixed_length_loop_drain_mode(this, trace);
            // A reduced drain reaches here only on a fresh trace (cp_offset() == 0):
            // the trivial post-flush trace, or Trace::flush's direct granted emission.
            // A pending cp advance would break the marker-equals-entry reasoning the
            // reduced modes rely on (see Trace::flush).
            if !matches!(drain_mode, DrainMode::Full) {
                // Non-kFull only for a LoopChoiceNode, so as_loop_choice_node() is non-null.
            }
            trace = Self::emit_fixed_length_loop(
                this,
                compiler,
                trace,
                &raw mut alt_gens,
                &raw mut preload,
                special_loop_state,
                text_length,
                drain_mode,
                body_parked_grant,
            );
            if trace.is_null() {
                return EmitResult::error();
            }
        } else {
            let mut bm_scan_emitted = false;
            preload.eats_at_least = Self::emit_optimized_unanchored_search(
                this,
                compiler,
                trace,
                special_loop_state,
                &raw mut bm_scan_emitted,
            );
            // Try the skip_until_one_of_masked dispatch and the skip_until* search prelude,
            // both restricted to the implicit `.*?` LoopChoice and only when BM
            // lookahead didn't already emit a competing scan. OneOfMasked is tried
            // first: it emits the op dispatching directly to the per-alt bodies and
            // owns the whole node (mirroring the peephole), so on a match it returns
            // and emit_choices is skipped. The prelude is a straight-line
            // position-finder that falls through to emit_choices.
            if (*V8_FLAGS.p()).regexp_simd_in_rc.to_bool()
                && !bm_scan_emitted
                && !((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node).is_null()
                && Trace::is_trivial(trace)
            {
                let mut wrapper: *mut ActionNode = std::ptr::null_mut::<ActionNode>();
                let body = Self::match_lazy_star_loop_body(this, compiler, &raw mut wrapper);
                if !body.is_null() {
                    let mut result = Self::emit_skip_until_one_of_masked_search(this, compiler, trace, body, wrapper);
                    if result.to_bool() {
                        return_if_error!(*optional::<EmitResult>::deref_mut(&raw mut result));
                        return EmitResult::success();
                    }
                    Self::emit_skip_until_search_prelude(this, compiler, trace, body);
                }
            }
            return_if_error!(Self::emit_choices(
                this,
                compiler,
                &raw mut alt_gens,
                0,
                trace,
                &raw mut preload,
                body_parked_grant
            ));
        }
        // At this point we need to generate slow checks for the alternatives where
        // the quick check was inlined.  We can recognize these because the associated
        // label was bound.
        let new_flush_budget: i32 = rt::div(Trace::flush_budget(trace), choice_count);
        for i in 0..choice_count {
            let alt_gen = AlternativeGenerationList::at(&raw mut alt_gens, i);
            let mut new_trace = Trace::new_copy(trace);
            // If there are actions to be flushed we have to limit how many times
            // they are flushed.  Take the budget of the parent trace and distribute
            // it fairly amongst the children.
            if Trace::has_any_actions(&raw const new_trace) {
                Trace::set_flush_budget(&raw mut new_trace, new_flush_budget);
            }
            let next_expects_preload: bool = if i == choice_count - 1 {
                false
            } else {
                (*AlternativeGenerationList::at(&raw mut alt_gens, i + 1)).expects_preload
            };
            // Only the body (alternative 0) gets the grant; its out-of-line
            // continuation exits to the advance-and-retry alternative, same as its
            // inline emission in emit_choices.
            let parked_grant: ParkedGrant = if i == 0 { body_parked_grant } else { ParkedGrant::None };
            return_if_error!(Self::emit_out_of_line_continuation(
                this,
                compiler,
                &raw mut new_trace,
                *ZoneList::<GuardedAlternative>::at((*this).alternatives, i),
                alt_gen,
                preload.preload_characters,
                next_expects_preload,
                parked_grant
            ));
        }
        EmitResult::success()
    }

    /// Returns nullptr on failure.
    /// TODO(jgruber): Consider wrapping the return value in EmitResult.
    pub unsafe fn emit_fixed_length_loop(
        this: *mut Self,
        compiler: *mut Compiler,
        trace: *mut Trace,
        alt_gens: *mut AlternativeGenerationList,
        preload: *mut PreloadState,
        fixed_length_loop_state: *mut SpecialLoopState,
        text_length: i32,
        drain_mode: DrainMode,
        body_parked_grant: ParkedGrant,
    ) -> *mut Trace {
        let macro_assembler = Compiler::macro_assembler(compiler);
        // Here we have special handling for greedy loops containing only text nodes
        // and other simple nodes.  We call these fixed length loops.  These are
        // handled by pushing the current position on the stack and then incrementing
        // the current position each time around the switch.  On backtrack we
        // decrement the current position and check it against the pushed value.
        // This avoids pushing backtrack information for each iteration of the loop,
        // which could take up a lot of space.
        //
        // Shape (the "loop envelope"); the per-iteration body and the fused consume
        // scan (maybe_emit_fixed_length_consume_scan) plug into the same frame:
        //
        //   push_current_position()             // step-back start marker
        //   loop_top:
        //     <body>                          // one iteration; backtracks to
        //                                     // after_body_match_attempt on failure
        //   after_body_match_attempt:
        //     <continuation>
        //   step_label:
        //     CheckFixedLengthLoop(backtrack) // at the marker? loop-exit backtrack
        //     advance_current_position(-len)    // else step back one iteration ...
        //     go_to(after_body_match_attempt)  // ... and retry the continuation
        //
        // Replacing <body> with a single forward scan leaves this frame untouched, so
        // backtracking is identical.
        //
        // The reduced drain modes replace the step_label block (and, for kOmit,
        // also the marker push); see DrainMode.
        if !matches!(drain_mode, DrainMode::Omit) {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).push_current_position)(macro_assembler);
        }
        // This is the label for trying to match what comes after the greedy
        // quantifier, either because the body of the quantifier failed, or because
        // we have stepped back to try again with one iteration fewer.
        let mut after_body_match_attempt = Label::new();
        let mut fixed_length_match_trace = Trace::new();
        if Self::not_at_start(this) {
            Trace::set_at_start(&raw mut fixed_length_match_trace, TriBool::FALSE_VALUE);
        }
        Trace::set_backtrack(&raw mut fixed_length_match_trace, &raw mut after_body_match_attempt);
        SpecialLoopState::bind_loop_top_label(fixed_length_loop_state, macro_assembler);
        Trace::set_special_loop_state(&raw mut fixed_length_match_trace, fixed_length_loop_state);
        // Fuse a greedy character-class body into a single forward scan; otherwise
        // emit the per-iteration body.
        let mut result = EmitResult::success();
        if !Self::maybe_emit_fixed_length_consume_scan(this, compiler, &raw mut after_body_match_attempt, text_length) {
            let object = (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).node();
            result =
                ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut fixed_length_match_trace);
        }
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
            macro_assembler,
            &raw mut after_body_match_attempt,
        );
        if result.is_error() {
            return std::ptr::null_mut::<Trace>();
        }
        let new_trace = SpecialLoopState::backtrack_trace(fixed_length_loop_state);
        if matches!(drain_mode, DrainMode::Omit) {
            // Skip the drain epilogue entirely.  Continuation failure goes straight
            // to the outer backtrack handler.
            Trace::set_backtrack(new_trace, Trace::backtrack(trace));
        }
        // In a fixed length loop there is only one other choice, which is what
        // comes after the greedy quantifer.  Try to match that now.
        result = Self::emit_choices(this, compiler, alt_gens, 1, new_trace, preload, body_parked_grant);
        if result.is_error() {
            return std::ptr::null_mut::<Trace>();
        }
        // kOmit emitted no marker and no step label; everything below is the
        // step-label epilogue for the other modes.
        if matches!(drain_mode, DrainMode::Omit) {
            return new_trace;
        }
        SpecialLoopState::bind_step_label(fixed_length_loop_state, macro_assembler);
        match drain_mode {
            DrainMode::Full => {
                // If we have unwound to the bottom then backtrack.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_fixed_length_loop)(
                    macro_assembler,
                    Trace::backtrack(trace),
                );
                // Otherwise try the second priority at an earlier position.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
                    macro_assembler,
                    text_length.wrapping_neg(),
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut after_body_match_attempt,
                );
            }
            DrainMode::RetryAtEntry => {
                // If the failed attempt was already at the entry marker, pop it and
                // backtrack.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).check_fixed_length_loop)(
                    macro_assembler,
                    Trace::backtrack(trace),
                );
                // Otherwise restore straight to the marker (interior positions are
                // futile) and retry the continuation there once.  Its failure
                // re-enters this block at the marker and takes the loop-exit backtrack
                // above.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).pop_current_position)(
                    macro_assembler,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).push_current_position)(
                    macro_assembler,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut after_body_match_attempt,
                );
            }
            DrainMode::RestoreOnly => {
                // Every retry is futile: restore the position to the entry marker and
                // take the loop-exit backtrack.  Final state matches kFull's exhausted
                // drain exactly.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).pop_current_position)(
                    macro_assembler,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    Trace::backtrack(trace),
                ); // Backtracks if null.
            }
            DrainMode::Omit => {
                unreachable!();
            }
        }
        new_trace
    }
}

impl LoopChoiceNode {
    /// True iff this is the implicit `.*?` search loop prepended to unanchored
    /// regexps: exactly two alternatives, the second an unguarded omnivorous
    /// TextNode re-entering this loop.
    /// The machine-generated `.*?` loop that preprocess_regexp prepends to every
    /// unanchored, non-sticky pattern to retry the match at each start position.
    /// Recognized structurally: a two-alternative loop whose second alternative is
    /// an omnivorous (matches-anything) text looping back to the loop.  A
    /// user-written loop of that exact shape (e.g. /[\s\S]*?foo/) matches too, which
    /// is harmless -- its loop-exit backtrack has the same rescan-forward behavior.
    pub unsafe fn is_implicit_search_loop(this: *mut Self, compiler: *mut Compiler) -> bool {
        if ZoneList::<GuardedAlternative>::length((*this).base.alternatives) != 2 {
            return false;
        }
        let alt1 = *ZoneList::<GuardedAlternative>::at((*this).base.alternatives, 1);
        if !alt1.guards().is_null() && ZoneList::<*mut Guard>::length(alt1.guards()) != 0 {
            return false;
        }
        let object = alt1.node();
        ((**(object as *const *const NodeVtable)).get_successor_of_omnivorous_text_node)(object, compiler)
            == this as *mut Node
    }
}

/// Tracks that a run of text all draws from one character source: a single
/// ClassRanges node (e.g. the `[a-z]` of /[a-z]+/) or a single literal code
/// unit.  Comparison is by AST-node identity, which suffices because quantifier
/// unrolling reuses the same node for a loop's mandatory copies and its body
/// (see Quantifier::to_node); two equal-but-distinct classes are conservatively
/// treated as different sources (rejected).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformTextSource {
    pub class_ranges: *mut ClassRanges,
    pub atom_char: u16,
    pub flags: FlagsPropertyHandlerFlags,
    pub is_atom: bool,
    pub is_empty: bool,
}

impl UniformTextSource {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            class_ranges: std::ptr::null_mut::<ClassRanges>(),
            atom_char: 0,
            flags: FlagsPropertyHandlerFlags::new_2(),
            is_atom: false,
            is_empty: true,
        }
    }

    /// Folds |text| into the source.  Returns false if |text| introduces a
    /// second source (a different class node, or a different literal character).
    #[inline]
    pub unsafe fn accumulate(this: *mut Self, text: *mut TextNode) -> bool {
        if TextNode::read_backward(text) {
            return false;
        }
        // Atoms are identified by their raw character, but the set one accepts
        // also depends on case folding, which a modifier group can change
        // between the prefix and the loop body.
        if (*this).is_empty {
            (*this).flags = Node::flags(text as *const Node);
        } else if is_ignore_case(Node::flags(text as *const Node)) != is_ignore_case((*this).flags) {
            return false;
        }
        let elms = TextNode::elements(text);
        let mut i: i32 = 0;
        while i < ZoneList::<TextElement>::length(elms) {
            let elm = ZoneList::<TextElement>::at(elms, i);
            if matches!((*elm).text_type(), TextType::CLASS_RANGES) {
                let cr = (*elm).class_ranges();
                if !(*this).is_empty && ((*this).is_atom || (*this).class_ranges != cr) {
                    return false;
                }
                (*this).class_ranges = cr;
                (*this).is_empty = false;
            } else {
                let data = Atom::data((*elm).atom());
                let mut j: i32 = 0;
                while j < data.length() {
                    if !(*this).is_empty && (!(*this).is_atom || (*this).atom_char != *data.index(j as usize)) {
                        return false;
                    }
                    (*this).is_atom = true;
                    (*this).atom_char = *data.index(j as usize);
                    (*this).is_empty = false;
                    j += 1;
                }
            }
            i += 1;
        }
        true
    }
}

/// Whether the alternative rooted at |node| can only match at the input start,
/// i.e. its chain hits an AT_START (^) assertion before consuming or
/// repositioning (e.g. the `^b` arm of /a*|^b/).  A parked loop-exit backtrack
/// leaves the position at or past where the attempt began, so the positions it
/// skips are all strictly after start; such an alternative therefore cannot
/// match at a skipped position, and an inherited grant may cross it safely.
pub unsafe fn alternative_matches_only_at_start(mut node: *mut Node) -> bool {
    let mut depth: i32 = 0;
    while depth <= Compiler::MAX_RECURSION {
        let action: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
        if action.is_null() {
            let assertion: *mut AssertionNode = ((**(node as *const *const NodeVtable)).as_assertion_node)(node);
            return !assertion.is_null()
                && matches!(AssertionNode::assertion_type(assertion), AssertionNodeAssertionType::AT_START);
        }
        if !ActionNode::is_register_only_action(action) {
            return false;
        }
        node = SeqNode::on_success(action as *const SeqNode);
        depth += 1;
    }
    false
}

/// A parked loop can skip positions when it fails. If another alternative
/// could match there, clear the grant: /:|\w*\s/ on "c:" must still match
/// ":" at index 1. Alternatives requiring input start cannot match at skipped
/// positions, so exclude them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingAlternatives {
    pub count: i32,
    pub last: i32,
}

impl FloatingAlternatives {
    #[inline]
    pub unsafe fn new(alternatives: *mut ZoneList<GuardedAlternative>, has_parked_grant: bool) -> Self {
        let mut this = Self { count: 0, last: -1 };
        if !has_parked_grant {
            return this;
        }
        let mut i: i32 = 0;
        while i < ZoneList::<GuardedAlternative>::length(alternatives) {
            'next: {
                if alternative_matches_only_at_start((*ZoneList::<GuardedAlternative>::at(alternatives, i)).node()) {
                    break 'next;
                }
                this.count = this.count.wrapping_add(1);
                this.last = i;
            }
            i += 1;
        }
        this
    }

    #[inline]
    pub unsafe fn has_sibling(self, i: i32) -> bool { self.count > 1 || (self.count == 1 && self.last != i) }
}

impl LoopChoiceNode {
    /// The ParkedGrant level this node's body alternative may carry: kNone if
    /// this is not the implicit search loop, else Parked, upgraded to
    /// ParkedUniformPrefix when the body is a chain of deferrable actions and
    /// text nodes drawing from a single character source that ends in an
    /// eligible loop over that same source (the `<class>+<AT_END>` expansion).
    /// The grant the search-loop body carries (kNone off the search loop).  The
    /// body's loop-exit backtrack always targets the advance-and-retry alternative,
    /// which rescans forward, so the base Parked always holds.  This walk looks for
    /// the stronger
    /// ParkedUniformPrefix: the body reaches a trailing atomic loop after consuming
    /// only that loop's own character source, so the mandatory prefix is uniform (a
    /// `+` loop like /\s+$/, whose leading `\s` would otherwise force the O(n^2)
    /// restore; see the ParkedGrant levels in regexp-nodes.h).
    pub unsafe fn compute_search_body_parked_grant(this: *mut Self, compiler: *mut Compiler) -> ParkedGrant {
        if !Self::is_implicit_search_loop(this, compiler) {
            return ParkedGrant::None;
        }
        // The walk mirrors body emission exactly: only zero-width assertions,
        // register-only actions, and text advances leave the granted trace uniform.
        // Anything else ends the grant's reach and yields the base Parked (a choice
        // retargets the backtrack; back references, submatches, and flushes restart
        // from a trivial trace).
        let mut source = UniformTextSource::new();
        let mut node = (*ZoneList::<GuardedAlternative>::at((*this).base.alternatives, 0)).node();
        let mut depth: i32 = 0;
        while depth <= Compiler::MAX_RECURSION {
            'next: {
                let assertion: *mut AssertionNode = ((**(node as *const *const NodeVtable)).as_assertion_node)(node);
                if !assertion.is_null() {
                    // Zero-width and emitted with the trace unchanged, so prefix
                    // uniformity is preserved (a leading \b as in /\b\w+\b/ is fine).
                    node = SeqNode::on_success(assertion as *const SeqNode);
                    break 'next;
                }
                let action: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
                if !action.is_null() {
                    // Only register-only actions keep the prefix uniform; others reposition
                    // (RESTORE_POSITION, submatches).
                    if !ActionNode::is_register_only_action(action) {
                        return ParkedGrant::Parked;
                    }
                    node = SeqNode::on_success(action as *const SeqNode);
                    break 'next;
                }
                let text: *mut TextNode = ((**(node as *const *const NodeVtable)).as_text_node)(node);
                if !text.is_null() {
                    if !UniformTextSource::accumulate(&raw mut source, text) {
                        return ParkedGrant::Parked;
                    }
                    node = SeqNode::on_success(text as *const SeqNode);
                    break 'next;
                }
                let loop_: *mut Self = ((**(node as *const *const NodeVtable)).as_loop_choice_node)(node);
                if loop_.is_null() || matches!(Self::atomic_loop_kind(loop_), AtomicLoopKind::None) {
                    return ParkedGrant::Parked;
                }
                // The loop body must draw from the same source as the prefix.
                let mut body =
                    (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(loop_ as *mut ChoiceNode), 0)).node();
                let mut i: i32 = 0;
                while i <= Compiler::MAX_RECURSION {
                    if body == loop_ as *mut Node {
                        return ParkedGrant::ParkedUniformPrefix;
                    }
                    let body_text: *mut TextNode = ((**(body as *const *const NodeVtable)).as_text_node)(body);
                    if body_text.is_null() || !UniformTextSource::accumulate(&raw mut source, body_text) {
                        break;
                    }
                    body = SeqNode::on_success(body_text as *const SeqNode);
                    i += 1;
                }
                return ParkedGrant::Parked;
            }
            depth += 1;
        }
        ParkedGrant::Parked
    }
}

impl ChoiceNode {
    /// Sets *bm_scan_emitted iff a Boyer-Moore skip-scan was emitted as a
    /// straight-line prelude. Callers can use this to gate alternative scan-loop
    /// strategies that would otherwise conflict.
    pub unsafe fn emit_optimized_unanchored_search(
        this: *mut Self,
        compiler: *mut Compiler,
        trace: *mut Trace,
        search_loop_state: *mut SpecialLoopState,
        bm_scan_emitted: *mut bool,
    ) -> i32 {
        *bm_scan_emitted = false;
        let mut eats_at_least = PreloadState::EATS_AT_LEAST_NOT_YET_INITIALIZED;
        let loop_choice: *mut LoopChoiceNode =
            ((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node);
        if loop_choice.is_null() || !LoopChoiceNode::is_implicit_search_loop(loop_choice, compiler) {
            return eats_at_least;
        }
        // Really we should be creating a new trace when we execute this function,
        // but there is no need, because the code it generates cannot backtrack, and
        // we always arrive here with a trivial trace (since it's the entry to a
        // loop.  That also implies that there are no preloaded characters, which is
        // good, because it means we won't be violating any assumptions by
        // overwriting those characters with new load instructions.
        let macro_assembler = Compiler::macro_assembler(compiler);
        let isolate = RegExpMacroAssembler::isolate(macro_assembler);
        // At this point we know that we are at a non-greedy loop that will eat
        // any character one at a time.  Any non-anchored regexp has such a
        // loop prepended to it in order to find where it starts.  We look for
        // a pattern of the form ...abc... where we can look 6 characters ahead
        // and step forwards 3 if the character is not one of abc.  Abc need
        // not be atoms, they can be any reasonably limited character class or
        // small alternation.
        let mut bm = Node::bm_info(this as *mut Node, false);
        // The --no-regexp-quick-check is for testing.  It disables the compiler's
        // clever optimizations that attempt to eliminate match positions. This
        // way the regular regexp machinery gets more exercise and test coverage.
        if bm.is_null() && (*V8_FLAGS.p()).regexp_quick_check.to_bool() {
            eats_at_least = MAX_LOOKAHEAD_FOR_BOYER_MOORE.min(Node::eats_at_least(this as *mut Node, false)) as i32;
            if eats_at_least >= 1 {
                bm = Zone::make_boyer_moore_lookahead(
                    Node::zone(this as *const Node),
                    eats_at_least,
                    compiler,
                    Node::zone(this as *const Node),
                );
                let alt0 = *ZoneList::<GuardedAlternative>::at((*this).alternatives, 0);
                let object = alt0.node();
                ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
                    object,
                    isolate,
                    0,
                    Node::RECURSION_BUDGET,
                    bm,
                    false,
                );
            }
        }
        if !bm.is_null() {
            // Prefer the fused skip_until_one_of_masked3 over a bare skip-table scan when
            // the body is a shared-prefix 3-way alternation: it keeps the per-candidate
            // dispatch inside the SIMD scan loop instead of leaving it to scalar
            // emit_choices code at every table hit.
            if Self::emit_one_of_masked3_search(this, compiler, bm)
                || BoyerMooreLookahead::emit_skip_instructions(bm, macro_assembler)
            {
                // BM owns the search; do not attempt the inline skip_until* scan paths.
                *bm_scan_emitted = true;
            }
        }
        eats_at_least
    }
}

/// EATS_AT_LEAST tags are no-ops that propagate to on_success; skip past any
/// run of them.
pub unsafe fn skip_eats_at_least_tags(mut node: *mut Node) -> *mut Node {
    loop {
        let a: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
        if a.is_null() {
            break;
        }
        if !matches!(ActionNode::action_type(a), ActionType::EATS_AT_LEAST) {
            break;
        }
        node = SeqNode::on_success(a as *const SeqNode);
    }
    node
}

/// Walks past EATS_AT_LEAST tags and at most one deferrable ActionNode wrapper
/// to expose the first "real" body node. Returns nullptr if the chain has more
/// than one non-deferrable action. The wrapper (e.g. STORE_POSITION for the
/// implicit capture group 0) is returned in *wrapper_out when non-null, so a
/// caller that emits the body directly can defer it into the body's trace; a
/// caller that goes through emit_choices passes nullptr and lets the real node
/// graph emit it.
pub unsafe fn find_body_node_under_one_wrapper(body: *mut Node, wrapper_out: *mut *mut ActionNode) -> *mut Node {
    if !wrapper_out.is_null() {
        *wrapper_out = std::ptr::null_mut::<ActionNode>();
    }
    let mut node = skip_eats_at_least_tags(body);
    let a: *mut ActionNode = ((**(node as *const *const NodeVtable)).as_action_node)(node);
    if !a.is_null() {
        if !ActionNode::is_simple_action(a) {
            return std::ptr::null_mut::<Node>();
        }
        if !wrapper_out.is_null() {
            *wrapper_out = a;
        }
        node = skip_eats_at_least_tags(SeqNode::on_success(a as *const SeqNode));
    }
    node
}

/// Emits `body` against a copy of `base_trace`, deferring `wrapper` (if any)
/// into the trace so its action (e.g. the capture-0 STORE_POSITION) runs as part
/// of the body's flush. For callers that emit the body directly rather than
/// through emit_choices.
pub unsafe fn emit_body_maybe_wrapped(
    compiler: *mut Compiler,
    body: *mut Node,
    base_trace: *const Trace,
    wrapper: *mut ActionNode,
) -> EmitResult {
    let mut trace = Trace::new_copy(base_trace);
    if !wrapper.is_null() {
        Trace::add_action(&raw mut trace, wrapper);
    }
    ((**(body as *const *const NodeVtable)).emit)(body, compiler, &raw mut trace)
}

impl ChoiceNode {
    /// Shared structural gate for the inline skip_until* scan strategies below.
    /// Returns the body node of the implicit `.*?` lazy-star loop (alt 1 is an
    /// omnivorous Text re-entering this loop) for inspection, skipping past any
    /// EATS_AT_LEAST tags and at most one deferrable ActionNode wrapper (e.g.
    /// STORE_POSITION for capture 0). When *wrapper_out is provided it receives
    /// that wrapper (for callers that emit the body directly and must defer it).
    /// Returns nullptr if `this` is not that shape. The caller computes this once
    /// and passes the result into both EmitSkipUntil* strategies below.
    /// Shared structural gate for the two inline skip_until* scan strategies. See the
    /// header for the full contract.
    pub unsafe fn match_lazy_star_loop_body(
        this: *mut Self,
        compiler: *mut Compiler,
        wrapper_out: *mut *mut ActionNode,
    ) -> *mut Node {
        // The caller has established that `this` is some LoopChoiceNode with a
        // trivial entry trace, but it might just be a `(?:foo)*` quantifier loop.
        // We only fire on the implicit `.*?` shape.
        if !LoopChoiceNode::is_implicit_search_loop(
            ((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node),
            compiler,
        ) {
            return std::ptr::null_mut::<Node>();
        }
        find_body_node_under_one_wrapper(
            (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).node(),
            wrapper_out,
        )
    }

    /// Sibling of emit_optimized_unanchored_search for the skip_until_one_of_masked
    /// peephole pattern. `body`/`wrapper` come from match_lazy_star_loop_body. If
    /// `body` is a 2-alt Choice of Texts whose first 4 chars yield useful
    /// QuickCheck details, emits the scan op dispatching directly to the two
    /// alternative bodies (with a back-edge re-checking alt 1 at the same
    /// position, mirroring the peephole) and returns the body-emission result;
    /// the caller propagates it and skips emit_choices. Returns nullopt if `body`
    /// is not that shape, so the caller falls through to the BitInTable strategy.
    pub unsafe fn emit_skip_until_one_of_masked_search(
        this: *mut Self,
        mut compiler: *mut Compiler,
        trace: *mut Trace,
        body: *mut Node,
        mut wrapper: *mut ActionNode,
    ) -> optional<EmitResult> {
        // Matches the implicit unanchored-search sub-graph whose body is a plain
        // 2-alternative Choice of TextNodes, and emits a skip_until_one_of_masked scan
        // that dispatches straight to the two alternative bodies (see the block
        // comment on the emission below for the resulting control flow):
        //
        // clang-format off
        //   LoopChoiceNode (implicit `.*?` search)
        //    |- alt 0: ChoiceNode  <- `inner`: the A|B we accelerate
        //    |          |- alt 0: TextNode  (e.g. [cgt]gggtaaa)
        //    |          `- alt 1: TextNode  (e.g. tttaccc[acg])
        //    `- alt 1: TextNode  (omnivorous advance; re-enters the loop)
        // clang-format on
        if !(*V8_FLAGS.p()).regexp_quick_check.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        // The op lowerings only handle 1-byte (LATIN1) input.
        // TODO(jgruber): Support 2-byte.
        if !Compiler::one_byte(compiler) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !RegExpMacroAssembler::can_read_unaligned(Compiler::macro_assembler(compiler)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut inner: *mut Self = ((**(body as *const *const NodeVtable)).as_choice_node)(body);
        if inner.is_null() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if ZoneList::<GuardedAlternative>::length(Self::alternatives(inner)) != NUM_ALTERNATIVES {
            return optional::from_nullopt_t(NULLOPT);
        }
        // Must be a plain ChoiceNode-style alternation. LoopChoiceNode's two alts
        // are (body, continue), not parallel patterns; NegativeLookaroundChoice's
        // alts encode lookaround semantics. Neither matches the skip_until_one_of_masked
        // dispatch model.
        if !((**(inner as *const *const NodeVtable)).as_loop_choice_node)(inner as *mut Node).is_null() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !((**(inner as *const *const NodeVtable)).as_negative_lookaround_choice_node)(inner as *mut Node).is_null() {
            return optional::from_nullopt_t(NULLOPT);
        }
        // Both alternatives must be direct TextNodes; this keeps QuickCheck local
        // and matches the peephole's target shape.
        for i in 0..NUM_ALTERNATIVES {
            let guards = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(inner), i)).guards();
            if !guards.is_null() && ZoneList::<*mut Guard>::length(guards) != 0 {
                return optional::from_nullopt_t(NULLOPT);
            }
            let object = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(inner), i)).node();
            let alt_text: *mut TextNode = ((**(object as *const *const NodeVtable)).as_text_node)(object);
            if alt_text.is_null() {
                return optional::from_nullopt_t(NULLOPT);
            }
            // The bodies are emitted forward from the candidate with at_start=FALSE
            // (see the emit_alt lambda below); the inner alternatives of the implicit
            // `.*?` search are always forward-reading. A backward TextNode would break
            // both the forward scan geometry and the at_start assumption.
        }
        // The masked op loads a 4-char window at each candidate.
        let possibly_at_start = false;
        // eats_at_least is cached by the analysis pass, so this cheap bail (each
        // alternative must supply the kSkipChars-wide load) can run before the QC
        // work below.
        let eats_at_least = Node::eats_at_least(inner as *mut Node, possibly_at_start) as i32;
        if eats_at_least < SKIP_CHARS {
            return optional::from_nullopt_t(NULLOPT);
        }
        let max_offset = eats_at_least - 1;
        // Per-alt and union QuickCheck details across the first kSkipChars
        // characters. Budget=1 is enough since both alts are TextNodes; QC fills
        // positions locally without recursing into Choices.
        // Both alternatives' QC details describe the window starting at the scan
        // candidate, so each fills from -- and the union merges at -- window
        // position 0.
        rt::local!(alt0_qc = QuickCheckDetails::construct(SKIP_CHARS));
        rt::local!(alt1_qc = QuickCheckDetails::construct(SKIP_CHARS));
        let object = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(inner), 0)).node();
        ((**(object as *const *const NodeVtable)).get_quick_check_details)(
            object,
            alt0_qc,
            compiler,
            QC_WINDOW_START,
            possibly_at_start,
            QC_BUDGET,
        );
        if QuickCheckDetails::cannot_match(alt0_qc) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let object_2 = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(inner), 1)).node();
        ((**(object_2 as *const *const NodeVtable)).get_quick_check_details)(
            object_2,
            alt1_qc,
            compiler,
            QC_WINDOW_START,
            possibly_at_start,
            QC_BUDGET,
        );
        if QuickCheckDetails::cannot_match(alt1_qc) {
            return optional::from_nullopt_t(NULLOPT);
        }
        // The union is the per-alt details merged. Merge mutates both its receiver
        // and its argument, so merge into copies to keep alt0_qc/alt1_qc intact for
        // the per-alt filter.
        let mut union_qc = *alt0_qc;
        let mut tmp = *alt1_qc;
        QuickCheckDetails::merge(&raw mut union_qc, &raw mut tmp, QC_WINDOW_START);
        if !QuickCheckDetails::rationalize(alt0_qc, Compiler::one_byte(compiler)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !QuickCheckDetails::rationalize(alt1_qc, Compiler::one_byte(compiler)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !QuickCheckDetails::rationalize(&raw mut union_qc, Compiler::one_byte(compiler)) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if QuickCheckDetails::mask(alt0_qc) == 0
            || QuickCheckDetails::mask(alt1_qc) == 0
            || QuickCheckDetails::mask(&raw const union_qc) == 0
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        // Emit the op dispatching directly to the two alternative bodies, mirroring
        // the peephole-folded form (which routes on_match1->alt0, on_match2->alt1
        // plus a preserved-tail back-edge, and is ~2% faster on regex-dna than
        // routing all exits to one candidate and re-deriving the dispatch in
        // emit_choices). The resulting control flow:
        //
        //   loop:       skip_until_one_of_masked(...) -> alt0_body / alt1_body / fail
        //   advance:    cp += 1; goto loop
        //   retry_alt1: reload, re-check alt 1's QC; miss -> advance, else fall
        //               through to alt1_body   (alt 0's backtrack target)
        //   alt1_body:  <alt 1>   backtrack -> advance
        //   alt0_body:  <alt 0>   backtrack -> retry_alt1   (try alt 1 here)
        //   fail:       Backtrack
        //
        // The op's scalar dispatcher (which the SIMD path funnels through) loads
        // kSkipChars chars, bounds-checks to max_offset, and verifies the per-alt
        // mask before reaching on_match*, so each body carries characters_preloaded /
        // bound_checked_up_to / quick_check_performed for its alternative.
        let mut masm = Compiler::macro_assembler(compiler);
        // The scan reads the candidate at offset 0 and steps forward one char.
        let scan_cp_offset: i32 = 0;
        let scan_advance_by: i32 = 1;
        rt::scoped!(NonAssertingLabel, loop_ = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, advance = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, retry_alt1 = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, alt0_body = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, alt1_body = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, fail = NonAssertingLabel::new(compiler));
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut loop_ as *mut Label);
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked)(
            masm,
            scan_cp_offset,
            scan_advance_by,
            QuickCheckDetails::value(&raw const union_qc),
            QuickCheckDetails::mask(&raw const union_qc),
            max_offset,
            QuickCheckDetails::value(alt0_qc),
            QuickCheckDetails::mask(alt0_qc),
            QuickCheckDetails::value(alt1_qc),
            QuickCheckDetails::mask(alt1_qc),
            &raw mut alt0_body as *mut Label,
            &raw mut alt1_body as *mut Label,
            &raw mut fail as *mut Label,
        );
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut advance as *mut Label);
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(masm, scan_advance_by);
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).go_to)(masm, &raw mut loop_ as *mut Label);
        // alt 0's body failed: try alt 1 at the same position. The op bounds-checked
        // the kSkipChars chars, so the reload is unchecked; re-check alt 1's quick-
        // check and on a miss advance, otherwise fall into alt 1's body.
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut retry_alt1 as *mut Label);
        RegExpMacroAssembler::load_current_character(
            masm,
            scan_cp_offset,
            std::ptr::null_mut::<Label>(),
            /* check_bounds= */ false,
            SKIP_CHARS,
            RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
        );
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
            masm,
            QuickCheckDetails::value(alt1_qc),
            QuickCheckDetails::mask(alt1_qc),
            &raw mut advance as *mut Label,
        );
        let emit_alt = EmitSkipUntilOneOfMaskedSearchClosure {
            masm: &raw mut masm,
            max_offset: &raw const max_offset,
            compiler: &raw mut compiler,
            inner: &raw mut inner,
            wrapper: &raw mut wrapper,
        };
        // alt 1 is emitted first so it falls through from retry_alt1; alt 0
        // backtracks to retry_alt1 (the priority chain).
        let r = EmitSkipUntilOneOfMaskedSearchClosure::call(
            &raw const emit_alt,
            &raw mut alt1_body as *mut Label,
            1,
            alt1_qc,
            &raw mut advance as *mut Label,
        );
        if r.is_error() {
            return optional::from_v(r);
        }
        let r = EmitSkipUntilOneOfMaskedSearchClosure::call(
            &raw const emit_alt,
            &raw mut alt0_body as *mut Label,
            0,
            alt0_qc,
            &raw mut retry_alt1 as *mut Label,
        );
        if r.is_error() {
            return optional::from_v(r);
        }
        // skip_until_one_of_masked exhausted the input. Trace is trivial, so backtrack
        // pops the stack and lands on the bottom-of-stack push_backtrack(fail).
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut fail as *mut Label);
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).backtrack)(masm);
        optional::from_v(EmitResult::success())
    }
}

pub const NUM_ALTERNATIVES: i32 = 2;

/// The masked op loads a 4-char window at each candidate.
pub const SKIP_CHARS: i32 = 4;

/// Per-alt and union QuickCheck details across the first kSkipChars
/// characters. Budget=1 is enough since both alts are TextNodes; QC fills
/// positions locally without recursing into Choices.
pub const QC_BUDGET: i32 = 1;

/// Both alternatives' QC details describe the window starting at the scan
/// candidate, so each fills from -- and the union merges at -- window
/// position 0.
pub const QC_WINDOW_START: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitSkipUntilOneOfMaskedSearchClosure {
    pub masm: *mut *mut RegExpMacroAssembler,
    pub max_offset: *const i32,
    pub compiler: *mut *mut Compiler,
    pub inner: *mut *mut ChoiceNode,
    pub wrapper: *mut *mut ActionNode,
}

impl EmitSkipUntilOneOfMaskedSearchClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        entry: *mut Label,
        alt_index: i32,
        qc: *mut QuickCheckDetails,
        backtrack: *mut Label,
    ) -> EmitResult {
        ((**(*(*this).masm as *const *const RegExpMacroAssemblerVtable)).bind)(*(*this).masm, entry);
        let mut base_trace = Trace::new();
        Trace::set_characters_preloaded(&raw mut base_trace, SKIP_CHARS);
        Trace::set_bound_checked_up_to(&raw mut base_trace, *(*this).max_offset);
        Trace::set_quick_check_performed(&raw mut base_trace, qc);
        Trace::set_at_start(&raw mut base_trace, TriBool::FALSE_VALUE);
        Trace::set_backtrack(&raw mut base_trace, backtrack);
        emit_body_maybe_wrapped(
            *(*this).compiler,
            (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(*(*this).inner), alt_index)).node(),
            &raw const base_trace,
            *(*this).wrapper,
        )
    }
}

/// Builds the skip_until_bit_in_table boolean table (and the SIMD nibble table when
/// want_nibble_table) from the leading ClassRanges into *table_out /
/// *nibble_table_out. Returns false without allocating if the class is
/// unsuitable. 1 = "might match, stop scanning"; 0 = "skip". Chars >= 128 fold
/// into (c & 0x7f) with OR; the extra false positives are filtered by the body.
pub unsafe fn build_bit_table_for_class_prefix(
    cr: *mut ClassRanges,
    one_byte: bool,
    want_nibble_table: bool,
    factory: *mut Factory,
    zone: *mut Zone,
    table_out: *mut Handle<ByteArray>,
    nibble_table_out: *mut Handle<ByteArray>,
) -> bool {
    // The table indexes by (c & 0x7f) and caps iteration at the one-byte max, so
    // it is only correct for 1-byte subjects today. The `one_byte` parameter is
    // kept for the planned 2-byte widening (see the TODO at the call site).
    // TODO(jgruber): Negated classes (e.g. `[^"]*"`) are common leading classes
    // and could be supported by marking the complement set. Mind the mod-128
    // folding order: compute membership over the full [0, 0xff] range first
    // (i.e. the chars NOT in the class), then fold into slots with OR. Inverting
    // the table after folding is wrong, since a slot may collide a matching and a
    // non-matching char.
    if ClassRanges::is_negated(cr) {
        return false;
    }
    let ranges = ClassRanges::ranges(cr, zone);
    CharacterRange::canonicalize(ranges);
    if one_byte {
        CharacterRange::clamp_to_one_byte(ranges);
    }
    if ZoneList::<CharacterRange>::is_empty(ranges) {
        return false;
    }
    // In 1-byte mode the subject character is at most 0xff, so we only consider
    // that far. Ranges are canonicalized (ascending), so if the smallest `from`
    // is already past MAX_CHAR nothing would be set: bail without allocating.
    if (*ZoneList::<CharacterRange>::at(ranges, 0)).from() > MAX_CHAR {
        return false;
    }
    // The class is suitable; allocate the table(s) now.
    // TODO(jgruber): Dedupe with get_skip_table.
    let table = FactoryBase::<Factory>::new_byte_array(
        factory as *mut FactoryBase<Factory>,
        BUILD_BIT_TABLE_FOR_CLASS_PREFIX_SIZE as u32,
        AllocationType::Old,
        AllocationAlignment::TaggedAligned,
    );
    let mut nibble_table = Handle::<ByteArray>::new();
    if want_nibble_table {
        const { assert!(RegExpMacroAssembler::TABLE_SIZE == 128) };
        nibble_table = FactoryBase::<Factory>::new_byte_array(
            factory as *mut FactoryBase<Factory>,
            (RegExpMacroAssembler::TABLE_SIZE / 8) as u32,
            AllocationType::Old,
            AllocationAlignment::TaggedAligned,
        );
    }
    rt::memset(
        <PrimitiveArrayBase<ByteArray, u8>>::begin(table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>)
            as *mut rt::c_void,
        0i32,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            table.arrow().arrow() as *const FixedArrayBase
        )) as usize,
    );
    let fill_nibble = !nibble_table.base.is_null();
    if fill_nibble {
        rt::memset(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                nibble_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut rt::c_void,
            0i32,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                nibble_table.arrow().arrow() as *const FixedArrayBase
            )) as usize,
        );
    }
    for r in rt::each(ZoneList::<CharacterRange>::begin(ranges), ZoneList::<CharacterRange>::end(ranges)) {
        let lo = (*r).from();
        let hi = (*r).to().min(MAX_CHAR);
        // lo > hi means lo > MAX_CHAR; ranges are canonicalized ascending, so every
        // later range starts even higher. Nothing more can be set.
        if lo > hi {
            break;
        }
        let mut c = lo;
        while c <= hi {
            let idx = c as i32 & BUILD_BIT_TABLE_FOR_CLASS_PREFIX_MASK;
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                idx,
                1,
            );
            if fill_nibble {
                let lo_nibble = idx & 0x0f;
                let hi_nibble = (idx >> 4) & 7;
                let mut row = <PrimitiveArrayBase<ByteArray, u8>>::get(
                    nibble_table.arrow().arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                ) as i32;
                row |= 1 << hi_nibble;
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    nibble_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                    row as u8,
                );
            }
            c = c.wrapping_add(1);
        }
    }
    *table_out = table;
    *nibble_table_out = nibble_table;
    true
}

/// In 1-byte mode the subject character is at most 0xff, so we only consider
/// that far. Ranges are canonicalized (ascending), so if the smallest `from`
/// is already past MAX_CHAR nothing would be set: bail without allocating.
pub const MAX_CHAR: u32 = String::MAX_ONE_BYTE_CHAR_CODE as u32;

/// The class is suitable; allocate the table(s) now.
/// TODO(jgruber): Dedupe with get_skip_table.
pub const BUILD_BIT_TABLE_FOR_CLASS_PREFIX_MASK: i32 = RegExpMacroAssembler::TABLE_MASK;

pub const BUILD_BIT_TABLE_FOR_CLASS_PREFIX_SIZE: i32 = RegExpMacroAssembler::TABLE_SIZE;

/// Collects up to two code units <= max_char from the canonical (ascending)
/// range list `ranges` into `chars`, in order. Returns the number collected (0,
/// 1, or 2), or CHAR_SET_TOO_LARGE if a third such unit exists, in which case no
/// single skip_until* op covers the set.
pub const CHAR_SET_TOO_LARGE: i32 = -1;

pub unsafe fn collect_small_char_set(ranges: *const ZoneList<CharacterRange>, max_char: u32, chars: *mut u32) -> i32 {
    let mut count: i32 = 0;
    for r in rt::each(ZoneList::<CharacterRange>::begin_const(ranges), ZoneList::<CharacterRange>::end_const(ranges)) {
        if (*r).from() > max_char {
            // canonical ascending: nothing lower left
            break;
        }
        let mut c = (*r).from();
        while c <= (*r).to().min(max_char) {
            if count == 2 {
                return CHAR_SET_TOO_LARGE;
            }
            let v = count;
            count = v.wrapping_add(1);
            *chars.offset(v as isize) = c;
            c = c.wrapping_add(1);
        }
    }
    count
}

/// Emits the cheapest skip_until* op that stops the scan at one of `chars`
/// (`count` is 1 or 2 code units). Mirrors emit_quick_check's masked/unmasked
/// selection: a one-bit-apart pair (e.g. the case-insensitive {a, A}) folds into
/// a single masked compare, as in short_cut_emit_character_pair. Both exits target
/// the same labels; search preludes pass on_match == on_no_match and re-check
/// the body there, consume loops pass the loop exit for both.
pub unsafe fn emit_skip_until_small_char_set(
    masm: *mut RegExpMacroAssembler,
    one_byte: bool,
    cp_offset: i32,
    advance_by: i32,
    chars: *const u32,
    count: i32,
    bounds_check_offset: i32,
    on_match: *mut Label,
    on_no_match: *mut Label,
) {
    if count == 1 {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char)(
            masm,
            cp_offset,
            advance_by,
            *chars.add(0),
            bounds_check_offset,
            on_match,
            on_no_match,
        );
        return;
    }
    let exor = *chars.add(0) ^ *chars.add(1);
    if (exor & exor.wrapping_sub(1)) == 0 {
        let mask = char_mask(one_byte) ^ exor;
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and)(
            masm,
            cp_offset,
            advance_by,
            *chars.add(0),
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    } else {
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_or_char)(
            masm,
            cp_offset,
            advance_by,
            *chars.add(0),
            *chars.add(1),
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }
}

impl ChoiceNode {
    /// Sibling of emit_optimized_unanchored_search: accelerates the implicit
    /// unanchored search to the first position where `body` (from
    /// match_lazy_star_loop_body) can match, via the cheapest applicable skip_until*
    /// scan (Char / CharAnd / CharOrChar / BitInTable). Emits a straight-line
    /// prelude; the caller unconditionally falls through to emit_choices afterwards
    /// (which emits the body at the candidate position), so there is no need to
    /// report back whether the prelude fired.
    pub unsafe fn emit_skip_until_search_prelude(
        this: *mut Self,
        compiler: *mut Compiler,
        trace: *mut Trace,
        body: *mut Node,
    ) {
        // Matches the implicit unanchored-search sub-graph and accelerates the scan
        // to the first position where the body can match. The op is only a
        // position-finder: emit_choices emits the body at the candidate and re-checks
        // it, so an over-approximate stop set is fine.
        //
        // clang-format off
        //   LoopChoiceNode (implicit `.*?` search)
        //    |- alt 0: body  <- what we accelerate
        //    `- alt 1: TextNode  (omnivorous advance; re-enters the loop)
        // clang-format on
        //
        // Three strategies, cheapest first:
        //   (1) an exact small positive leading class [c] / [cd] -> skip_until_char /
        //       skip_until_char_or_char / skip_until_char_and,
        //   (2) otherwise the body's 1-char quick check -> skip_until_char / CharAnd
        //       (covers leading atoms and sub-loops, e.g. /a+/),
        //   (3) otherwise a leading-class bit table -> skip_until_bit_in_table (1-byte).
        // (1) and (2) are valid for 2-byte input; (3) is 1-byte only. Gated on the
        // same flag as the sibling scan strategies it competes with so that
        // --no-regexp-quick-check disables all of them uniformly when debugging.
        if !(*V8_FLAGS.p()).regexp_quick_check.to_bool() {
            return;
        }
        let masm = Compiler::macro_assembler(compiler);
        let one_byte = Compiler::one_byte(compiler);
        // The scan reads the candidate at offset 0 and steps forward one char; only
        // the candidate position must be in bounds.
        let scan_cp_offset: i32 = 0;
        let scan_advance_by: i32 = 1;
        let bounds_check_offset: i32 = 0;
        let max_char = max_code_unit(one_byte);
        let mut cont = Label::new();
        // (1) Exact small positive leading class. skip_until_char / CharOrChar /
        // CharAnd are valid for 2-byte input: the scalar lowerings go through the
        // width-aware load_current_character, and the SIMD lowerings compare
        // char_size()-wide lanes.
        let body_text: *mut TextNode = ((**(body as *const *const NodeVtable)).as_text_node)(body);
        let class_led = !body_text.is_null()
            && !TextNode::read_backward(body_text)
            && !ZoneList::<TextElement>::is_empty(TextNode::elements(body_text))
            && matches!(
                (*ZoneList::<TextElement>::at(TextNode::elements(body_text), 0)).text_type(),
                TextType::CLASS_RANGES
            );
        if class_led {
            let cr = (*ZoneList::<TextElement>::at(TextNode::elements(body_text), 0)).class_ranges();
            if !ClassRanges::is_negated(cr) {
                // Work on a copy; Canonicalize mutates, and the ranges are shared with
                // the AST.
                let ranges = Zone::make::<ZoneList<CharacterRange>>(
                    Node::zone(this as *const Node),
                    ZoneList::<CharacterRange>::new(2, Node::zone(this as *const Node)),
                );
                ZoneList::<CharacterRange>::add_all(
                    ranges,
                    ClassRanges::ranges(cr, Node::zone(this as *const Node)),
                    Node::zone(this as *const Node),
                );
                CharacterRange::canonicalize(ranges);
                let mut chars = rt::room!([u32; 2]);
                let count = collect_small_char_set(ranges, max_char, &raw mut chars as *mut u32);
                if count >= 1 {
                    emit_skip_until_small_char_set(
                        masm,
                        one_byte,
                        scan_cp_offset,
                        scan_advance_by,
                        &raw mut chars as *const u32,
                        count,
                        bounds_check_offset,
                        &raw mut cont,
                        &raw mut cont,
                    );
                    ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
                    return;
                }
            }
        }
        // (2) General: the body's 1-char quick check, mirroring emit_quick_check's
        // masked/unmasked selection. Covers leading atoms and sub-loops (e.g. /a+/).
        // The quick check is only a *necessary* condition for a match when the body
        // must consume at least one character. If the body can match the empty string
        // (e.g. /|z/), some match positions impose no first-char constraint, so a
        // skip would wrongly jump over them; require eats_at_least >= 1. Within that,
        // the check never skips a real match; false positives are filtered by the
        // body re-check at `cont`.
        let possibly_at_start = false;
        if Node::eats_at_least(body, possibly_at_start) >= 1 {
            rt::local!(qc = QuickCheckDetails::construct(1));
            ((**(body as *const *const NodeVtable)).get_quick_check_details)(
                body,
                qc,
                compiler,
                0,
                possibly_at_start,
                Node::RECURSION_BUDGET,
            );
            if !QuickCheckDetails::cannot_match(qc) && QuickCheckDetails::rationalize(qc, one_byte) {
                let char_mask = self::char_mask(one_byte);
                let mask = QuickCheckDetails::mask(qc) & char_mask;
                let value = QuickCheckDetails::value(qc) & char_mask;
                if mask != 0 {
                    if mask == char_mask {
                        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char)(
                            masm,
                            scan_cp_offset,
                            scan_advance_by,
                            value,
                            bounds_check_offset,
                            &raw mut cont,
                            &raw mut cont,
                        );
                    } else {
                        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and)(
                            masm,
                            scan_cp_offset,
                            scan_advance_by,
                            value,
                            mask,
                            bounds_check_offset,
                            &raw mut cont,
                            &raw mut cont,
                        );
                    }
                    ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
                    return;
                }
            }
        }
        // (3) Fall back to a leading-class bit table. The 128-entry table is 1-byte
        // only.
        // TODO(jgruber): Support 2-byte (the (c & 0x7f) table stays valid; needs
        // 2-byte loads in the lowerings).
        if !one_byte || !class_led {
            return;
        }
        let cr = (*ZoneList::<TextElement>::at(TextNode::elements(body_text), 0)).class_ranges();
        let mut table = Handle::<ByteArray>::new();
        let mut nibble_table = Handle::<ByteArray>::new();
        if !build_bit_table_for_class_prefix(
            cr,
            one_byte,
            ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(
                masm,
                scan_advance_by,
            ),
            Isolate::factory(RegExpMacroAssembler::isolate(masm)),
            Node::zone(this as *const Node),
            &raw mut table,
            &raw mut nibble_table,
        ) {
            return;
        }
        // Emit the scan as a straight-line prelude, mirroring
        // emit_optimized_unanchored_search: it advances to the next position whose first
        // character is in the class and falls through to `cont`. The caller emits the
        // body there via emit_choices, and the loop's continue-alternative provides
        // advance + rescan. At end-of-input the scan also falls through to `cont`,
        // where the body fails its bounds check and the loop terminates.
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table)(
            masm,
            scan_cp_offset,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            scan_advance_by,
            bounds_check_offset,
            &raw mut cont,
            &raw mut cont,
        );
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
    }

    /// Emitted from emit_optimized_unanchored_search (the Boyer-Moore seam). If the
    /// search body is Text(prefix) -> Choice(3 Texts) -- what a shared-prefix
    /// 3-way alternation factors into, e.g. /<script|<style|<link/ -- emits a
    /// skip_until_one_of_masked3 that fuses |bm|'s skip-table scan with a 3-way masked
    /// dispatch, routing every exit to one `cont`. Returns true if emitted, so the
    /// caller skips the bare table scan and falls through to emit_choices.
    pub unsafe fn emit_one_of_masked3_search(
        this: *mut Self,
        compiler: *mut Compiler,
        bm: *mut BoyerMooreLookahead,
    ) -> bool {
        if !(*V8_FLAGS.p()).regexp_simd_in_rc.to_bool() {
            return false;
        }
        // The op lowering only handles 1-byte (LATIN1) input.
        if !Compiler::one_byte(compiler) {
            return false;
        }
        if !RegExpMacroAssembler::can_read_unaligned(Compiler::macro_assembler(compiler)) {
            return false;
        }
        // Shape: alt0 = <wrapper> -> Text(prefix) -> Choice(3 forward Text alts),
        // what rationalize_consecutive_atoms produces for a shared-prefix 3-way
        // alternation (e.g. /<script|<style|<link/ -> '<' then (script|style|link)).
        // The window covers the prefix and the three alternatives' heads.
        let body = find_body_node_under_one_wrapper(
            (*ZoneList::<GuardedAlternative>::at((*this).alternatives, 0)).node(),
            std::ptr::null_mut::<*mut ActionNode>(),
        );
        let prefix: *mut TextNode = if !body.is_null() {
            ((**(body as *const *const NodeVtable)).as_text_node)(body)
        } else {
            std::ptr::null_mut::<TextNode>()
        };
        if prefix.is_null() || TextNode::read_backward(prefix) {
            return false;
        }
        let object = skip_eats_at_least_tags(SeqNode::on_success(prefix as *const SeqNode));
        let choice: *mut Self = ((**(object as *const *const NodeVtable)).as_choice_node)(object);
        if choice.is_null()
            || !((**(choice as *const *const NodeVtable)).as_loop_choice_node)(choice as *mut Node).is_null()
            || !((**(choice as *const *const NodeVtable)).as_negative_lookaround_choice_node)(choice as *mut Node)
                .is_null()
        {
            return false;
        }
        if ZoneList::<GuardedAlternative>::length(Self::alternatives(choice))
            != EMIT_ONE_OF_MASKED3_SEARCH_NUM_ALTERNATIVES
        {
            return false;
        }
        for i in 0..EMIT_ONE_OF_MASKED3_SEARCH_NUM_ALTERNATIVES {
            let guards = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(choice), i)).guards();
            if !guards.is_null() && ZoneList::<*mut Guard>::length(guards) != 0 {
                return false;
            }
            let object_2 = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(choice), i)).node();
            let alt: *mut TextNode = ((**(object_2 as *const *const NodeVtable)).as_text_node)(object_2);
            if alt.is_null() || TextNode::read_backward(alt) {
                return false;
            }
        }
        let prefix_len = TextNode::length(prefix);
        // The op loads a 4-char window at offset 0 (combined check) and another at
        // the prefix end (per-alt dispatch); both must be in bounds.
        if BoyerMooreLookahead::length(bm) < prefix_len.wrapping_add(EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS) {
            return false;
        }
        // bc0: the leading scan over BM's most discriminating lookahead position.
        let mut scan_offset: i32 = 0;
        let mut advance_by: i32 = 0;
        let mut table = Handle::<ByteArray>::new();
        let mut nibble_table = Handle::<ByteArray>::new();
        if !BoyerMooreLookahead::build_skip_table(
            bm,
            Compiler::macro_assembler(compiler),
            &raw mut scan_offset,
            &raw mut advance_by,
            &raw mut table,
            &raw mut nibble_table,
        ) {
            return false;
        }
        // QuickCheck masks: the combined (whole body) over the window at offset 0,
        // and each alternative's head over the window at the prefix end. cont-routing
        // makes these a prefilter only -- emit_choices does the real, priority-correct
        // match at a surviving candidate -- so loose over-approximations stay
        // correct.
        let possibly_at_start = false;
        rt::local!(combined = QuickCheckDetails::construct(EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS));
        TextNode::get_quick_check_details(prefix, combined, compiler, 0, possibly_at_start, COMBINED_BUDGET);
        if QuickCheckDetails::cannot_match(combined)
            || !QuickCheckDetails::rationalize(combined, Compiler::one_byte(compiler))
            || QuickCheckDetails::mask(combined) == 0
        {
            return false;
        }
        rt::local!(alt_qc, [QuickCheckDetails; 3]);
        QuickCheckDetails::construct(alt_qc as *mut QuickCheckDetails, EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS);
        QuickCheckDetails::construct((alt_qc as *mut QuickCheckDetails).add(1), EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS);
        QuickCheckDetails::construct((alt_qc as *mut QuickCheckDetails).add(2), EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS);
        for i in 0..EMIT_ONE_OF_MASKED3_SEARCH_NUM_ALTERNATIVES {
            let object_2 = (*ZoneList::<GuardedAlternative>::at(Self::alternatives(choice), i)).node();
            ((**(object_2 as *const *const NodeVtable)).get_quick_check_details)(
                object_2,
                (alt_qc as *mut QuickCheckDetails).offset(i as isize),
                compiler,
                0,
                possibly_at_start,
                ALT_BUDGET,
            );
            if QuickCheckDetails::cannot_match((alt_qc as *mut QuickCheckDetails).offset(i as isize))
                || !QuickCheckDetails::rationalize(
                    (alt_qc as *mut QuickCheckDetails).offset(i as isize),
                    Compiler::one_byte(compiler),
                )
                || QuickCheckDetails::mask((alt_qc as *mut QuickCheckDetails).offset(i as isize)) == 0
            {
                return false;
            }
        }
        // cont-routing: every exit (end-of-input and all three dispatch matches)
        // lands on `cont`; the op's internal advance loop rejects non-candidates in
        // SIMD. The caller falls through to EmitChoices, which matches the prefix +
        // alternation (with correct priority) at the surviving candidate.
        let masm = Compiler::macro_assembler(compiler);
        let mut cont = Label::new();
        let bounds = BoyerMooreLookahead::length(bm).wrapping_sub(1);
        let mut args = SkipUntilOneOfMasked3Args::new();
        args.bc0_cp_offset = scan_offset;
        args.bc0_advance_by = advance_by;
        args.bc0_table = table;
        args.bc0_nibble_table = nibble_table;
        args.bc1_bounds_check_offset = bounds;
        args.bc1_on_failure = &raw mut cont;
        args.bc1_cp_offset = 0;
        args.bc2_characters = QuickCheckDetails::value(combined);
        args.bc2_mask = QuickCheckDetails::mask(combined);
        args.bc3_by = 1;
        args.bc4_bounds_check_offset = bounds;
        args.bc4_cp_offset = prefix_len;
        args.bc5_characters = QuickCheckDetails::value(&raw const (*alt_qc)[0]);
        args.bc5_mask = QuickCheckDetails::mask(&raw const (*alt_qc)[0]);
        args.bc5_on_equal = &raw mut cont;
        args.bc6_characters = QuickCheckDetails::value(&raw const (*alt_qc)[1]);
        args.bc6_mask = QuickCheckDetails::mask(&raw const (*alt_qc)[1]);
        args.bc6_on_equal = &raw mut cont;
        args.bc7_characters = QuickCheckDetails::value(&raw const (*alt_qc)[2]);
        args.bc7_mask = QuickCheckDetails::mask(&raw const (*alt_qc)[2]);
        args.fallthrough_jump_target = &raw mut cont;
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked3)(masm, &raw const args);
        ((**(masm as *const *const RegExpMacroAssemblerVtable)).bind)(masm, &raw mut cont);
        true
    }
}

/// The op dispatches three ways.
pub const EMIT_ONE_OF_MASKED3_SEARCH_NUM_ALTERNATIVES: i32 = 3;

/// The op loads a 4-char window at offset 0 (combined check) and another at
/// the prefix end (per-alt dispatch); both must be in bounds.
pub const EMIT_ONE_OF_MASKED3_SEARCH_SKIP_CHARS: i32 = 4;

/// recurse prefix -> Choice
pub const COMBINED_BUDGET: i32 = 4;

/// each alt is a plain Text
pub const ALT_BUDGET: i32 = 1;

impl ChoiceNode {
    /// For a greedy one-byte character-class body, emit a single skip_until_char /
    /// skip_until_char_or_char / skip_until_char_and scan over its exit set in place of
    /// the per-iteration body + back-edge (landing on |exit|), and return true.
    /// The caller keeps the surrounding loop frame. False if not fusible.
    pub unsafe fn maybe_emit_fixed_length_consume_scan(
        this: *mut Self,
        compiler: *mut Compiler,
        exit: *mut Label,
        text_length: i32,
    ) -> bool {
        // Called from emit_fixed_length_loop. If the greedy loop body is a character
        // class [B], replace the per-iteration body + back-edge with a single forward
        // scan over its exit set (the complement of B: the chars that end the loop),
        // landing on |exit|; return true. The op follows the exit-set shape via
        // emit_skip_until_small_char_set (skip_until_char / skip_until_char_and /
        // skip_until_char_or_char). A larger exit set falls through to the generic loop.
        //
        // The caller keeps the fixed-length-loop frame (pushed start +
        // check_fixed_length_loop step-back), so this replaces only the forward scan: no
        // atomicity precondition on the continuation is needed.
        if !(*V8_FLAGS.p()).regexp_simd_in_rc.to_bool() {
            return false;
        }
        // The scan compares single code units and advances by one. Only a two-byte
        // subject under /u or /v is unsafe: there a class can match a supplementary
        // code point (a surrogate pair), so the loop's one-code-unit step-back could
        // land mid-pair. One-byte subjects (latin1, all BMP) and non-unicode two-byte
        // subjects (each code unit independent) are both fine.
        if !Compiler::one_byte(compiler) && is_either_unicode(Node::flags(this as *const Node)) {
            return false;
        }
        let loop_: *mut LoopChoiceNode =
            ((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node);
        if loop_.is_null() || LoopChoiceNode::read_backward(loop_) {
            return false;
        }
        // The body is alternative 0 (alternative 1 is the continuation). Counted
        // quantifiers carry guards that need per-iteration bookkeeping.
        let body_alt = *ZoneList::<GuardedAlternative>::at((*this).alternatives, 0);
        if !body_alt.guards().is_null() && ZoneList::<*mut Guard>::length(body_alt.guards()) != 0 {
            return false;
        }
        // Body must be a single character class, so "matches the body" is "in the
        // class" and the loop ends on its complement.
        let object = body_alt.node();
        let body: *mut TextNode = ((**(object as *const *const NodeVtable)).as_text_node)(object);
        if body.is_null() || TextNode::read_backward(body) {
            return false;
        }
        if ZoneList::<TextElement>::length(TextNode::elements(body)) != 1 {
            return false;
        }
        let el = *ZoneList::<TextElement>::at(TextNode::elements(body), 0);
        if !matches!(el.text_type(), TextType::CLASS_RANGES) {
            return false;
        }
        // The class must be the whole iteration. The check above only inspects the
        // first node, so a body that keeps consuming past it (e.g. /(?:.z)+/) has a
        // text_length above one and cannot be fused into a single-unit scan.
        if text_length != 1 {
            return false;
        }
        let cr = el.class_ranges();
        // The loop ends on the first char the body does not match, so the exit set is
        // the complement of [B]'s match set. A class stores positive ranges plus a
        // negate flag, so the complement is:
        //   [c...]  (positive): body matches the ranges  -> exit = Negate(ranges)
        //   [^c...] (negated):  body matches the rest    -> exit = ranges
        // Work on a copy; Canonicalize/Negate mutate, and the ranges are shared with
        // the AST.
        let mut exit_set = Zone::make::<ZoneList<CharacterRange>>(
            Node::zone(this as *const Node),
            ZoneList::<CharacterRange>::new(2, Node::zone(this as *const Node)),
        );
        ZoneList::<CharacterRange>::add_all(
            exit_set,
            ClassRanges::ranges(cr, Node::zone(this as *const Node)),
            Node::zone(this as *const Node),
        );
        CharacterRange::canonicalize(exit_set);
        if !ClassRanges::is_negated(cr) {
            let negated = Zone::make::<ZoneList<CharacterRange>>(
                Node::zone(this as *const Node),
                ZoneList::<CharacterRange>::new(2, Node::zone(this as *const Node)),
            );
            CharacterRange::negate(exit_set, negated, Node::zone(this as *const Node));
            exit_set = negated;
        }
        // Collect up to two exit chars within the subject's code-unit range; a larger
        // set has no single-op scan. Clamping to the code-unit max here subsumes a
        // clamp_to_one_byte step and covers 2-byte subjects.
        let max_char = max_code_unit(Compiler::one_byte(compiler));
        let mut chars = rt::room!([u32; 2]);
        let count = collect_small_char_set(exit_set, max_char, &raw mut chars as *mut u32);
        if count == CHAR_SET_TOO_LARGE {
            return false;
        }
        if count == 0 {
            // Body matches everything: never stops.
            return false;
        }
        // The scan reads the current position and steps forward one code unit; only
        // that position must be in bounds.
        let scan_cp_offset: i32 = 0;
        let scan_advance_by: i32 = 1;
        let bounds_check_offset: i32 = 0;
        // Both exits target |exit|: on a stop char the position is left there for the
        // continuation, at end-of-input at the greedy maximum; the caller's step-back
        // walks back from either. See the skip_until* position contract in
        // regexp-macro-assembler.h.
        emit_skip_until_small_char_set(
            Compiler::macro_assembler(compiler),
            Compiler::one_byte(compiler),
            scan_cp_offset,
            scan_advance_by,
            &raw mut chars as *const u32,
            count,
            bounds_check_offset,
            exit,
            exit,
        );
        true
    }

    /// Emits the choice as a dispatch over a shared masked quick-check value
    /// when all alternatives agree on the mask; nullopt if not eligible.
    /// Attempts to emit this choice as a masked-value dispatch instead of the
    /// linear alternative chain in emit_choices.  Eligible when every
    /// alternative's first-load quick check rationalizes to the SAME mask over
    /// the preloaded word: the masked input then selects the only group of
    /// alternatives that can possibly match, because a quick check's
    /// (mask, value) pair is a necessary condition for its alternative.  Two
    /// consequences replace the linear chain:
    ///
    /// - Selection costs one masked compare per DISTINCT value (a group), not
    ///   one per alternative.
    /// - On a selected alternative's failure, only same-value alternatives
    ///   remain viable; once the group is exhausted the whole choice
    ///   backtracks, skipping the remaining alternatives' quick checks
    ///   entirely.
    ///
    /// Match priority is preserved: within a group, alternatives are tried in
    /// their original order; across groups, the masked value is mutually
    /// exclusive, so skipped alternatives could not have matched.
    ///
    /// Returns the emission result if the dispatch was emitted, nullopt if the
    /// choice is not eligible (the caller falls through to the linear chain).
    pub unsafe fn try_emit_masked_value_dispatch(
        this: *mut Self,
        compiler: *mut Compiler,
        alt_gens: *mut AlternativeGenerationList,
        trace: *mut Trace,
        preload: *mut PreloadState,
    ) -> optional<EmitResult> {
        if !(*V8_FLAGS.p()).regexp_masked_dispatch.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !((**(this as *const *const NodeVtable)).as_loop_choice_node)(this as *mut Node).is_null() {
            return optional::from_nullopt_t(NULLOPT);
        }
        let choice_count = ZoneList::<GuardedAlternative>::length((*this).alternatives);
        if choice_count < MIN_ALTERNATIVES {
            return optional::from_nullopt_t(NULLOPT);
        }
        let assembler = Compiler::macro_assembler(compiler);
        let preload_characters = (*preload).preload_characters;
        if preload_characters == 0 {
            return optional::from_nullopt_t(NULLOPT);
        }
        if preload_characters != 1 && !RegExpMacroAssembler::can_read_unaligned(assembler) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let not_at_start = matches!(Trace::at_start(trace), TriBool::FALSE_VALUE);
        // The bounds check below covers eats_at_least characters, so a failing
        // check rules out every alternative (see also Node::emit_quick_check).
        let eats_at_least = Node::eats_at_least(this as *mut Node, not_at_start) as i32;
        if eats_at_least < preload_characters {
            return optional::from_nullopt_t(NULLOPT);
        }
        // Compute one rationalized (mask, value) per alternative and require a
        // common mask.  The masks and values returned by Rationalize are already
        // restricted to the bits the preload can produce (see
        // QuickCheckDetails::rationalize), so equal masks compare like the
        // emitted operations would.
        let mut common_mask: u32 = 0;
        rt::object!(SmallVector<u32, 16>, values = <SmallVector<u32, 16>>::construct());
        for i in 0..choice_count {
            let alternative = *ZoneList::<GuardedAlternative>::at((*this).alternatives, i);
            if !alternative.guards().is_null() && ZoneList::<*mut Guard>::length(alternative.guards()) != 0 {
                return optional::from_nullopt_t(NULLOPT);
            }
            let alt_gen = AlternativeGenerationList::at(alt_gens, i);
            QuickCheckDetails::set_characters(&raw mut (*alt_gen).quick_check_details, preload_characters);
            let details = &raw mut (*alt_gen).quick_check_details;
            let object = alternative.node();
            ((**(object as *const *const NodeVtable)).get_quick_check_details)(
                object,
                details,
                compiler,
                0,
                not_at_start,
                Node::RECURSION_BUDGET,
            );
            if QuickCheckDetails::cannot_match(details) {
                return optional::from_nullopt_t(NULLOPT);
            }
            if !QuickCheckDetails::rationalize(details, Compiler::one_byte(compiler)) {
                return optional::from_nullopt_t(NULLOPT);
            }
            if i == 0 {
                common_mask = QuickCheckDetails::mask(details);
            } else if QuickCheckDetails::mask(details) != common_mask {
                return optional::from_nullopt_t(NULLOPT);
            }
            <SmallVector<u32, 16>>::push_back(values, QuickCheckDetails::value(details));
        }
        if common_mask == 0 {
            return optional::from_nullopt_t(NULLOPT);
        }
        // Group alternatives by value, preserving the order of first occurrence
        // (and, within a group, alternative order).  Alternatives sharing a value
        // need not be adjacent: the ones in between cannot match when the shared
        // value did, so skipping them is priority-safe.
        // The distinct masked values, in first-occurrence order; one group per entry.
        rt::object!(SmallVector<u32, 16>, group_values = <SmallVector<u32, 16>>::construct());
        // Per alternative, the index into |group_values| of its value's group.
        rt::object!(SmallVector<i32, 16>, group_of_alt = <SmallVector<i32, 16>>::construct());
        for i in 0..choice_count {
            let value = *<SmallVector<u32, 16>>::index(values, i as usize);
            let mut group_index: i32 = -1;
            for j in 0..<SmallVector<u32, 16>>::size(group_values) {
                if *<SmallVector<u32, 16>>::index(group_values, j) == value {
                    group_index = j as i32;
                    break;
                }
            }
            if group_index < 0 {
                group_index = <SmallVector<u32, 16>>::size(group_values) as i32;
                <SmallVector<u32, 16>>::push_back(group_values, value);
            }
            <SmallVector<i32, 16>>::push_back(group_of_alt, group_index);
        }
        let group_count = <SmallVector<u32, 16>>::size(group_values) as i32;
        if group_count < MIN_GROUPS {
            return optional::from_nullopt_t(NULLOPT);
        }
        let floating =
            FloatingAlternatives::new((*this).alternatives, !matches!(Trace::parked_grant(trace), ParkedGrant::None));
        // Preload the word if the trace has not already; the bounds check covers
        // the minimum any alternative eats (mirrors Node::emit_quick_check).
        if Trace::characters_preloaded(trace) != preload_characters {
            let cp_offset = Trace::cp_offset(trace);
            RegExpMacroAssembler::load_current_character(
                assembler,
                cp_offset,
                Trace::backtrack(trace),
                !(*preload).preload_has_checked_bounds,
                preload_characters,
                RegExpMacroAssembler::calculate_bounds_check_offset(assembler, cp_offset, eats_at_least),
            );
        }
        // The dispatch: one fused masked compare per group; no group matching
        // means no alternative can match.
        // Label is not copyable and, on some architectures, not movable, so store
        // pointers to zone-allocated labels rather than labels by value.
        let mut group_labels =
            ZoneVector::<*mut Label>::with_size_usize_zone(group_count as usize, Node::zone(this as *const Node));
        for g in 0..group_count {
            *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize) =
                Zone::make::<Label>(Node::zone(this as *const Node), Label::new());
        }
        // Bits the preload can produce (mirrors Node::emit_quick_check's masking).
        let load_mask: u32 = if preload_characters == 1 {
            self::char_mask(Compiler::one_byte(compiler))
        } else if preload_characters == 2 && Compiler::one_byte(compiler) {
            0xffff
        } else {
            0xffffffff
        };
        // The bits on which the group values differ select the group; the
        // remaining value bits are common to all groups.  When there are enough
        // groups and the differing bits span a small window, dispatch through a
        // jump table on that window instead of the compare chain.
        //
        // Three quantities drive the table: |value_diff| bounds the window (the
        // contiguous bit range in which any two groups differ); |common_mask|
        // says which bits within that window actually constrain the value (the
        // rest are don't-cares that repeat a group across several indices); and
        // the fill loop below replicates each group over its don't-care bits.
        //
        // Example: groups {0x41, 0x43, 0x61} under common_mask 0xFF differ only
        // in bits 1 and 5, so value_diff = 0x22, table_shift = 1, table_bits = 5
        // (a 32-entry table indexed by bits 1..5).  The common_mask bits outside
        // the window (0xFF & ~0x3E = 0xC1) are constant across groups and are
        // checked once up front (pre_mask); the table resolves the rest.
        let mut value_diff: u32 = 0;
        for g in 1..group_count {
            value_diff |= *<SmallVector<u32, 16>>::index(group_values, g as usize)
                ^ *<SmallVector<u32, 16>>::index(group_values, 0);
        }
        let mut table_shift: i32 = 0;
        let mut table_bits: i32 = 0;
        if ((**(assembler as *const *const RegExpMacroAssemblerVtable)).can_table_switch_on_bits)(assembler)
            && group_count >= MIN_GROUPS_FOR_TABLE_SWITCH
            && value_diff != 0
        {
            table_shift = count_trailing_zeros_u32(value_diff) as i32;
            table_bits =
                32u32.wrapping_sub(count_leading_zeros_u32(value_diff)).wrapping_sub(table_shift as u32) as i32;
            if table_bits > MAX_TABLE_SWITCH_BITS {
                table_bits = 0;
            }
        }
        // Zone-allocated for the error path: body emission below can bail out
        // before the table data referencing this label is emitted.
        let table_label: *mut Label = if table_bits > 0 {
            Zone::make::<Label>(Node::zone(this as *const Node), Label::new())
        } else {
            std::ptr::null_mut::<Label>()
        };
        rt::object!(SmallVector<*mut Label, 64>, table = <SmallVector<*mut Label, 64>>::construct_7());
        let mut no_group = Label::new();
        if table_bits > 0 {
            let table_size: i32 = 1i32.wrapping_shl(table_bits as u32);
            let index_mask = table_size.wrapping_sub(1) as u32;
            let span_mask = index_mask.wrapping_shl(table_shift as u32);
            // known_mask/known_value hold the bits, and their values, that a prior
            // quick check on this path already proved.
            let mut known_mask: u32 = 0;
            let mut known_value: u32 = 0;
            let prior = Trace::quick_check_performed(trace) as *const QuickCheckDetails;
            if !prior.is_null() {
                let char_mask = self::char_mask(Compiler::one_byte(compiler));
                let bits_per_char: i32 = if Compiler::one_byte(compiler) { 8 } else { 16 };
                let mut i: i32 = 0;
                while i < QuickCheckDetails::characters(prior) && i < preload_characters {
                    let pos = QuickCheckDetails::positions_const(prior, i);
                    known_mask |= ((*pos).mask & char_mask).wrapping_shl(i.wrapping_mul(bits_per_char) as u32);
                    known_value |= ((*pos).value & char_mask).wrapping_shl(i.wrapping_mul(bits_per_char) as u32);
                    i += 1;
                }
            }
            // Constrained bits outside the index window need a separate check.  Of
            // those, drop the ones a prior quick check already pinned to the value
            // we would test: known_mask picks the proven bits, and clearing where
            // known_value disagrees with group_values[0] leaves only the redundant
            // ones, which are removed from pre_mask.
            let mut pre_mask = common_mask & !span_mask;
            pre_mask &= !(known_mask & !(known_value ^ *<SmallVector<u32, 16>>::index(group_values, 0)));
            if pre_mask != 0 {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
                    assembler,
                    *<SmallVector<u32, 16>>::index(group_values, 0) & pre_mask,
                    pre_mask,
                    &raw mut no_group,
                );
            }
            // Within the window, the masked bits select the group; the remaining
            // (free) bits are unconstrained, so a group occupies every index formed
            // by its masked bits OR any combination of the free bits.
            let masked_index_bits = common_mask.wrapping_shr(table_shift as u32) & index_mask;
            let free_bits = index_mask & !masked_index_bits;
            <SmallVector<*mut Label, 64>>::resize_no_init(table, table_size as usize);
            for idx in 0..table_size {
                *<SmallVector<*mut Label, 64>>::index(table, idx as usize) = &raw mut no_group;
            }
            for g in 0..group_count {
                let group_bits = (*<SmallVector<u32, 16>>::index(group_values, g as usize))
                    .wrapping_shr(table_shift as u32)
                    & masked_index_bits;
                // Enumerate the submasks of free_bits (including 0) to visit only this
                // group's entries, rather than scanning the whole table per group.
                let mut sub = free_bits;
                loop {
                    *<SmallVector<*mut Label, 64>>::index(table, (group_bits | sub) as usize) =
                        *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize);
                    if sub == 0 {
                        break;
                    }
                    sub = sub.wrapping_sub(1) & free_bits;
                }
            }
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).table_switch_on_bits)(
                assembler,
                table_shift,
                table_size,
                table_label,
            );
            // The table dispatches with an indirect jump, so its targets need jump-
            // target landing pads under control-flow integrity (bind_jump_target).
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(
                assembler,
                &raw mut no_group,
            );
        } else {
            // If the mask already covers every bit the load can produce, the AND is
            // a no-op and a plain character compare suffices.
            let need_mask = (common_mask & load_mask) != load_mask;
            for g in 0..group_count {
                if need_mask {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
                        assembler,
                        *<SmallVector<u32, 16>>::index(group_values, g as usize),
                        common_mask,
                        *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize),
                    );
                } else {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_character)(
                        assembler,
                        *<SmallVector<u32, 16>>::index(group_values, g as usize),
                        *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize),
                    );
                }
            }
        }
        // A null backtrack target means Backtrack; go_to handles that.
        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(assembler, Trace::backtrack(trace));
        // Group bodies: full checks in original alternative order, chained
        // within the group; the last alternative of a group backtracks like the
        // last alternative of the linear chain (keeping the outer trace's
        // backtrack and any parked grant).
        let new_flush_budget = Trace::flush_budget(trace) / choice_count;
        let mut chain_labels =
            ZoneVector::<*mut Label>::with_size_usize_zone(choice_count as usize, Node::zone(this as *const Node));
        for i in 0..choice_count {
            *ZoneVector::<*mut Label>::index(&raw mut chain_labels, i as usize) =
                Zone::make::<Label>(Node::zone(this as *const Node), Label::new());
        }
        for g in 0..group_count {
            // The table path reaches the group bodies through an indirect jump, so
            // they need jump-target landing pads under control-flow integrity; the
            // compare chain reaches them by a direct branch and does not.
            if table_bits > 0 {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(
                    assembler,
                    *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize),
                );
            } else {
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                    assembler,
                    *ZoneVector::<*mut Label>::index(&raw mut group_labels, g as usize),
                );
            }
            let mut last_in_group: i32 = -1;
            let mut i = choice_count - 1;
            while i >= 0 {
                if *<SmallVector<i32, 16>>::index(group_of_alt, i as usize) == g {
                    last_in_group = i;
                    break;
                }
                i -= 1;
            }
            for i in 0..choice_count {
                if *<SmallVector<i32, 16>>::index(group_of_alt, i as usize) != g {
                    continue;
                }
                let mut new_trace = Trace::new_copy(trace);
                if floating.has_sibling(i) {
                    Trace::reset_parked_grant(&raw mut new_trace);
                }
                Trace::set_characters_preloaded(&raw mut new_trace, preload_characters);
                Trace::set_bound_checked_up_to(&raw mut new_trace, preload_characters);
                // The dispatch compare already established this alternative's
                // rationalized quick check, so its body need not repeat it.
                Trace::set_quick_check_performed(
                    &raw mut new_trace,
                    &raw mut (*AlternativeGenerationList::at(alt_gens, i)).quick_check_details,
                );
                if (*this).not_at_start {
                    Trace::set_at_start(&raw mut new_trace, TriBool::FALSE_VALUE);
                }
                if i != last_in_group {
                    Trace::set_backtrack(
                        &raw mut new_trace,
                        *ZoneVector::<*mut Label>::index(&raw mut chain_labels, i as usize),
                    );
                }
                if Trace::has_any_actions(&raw const new_trace) {
                    Trace::set_flush_budget(&raw mut new_trace, new_flush_budget);
                }
                let object = (*ZoneList::<GuardedAlternative>::at((*this).alternatives, i)).node();
                let result: EmitResult =
                    ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut new_trace);
                if result.is_error() {
                    return optional::from_v(result);
                }
                if i != last_in_group {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                        assembler,
                        *ZoneVector::<*mut Label>::index(&raw mut chain_labels, i as usize),
                    );
                    // The intra-group retry re-reads the preloaded word, which the
                    // failed alternative may have invalidated via nested emission;
                    // reload for the next alternative's elided checks.
                    RegExpMacroAssembler::load_current_character(
                        assembler,
                        Trace::cp_offset(trace),
                        std::ptr::null_mut::<Label>(),
                        false,
                        preload_characters,
                        RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                    );
                }
            }
        }
        // All dispatch targets are bound now; emit the table data. The group
        // bodies above never fall through past their last emitted instruction.
        if table_bits > 0 {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).emit_table_switch_table)(
                assembler,
                table_label,
                vector_of::<SmallVector<*mut Label, 64>, *mut Label>(table).to_label_ptr_vector(),
            );
        }
        (*preload).preload_is_current = false;
        optional::from_v(EmitResult::success())
    }
}

pub const MIN_ALTERNATIVES: i32 = 4;

pub const MIN_GROUPS: i32 = 3;

/// The bits on which the group values differ select the group; the
/// remaining value bits are common to all groups.  When there are enough
/// groups and the differing bits span a small window, dispatch through a
/// jump table on that window instead of the compare chain.
///
/// Three quantities drive the table: |value_diff| bounds the window (the
/// contiguous bit range in which any two groups differ); |common_mask|
/// says which bits within that window actually constrain the value (the
/// rest are don't-cares that repeat a group across several indices); and
/// the fill loop below replicates each group over its don't-care bits.
///
/// Example: groups {0x41, 0x43, 0x61} under common_mask 0xFF differ only
/// in bits 1 and 5, so value_diff = 0x22, table_shift = 1, table_bits = 5
/// (a 32-entry table indexed by bits 1..5).  The common_mask bits outside
/// the window (0xFF & ~0x3E = 0xC1) are constant across groups and are
/// checked once up front (pre_mask); the table resolves the rest.
pub const MIN_GROUPS_FOR_TABLE_SWITCH: i32 = 6;

/// Up to 64 entries.
pub const MAX_TABLE_SWITCH_BITS: i32 = 6;

impl ChoiceNode {
    pub unsafe fn emit_choices(
        this: *mut Self,
        compiler: *mut Compiler,
        alt_gens: *mut AlternativeGenerationList,
        first_choice: i32,
        trace: *mut Trace,
        preload: *mut PreloadState,
        body_parked_grant: ParkedGrant,
    ) -> EmitResult {
        let macro_assembler = Compiler::macro_assembler(compiler);
        Self::set_up_pre_load(this, compiler, trace, preload);
        if first_choice == 0 {
            let mut dispatched = Self::try_emit_masked_value_dispatch(this, compiler, alt_gens, trace, preload);
            if dispatched.to_bool() {
                return *optional::<EmitResult>::deref_mut(&raw mut dispatched);
            }
        }
        // For now we just call all choices one after the other.  The idea ultimately
        // is to use the Dispatch table to try only the relevant ones.
        let choice_count = ZoneList::<GuardedAlternative>::length((*this).alternatives);
        let new_flush_budget: i32 = rt::div(Trace::flush_budget(trace), choice_count);
        let quick_check_flags =
            (*V8_FLAGS.p()).regexp_optimization.to_bool() && (*V8_FLAGS.p()).regexp_quick_check.to_bool();
        // Landing stub for parked loop-exit backtracks from the body's inline
        // emission; see its use below and the binding after the loop.
        rt::scoped!(NonAssertingLabel, parked_reentry = NonAssertingLabel::new(compiler));
        let floating =
            FloatingAlternatives::new((*this).alternatives, !matches!(Trace::parked_grant(trace), ParkedGrant::None));
        for i in first_choice..choice_count {
            let is_last = i == choice_count - 1;
            let fall_through_on_failure = !is_last;
            let alternative = *ZoneList::<GuardedAlternative>::at((*this).alternatives, i);
            let alt_gen = AlternativeGenerationList::at(alt_gens, i);
            QuickCheckDetails::set_characters(&raw mut (*alt_gen).quick_check_details, (*preload).preload_characters);
            let guards = alternative.guards();
            let guard_count: i32 = if guards.is_null() { 0 } else { ZoneList::<*mut Guard>::length(guards) };
            let mut new_trace = Trace::new_copy(trace);
            if floating.has_sibling(i) {
                Trace::reset_parked_grant(&raw mut new_trace);
            }
            Trace::set_characters_preloaded(
                &raw mut new_trace,
                if (*preload).preload_is_current { (*preload).preload_characters } else { 0 },
            );
            if (*preload).preload_has_checked_bounds {
                Trace::set_bound_checked_up_to(&raw mut new_trace, (*preload).preload_characters);
            }
            QuickCheckDetails::clear(Trace::quick_check_performed(&raw mut new_trace));
            if (*this).not_at_start {
                Trace::set_at_start(&raw mut new_trace, TriBool::FALSE_VALUE);
            }
            if !is_last {
                // Parked loop-exit backtracks arrive with the position moved,
                // invalidating the preload register and bounds guarantee the next
                // alternative may assume; route them through a checked reload.
                if !matches!(body_parked_grant, ParkedGrant::None) {
                    // The grant is only ever set on the two-alternative search loop, so
                    // the granted alternative is the body at index 0.
                    Trace::set_backtrack(&raw mut new_trace, &raw mut parked_reentry as *mut Label);
                    Trace::set_parked_grant(&raw mut new_trace, body_parked_grant);
                } else {
                    Trace::set_backtrack(&raw mut new_trace, &raw mut (*alt_gen).after as *mut Label);
                }
            }
            (*alt_gen).expects_preload = (*preload).preload_is_current;
            let mut generate_full_check_inline = false;
            if quick_check_flags
                && ((**(this as *const *const ChoiceNodeVtable)).try_to_emit_quick_check_for_alternative)(this, i == 0)
                && Node::emit_quick_check(
                    alternative.node(),
                    compiler,
                    trace,
                    &raw mut new_trace,
                    (*preload).preload_has_checked_bounds,
                    &raw mut (*alt_gen).possible_success as *mut Label,
                    &raw mut (*alt_gen).quick_check_details,
                    fall_through_on_failure,
                    this,
                )
            {
                // Quick check was generated for this choice.
                (*preload).preload_is_current = true;
                (*preload).preload_has_checked_bounds = true;
                // If we generated the quick check to fall through on possible success,
                // we now need to generate the full check inline.
                if !fall_through_on_failure {
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                        macro_assembler,
                        &raw mut (*alt_gen).possible_success as *mut Label,
                    );
                    Trace::set_quick_check_performed(&raw mut new_trace, &raw mut (*alt_gen).quick_check_details);
                    Trace::set_characters_preloaded(&raw mut new_trace, (*preload).preload_characters);
                    Trace::set_bound_checked_up_to(&raw mut new_trace, (*preload).preload_characters);
                    generate_full_check_inline = true;
                }
            } else if QuickCheckDetails::cannot_match(&raw const (*alt_gen).quick_check_details) {
                if !fall_through_on_failure {
                    ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                        macro_assembler,
                        Trace::backtrack(trace),
                    );
                }
                continue;
            } else {
                // No quick check was generated.  Put the full code here.
                // If this is not the first choice then there could be slow checks from
                // previous cases that go here when they fail.  There's no reason to
                // insist that they preload characters since the slow check we are about
                // to generate probably can't use it.
                if i != first_choice {
                    (*alt_gen).expects_preload = false;
                    Trace::invalidate_current_character(&raw mut new_trace);
                }
                generate_full_check_inline = true;
            }
            if generate_full_check_inline {
                if Trace::has_any_actions(&raw const new_trace) {
                    Trace::set_flush_budget(&raw mut new_trace, new_flush_budget);
                }
                for j in 0..guard_count {
                    Self::generate_guard(
                        this,
                        macro_assembler,
                        *ZoneList::<*mut Guard>::at(guards, j),
                        &raw mut new_trace,
                    );
                }
                let object = alternative.node();
                let r: EmitResult =
                    ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut new_trace);
                if r.is_error() {
                    return r;
                }
                (*preload).preload_is_current = false;
            }
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                macro_assembler,
                &raw mut (*alt_gen).after as *mut Label,
            );
        }
        if parked_reentry.base.is_linked() {
            // Re-establish the preload register and bounds guarantee with a checked
            // reload before re-entering the advance-and-retry alternative (a parked
            // position can be as far as the subject end).  Running out of input
            // here ends the search: the reload width is bounded by the choice's
            // eats_at_least, so every later attempt runs out of input as well.  With
            // preload width zero there is no contract to re-establish.
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                macro_assembler,
                &raw mut parked_reentry as *mut Label,
            );
            if (*preload).preload_characters > 0 {
                let mut out_of_input = Label::new();
                RegExpMacroAssembler::load_current_character(
                    macro_assembler,
                    Trace::cp_offset(trace),
                    &raw mut out_of_input,
                    true,
                    (*preload).preload_characters,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut (*AlternativeGenerationList::at(alt_gens, 0)).after as *mut Label,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                    macro_assembler,
                    &raw mut out_of_input,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    Trace::backtrack(trace),
                ); // Backtracks if null.
            } else {
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut (*AlternativeGenerationList::at(alt_gens, 0)).after as *mut Label,
                );
            }
        }
        EmitResult::success()
    }

    pub unsafe fn emit_out_of_line_continuation(
        this: *mut Self,
        compiler: *mut Compiler,
        trace: *mut Trace,
        alternative: GuardedAlternative,
        alt_gen: *mut AlternativeGeneration,
        preload_characters: i32,
        next_expects_preload: bool,
        parked_grant: ParkedGrant,
    ) -> EmitResult {
        if !(*alt_gen).possible_success.base.is_linked() {
            return EmitResult::success();
        }
        let macro_assembler = Compiler::macro_assembler(compiler);
        ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
            macro_assembler,
            &raw mut (*alt_gen).possible_success as *mut Label,
        );
        let mut out_of_line_trace = Trace::new_copy(trace);
        Trace::set_characters_preloaded(&raw mut out_of_line_trace, preload_characters);
        Trace::set_quick_check_performed(&raw mut out_of_line_trace, &raw mut (*alt_gen).quick_check_details);
        if (*this).not_at_start {
            Trace::set_at_start(&raw mut out_of_line_trace, TriBool::FALSE_VALUE);
        }
        let guards = alternative.guards();
        let guard_count: i32 = if guards.is_null() { 0 } else { ZoneList::<*mut Guard>::length(guards) };
        rt::scoped!(NonAssertingLabel, reload_current_char = NonAssertingLabel::new(compiler));
        rt::scoped!(NonAssertingLabel, parked_landing = NonAssertingLabel::new(compiler));
        if !matches!(parked_grant, ParkedGrant::None) {
            // Parked loop-exit backtracks arrive with the position moved -- up to and
            // including the subject end (a Disjoint or Boundary continuation can fail
            // at the end, unlike AT_END).  That invalidates the preload register and
            // bounds guarantee the next alternative may assume; route everything
            // through a checked landing stub.
            Trace::set_backtrack(&raw mut out_of_line_trace, &raw mut parked_landing as *mut Label);
            Trace::set_parked_grant(&raw mut out_of_line_trace, parked_grant);
        } else if next_expects_preload {
            // reload_current_char is a pure forwarder to alt_gen->after: it reloads
            // relative to the current position.
            Trace::set_backtrack(&raw mut out_of_line_trace, &raw mut reload_current_char as *mut Label);
        } else {
            Trace::set_backtrack(&raw mut out_of_line_trace, &raw mut (*alt_gen).after as *mut Label);
        }
        for j in 0..guard_count {
            Self::generate_guard(
                this,
                macro_assembler,
                *ZoneList::<*mut Guard>::at(guards, j),
                &raw mut out_of_line_trace,
            );
        }
        let object = alternative.node();
        let r: EmitResult =
            ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut out_of_line_trace);
        if r.is_error() {
            return r;
        }
        if !matches!(parked_grant, ParkedGrant::None) {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                macro_assembler,
                &raw mut parked_landing as *mut Label,
            );
            if preload_characters > 0 {
                // Checked reload; running out of input here ends the search (the
                // reload width is bounded by the choice's eats_at_least, so every
                // later attempt runs out of input as well).
                let mut out_of_input = Label::new();
                RegExpMacroAssembler::load_current_character(
                    macro_assembler,
                    Trace::cp_offset(trace),
                    &raw mut out_of_input,
                    true,
                    preload_characters,
                    RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut (*alt_gen).after as *mut Label,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                    macro_assembler,
                    &raw mut out_of_input,
                );
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    Trace::backtrack(trace),
                ); // Backtracks if null.
            } else {
                // Preload width zero: there is no preload contract to re-establish,
                // and the next alternative checks its own bounds.
                ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                    macro_assembler,
                    &raw mut (*alt_gen).after as *mut Label,
                );
            }
        } else if next_expects_preload {
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                macro_assembler,
                &raw mut reload_current_char as *mut Label,
            );
            // Reload the current character, since the next quick check expects
            // that.  We don't need to check bounds here because we only get into
            // this code through a quick check which already did the checked load.
            RegExpMacroAssembler::load_current_character(
                macro_assembler,
                Trace::cp_offset(trace),
                std::ptr::null_mut::<Label>(),
                false,
                preload_characters,
                RegExpMacroAssembler::DEFAULT_BOUNDS_CHECK_OFFSET,
            );
            ((**(macro_assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                macro_assembler,
                &raw mut (*alt_gen).after as *mut Label,
            );
        }
        EmitResult::success()
    }
}

impl ActionNode {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        let limit_result = Node::limit_versions(this as *mut Node, compiler, trace);
        if matches!(limit_result, LimitResult::DONE) {
            return EmitResult::success();
        }
        if matches!(limit_result, LimitResult::FAILED) {
            return EmitResult::error();
        }
        let _rc = rt::scoped(RecursionCheck::new(compiler));
        match (*this).action_type {
            // Start with the actions we know how to defer. These are just recorded in
            // the new trace, no code is emitted right now.  (If we backtrack then we
            // don't have to perform and undo these actions.)
            ActionType::STORE_POSITION
            | ActionType::RESTORE_POSITION
            | ActionType::INCREMENT_REGISTER
            | ActionType::SET_REGISTER_FOR_LOOP
            | ActionType::CLEAR_CAPTURES => {
                let mut new_trace = Trace::new_copy(trace);
                Trace::add_action(&raw mut new_trace, this);
                let object = SeqNode::on_success(this as *const SeqNode);
                let r: EmitResult =
                    ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut new_trace);
                if r.is_error() {
                    return r;
                }
            }
            ActionType::EATS_AT_LEAST => {
                let object = SeqNode::on_success(this as *const SeqNode);
                let r: EmitResult = ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
                if r.is_error() {
                    return r;
                }
            }
            // We don't yet have the ability to defer these.
            ActionType::BEGIN_POSITIVE_SUBMATCH | ActionType::BEGIN_NEGATIVE_SUBMATCH => {
                if !Trace::is_trivial(trace) {
                    // Complex situation: Flush the trace state to the assembler and
                    // generate a generic version of this action.  This call will
                    // recurse back to the else clause here.
                    return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
                } else {
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(
                        assembler,
                        (*this).data.u_submatch.current_position_register,
                        0,
                    );
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).write_stack_pointer_to_register)(
                        assembler,
                        (*this).data.u_submatch.stack_pointer_register,
                    );
                    let object = SeqNode::on_success(this as *const SeqNode);
                    let r: EmitResult = ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
                    if r.is_error() {
                        return r;
                    }
                }
            }
            ActionType::EMPTY_MATCH_CHECK => {
                let start_pos_reg = (*(*this).data.u_empty_match_check()).start_register;
                let mut stored_pos: i32 = 0;
                let rep_reg = (*(*this).data.u_empty_match_check()).repetition_register;
                let has_minimum = rep_reg != Compiler::NO_REGISTER;
                let know_dist = Trace::get_stored_position(trace, start_pos_reg, &raw mut stored_pos);
                if know_dist && !has_minimum && stored_pos == Trace::cp_offset(trace) {
                    // If we know we haven't advanced and there is no minimum we
                    // can just backtrack immediately.
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).go_to)(
                        assembler,
                        Trace::backtrack(trace),
                    );
                } else if know_dist && stored_pos < Trace::cp_offset(trace) {
                    // If we know we've advanced we can generate the continuation
                    // immediately.
                    let object = SeqNode::on_success(this as *const SeqNode);
                    let r: EmitResult = ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
                    if r.is_error() {
                        return r;
                    }
                } else if !Trace::is_trivial(trace) {
                    return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
                } else {
                    let mut skip_empty_check = Label::new();
                    // If we have a minimum number of repetitions we check the current
                    // number first and skip the empty check if it's not enough.
                    if has_minimum {
                        let limit = (*(*this).data.u_empty_match_check()).repetition_limit;
                        ((**(assembler as *const *const RegExpMacroAssemblerVtable)).if_register_lt)(
                            assembler,
                            rep_reg,
                            limit,
                            &raw mut skip_empty_check,
                        );
                    }
                    // If the match is empty we bail out, otherwise we fall through
                    // to the on-success continuation.
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).if_register_eq_pos)(
                        assembler,
                        start_pos_reg,
                        Trace::backtrack(trace),
                    );
                    ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                        assembler,
                        &raw mut skip_empty_check,
                    );
                    let object = SeqNode::on_success(this as *const SeqNode);
                    let r: EmitResult = ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
                    if r.is_error() {
                        return r;
                    }
                }
            }
            ActionType::POSITIVE_SUBMATCH_SUCCESS => {
                if !Trace::is_trivial(trace) {
                    return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushSuccess);
                }
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).read_current_position_from_register)(
                    assembler,
                    (*this).data.u_submatch.current_position_register,
                );
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).read_stack_pointer_from_register)(
                    assembler,
                    (*this).data.u_submatch.stack_pointer_register,
                );
                let clear_register_count = (*this).data.u_submatch.clear_register_count;
                if clear_register_count == 0 {
                    let object = SeqNode::on_success(this as *const SeqNode);
                    return ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace);
                }
                let clear_registers_from = (*this).data.u_submatch.clear_register_from;
                rt::scoped!(NonAssertingLabel, clear_registers_backtrack = NonAssertingLabel::new(compiler));
                let mut new_trace = Trace::new_copy(trace);
                Trace::set_backtrack(&raw mut new_trace, &raw mut clear_registers_backtrack as *mut Label);
                let object = SeqNode::on_success(this as *const SeqNode);
                let r: EmitResult =
                    ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut new_trace);
                if r.is_error() {
                    return r;
                }
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).bind)(
                    assembler,
                    &raw mut clear_registers_backtrack as *mut Label,
                );
                let clear_registers_to = clear_registers_from.wrapping_add(clear_register_count).wrapping_sub(1);
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).clear_registers)(
                    assembler,
                    clear_registers_from,
                    clear_registers_to,
                );
                ((**(assembler as *const *const RegExpMacroAssemblerVtable)).backtrack)(assembler);
                return EmitResult::success();
            }
        }
        EmitResult::success()
    }
}

impl UnanchoredAdvanceNode {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        if !Trace::is_trivial(trace) {
            return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
        }
        RegExpMacroAssembler::unanchored_advance(
            assembler,
            is_either_unicode(Node::flags(this as *const Node)),
            Trace::backtrack(trace),
        );
        let mut successor_trace = Trace::new_copy(trace);
        Trace::invalidate_current_character(&raw mut successor_trace);
        Trace::set_at_start(&raw mut successor_trace, TriBool::FALSE_VALUE);
        let object = SeqNode::on_success(this as *const SeqNode);
        let r: EmitResult = ((**(object as *const *const NodeVtable)).emit)(object, compiler, &raw mut successor_trace);
        if r.is_error() {
            return r;
        }
        EmitResult::success()
    }

    pub unsafe fn get_quick_check_details(
        this: *mut Self,
        details: *mut QuickCheckDetails,
        compiler: *mut Compiler,
        characters_filled_in: i32,
        not_at_start: bool,
        budget: i32,
    ) {
        // unanchored_advance dynamically shifts position, so we do not propagate
        // details through it.
    }

    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        // unanchored_advance dynamically shifts position, so we do not propagate
        // details through it.
    }
}

impl BackReferenceNode {
    pub unsafe fn emit(this: *mut Self, compiler: *mut Compiler, trace: *mut Trace) -> EmitResult {
        let assembler = Compiler::macro_assembler(compiler);
        if !Trace::is_trivial(trace) {
            return Trace::flush(trace, compiler, this as *mut Node, FlushMode::FlushFull);
        }
        let limit_result = Node::limit_versions(this as *mut Node, compiler, trace);
        if matches!(limit_result, LimitResult::DONE) {
            return EmitResult::success();
        }
        if matches!(limit_result, LimitResult::FAILED) {
            return EmitResult::error();
        }
        let _rc = rt::scoped(RecursionCheck::new(compiler));
        if is_ignore_case(Node::flags(this as *const Node)) {
            let unicode = is_either_unicode(Node::flags(this as *const Node));
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
                assembler,
                (*this).start_reg,
                Self::read_backward(this),
                unicode,
                Trace::backtrack(trace),
            );
        } else {
            ((**(assembler as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference)(
                assembler,
                (*this).start_reg,
                Self::read_backward(this),
                Trace::backtrack(trace),
            );
        }
        // We are going to advance backward, so we may end up at the start.
        if Self::read_backward(this) {
            Trace::set_at_start(trace, TriBool::UNKNOWN);
        }
        // Check that the back reference does not end inside a surrogate pair.
        if is_either_unicode(Node::flags(this as *const Node)) && !Compiler::one_byte(compiler) {
            RegExpMacroAssembler::check_not_in_surrogate_pair(
                assembler,
                Trace::cp_offset(trace),
                Trace::backtrack(trace),
            );
        }
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).emit)(object, compiler, trace)
    }
}

impl TextNode {
    pub unsafe fn calculate_offsets(this: *mut Self) {
        let element_count = ZoneList::<TextElement>::length(Self::elements(this));
        // Set up the offsets of the elements relative to the start.  This is a fixed
        // quantity since a TextNode can only contain fixed-width things.
        let mut cp_offset: i32 = 0;
        for i in 0..element_count {
            let elm = ZoneList::<TextElement>::at(Self::elements(this), i);
            TextElement::set_cp_offset(elm, cp_offset);
            cp_offset = cp_offset.wrapping_add(TextElement::length(elm));
        }
    }
}

/// Assertion propagation moves information about assertions such as
/// \b to the affected nodes.  For instance, in /.\b./ information must
/// be propagated to the first '.' that whatever follows needs to know
/// if it matched a word or a non-word, and to the second '.' that it
/// has to check if it succeeds a word or non-word.  In this case the
/// result will be something like:
///
///   +-------+        +------------+
///   |   .   |        |      .     |
///   +-------+  --->  +------------+
///   | word? |        | check word |
///   +-------+        +------------+
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionPropagator {
    pub _empty: u8,
}

impl AssertionPropagator {
    #[inline]
    pub unsafe fn visit_action(that: *mut ActionNode) {
        // If the next node is interested in what it follows then this node
        // has to be interested too so it can pass the information on.
        NodeInfo::add_from_following(
            Node::info(that as *mut Node),
            Node::info(SeqNode::on_success(that as *const SeqNode)),
        );
    }

    #[inline]
    pub unsafe fn visit_unanchored_advance(that: *mut UnanchoredAdvanceNode) {
        NodeInfo::add_from_following(
            Node::info(that as *mut Node),
            Node::info(SeqNode::on_success(that as *const SeqNode)),
        );
    }

    #[inline]
    pub unsafe fn visit_choice(that: *mut ChoiceNode, i: i32) {
        // Anything the following nodes need to know has to be known by
        // this node also, so it can pass it on.
        NodeInfo::add_from_following(
            Node::info(that as *mut Node),
            Node::info((*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(that), i)).node()),
        );
    }

    #[inline]
    pub unsafe fn visit_loop_choice_continue_node(that: *mut LoopChoiceNode) {
        NodeInfo::add_from_following(Node::info(that as *mut Node), Node::info(LoopChoiceNode::continue_node(that)));
    }

    #[inline]
    pub unsafe fn visit_loop_choice_loop_node(that: *mut LoopChoiceNode) {
        NodeInfo::add_from_following(Node::info(that as *mut Node), Node::info(LoopChoiceNode::loop_node(that)));
    }

    #[inline]
    pub unsafe fn visit_negative_lookaround_choice_lookaround_node(that: *mut NegativeLookaroundChoiceNode) {
        Self::visit_choice(that as *mut ChoiceNode, NegativeLookaroundChoiceNode::LOOKAROUND_INDEX);
    }

    #[inline]
    pub unsafe fn visit_negative_lookaround_choice_continue_node(that: *mut NegativeLookaroundChoiceNode) {
        Self::visit_choice(that as *mut ChoiceNode, NegativeLookaroundChoiceNode::CONTINUE_INDEX);
    }
}

/// Propagates information about the minimum size of successful matches from
/// successor nodes to their predecessors. Note that all eats_at_least values
/// are initialized to zero before analysis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EatsAtLeastPropagator {
    pub _empty: u8,
}

impl EatsAtLeastPropagator {
    #[inline]
    pub unsafe fn visit_text(that: *mut TextNode) {
        // The eats_at_least value is not used if reading backward.
        if !TextNode::read_backward(that) {
            // We are not at the start after this node, and thus we can use the
            // successor's from_not_start value.
            let eats_at_least = saturated_cast::<
                i32,
                u8,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<u8, i32>,
                DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
            >(TextNode::length(that).wrapping_add(
                (*Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode))).from_not_start as i32,
            ));
            Node::set_eats_at_least_info(that as *mut Node, EatsAtLeastInfo::with_eats(eats_at_least));
        }
    }

    #[inline]
    pub unsafe fn visit_action(that: *mut ActionNode) {
        match ActionNode::action_type(that) {
            ActionType::BEGIN_POSITIVE_SUBMATCH => {
                // For a begin positive submatch we propagate the eats_at_least
                // data from the successor of the success node, ignoring the body of
                // the lookahead, which eats nothing, since it is a zero-width
                // assertion.
                // TODO(chromium:42201836) This is better than discarding all
                // information when there is a positive lookahead, but it loses some
                // information that could be useful, since the body of the lookahead
                // could tell us something about how close to the end of the string we
                // are.
                Node::set_eats_at_least_info(
                    that as *mut Node,
                    *Node::eats_at_least_info(SeqNode::on_success(ActionNode::success_node(that) as *const SeqNode)),
                );
            }
            ActionType::POSITIVE_SUBMATCH_SUCCESS => {
                // We do not propagate eats_at_least data through positive submatch
                // success because it rewinds input.
            }
            ActionType::EATS_AT_LEAST => {
                let mut eats = *Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode));
                EatsAtLeastInfo::set_max(&raw mut eats, ActionNode::stored_eats_at_least(that));
                Node::set_eats_at_least_info(that as *mut Node, eats);
            }
            _ => {
                // Otherwise, the current node eats at least as much as its successor.
                // Note: we can propagate eats_at_least data for BEGIN_NEGATIVE_SUBMATCH
                // because NegativeLookaroundChoiceNode ignores its lookaround successor
                // when computing eats-at-least and quick check information.
                Node::set_eats_at_least_info(
                    that as *mut Node,
                    *Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_unanchored_advance(that: *mut UnanchoredAdvanceNode) {
        let eats_at_least = saturated_cast::<
            i32,
            u8,
            { SATURATE_FAST_OP_IS_SUPPORTED_2 },
            SaturateFastOp<u8, i32>,
            DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
        >(
            1 + (*Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode))).from_not_start as i32,
        );
        Node::set_eats_at_least_info(that as *mut Node, EatsAtLeastInfo::with_eats(eats_at_least));
    }

    #[inline]
    pub unsafe fn visit_choice(that: *mut ChoiceNode, i: i32) {
        // The minimum possible match from a choice node is the minimum of its
        // successors.
        let mut eats_at_least: EatsAtLeastInfo =
            if i == 0 { EatsAtLeastInfo::with_eats(255) } else { *Node::eats_at_least_info(that as *const Node) };
        EatsAtLeastInfo::set_min(
            &raw mut eats_at_least,
            Node::eats_at_least_info((*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(that), i)).node()),
        );
        Node::set_eats_at_least_info(that as *mut Node, eats_at_least);
    }

    #[inline]
    pub unsafe fn visit_loop_choice_continue_node(that: *mut LoopChoiceNode) {
        if !LoopChoiceNode::read_backward(that) {
            Node::set_eats_at_least_info(
                that as *mut Node,
                *Node::eats_at_least_info(LoopChoiceNode::continue_node(that)),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_negative_lookaround_choice_continue_node(that: *mut NegativeLookaroundChoiceNode) {
        Node::set_eats_at_least_info(
            that as *mut Node,
            *Node::eats_at_least_info(NegativeLookaroundChoiceNode::continue_node(that)),
        );
    }

    #[inline]
    pub unsafe fn visit_back_reference(that: *mut BackReferenceNode) {
        if !BackReferenceNode::read_backward(that) {
            Node::set_eats_at_least_info(
                that as *mut Node,
                *Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode)),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_assertion(that: *mut AssertionNode) {
        let mut eats_at_least = *Node::eats_at_least_info(SeqNode::on_success(that as *const SeqNode));
        if matches!(AssertionNode::assertion_type(that), AssertionNodeAssertionType::AT_START) {
            // If we know we are not at the start and we are asked "how many
            // characters will you match if you succeed?" then we can answer anything
            // since false implies false.  So let's just set the max answer
            // (UINT8_MAX) since that won't prevent us from preloading a lot of
            // characters for the other branches in the node graph.
            eats_at_least.from_not_start = 255;
        }
        Node::set_eats_at_least_info(that as *mut Node, eats_at_least);
    }
}

// -------------------------------------------------------------------
// Analysis

/// Iterates the node graph and provides the opportunity for propagators to set
/// values that depend on successor nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Analysis {
    pub base: NodeVisitor,
    pub isolate: *mut Isolate,
    pub is_one_byte: bool,
    pub error: Error,
}

impl Analysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodeVisitor::destroy(this as *mut NodeVisitor); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, is_one_byte: bool) -> Self {
        let mut this = Self { base: NodeVisitor::new(), isolate, is_one_byte, error: Error::None };
        this.base.vptr = &raw const ANALYSIS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ensure_analyzed(this: *mut Self, that: *mut Node) {
        let check = StackLimitCheck::new(Self::isolate(this));
        if check.has_overflowed() {
            Self::fail(this, Error::AnalysisStackOverflow);
            return;
        }
        if (*Node::info(that)).been_analyzed() || (*Node::info(that)).being_analyzed() {
            return;
        }
        (*Node::info(that)).set_being_analyzed(true);
        ((**(that as *const *const NodeVtable)).accept)(that, this as *mut NodeVisitor);
        (*Node::info(that)).set_being_analyzed(false);
        (*Node::info(that)).set_been_analyzed(true);
    }

    #[inline]
    pub unsafe fn has_failed(this: *mut Self) -> bool { !matches!((*this).error, Error::None) }

    #[inline]
    pub unsafe fn error(this: *mut Self) -> Error { (*this).error }

    #[inline]
    pub unsafe fn fail(this: *mut Self, error: Error) { (*this).error = error; }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn visit_end(this: *mut Self, that: *mut EndNode) {
        // nothing to do
    }

    #[inline]
    pub unsafe fn visit_text(this: *mut Self, that: *mut TextNode) {
        TextNode::make_case_independent(that, Self::isolate(this), (*this).is_one_byte);
        Self::ensure_analyzed(this, SeqNode::on_success(that as *const SeqNode));
        if Self::has_failed(this) {
            return;
        }
        TextNode::calculate_offsets(that);
        static_for_each!(EatsAtLeastPropagator::visit_text(that));
    }

    #[inline]
    pub unsafe fn visit_action(this: *mut Self, that: *mut ActionNode) {
        Self::ensure_analyzed(this, SeqNode::on_success(that as *const SeqNode));
        if Self::has_failed(this) {
            return;
        }
        AssertionPropagator::visit_action(that);
        EatsAtLeastPropagator::visit_action(that);
        let dummy: [i32; 2] = [0, 0];
    }

    #[inline]
    pub unsafe fn visit_unanchored_advance(this: *mut Self, that: *mut UnanchoredAdvanceNode) {
        Self::ensure_analyzed(this, SeqNode::on_success(that as *const SeqNode));
        if Self::has_failed(this) {
            return;
        }
        AssertionPropagator::visit_unanchored_advance(that);
        EatsAtLeastPropagator::visit_unanchored_advance(that);
        let dummy: [i32; 2] = [0, 0];
    }

    #[inline]
    pub unsafe fn visit_choice(this: *mut Self, that: *mut ChoiceNode) {
        let mut i: i32 = 0;
        while i < ZoneList::<GuardedAlternative>::length(ChoiceNode::alternatives(that)) {
            {
                Self::ensure_analyzed(
                    this,
                    (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(that), i)).node(),
                );
                if Self::has_failed(this) {
                    return;
                }
                AssertionPropagator::visit_choice(that, i);
                EatsAtLeastPropagator::visit_choice(that, i);
                let dummy: [i32; 2] = [0, 0];
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_loop_choice(this: *mut Self, that: *mut LoopChoiceNode) {
        // First propagate all information from the continuation node.
        Self::ensure_analyzed(this, LoopChoiceNode::continue_node(that));
        if Self::has_failed(this) {
            return;
        }
        {
            AssertionPropagator::visit_loop_choice_continue_node(that);
            EatsAtLeastPropagator::visit_loop_choice_continue_node(that);
            let dummy: [i32; 2] = [0, 0];
        }
        // Check the loop last since it may need the value of this node
        // to get a correct result.
        Self::ensure_analyzed(this, LoopChoiceNode::loop_node(that));
        if Self::has_failed(this) {
            return;
        }
        static_for_each!(AssertionPropagator::visit_loop_choice_loop_node(that));
    }

    #[inline]
    pub unsafe fn visit_negative_lookaround_choice(this: *mut Self, that: *mut NegativeLookaroundChoiceNode) {
        Self::ensure_analyzed(this, NegativeLookaroundChoiceNode::lookaround_node(that));
        if Self::has_failed(this) {
            return;
        }
        {
            AssertionPropagator::visit_negative_lookaround_choice_lookaround_node(that);
            let dummy: [i32; 2] = [0, 0];
        }
        Self::ensure_analyzed(this, NegativeLookaroundChoiceNode::continue_node(that));
        if Self::has_failed(this) {
            return;
        }
        AssertionPropagator::visit_negative_lookaround_choice_continue_node(that);
        EatsAtLeastPropagator::visit_negative_lookaround_choice_continue_node(that);
        let dummy: [i32; 2] = [0, 0];
    }

    #[inline]
    pub unsafe fn visit_back_reference(this: *mut Self, that: *mut BackReferenceNode) {
        Self::ensure_analyzed(this, SeqNode::on_success(that as *const SeqNode));
        if Self::has_failed(this) {
            return;
        }
        static_for_each!(EatsAtLeastPropagator::visit_back_reference(that));
    }

    #[inline]
    pub unsafe fn visit_assertion(this: *mut Self, that: *mut AssertionNode) {
        Self::ensure_analyzed(this, SeqNode::on_success(that as *const SeqNode));
        if Self::has_failed(this) {
            return;
        }
        static_for_each!(EatsAtLeastPropagator::visit_assertion(that));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalysisVtable {
    pub destroy: unsafe fn(*mut Analysis),
    pub delete: unsafe fn(*mut Analysis),
    pub visit_end: unsafe fn(*mut Analysis, *mut EndNode),
    pub visit_action: unsafe fn(*mut Analysis, *mut ActionNode),
    pub visit_choice: unsafe fn(*mut Analysis, *mut ChoiceNode),
    pub visit_loop_choice: unsafe fn(*mut Analysis, *mut LoopChoiceNode),
    pub visit_negative_lookaround_choice: unsafe fn(*mut Analysis, *mut NegativeLookaroundChoiceNode),
    pub visit_back_reference: unsafe fn(*mut Analysis, *mut BackReferenceNode),
    pub visit_assertion: unsafe fn(*mut Analysis, *mut AssertionNode),
    pub visit_text: unsafe fn(*mut Analysis, *mut TextNode),
    pub visit_unanchored_advance: unsafe fn(*mut Analysis, *mut UnanchoredAdvanceNode),
}

pub static ANALYSIS_VTABLE: rt::Const<(rt::VTable<AnalysisVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AnalysisVtable {
        destroy: Analysis::destroy,
        delete: |p0| unsafe {
            Analysis::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_end: Analysis::visit_end,
        visit_action: Analysis::visit_action,
        visit_choice: Analysis::visit_choice,
        visit_loop_choice: Analysis::visit_loop_choice,
        visit_negative_lookaround_choice: Analysis::visit_negative_lookaround_choice,
        visit_back_reference: Analysis::visit_back_reference,
        visit_assertion: Analysis::visit_assertion,
        visit_text: Analysis::visit_text,
        visit_unanchored_advance: Analysis::visit_unanchored_advance,
    },
},));

// Used to call the given static function on each propagator / variadic template
// argument.
macro_rules! static_for_each {
    ($expr:expr) => {
        $expr;
        let dummy: [i32; 2] = [0, 0];
    };
}
pub(crate) use static_for_each;

/// Analysis performs assertion propagation and computes eats_at_least values.
/// See the comments on AssertionPropagator and EatsAtLeastPropagator for more
/// details.
pub unsafe fn analyze_regexp(isolate: *mut Isolate, is_one_byte: bool, node: *mut Node) -> Error {
    let mut analysis = Analysis::new(isolate, is_one_byte);
    Analysis::ensure_analyzed(&raw mut analysis, node);
    if Analysis::has_failed(&raw mut analysis) { Analysis::error(&raw mut analysis) } else { Error::None }
}

impl BackReferenceNode {
    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        // Working out the set of characters that a backreference can match is too
        // hard, so we just say that any character can match.
        BoyerMooreLookahead::set_rest(bm, offset);
        Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
    }
}

const _: () = assert!(BoyerMoorePositionInfo::MAP_SIZE == RegExpMacroAssembler::TABLE_SIZE);

impl ChoiceNode {
    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        offset: i32,
        mut budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        let alts = Self::alternatives(this);
        budget = rt::div(budget.wrapping_sub(1), ZoneList::<GuardedAlternative>::length(alts));
        let mut i: i32 = 0;
        while i < ZoneList::<GuardedAlternative>::length(alts) {
            let alt = ZoneList::<GuardedAlternative>::at(alts, i);
            if !(*alt).guards().is_null() && ZoneList::<*mut Guard>::length((*alt).guards()) != 0 {
                BoyerMooreLookahead::set_rest(bm, offset); // Give up trying to fill in info.
                Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
                return;
            }
            let object = (*alt).node();
            ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
                object,
                isolate,
                offset,
                budget,
                bm,
                not_at_start,
            );
            i += 1;
        }
        Node::save_bm_info(this as *mut Node, bm, not_at_start, offset);
    }
}

impl TextNode {
    pub unsafe fn fill_in_bm_info(
        this: *mut Self,
        isolate: *mut Isolate,
        initial_offset: i32,
        budget: i32,
        bm: *mut BoyerMooreLookahead,
        not_at_start: bool,
    ) {
        if initial_offset >= BoyerMooreLookahead::length(bm) {
            return;
        }
        if Self::read_backward(this) {
            return;
        }
        let mut offset = initial_offset;
        let max_char = BoyerMooreLookahead::max_char(bm);
        let mut i: i32 = 0;
        while i < ZoneList::<TextElement>::length(Self::elements(this)) {
            if offset >= BoyerMooreLookahead::length(bm) {
                if initial_offset == 0 {
                    Node::set_bm_info(this as *mut Node, not_at_start, bm);
                }
                return;
            }
            let text = *ZoneList::<TextElement>::at(Self::elements(this), i);
            if matches!(text.text_type(), TextType::ATOM) {
                let atom = text.atom();
                let mut j: i32 = 0;
                while j < Atom::length(atom) {
                    if offset >= BoyerMooreLookahead::length(bm) {
                        if initial_offset == 0 {
                            Node::set_bm_info(this as *mut Node, not_at_start, bm);
                        }
                        return;
                    }
                    let character = *Atom::data(atom).index(j as usize);
                    if is_ignore_case(Node::flags(this as *const Node)) {
                        let mut chars = rt::room!([u32; 4]);
                        let length = Self::get_case_independent_letters(
                            this,
                            BoyerMooreLookahead::compiler(bm),
                            character,
                            &raw mut chars as *mut u32,
                            4,
                        );
                        for k in 0..length {
                            BoyerMooreLookahead::set(
                                bm,
                                offset,
                                *(&raw mut chars as *mut u32).offset(k as isize) as i32,
                            );
                        }
                    } else if character as i32 <= max_char {
                        BoyerMooreLookahead::set(bm, offset, character as i32);
                    }
                    j += 1;
                    offset = offset.wrapping_add(1);
                }
            } else {
                let class_ranges = text.class_ranges();
                let ranges = ClassRanges::ranges(class_ranges, Node::zone(this as *const Node));
                if ClassRanges::is_negated(class_ranges) {
                    BoyerMooreLookahead::set_all(bm, offset);
                } else {
                    let mut k: i32 = 0;
                    while k < ZoneList::<CharacterRange>::length(ranges) {
                        'next: {
                            let range = ZoneList::<CharacterRange>::at(ranges, k);
                            if (*range).from() as i32 > max_char {
                                break 'next;
                            }
                            let to = max_char.min((*range).to() as i32);
                            BoyerMooreLookahead::set_interval(
                                bm,
                                offset,
                                &Interval::with_from((*range).from() as i32, to),
                            );
                        }
                        k += 1;
                    }
                }
                offset = offset.wrapping_add(1);
            }
            i += 1;
        }
        if offset >= BoyerMooreLookahead::length(bm) {
            if initial_offset == 0 {
                Node::set_bm_info(this as *mut Node, not_at_start, bm);
            }
            return;
        }
        let object = SeqNode::on_success(this as *const SeqNode);
        ((**(object as *const *const NodeVtable)).fill_in_bm_info)(
            object,
            isolate,
            offset,
            budget.wrapping_sub(1),
            bm,
            true,
        ); // Not at start after a text node.
        if initial_offset == 0 {
            Node::set_bm_info(this as *mut Node, not_at_start, bm);
        }
    }
}

impl Compiler {
    /// Preprocessing is the final step of node creation before analysis
    /// and assembly. It includes:
    /// - Wrapping the body of the regexp in capture 0.
    /// - Inserting the implicit .* before/after the regexp if necessary.
    /// - If the input is a one-byte string, filtering out nodes that can't match.
    pub unsafe fn preprocess_regexp(this: *mut Self, data: *mut CompileData, is_one_byte: bool) -> *mut Node {
        // Wrap the body of the regexp in capture #0.
        let captured_body =
            Capture::to_node((*data).tree, this, Self::accept(this) as *mut Node, std::ptr::null::<Capture>());
        let mut node = captured_body;
        if !((**((*data).tree as *const *const TreeVtable)).is_certainly_anchored_at_start)(
            (*data).tree,
            Node::RECURSION_BUDGET,
        ) && !is_sticky(Self::flags(this))
        {
            // Add a .*? at the beginning, outside the body capture, unless
            // this expression is anchored at the beginning or sticky.
            (*this).has_search_prefix = true;
            let loop_node = Quantifier::to_node(
                0,
                Tree::INFINITY,
                false,
                Zone::make::<ClassRanges>(Self::zone(this), ClassRanges::new(standard_character_set::EVERYTHING))
                    as *mut Tree,
                this,
                captured_body,
                (*data).contains_anchor,
            );
            if (*data).contains_anchor {
                // Unroll loop once, to take care of the case that might start
                // at the start of input.
                let first_step_node =
                    Zone::make::<ChoiceNode>(Self::zone(this), ChoiceNode::new(2, Self::flags(this), Self::zone(this)));
                ChoiceNode::add_alternative(first_step_node, GuardedAlternative::new(captured_body));
                // Use code point advancement in Unicode mode to avoid matching between
                // surrogate halves.
                let step = Tree::to_node(
                    Zone::make::<ClassRanges>(Self::zone(this), ClassRanges::new(standard_character_set::EVERYTHING))
                        as *mut Tree,
                    this,
                    loop_node,
                );
                ChoiceNode::add_alternative(first_step_node, GuardedAlternative::new(step));
                node = first_step_node as *mut Node;
            } else {
                node = loop_node;
            }
        }
        // We can run out of registers during preprocessing, or we can recurse too
        // deep during to_node. Indicate an error in either case.
        if (*this).reg_exp_too_big {
            (*data).error = Error::TooLarge;
        }
        let _cmp = cmp_ne_impl_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), node);
        rt::check!(_cmp, v8_fatal, c"nullptr != node");
        node
    }

    pub unsafe fn to_node_check_for_stack_overflow(this: *mut Self) {
        if StackLimitCheck::new(Self::isolate(this)).has_overflowed() {
            Self::set_regexp_too_big(this);
        }
    }
}

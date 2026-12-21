// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-compiler-tonode.cc

use crate::imports::{
    add_with_end, construct_4, construct_copy_unicode_set, get_range_count, get_range_end, get_range_start, remove_all,
};
use crate::lib::map;
use crate::lib::map::{MapTree, __map_iterator, ne};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::tree::TreeIteratorTree;
use crate::lib::unordered_map::{UnorderedMapCharacterRange, eq};
use crate::lib::utility::swap_mut;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, array_vector};
use crate::src::copies::lib::utility::swap_mut_character_range;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::string::String;
use crate::src::regexp::regexp_ast;
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, AssertionType, Atom, BackReference, Capture, CharacterClassStringLess, CharacterRange,
    CharacterSet, ClassRanges, ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Lookaround,
    LookaroundBuilder, LookaroundType, OperationType, Quantifier, StackLimiter, StandardCharacterSet, Text,
    TextElement, Tree, standard_character_set,
};
use crate::src::regexp::regexp_compiler::{
    Compiler, DIGIT_RANGES, DIGIT_RANGE_COUNT, LINE_TERMINATOR_RANGES, LINE_TERMINATOR_RANGE_COUNT, SPACE_RANGES,
    SPACE_RANGE_COUNT, UnicodeRangeSplitter, WORD_RANGES, WORD_RANGE_COUNT, needs_unicode_case_equivalents,
    range_contains_latin1_equivalents,
};
use crate::src::regexp::regexp_flags::{is_either_unicode, is_ignore_case};
use crate::src::regexp::regexp_macro_assembler::{
    LEAD_SURROGATE_END, LEAD_SURROGATE_START, NON_BMP_END, NON_BMP_START, TRAIL_SURROGATE_END, TRAIL_SURROGATE_START,
};
use crate::src::regexp::regexp_nodes::{
    ActionNode, AssertionNode, BackReferenceNode, ChoiceNode, EndNodeAction, Guard, GuardRelation, GuardedAlternative,
    LoopChoiceNode, NegativeSubmatchSuccess, Node, TextNode, UnanchoredAdvanceNode,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::strings::unicode::Utf16;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMapCharacterRange;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::regexp::regexp_compiler::RANGE_END_MARKER};

pub const MAX_CODE_POINT: u32 = 0x10ffff;

pub const MAX_UTF16_CODE_UNIT: i32 = 0xffff;

pub const MAX_UTF16_CODE_UNIT_U: u32 = 0xffff;

impl Tree {
    // -------------------------------------------------------------------
    // Tree to graph conversion

    pub unsafe fn to_node(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        // We try to remove entire subbranches of the node structure that can't
        // succeed by returning backtrack nodes instead of nodes that first match
        // something and then inevitably backtrack.
        if on_success.dyn_is_backtrack() {
            return on_success;
        }
        compiler.to_node_maybe_check_for_stack_overflow();
        if compiler.is_regexp_too_big() {
            // We can always return this even though it may not be the expected
            // subclass because all call sites already have to check for this case.
            let zone = compiler.zone();
            return zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast();
        }
        self.to_node_impl(compiler, on_success)
    }
}

impl Atom {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let zone = compiler.zone();
        let elms = zone.make(ZoneList::<TextElement>::new(1, zone));
        (*elms).add(Ptr::to(&mut TextElement::from_atom(self.p())), zone);
        let result = zone.make(TextNode::new(elms, compiler.read_backward(), on_success, compiler.flags()));
        if compiler.one_byte() && !result.can_match_latin1(compiler) {
            let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
            return backtrack;
        }
        result.cast()
    }
}

impl Text {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let zone = compiler.zone();
        let result = zone.make(TextNode::new(self.elements(), compiler.read_backward(), on_success, compiler.flags()));
        if compiler.one_byte() && !result.can_match_latin1(compiler) {
            let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
            return backtrack;
        }
        result.cast()
    }
}

pub unsafe fn compare_inverse_ranges(
    ranges: Ptr<ZoneList<CharacterRange>>,
    special_class: Ptr<i32>,
    mut length: i32,
) -> bool {
    length = length.wrapping_sub(1); // Remove final marker.
    rt::dcheck!(RANGE_END_MARKER as i128 == *special_class.offset(length as isize) as i128);
    // DCHECK_NE(0, ranges->length());
    rt::dcheck!(0 != length);
    rt::dcheck!(0 != *special_class.add(0));
    if ranges.length() != (length >> 1) + 1 {
        return false;
    }
    let mut range = *ranges.at(0);
    if range.from() != 0 {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        if *special_class.offset(i as isize) as u32 != range.to().wrapping_add(1) {
            return false;
        }
        range = *ranges.at((i >> 1) + 1);
        if *special_class.offset((i + 1) as isize) as u32 != range.from() {
            return false;
        }
        i = i.wrapping_add(2);
    }
    range.to() == MAX_CODE_POINT
}

pub unsafe fn compare_ranges(ranges: Ptr<ZoneList<CharacterRange>>, special_class: Ptr<i32>, mut length: i32) -> bool {
    length = length.wrapping_sub(1); // Remove final marker.
    rt::dcheck!(RANGE_END_MARKER as i128 == *special_class.offset(length as isize) as i128);
    if ranges.length().wrapping_mul(2) != length {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        let range = *ranges.at(i >> 1);
        if range.from() != *special_class.offset(i as isize) as u32
            || range.to() != (*special_class.offset((i + 1) as isize)).wrapping_sub(1) as u32
        {
            return false;
        }
        i = i.wrapping_add(2);
    }
    true
}

impl ClassRanges {
    /// TODO(lrn): Remove need for complex version if is_standard that
    /// recognizes a mangled standard set and just do { return set.is_special(); }
    pub unsafe fn is_standard(&self, zone: Ptr<Zone>) -> bool {
        // TODO(lrn): Remove need for this function, by not throwing away information
        // along the way.
        if self.is_negated() {
            return false;
        }
        if self.set.is_standard() {
            return true;
        }
        if compare_ranges(self.set.ranges(zone), SPACE_RANGES.p().cast(), SPACE_RANGE_COUNT) {
            self.set.set_standard_set_type(standard_character_set::WHITESPACE);
            return true;
        }
        if compare_inverse_ranges(self.set.ranges(zone), SPACE_RANGES.p().cast(), SPACE_RANGE_COUNT) {
            self.set.set_standard_set_type(standard_character_set::NOT_WHITESPACE);
            return true;
        }
        if compare_inverse_ranges(self.set.ranges(zone), LINE_TERMINATOR_RANGES.p().cast(), LINE_TERMINATOR_RANGE_COUNT)
        {
            self.set.set_standard_set_type(standard_character_set::NOT_LINE_TERMINATOR);
            return true;
        }
        if compare_ranges(self.set.ranges(zone), LINE_TERMINATOR_RANGES.p().cast(), LINE_TERMINATOR_RANGE_COUNT) {
            self.set.set_standard_set_type(standard_character_set::LINE_TERMINATOR);
            return true;
        }
        if compare_ranges(self.set.ranges(zone), WORD_RANGES.p().cast(), WORD_RANGE_COUNT) {
            self.set.set_standard_set_type(standard_character_set::WORD);
            return true;
        }
        if compare_inverse_ranges(self.set.ranges(zone), WORD_RANGES.p().cast(), WORD_RANGE_COUNT) {
            self.set.set_standard_set_type(standard_character_set::NOT_WORD);
            return true;
        }
        false
    }
}

impl UnicodeRangeSplitter {
    pub unsafe fn construct(&self, base: Ptr<ZoneList<CharacterRange>>) {
        self.bmp.construct();
        self.lead_surrogates.construct();
        self.trail_surrogates.construct();
        self.non_bmp.construct();
        // The unicode range splitter categorizes given character ranges into:
        // - Code points from the BMP representable by one code unit.
        // - Code points outside the BMP that need to be split into
        // surrogate pairs.
        // - Lone lead surrogates.
        // - Lone trail surrogates.
        // Lone surrogates are valid code points, even though no actual characters.
        // They require special matching to make sure we do not split surrogate pairs.

        let mut i: i32 = 0;
        while i < base.length() {
            self.add_range(*base.at(i));
            i += 1;
        }
    }

    pub unsafe fn add_range(&self, range: CharacterRange) {
        // Ends are all inclusive.
        const { assert!(0 < LEAD_SURROGATE_START - 1) };
        const { assert!(LEAD_SURROGATE_START - 1 + 1 == LEAD_SURROGATE_START) };
        const { assert!(LEAD_SURROGATE_START < LEAD_SURROGATE_END) };
        const { assert!(LEAD_SURROGATE_END + 1 == TRAIL_SURROGATE_START) };
        const { assert!(TRAIL_SURROGATE_START < TRAIL_SURROGATE_END) };
        const { assert!(TRAIL_SURROGATE_END + 1 == TRAIL_SURROGATE_END + 1) };
        const { assert!(TRAIL_SURROGATE_END + 1 < NON_BMP_START - 1) };
        const { assert!(NON_BMP_START - 1 + 1 == NON_BMP_START) };
        const { assert!(NON_BMP_START < NON_BMP_END) };
        let targets: [Ptr<SmallVector<CharacterRange, 8>>; 5] =
            [self.bmp.p(), self.lead_surrogates.p(), self.trail_surrogates.p(), self.bmp.p(), self.non_bmp.p()];
        const { assert!(rt::len(ADD_RANGE_STARTS.p()) as i32 as usize == rt::len(ADD_RANGE_ENDS.p())) };
        const { assert!(rt::len(ADD_RANGE_STARTS.p()) as i32 as usize == size_of::<[i8; 5]>()) };
        for i in 0..ADD_RANGE_COUNT {
            if *ADD_RANGE_STARTS.p().cast::<u32>().offset(i as isize) > range.to() {
                break;
            }
            let from = (*ADD_RANGE_STARTS.p().cast::<u32>().offset(i as isize)).max(range.from());
            let to = (*ADD_RANGE_ENDS.p().cast::<u32>().offset(i as isize)).min(range.to());
            if from > to {
                continue;
            }
            (*targets.p().cast::<Ptr<SmallVector<CharacterRange, 8>>>().offset(i as isize))
                .emplace_back(Ptr::to(&mut CharacterRange::range(from, to)));
        }
    }
}

pub static ADD_RANGE_STARTS: rt::Const<[u32; 5]> =
    rt::Const::new([0, LEAD_SURROGATE_START, TRAIL_SURROGATE_START, TRAIL_SURROGATE_END + 1, NON_BMP_START]);

pub static ADD_RANGE_ENDS: rt::Const<[u32; 5]> =
    rt::Const::new([LEAD_SURROGATE_START - 1, LEAD_SURROGATE_END, TRAIL_SURROGATE_END, NON_BMP_START - 1, NON_BMP_END]);

pub const ADD_RANGE_COUNT: i32 = rt::len(ADD_RANGE_STARTS.p()) as i32;

/// Translates between new and old V8-isms (SmallVector, ZoneList).
pub unsafe fn to_canonical_zone_list(
    v: Ptr<SmallVector<CharacterRange, 8>>,
    zone: Ptr<Zone>,
) -> Ptr<ZoneList<CharacterRange>> {
    if v.empty() {
        return Ptr::null();
    }
    let result = zone.make(ZoneList::<CharacterRange>::new(v.size() as i32, zone));
    let mut i: usize = 0;
    while i < v.size() {
        (*result).add(v.at(i), zone);
        i += 1;
    }
    CharacterRange::canonicalize(result);
    result
}

pub unsafe fn add_bmp_characters(
    compiler: Ptr<Compiler>,
    result: Ptr<ChoiceNode>,
    on_success: Ptr<Node>,
    splitter: Ptr<UnicodeRangeSplitter>,
) {
    let bmp = to_canonical_zone_list(splitter.bmp(), compiler.zone());
    if bmp.is_null() {
        return;
    }
    let node = TextNode::create_for_character_ranges(
        compiler.zone(),
        bmp,
        compiler.read_backward(),
        on_success,
        compiler.flags(),
    )
    .cast::<Node>();
    result.add_alternative(GuardedAlternative::new(node));
}

#[inline]
pub unsafe fn to_uc16_range(from: u16, to: u16) -> u32 { ((from as u32) << 16) | to as u32 }

#[inline]
pub unsafe fn extract_from(r: u32) -> u16 { (r >> 16) as u16 }

#[inline]
pub unsafe fn extract_to(r: u32) -> u16 { r as u16 }

pub unsafe fn add_non_bmp_surrogate_pairs(
    compiler: Ptr<Compiler>,
    result: Ptr<ChoiceNode>,
    on_success: Ptr<Node>,
    splitter: Ptr<UnicodeRangeSplitter>,
) {
    rt::dcheck!(!compiler.one_byte());
    let zone = compiler.zone();
    let non_bmp = to_canonical_zone_list(splitter.non_bmp(), zone);
    if non_bmp.is_null() {
        return;
    }
    // Translate each 32-bit code point range into the corresponding 16-bit code
    // unit representation consisting of the lead- and trail surrogate.
    //
    // The generated alternatives are grouped by the leading surrogate to avoid
    // emitting excessive code. For example, for
    //
    //  { \ud800[\udc00-\udc01]
    //  , \ud800[\udc05-\udc06]
    //  }
    //
    // there's no need to emit matching code for the leading surrogate \ud800
    // twice. We also create a dedicated grouping for full trailing ranges, i.e.
    // [dc00-dfff].
    rt::object!(grouped_by_leading = ZoneUnorderedMapCharacterRange::construct(zone, 0));
    let leading_with_full_trailing_range = zone.make(ZoneList::<CharacterRange>::new(1, zone));
    let add_range = move |from_l: u16, to_l: u16, from_t: u16, to_t: u16| {
        let leading_range = to_uc16_range(from_l, to_l);
        if UnorderedMapCharacterRange::count(&*grouped_by_leading, leading_range.p()) == 0 {
            if from_t as u32 == TRAIL_SURROGATE_START && to_t as u32 == TRAIL_SURROGATE_END {
                (*leading_with_full_trailing_range)
                    .add(Ptr::to(&mut CharacterRange::range(from_l as u32, to_l as u32)), zone);
                return;
            }
            *UnorderedMapCharacterRange::index_copy(&*grouped_by_leading, leading_range.p()).m() =
                zone.make(ZoneList::<CharacterRange>::new(2, zone));
        }
        (**UnorderedMapCharacterRange::index_copy(&*grouped_by_leading, leading_range.p()))
            .add(Ptr::to(&mut CharacterRange::range(from_t as u32, to_t as u32)), zone);
    };
    // First, create the grouped ranges.
    CharacterRange::canonicalize(non_bmp);
    let mut i: i32 = 0;
    while i < non_bmp.length() {
        'next: {
            // Match surrogate pair.
            // E.g. [\u10005-\u11005] becomes
            //      \ud800[\udc05-\udfff]|
            //      [\ud801-\ud803][\udc00-\udfff]|
            //      \ud804[\udc00-\udc05]
            let from = non_bmp.at(i).from();
            let to = non_bmp.at(i).to();
            let mut from_l = Utf16::lead_surrogate(from);
            let from_t = Utf16::trail_surrogate(from);
            let mut to_l = Utf16::lead_surrogate(to);
            let to_t = Utf16::trail_surrogate(to);
            if from_l == to_l {
                // The lead surrogate is the same.
                add_range(from_l, to_l, from_t, to_t);
                break 'next;
            }
            if from_t as u32 != TRAIL_SURROGATE_START {
                // Add [from_l][from_t-\udfff].
                add_range(from_l, from_l, from_t, TRAIL_SURROGATE_END as u16);
                from_l = from_l.wrapping_add(1);
            }
            if to_t as u32 != TRAIL_SURROGATE_END {
                // Add [to_l][\udc00-to_t].
                add_range(to_l, to_l, TRAIL_SURROGATE_START as u16, to_t);
                to_l = to_l.wrapping_sub(1);
            }
            if from_l <= to_l {
                // Add [from_l-to_l][\udc00-\udfff].
                add_range(from_l, to_l, TRAIL_SURROGATE_START as u16, TRAIL_SURROGATE_END as u16);
            }
        }
        i += 1;
    }
    // Create the actual TextNode now that ranges are fully grouped.
    if !leading_with_full_trailing_range.is_empty() {
        CharacterRange::canonicalize(leading_with_full_trailing_range);
        let node = TextNode::create_for_surrogate_pair_zone_list(
            zone,
            leading_with_full_trailing_range,
            CharacterRange::range(TRAIL_SURROGATE_START, TRAIL_SURROGATE_END),
            compiler.read_backward(),
            on_success,
            compiler.flags(),
        )
        .cast::<Node>();
        result.add_alternative(GuardedAlternative::new(node));
    }
    let begin = UnorderedMapCharacterRange::begin_mut(&*grouped_by_leading);
    let end = UnorderedMapCharacterRange::end_mut(&*grouped_by_leading);
    while !eq(begin, end) {
        let it = begin.deref();
        let leading_range = CharacterRange::range(extract_from(it.first) as u32, extract_to(it.first) as u32);
        let trailing_ranges = it.second;
        CharacterRange::canonicalize(trailing_ranges);
        let node = TextNode::create_for_surrogate_pair(
            zone,
            leading_range,
            trailing_ranges,
            compiler.read_backward(),
            on_success,
            compiler.flags(),
        )
        .cast::<Node>();
        result.add_alternative(GuardedAlternative::new(node));
        begin.inc();
    }
}

pub unsafe fn negative_lookaround_against_read_direction_and_match(
    compiler: Ptr<Compiler>,
    lookbehind: Ptr<ZoneList<CharacterRange>>,
    match_: Ptr<ZoneList<CharacterRange>>,
    on_success: Ptr<Node>,
    read_backward: bool,
) -> Ptr<Node> {
    let zone = compiler.zone();
    let match_node =
        TextNode::create_for_character_ranges(zone, match_, read_backward, on_success, compiler.flags()).cast::<Node>();
    let stack_register = compiler.unicode_lookaround_stack_register();
    let position_register = compiler.unicode_lookaround_position_register();
    rt::local!(
        lookaround = LookaroundBuilder::construct(false, match_node, compiler, stack_register, position_register, 0, 0)
    );
    let negative_match = TextNode::create_for_character_ranges(
        zone,
        lookbehind,
        !read_backward,
        lookaround.on_match_success(),
        compiler.flags(),
    )
    .cast::<Node>();
    lookaround.for_match(compiler, negative_match)
}

pub unsafe fn match_and_negative_lookaround_in_read_direction(
    compiler: Ptr<Compiler>,
    match_: Ptr<ZoneList<CharacterRange>>,
    lookahead: Ptr<ZoneList<CharacterRange>>,
    on_success: Ptr<Node>,
    read_backward: bool,
) -> Ptr<Node> {
    let zone = compiler.zone();
    let stack_register = compiler.unicode_lookaround_stack_register();
    let position_register = compiler.unicode_lookaround_position_register();
    rt::local!(
        lookaround = LookaroundBuilder::construct(false, on_success, compiler, stack_register, position_register, 0, 0)
    );
    let negative_match = TextNode::create_for_character_ranges(
        zone,
        lookahead,
        read_backward,
        lookaround.on_match_success(),
        compiler.flags(),
    )
    .cast::<Node>();
    let node = TextNode::create_for_character_ranges(
        zone,
        match_,
        read_backward,
        lookaround.for_match(compiler, negative_match),
        compiler.flags(),
    )
    .cast::<Node>();
    node
}

pub unsafe fn add_lone_lead_surrogates(
    compiler: Ptr<Compiler>,
    result: Ptr<ChoiceNode>,
    on_success: Ptr<Node>,
    splitter: Ptr<UnicodeRangeSplitter>,
) {
    let lead_surrogates = to_canonical_zone_list(splitter.lead_surrogates(), compiler.zone());
    if lead_surrogates.is_null() {
        return;
    }
    let zone = compiler.zone();
    // E.g. \ud801 becomes \ud801(?![\udc00-\udfff]).
    let trail_surrogates =
        CharacterRange::list(zone, CharacterRange::range(TRAIL_SURROGATE_START, TRAIL_SURROGATE_END));
    let match_: Ptr<Node> = if compiler.read_backward() {
        // Reading backward. Assert that reading forward, there is no trail
        // surrogate, and then backward match the lead surrogate.
        negative_lookaround_against_read_direction_and_match(
            compiler,
            trail_surrogates,
            lead_surrogates,
            on_success,
            true,
        )
    } else {
        // Reading forward. Forward match the lead surrogate and assert that
        // no trail surrogate follows.
        match_and_negative_lookaround_in_read_direction(compiler, lead_surrogates, trail_surrogates, on_success, false)
    };
    result.add_alternative(GuardedAlternative::new(match_));
}

pub unsafe fn add_lone_trail_surrogates(
    compiler: Ptr<Compiler>,
    result: Ptr<ChoiceNode>,
    on_success: Ptr<Node>,
    splitter: Ptr<UnicodeRangeSplitter>,
) {
    let trail_surrogates = to_canonical_zone_list(splitter.trail_surrogates(), compiler.zone());
    if trail_surrogates.is_null() {
        return;
    }
    let zone = compiler.zone();
    // E.g. \udc01 becomes (?<![\ud800-\udbff])\udc01
    let lead_surrogates = CharacterRange::list(zone, CharacterRange::range(LEAD_SURROGATE_START, LEAD_SURROGATE_END));
    let match_: Ptr<Node> = if compiler.read_backward() {
        // Reading backward. Backward match the trail surrogate and assert that no
        // lead surrogate precedes it.
        match_and_negative_lookaround_in_read_direction(compiler, trail_surrogates, lead_surrogates, on_success, true)
    } else {
        // Reading forward. Assert that reading backward, there is no lead
        // surrogate, and then forward match the trail surrogate.
        negative_lookaround_against_read_direction_and_match(
            compiler,
            lead_surrogates,
            trail_surrogates,
            on_success,
            false,
        )
    };
    result.add_alternative(GuardedAlternative::new(match_));
}

pub unsafe fn unanchored_advance(compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
    // This implements ES2015 21.2.5.2.3, AdvanceStringIndex.
    rt::dcheck!(!compiler.read_backward());
    let node = compiler.zone().make(UnanchoredAdvanceNode::new(on_success, compiler.flags())).cast::<Node>();
    node
}

impl CharacterRange {
    /// Add case equivalent code points to ranges. Only used for /ui and /vi, not
    /// for /i, as the semantics for non-unicode mode are slightly different.
    /// See https://tc39.es/ecma262/#sec-runtime-semantics-canonicalize-ch Note 4.
    /// Only for /ui and /vi, not for /i regexps.
    pub unsafe fn add_unicode_case_equivalents(ranges: Ptr<ZoneList<Self>>, zone: Ptr<Zone>) {
        rt::dcheck!(Self::is_canonical(ranges));
        // Micro-optimization to avoid passing large ranges to UnicodeSet::closeOver.
        // See also https://crbug.com/v8/6727.
        // TODO(jgruber): This only covers the special case of the {0,0x10FFFF} range,
        // which we use frequently internally. But large ranges can also easily be
        // created by the user. We might want to have a more general caching mechanism
        // for such ranges.
        if ranges.length() == 1 && ranges.at(0).is_everything(NON_BMP_END) {
            return;
        }
        // Use ICU to compute the case fold closure over the ranges.
        rt::local!(set, UnicodeSet);
        construct_4(set.raw());
        let _set = rt::guard(set);
        let mut i: i32 = 0;
        while i < ranges.length() {
            add_with_end(set.raw(), ranges.at(i).from() as i32, ranges.at(i).to() as i32);
            i += 1;
        }
        // Clear the ranges list without freeing the backing store.
        ranges.rewind(0);
        CaseFolding::close_over(set, CaseFoldingMode::Unicode);
        let mut i: i32 = 0;
        while i < get_range_count(set.raw()) {
            (*ranges).add(
                Ptr::to(&mut Self::range(get_range_start(set.raw(), i) as u32, get_range_end(set.raw(), i) as u32)),
                zone,
            );
            i += 1;
        }
        // No errors and everything we collected have been ranges.
        Self::canonicalize(ranges);
    }
}

impl ClassRanges {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        self.set.canonicalize();
        let zone = compiler.zone();
        let mut ranges = self.ranges(zone);
        let needs_case_folding = needs_unicode_case_equivalents(compiler.flags()) && !self.no_case_folding_needed();
        if needs_case_folding {
            CharacterRange::add_unicode_case_equivalents(ranges, zone);
        }
        if !is_either_unicode(compiler.flags()) || compiler.one_byte() || self.contains_split_surrogate() {
            let result = zone.make_text_node(self.p(), compiler.read_backward(), on_success, compiler.flags());
            if compiler.one_byte() && !result.can_match_latin1(compiler) {
                let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
                return backtrack;
            }
            return result.cast();
        }
        if self.is_negated() {
            // With /v, character classes are never negated.
            // https://tc39.es/ecma262/#sec-compileatom
            // Atom :: CharacterClass
            //   4. Assert: cc.[[Invert]] is false.
            // Instead the complement is created when evaluating the class set.
            // The only exception is the "nothing range" (negated everything), which is
            // internally created for an empty set.
            // DCHECK_IMPLIES(is_unicode_sets(compiler->flags()), ranges->length() == 1 &&
            //     ranges->first().is_everything(MAX_CODE_POINT));
            let negated = zone.make(ZoneList::<CharacterRange>::new(2, zone));
            CharacterRange::negate(ranges, negated, zone);
            ranges = negated;
        }
        if ranges.length() == 0 {
            let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
            return backtrack;
        }
        if self.set.is_standard() && self.standard_type() == standard_character_set::EVERYTHING {
            return unanchored_advance(compiler, on_success);
        }
        // Split ranges in order to handle surrogates correctly:
        // - Surrogate pairs: translate the 32-bit code point into two uc16 code
        //   units (irregexp operates only on code units).
        // - Lone surrogates: these require lookarounds to ensure we don't match in
        //   the middle of a surrogate pair.
        let result = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
        rt::object!(splitter = UnicodeRangeSplitter::construct(ranges));
        add_bmp_characters(compiler, result, on_success, splitter);
        add_non_bmp_surrogate_pairs(compiler, result, on_success, splitter);
        add_lone_lead_surrogates(compiler, result, on_success, splitter);
        add_lone_trail_surrogates(compiler, result, on_success, splitter);
        if ranges.length() > MAX_RANGES_TO_INLINE {
            result.set_do_not_inline();
        }
        if result.alternatives().length() == 1 {
            return result.alternatives().at(0).node();
        }
        result.cast()
    }
}

/// Arbitrary.
pub const MAX_RANGES_TO_INLINE: i32 = 32;

impl ClassSetOperand {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let zone = compiler.zone();
        let size: i32 = (if self.has_strings() { MapTree::size(&*self.strings()) as i32 } else { 0i32 })
            .wrapping_add(if self.ranges().is_empty() { 0 } else { 1 });
        if size == 0 {
            // If neither ranges nor strings are present, the operand is equal to an
            // empty range (matching nothing).
            let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
            return backtrack;
        }
        let alternatives = zone.make(ZoneList::<Ptr<Tree>>::new(size, zone));
        // Strings are sorted by length first (larger strings before shorter ones).
        // See the comment on CharacterClassStrings.
        // Empty strings (if present) are added after character ranges.
        let mut empty_string: Ptr<Tree> = Ptr::null();
        if self.has_strings() {
            let range = self.strings();
            let begin = MapTree::begin_mut(&*range);
            let end = MapTree::end_mut(&*range);
            while ne(begin, end) {
                let string = *begin.deref();
                if string.second.dyn_is_empty() {
                    empty_string = string.second;
                } else {
                    (*alternatives).add_2(string.second, zone);
                }
                begin.inc();
            }
        }
        if !self.ranges().is_empty() {
            // In unicode sets mode case folding has to be done at precise locations
            // (e.g. before building complements).
            // It is therefore the parsers responsibility to case fold (sub-) ranges
            // before creating ClassSetOperands.
            (*alternatives).add_2(
                zone.make_class_ranges(zone, self.ranges(), Flags::from_flag(ClassRanges::NO_CASE_FOLDING_NEEDED))
                    .cast(),
                zone,
            );
        }
        if !empty_string.is_null() {
            (*alternatives).add_2(empty_string, zone);
        }
        let tree: Ptr<Tree> =
            if size == 1 { *alternatives.first() } else { zone.make_disjunction(alternatives).cast() };
        let node = tree.to_node(compiler, on_success);
        node
    }
}

impl ClassSetExpression {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let zone = compiler.zone();
        let temp_ranges = zone.make(ZoneList::<CharacterRange>::new(4, zone));
        let root = Self::compute_expression(self.p().cast(), temp_ranges, zone);
        let node = root.to_node(compiler, on_success);
        node
    }
}

impl ClassSetOperand {
    pub unsafe fn union_(&self, other: Ptr<Self>, zone: Ptr<Zone>) {
        self.ranges().add_all(other.ranges(), zone);
        if other.has_strings() {
            if self.strings.is_null() {
                self.m().strings = zone.make_zone_map::<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>(zone);
            }
            MapTree::insert_with_last::<__map_iterator<TreeIteratorTree>>(
                &*self.strings(),
                MapTree::begin_mut(&*other.strings()),
                MapTree::end_mut(&*other.strings()),
            );
        }
    }

    pub unsafe fn intersect(&self, other: Ptr<Self>, temp_ranges: Ptr<ZoneList<CharacterRange>>, zone: Ptr<Zone>) {
        CharacterRange::intersect(self.ranges(), other.ranges(), temp_ranges, zone);
        swap_mut_character_range(self.ranges(), temp_ranges);
        temp_ranges.rewind(0);
        if self.has_strings() {
            if !other.has_strings() {
                MapTree::clear(&*self.strings());
            } else {
                let mut iter = MapTree::begin_mut(&*self.strings());
                while ne(iter, MapTree::end_mut(&*self.strings())) {
                    if map::eq(
                        MapTree::find_mut(&*other.strings(), iter.first.p()),
                        MapTree::end_mut(&*other.strings()),
                    ) {
                        iter = MapTree::erase(&*self.strings(), iter);
                    } else {
                        iter.post_inc(0);
                    }
                }
            }
        }
    }

    pub unsafe fn subtract(&self, other: Ptr<Self>, temp_ranges: Ptr<ZoneList<CharacterRange>>, zone: Ptr<Zone>) {
        CharacterRange::subtract(self.ranges(), other.ranges(), temp_ranges, zone);
        swap_mut_character_range(self.ranges(), temp_ranges);
        temp_ranges.rewind(0);
        if self.has_strings() && other.has_strings() {
            let mut iter = MapTree::begin_mut(&*self.strings());
            while ne(iter, MapTree::end_mut(&*self.strings())) {
                if ne(MapTree::find_mut(&*other.strings(), iter.first.p()), MapTree::end_mut(&*other.strings())) {
                    iter = MapTree::erase(&*self.strings(), iter);
                } else {
                    iter.post_inc(0);
                }
            }
        }
    }
}

impl ClassSetExpression {
    /// Recursively evaluates the tree rooted at |root|, computing the valid
    /// CharacterRanges and strings after applying all set operations.
    /// The original tree will be modified by this method, so don't store pointers
    /// to inner nodes of the tree somewhere else!
    /// Modifying the tree in-place saves memory and speeds up multiple calls of
    /// the method (e.g. when unrolling quantifiers).
    /// |temp_ranges| is used for intermediate results, passed as parameter to
    /// avoid allocating new lists all the time.
    pub unsafe fn compute_expression(
        root: Ptr<Tree>,
        temp_ranges: Ptr<ZoneList<CharacterRange>>,
        zone: Ptr<Zone>,
    ) -> Ptr<ClassSetOperand> {
        // DCHECK(temp_ranges->is_empty());
        if root.dyn_is_class_set_operand() {
            return root.dyn_as_class_set_operand();
        }
        // DCHECK(root->is_class_set_expression());
        let node = root.dyn_as_class_set_expression();
        let result = Self::compute_expression(*node.operands().at(0), temp_ranges, zone);
        match node.operation() {
            OperationType::Union => {
                let mut i: i32 = 1;
                while i < node.operands().length() {
                    let op = Self::compute_expression(*node.operands().at(i), temp_ranges, zone);
                    result.union_(op, zone);
                    i += 1;
                }
                CharacterRange::canonicalize(result.ranges());
            }
            OperationType::Intersection => {
                let mut i: i32 = 1;
                while i < node.operands().length() {
                    let op = Self::compute_expression(*node.operands().at(i), temp_ranges, zone);
                    result.intersect(op, temp_ranges, zone);
                    i += 1;
                }
            }
            OperationType::Subtraction => {
                let mut i: i32 = 1;
                while i < node.operands().length() {
                    let op = Self::compute_expression(*node.operands().at(i), temp_ranges, zone);
                    result.subtract(op, temp_ranges, zone);
                    i += 1;
                }
            }
        }
        if node.is_negated() {
            rt::dcheck!(!result.has_strings());
            CharacterRange::negate(result.ranges(), temp_ranges, zone);
            swap_mut_character_range(result.ranges(), temp_ranges);
            temp_ranges.rewind(0);
            node.m().is_negated = false;
        }
        // Store the result as single operand of the current node.
        node.operands().set(0, result.cast());
        node.operands().rewind(1);
        result
    }
}

pub unsafe fn starts_with_atom(tree: Ptr<Tree>) -> bool {
    if tree.dyn_is_atom() {
        return true;
    }
    tree.dyn_is_text() && tree.dyn_as_text().starts_with_atom()
}

pub unsafe fn first_atom(tree: Ptr<Tree>) -> Ptr<Atom> {
    if tree.dyn_is_atom() {
        return tree.dyn_as_atom();
    }
    tree.dyn_as_text().first_atom()
}

pub unsafe fn compare_first_char(a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> i32 {
    let atom1 = first_atom(*a);
    let atom2 = first_atom(*b);
    let character1 = *atom1.data().at(0);
    let character2 = *atom2.data().at(0);
    if character1 < character2 {
        return -1;
    }
    if character1 > character2 {
        return 1;
    }
    0
}

pub unsafe fn compare_first_char_plain(p0: *const Ptr<Tree>, p1: *const Ptr<Tree>) -> i32 {
    compare_first_char(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn case_folding_mode(flags: Flags<i32, i32, i32>) -> CaseFoldingMode {
    if is_either_unicode(flags) { CaseFoldingMode::Unicode } else { CaseFoldingMode::NonUnicode }
}

/// Use the matcher's case equivalence (see
/// TextNode::get_case_independent_letters). Full case folding would, for example,
/// conflate U+017F and 's' under /i.
pub unsafe fn compare_case_insensitive(mode: CaseFoldingMode, a: u16, b: u16) -> i32 {
    if a == b {
        return 0;
    }
    CaseFolding::equivalence_key(a as i32, mode).wrapping_sub(CaseFolding::equivalence_key(b as i32, mode))
}

pub unsafe fn compare_first_char_case_insensitive(mode: CaseFoldingMode, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> i32 {
    let atom1 = first_atom(*a);
    let atom2 = first_atom(*b);
    compare_case_insensitive(mode, *atom1.data().at(0), *atom2.data().at(0))
}

pub unsafe fn equals(ignore_case: bool, mode: CaseFoldingMode, a: u16, b: u16) -> bool {
    if a == b {
        return true;
    }
    if ignore_case {
        return compare_case_insensitive(mode, a, b) == 0;
    }
    // Case-sensitive equality already checked above.
    false
}

pub unsafe fn char_at_equals(ignore_case: bool, mode: CaseFoldingMode, index: i32, a: Ptr<Atom>, b: Ptr<Atom>) -> bool {
    equals(ignore_case, mode, *a.data().at(index as usize), *b.data().at(index as usize))
}

impl Disjunction {
    /// We can stable sort runs of atoms, since the order does not matter if they
    /// start with different characters.
    /// Returns true if any consecutive atoms were found.
    pub unsafe fn sort_consecutive_atoms(&self, compiler: Ptr<Compiler>) -> bool {
        let alternatives = self.alternatives();
        let length = alternatives.length();
        let mut found_consecutive_atoms = false;
        let mut i: i32 = 0;
        while i < length {
            while i < length {
                let alternative = *alternatives.at(i);
                if starts_with_atom(alternative) {
                    break;
                }
                i += 1;
            }
            // i is length or it is the index of an atom.
            if i == length {
                break;
            }
            let first_atom = i;
            i = i.wrapping_add(1);
            while i < length {
                let alternative = *alternatives.at(i);
                if !starts_with_atom(alternative) {
                    break;
                }
                i += 1;
            }
            // Sort atoms to bring common prefixes together. A case-insensitive sort
            // must preserve the order of alternatives whose first characters are
            // equivalent: changing /is|I/ to /I|is/ would change the match result.
            // DCHECK_LT(first_atom, alternatives->length());
            // DCHECK_LE(i, alternatives->length());
            rt::dcheck!(first_atom <= i);
            if is_ignore_case(compiler.flags()) {
                let mode = case_folding_mode(compiler.flags());
                let compare_closure = SortConsecutiveAtomsClosure { mode };
                alternatives.stable_sort(compare_closure, first_atom as usize, i.wrapping_sub(first_atom) as usize);
            } else {
                alternatives.stable_sort::<Option<unsafe fn(*const Ptr<Tree>, *const Ptr<Tree>) -> i32>>(
                    Some(compare_first_char_plain),
                    first_atom as usize,
                    i.wrapping_sub(first_atom) as usize,
                );
            }
            if i.wrapping_sub(first_atom) > 1 {
                found_consecutive_atoms = true;
            }
            i = i.wrapping_add(1);
        }
        found_consecutive_atoms
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortConsecutiveAtomsClosure {
    pub mode: CaseFoldingMode,
}

impl SortConsecutiveAtomsClosure {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<Ptr<Tree>>, b: Ptr<Ptr<Tree>>) -> i32 {
        compare_first_char_case_insensitive(self.mode, a, b)
    }
}

impl Disjunction {
    /// Optimizes ab|ac|az to a(?:b|c|d).
    pub unsafe fn rationalize_consecutive_atoms(&self, compiler: Ptr<Compiler>) {
        let zone = compiler.zone();
        let alternatives = self.alternatives();
        let length = alternatives.length();
        let ignore_case = is_ignore_case(compiler.flags());
        let mode = case_folding_mode(compiler.flags());
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *alternatives.at(i);
            if !starts_with_atom(alternative) {
                *alternatives
                    .at({
                        let v = write_posn;
                        write_posn = v.wrapping_add(1);
                        v
                    })
                    .m() = *alternatives.at(i);
                i += 1;
                continue;
            }
            let atom = first_atom(alternative);
            let common_prefix = *atom.data().at(0);
            let first_with_prefix = i;
            let mut prefix_length = atom.length();
            i = i.wrapping_add(1);
            while i < length {
                alternative = *alternatives.at(i);
                if !starts_with_atom(alternative) {
                    break;
                }
                let alt_atom = first_atom(alternative);
                let new_prefix = *alt_atom.data().at(0);
                if !equals(ignore_case, mode, new_prefix, common_prefix) {
                    break;
                }
                prefix_length = prefix_length.min(alt_atom.length());
                i += 1;
            }
            if i > first_with_prefix.wrapping_add(2) {
                // Found worthwhile run of alternatives with common prefix of at least one
                // character.  The sorting function above did not sort on more than one
                // character for reasons of correctness, but there may still be a longer
                // common prefix if the terms were similar or presorted in the input.
                // Find out how long the common prefix is.
                let run_length = i.wrapping_sub(first_with_prefix);
                let alt_atom = first_atom(*alternatives.at(first_with_prefix));
                (*alternatives.at(first_with_prefix)).dyn_as_atom();
                let mut j: i32 = 1;
                while j < run_length && prefix_length > 1 {
                    let old_atom = first_atom(*alternatives.at(j.wrapping_add(first_with_prefix)));
                    let mut k: i32 = 1;
                    while k < prefix_length {
                        if !char_at_equals(ignore_case, mode, k, alt_atom, old_atom) {
                            prefix_length = k;
                            break;
                        }
                        k += 1;
                    }
                    j += 1;
                }
                let prefix = zone.make(Atom::new(alt_atom.data().sub_vector(0, prefix_length as usize)));
                let pair = zone.make(ZoneList::<Ptr<Tree>>::new(2, zone));
                (*pair).add_2(prefix.cast(), zone);
                let suffixes = zone.make(ZoneList::<Ptr<Tree>>::new(run_length, zone));
                for j in 0..run_length {
                    if (*alternatives.at(j.wrapping_add(first_with_prefix))).dyn_is_atom() {
                        let old_atom = (*alternatives.at(j.wrapping_add(first_with_prefix))).dyn_as_atom();
                        let len = old_atom.length();
                        if len == prefix_length {
                            (*suffixes).add_2(zone.make(Empty::new()).cast(), zone);
                        } else {
                            let suffix = zone
                                .make(Atom::new(old_atom.data().sub_vector(prefix_length as usize, len as usize)))
                                .cast::<Tree>();
                            (*suffixes).add_2(suffix, zone);
                        }
                    } else {
                        let new_text = zone.make(Text::new(zone));
                        let old_text = (*alternatives.at(j.wrapping_add(first_with_prefix))).dyn_as_text();
                        let old_atom = old_text.first_atom();
                        let len = old_atom.length();
                        if len != prefix_length {
                            let suffix =
                                zone.make(Atom::new(old_atom.data().sub_vector(prefix_length as usize, len as usize)));
                            new_text.add_element(TextElement::from_atom(suffix), zone);
                        }
                        let mut k: i32 = 1;
                        while k < old_text.elements().length() {
                            new_text.add_element(*old_text.elements().at(k), zone);
                            k += 1;
                        }
                        if new_text.elements().length() != 0 {
                            (*suffixes).add_2(new_text.cast(), zone);
                        } else {
                            (*suffixes).add_2(zone.make(Empty::new()).cast(), zone);
                        }
                    }
                }
                (*pair).add_2(zone.make_disjunction(suffixes).cast(), zone);
                *alternatives
                    .at({
                        let v = write_posn;
                        write_posn = v.wrapping_add(1);
                        v
                    })
                    .m() = zone.make_alternative(pair).cast();
            } else {
                // Just copy any non-worthwhile alternatives.
                for j in first_with_prefix..i {
                    *alternatives
                        .at({
                            let v = write_posn;
                            write_posn = v.wrapping_add(1);
                            v
                        })
                        .m() = *alternatives.at(j);
                }
            }
        }
        alternatives.rewind(write_posn); // Trim end of array.
    }

    /// Optimizes b|c|z to [bcz].
    pub unsafe fn fix_single_character_disjunctions(&self, compiler: Ptr<Compiler>) {
        let zone = compiler.zone();
        let alternatives = self.alternatives();
        let length = alternatives.length();
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *alternatives.at(i);
            if !alternative.dyn_is_atom() {
                *alternatives
                    .at({
                        let v = write_posn;
                        write_posn = v.wrapping_add(1);
                        v
                    })
                    .m() = *alternatives.at(i);
                i += 1;
                continue;
            }
            let atom = alternative.dyn_as_atom();
            if atom.length() != 1 {
                *alternatives
                    .at({
                        let v = write_posn;
                        write_posn = v.wrapping_add(1);
                        v
                    })
                    .m() = *alternatives.at(i);
                i = i.wrapping_add(1);
                continue;
            }
            let flags = compiler.flags();
            // DCHECK_IMPLIES(is_either_unicode(flags), !unibrow::Utf16::is_lead_surrogate(atom->data().at(0)));
            let mut contains_trail_surrogate = Utf16::is_trail_surrogate(*atom.data().at(0) as i32);
            let first_in_run = i;
            i = i.wrapping_add(1);
            // Find a run of single-character atom alternatives that have identical
            // flags (case independence and unicode-ness).
            while i < length {
                alternative = *alternatives.at(i);
                if !alternative.dyn_is_atom() {
                    break;
                }
                let alt_atom = alternative.dyn_as_atom();
                if alt_atom.length() != 1 {
                    break;
                }
                // DCHECK_IMPLIES(is_either_unicode(flags), !unibrow::Utf16::is_lead_surrogate(alt_atom->data().at(0)));
                contains_trail_surrogate |= Utf16::is_trail_surrogate(*alt_atom.data().at(0) as i32);
                i += 1;
            }
            if i > first_in_run.wrapping_add(1) {
                // Found non-trivial run of single-character alternatives.
                let run_length = i.wrapping_sub(first_in_run);
                let ranges = zone.make(ZoneList::<CharacterRange>::new(2, zone));
                for j in 0..run_length {
                    let old_atom = (*alternatives.at(j.wrapping_add(first_in_run))).dyn_as_atom();
                    rt::dcheck!(old_atom.length() == 1);
                    (*ranges).add(Ptr::to(&mut CharacterRange::singleton(*old_atom.data().at(0) as u32)), zone);
                }
                let mut class_ranges_flags = Flags::<u32, u32, u32>::new();
                if is_either_unicode(flags) && contains_trail_surrogate {
                    class_ranges_flags = Flags::from_flag(ClassRanges::CONTAINS_SPLIT_SURROGATE);
                }
                *alternatives
                    .at({
                        let v = write_posn;
                        write_posn = v.wrapping_add(1);
                        v
                    })
                    .m() = zone.make_class_ranges(zone, ranges, class_ranges_flags).cast();
            } else {
                // Just copy any trivial alternatives.
                for j in first_in_run..i {
                    *alternatives
                        .at({
                            let v = write_posn;
                            write_posn = v.wrapping_add(1);
                            v
                        })
                        .m() = *alternatives.at(j);
                }
            }
        }
        alternatives.rewind(write_posn); // Trim end of array.
    }

    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let alternatives = self.alternatives();
        if alternatives.length() > 2 {
            if !compiler.read_backward() && V8_FLAGS.regexp_optimization.to_value() {
                // We deliberately disable sort_consecutive_atoms and
                // rationalize_consecutive_atoms in lookbehinds rather than keep
                // rationalizing already-adjacent runs. Lookbehind disjunctions must keep
                // source order. The code generator already turns off quick checks,
                // Boyer-Moore and first-char dispatch when reading backward, so the
                // passes buy almost nothing there.
                let found_consecutive_atoms = self.sort_consecutive_atoms(compiler);
                if found_consecutive_atoms {
                    self.rationalize_consecutive_atoms(compiler);
                }
            }
            self.fix_single_character_disjunctions(compiler);
            if alternatives.length() == 1 {
                return (*alternatives.at(0)).to_node(compiler, on_success);
            }
        }
        let length = alternatives.length();
        let result = compiler.zone().make(ChoiceNode::new(length, compiler.flags(), compiler.zone()));
        for i in 0..length {
            let alternative = GuardedAlternative::new((*alternatives.at(i)).to_node(compiler, on_success));
            if !alternative.node().dyn_is_backtrack() {
                result.add_alternative(alternative);
            }
        }
        let node_length = result.alternatives().length();
        if node_length >= 2 {
            return result.cast();
        }
        if node_length == 1 {
            return result.alternatives().at(0).node();
        }
        let zone = on_success.zone();
        let backtrack = zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast::<Node>();
        backtrack
    }
}

impl Quantifier {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        Self::to_node(self.min(), self.max(), self.is_greedy(), self.body(), compiler, on_success, false)
    }
}

/// Desugar \b to (?<=\w)(?=\W)|(?<=\W)(?=\w) and
///         \B to (?<=\w)(?=\w)|(?<=\W)(?=\W)
pub unsafe fn boundary_assertion_as_lookaround(
    compiler: Ptr<Compiler>,
    on_success: Ptr<Node>,
    type_: AssertionType,
) -> Ptr<Node> {
    check!(needs_unicode_case_equivalents(compiler.flags()), c"NeedsUnicodeCaseEquivalents(compiler->flags())");
    let zone = compiler.zone();
    let word_range = zone.make(ZoneList::<CharacterRange>::new(2, zone));
    CharacterRange::add_class_escape(standard_character_set::WORD, word_range, true, zone);
    let stack_register = compiler.unicode_lookaround_stack_register();
    let position_register = compiler.unicode_lookaround_position_register();
    let result = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
    // Add two choices. The (non-)boundary could start with a word or
    // a non-word-character.
    for i in 0..2i32 {
        let lookbehind_for_word = i == 0;
        let lookahead_for_word = matches!(type_, AssertionType::BOUNDARY) ^ lookbehind_for_word;
        // Look to the left.
        rt::local!(
            lookbehind = LookaroundBuilder::construct(
                lookbehind_for_word,
                on_success,
                compiler,
                stack_register,
                position_register,
                0,
                0
            )
        );
        let backward = TextNode::create_for_character_ranges(
            zone,
            word_range,
            true,
            lookbehind.on_match_success(),
            compiler.flags(),
        )
        .cast::<Node>();
        // Look to the right.
        rt::local!(
            lookahead = LookaroundBuilder::construct(
                lookahead_for_word,
                lookbehind.for_match(compiler, backward),
                compiler,
                stack_register,
                position_register,
                0,
                0
            )
        );
        let forward = TextNode::create_for_character_ranges(
            zone,
            word_range,
            false,
            lookahead.on_match_success(),
            compiler.flags(),
        )
        .cast::<Node>();
        result.add_alternative(GuardedAlternative::new(lookahead.for_match(compiler, forward)));
    }
    result.cast()
}

impl Assertion {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let zone = compiler.zone();
        match self.assertion_type() {
            AssertionType::START_OF_LINE => {
                let node = AssertionNode::after_newline(on_success, compiler.flags()).cast::<Node>();
                node
            }
            AssertionType::START_OF_INPUT => {
                let node = AssertionNode::at_start(on_success, compiler.flags()).cast::<Node>();
                node
            }
            AssertionType::BOUNDARY => {
                let node: Ptr<Node> = if needs_unicode_case_equivalents(compiler.flags()) {
                    boundary_assertion_as_lookaround(compiler, on_success, AssertionType::BOUNDARY)
                } else {
                    AssertionNode::at_boundary(on_success, compiler.flags()).cast()
                };
                node
            }
            AssertionType::NON_BOUNDARY => {
                let node: Ptr<Node> = if needs_unicode_case_equivalents(compiler.flags()) {
                    boundary_assertion_as_lookaround(compiler, on_success, AssertionType::NON_BOUNDARY)
                } else {
                    AssertionNode::at_non_boundary(on_success, compiler.flags()).cast()
                };
                node
            }
            AssertionType::END_OF_INPUT => {
                let node = AssertionNode::at_end(on_success, compiler.flags()).cast::<Node>();
                node
            }
            AssertionType::END_OF_BUFFER => {
                // \Z matches at end-of-input, OR end-of-input preceded by a single
                // line terminator, OR end-of-input preceded by a trailing \r\n.
                // Desugar as:
                //   (?: (?:\r\n | [LF CR LS PS]) AT_END ) | AT_END
                // wrapped so that the inner consumption is a positive lookahead
                // (state is restored on success). The CRLF alternative is listed
                // first so that a trailing "\r\n" takes the two-char branch
                // without first trying the single-char branch and backtracking.
                let stack_pointer_register = compiler.allocate_register();
                let position_register = compiler.allocate_register();
                rt::local!(
                    lookahead = LookaroundBuilder::construct(
                        true,
                        on_success,
                        compiler,
                        stack_pointer_register,
                        position_register,
                        0,
                        0
                    )
                );
                let submatch_success = lookahead.on_match_success();
                // Alt A: \r\n atom then AT_END (inside the lookahead).
                let crlf_atom =
                    zone.make(Atom::new(zone.clone_vector(array_vector::<u16, 2>(TO_NODE_IMPL_CRLF.p())).to_vector()));
                let crlf_elms = zone.make(ZoneList::<TextElement>::new(1, zone));
                (*crlf_elms).add(Ptr::to(&mut TextElement::from_atom(crlf_atom)), zone);
                let crlf_at_end = AssertionNode::at_end(submatch_success, compiler.flags());
                let crlf_matcher = zone.make(TextNode::new(crlf_elms, false, crlf_at_end.cast(), compiler.flags()));
                // Alt B: [LF CR LS PS] then AT_END.
                let lt_atom = zone.make(ClassRanges::new(standard_character_set::LINE_TERMINATOR));
                let lt_at_end = AssertionNode::at_end(submatch_success, compiler.flags());
                let lt_matcher = zone.make_text_node(lt_atom, false, lt_at_end.cast(), compiler.flags());
                // Inner choice: CRLF first, then single LT.
                let inner_choice = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
                inner_choice.add_alternative(GuardedAlternative::new(crlf_matcher.cast()));
                inner_choice.add_alternative(GuardedAlternative::new(lt_matcher.cast()));
                // Wrap inner choice in a positive lookahead.
                let lookahead_node = lookahead.for_match(compiler, inner_choice.cast());
                // Outer choice: either the trailing-terminator lookahead matches, or
                // we're already at end-of-input.
                let result = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
                result.add_alternative(GuardedAlternative::new(lookahead_node));
                result.add_alternative(GuardedAlternative::new(
                    AssertionNode::at_end(on_success, compiler.flags()).cast(),
                ));
                result.cast()
            }
            AssertionType::END_OF_LINE => {
                // Compile $ in multiline regexps as an alternation with a positive
                // lookahead in one side and an end-of-input on the other side.
                // We need two registers for the lookahead.
                let stack_pointer_register = compiler.allocate_register();
                let position_register = compiler.allocate_register();
                // The ChoiceNode to distinguish between a newline and end-of-input.
                let result = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
                // Create a newline atom.
                let newline_ranges = zone.make(ZoneList::<CharacterRange>::new(3, zone));
                CharacterRange::add_class_escape(standard_character_set::LINE_TERMINATOR, newline_ranges, false, zone);
                let submatch_success = ActionNode::positive_submatch_success(
                    stack_pointer_register,
                    position_register,
                    /* No captures inside. */ 0,
                    /* Ignored if no captures. */ -1,
                    on_success,
                    compiler.flags(),
                );
                let newline_atom = zone.make(ClassRanges::new(standard_character_set::LINE_TERMINATOR));
                let newline_matcher =
                    zone.make_text_node(newline_atom, false, submatch_success.cast(), compiler.flags());
                // Create an end-of-input matcher.
                let end_of_line = ActionNode::begin_positive_submatch(
                    stack_pointer_register,
                    position_register,
                    newline_matcher.cast(),
                    submatch_success,
                    compiler.flags(),
                )
                .cast::<Node>();
                // Add the two alternatives to the ChoiceNode.
                let eol_alternative = GuardedAlternative::new(end_of_line);
                result.add_alternative(eol_alternative);
                let end_alternative =
                    GuardedAlternative::new(AssertionNode::at_end(on_success, compiler.flags()).cast());
                result.add_alternative(end_alternative);
                result.cast()
            }
        }
    }
}

/// Alt A: \r\n atom then AT_END (inside the lookahead).
pub static TO_NODE_IMPL_CRLF: rt::Const<[u16; 2]> = rt::Const::new([13, b'\n' as u16]);

impl BackReference {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let mut backref_node = on_success;
        // Only one of the captures in the list can actually match. Since
        // back-references to unmatched captures are treated as empty, we can simply
        // create back-references to all possible captures.
        let range = self.captures();
        for capture in rt::values(range.begin(), range.end()) {
            capture.set_is_backreferenced();
            backref_node = compiler
                .zone()
                .make(BackReferenceNode::new(
                    Capture::start_register(capture.index()),
                    Capture::end_register(capture.index()),
                    compiler.read_backward(),
                    backref_node,
                    compiler.flags(),
                ))
                .cast();
        }
        backref_node
    }
}

impl Empty {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> { on_success }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModifiersScope {
    pub compiler: Ptr<Compiler>,
    pub previous_flags: Flags<i32, i32, i32>,
}

impl ModifiersScope {
    #[inline]
    pub unsafe fn new(compiler: Ptr<Compiler>, flags: Flags<i32, i32, i32>) -> Self {
        let this = Self { compiler, previous_flags: compiler.flags() };
        compiler.set_flags(flags);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.compiler.set_flags(self.previous_flags); }
}

impl rt::Destroy for ModifiersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModifiersScope) { ModifiersScope::destroy(&*this) }
}

impl Group {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let _modifiers_scope = rt::scoped(ModifiersScope::new(compiler, self.flags()));
        self.body.to_node(compiler, on_success)
    }
}

impl LookaroundBuilder {
    pub unsafe fn construct(
        &self,
        is_positive: bool,
        on_success: Ptr<Node>,
        compiler: Ptr<Compiler>,
        stack_pointer_register: i32,
        position_register: i32,
        capture_register_count: i32,
        capture_register_start: i32,
    ) {
        self.m().is_positive = is_positive;
        self.m().on_success = on_success;
        self.m().stack_pointer_register = stack_pointer_register;
        self.m().position_register = position_register;
        if self.is_positive {
            self.m().on_match_success = ActionNode::positive_submatch_success(
                stack_pointer_register,
                position_register,
                capture_register_count,
                capture_register_start,
                self.on_success,
                compiler.flags(),
            )
            .cast();
        } else {
            let zone = self.on_success.zone();
            self.m().on_match_success = zone
                .make(NegativeSubmatchSuccess::new(
                    stack_pointer_register,
                    position_register,
                    capture_register_count,
                    capture_register_start,
                    compiler.flags(),
                    zone,
                ))
                .cast();
        }
    }

    pub unsafe fn for_match(&self, compiler: Ptr<Compiler>, match_: Ptr<Node>) -> Ptr<Node> {
        if self.is_positive {
            let on_match_success = self.on_match_success.dyn_as_action_node();
            let node = ActionNode::begin_positive_submatch(
                self.stack_pointer_register,
                self.position_register,
                match_,
                on_match_success,
                compiler.flags(),
            )
            .cast::<Node>();
            node
        } else {
            let zone = self.on_success.zone();
            // We use a ChoiceNode to represent the negative lookaround. The first
            // alternative is the negative match. On success, the end node backtracks.
            // On failure, the second alternative is tried and leads to success.
            // NegativeLookaroundChoiceNode is a special ChoiceNode that ignores the
            // first exit when calculating quick checks.
            let choice_node = zone
                .make_negative_lookaround_choice_node(
                    GuardedAlternative::new(match_),
                    GuardedAlternative::new(self.on_success),
                    compiler.flags(),
                    zone,
                )
                .cast::<ChoiceNode>();
            let node = ActionNode::begin_negative_submatch(
                self.stack_pointer_register,
                self.position_register,
                choice_node.cast(),
                compiler.flags(),
            )
            .cast::<Node>();
            node
        }
    }
}

impl Lookaround {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let stack_pointer_register = compiler.allocate_register();
        let position_register = compiler.allocate_register();
        let registers_per_capture: i32 = 2;
        let register_of_first_capture: i32 = 2;
        let register_count = self.capture_count.wrapping_mul(registers_per_capture);
        let register_start =
            register_of_first_capture.wrapping_add(self.capture_from.wrapping_mul(registers_per_capture));
        let was_reading_backward = compiler.read_backward();
        compiler.set_read_backward(matches!(self.type_(), LookaroundType::LOOKBEHIND));
        rt::local!(
            builder = LookaroundBuilder::construct(
                self.is_positive(),
                on_success,
                compiler,
                stack_pointer_register,
                position_register,
                register_count,
                register_start
            )
        );
        let match_ = self.body.to_node(compiler, builder.on_match_success());
        if match_.dyn_is_backtrack() && (self.is_positive() || compiler.is_regexp_too_big()) {
            compiler.set_read_backward(was_reading_backward);
            return match_;
        }
        let result = builder.for_match(compiler, match_);
        compiler.set_read_backward(was_reading_backward);
        result
    }
}

impl Capture {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        Self::to_node(self.body(), compiler, on_success, self.p())
    }

    pub unsafe fn to_node(
        body: Ptr<Tree>,
        compiler: Ptr<Compiler>,
        on_success: Ptr<Node>,
        capture: Ptr<Self>,
    ) -> Ptr<Node> {
        rt::dcheck!(!body.is_null());
        let index: i32 = if capture.is_null() { 0 } else { capture.index() };
        let mut start_reg = Self::start_register(index);
        let mut end_reg = Self::end_register(index);
        if compiler.read_backward() {
            swap_mut(start_reg.p(), end_reg.p());
        }
        let store_end = ActionNode::store_position(end_reg, on_success, compiler.flags(), capture).cast::<Node>();
        let body_node = body.to_node(compiler, store_end);
        if body_node.dyn_is_backtrack() {
            return body_node;
        }
        let node = ActionNode::store_position(start_reg, body_node, compiler.flags(), capture).cast::<Node>();
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionSequenceRewriter {
    pub _empty: u8,
}

impl AssertionSequenceRewriter {
    /// TODO(jgruber): Consider moving this to a separate AST tree rewriter pass
    /// instead of sprinkling rewrites into the AST->Node conversion process.
    #[inline]
    pub unsafe fn maybe_rewrite(terms: Ptr<ZoneList<Ptr<Tree>>>, compiler: Ptr<Compiler>) -> Ptr<ZoneList<Ptr<Tree>>> {
        let zone = compiler.zone();
        let flags = compiler.flags();
        let mut has_assertion = false;
        let mut needs_flattening = false;
        let mut i: i32 = 0;
        while i < terms.length() {
            let t = *terms.at(i);
            if t.dyn_is_assertion() {
                has_assertion = true;
            } else if t.dyn_is_alternative() || (t.dyn_is_group() && t.dyn_as_group().flags().eq(flags)) {
                needs_flattening = true;
            }
            i += 1;
        }
        if !has_assertion && !needs_flattening {
            return terms;
        }
        let flattened = zone.make(ZoneList::<Ptr<Tree>>::new(terms.length(), zone));
        let mut seen_assertions: u32 = 0;
        let mut sequence_start_idx: i32 = -1;
        let mut i: i32 = 0;
        while i < terms.length() {
            Self::append_flattened_and_fold(
                flattened,
                *terms.at(i),
                flags,
                zone,
                seen_assertions.p(),
                sequence_start_idx.p(),
            );
            i += 1;
        }
        flattened
    }

    /// Appends a term to the flattened list, unwrapping same-flag Groups and
    /// Alternatives while folding consecutive assertions in a single pass.
    ///
    /// All assertions are zero width, so a consecutive sequence of assertions is
    /// order-independent. We optimize consecutive assertions by:
    /// 1. Folding all identical assertions (e.g. \b\b -> \b). Duplicate assertions
    ///    are skipped during list construction without creating Empty AST nodes.
    /// 2. Collapsing conflicting assertion combinations (e.g. \b\B) into a single
    ///    failure node (ClassRanges).
    ///
    /// Note some crucial safety invariants:
    /// 1. Concatenation is associative, so nested Alternatives are completely
    ///    redundant and can be flattened: A(BC)D -> ABCD.
    /// 2. Only same-flags groups are flattened (ensuring flag scoping is
    ///    correct).
    /// 3. Quantified groups, capturing groups, and lookarounds are represented
    ///    by Quantifier, Capture, and Lookaround nodes respectively. Since they
    ///    are not Group nodes, they are naturally shielded from flattening here,
    ///    preserving correct syntax and quantifier bindings.
    #[inline]
    pub unsafe fn append_flattened_and_fold(
        list: Ptr<ZoneList<Ptr<Tree>>>,
        term: Ptr<Tree>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
        seen_assertions: Ptr<u32>,
        sequence_start_idx: Ptr<i32>,
    ) {
        if term.dyn_is_assertion() {
            let assertion = term.dyn_as_assertion();
            let bit = 1i32.wrapping_shl(assertion.assertion_type() as u32) as u32;
            if (*seen_assertions & bit) != 0 {
                // Duplicate assertion! Skip adding it to the list.
                return;
            }
            *seen_assertions.m() |= bit;
            let always_fails_mask =
                ((1i32 << AssertionType::BOUNDARY as i32) | (1 << AssertionType::NON_BOUNDARY as i32)) as u32;
            if (*seen_assertions & always_fails_mask) == always_fails_mask {
                // Replace the current assertion sequence with a single node that always
                // fails.
                rt::dcheck!(*sequence_start_idx != -1);
                list.rewind(*sequence_start_idx);
                let ranges = zone.make(ZoneList::<CharacterRange>::new(0, zone));
                (*list).add_2(zone.make_class_ranges(zone, ranges, Flags::<u32, u32, u32>::new()).cast(), zone);
                return;
            }
            if *sequence_start_idx == -1 {
                *sequence_start_idx.m() = list.length();
            }
            (*list).add_2(term, zone);
        } else if term.dyn_is_alternative() {
            let alternative = term.dyn_as_alternative();
            let nodes = alternative.nodes();
            let mut i: i32 = 0;
            while i < nodes.length() {
                Self::append_flattened_and_fold(list, *nodes.at(i), flags, zone, seen_assertions, sequence_start_idx);
                i += 1;
            }
        } else if term.dyn_is_group() {
            let group = term.dyn_as_group();
            if group.flags().eq(flags) {
                Self::append_flattened_and_fold(list, group.body(), flags, zone, seen_assertions, sequence_start_idx);
            } else {
                *seen_assertions.m() = 0;
                *sequence_start_idx.m() = -1;
                (*list).add_2(term, zone);
            }
        } else {
            *seen_assertions.m() = 0;
            *sequence_start_idx.m() = -1;
            (*list).add_2(term, zone);
        }
    }
}

impl Alternative {
    pub unsafe fn to_node_impl(&self, compiler: Ptr<Compiler>, on_success: Ptr<Node>) -> Ptr<Node> {
        let children = AssertionSequenceRewriter::maybe_rewrite(self.nodes(), compiler);
        let mut current = on_success;
        if compiler.read_backward() {
            let mut i: i32 = 0;
            while i < children.length() {
                current = (*children.at(i)).to_node(compiler, current);
                i += 1;
            }
        } else {
            let mut i = children.length().wrapping_sub(1);
            while i >= 0 {
                current = (*children.at(i)).to_node(compiler, current);
                i -= 1;
            }
        }
        current
    }
}

pub unsafe fn add_class(elmv: Ptr<i32>, mut elmc: i32, ranges: Ptr<ZoneList<CharacterRange>>, zone: Ptr<Zone>) {
    elmc = elmc.wrapping_sub(1);
    rt::dcheck!(RANGE_END_MARKER as i128 == *elmv.offset(elmc as isize) as i128);
    let mut i: i32 = 0;
    while i < elmc {
        rt::dcheck!(*elmv.offset(i as isize) < *elmv.offset((i + 1) as isize));
        (*ranges).add(
            Ptr::to(&mut CharacterRange::range(
                *elmv.offset(i as isize) as u32,
                (*elmv.offset((i + 1) as isize)).wrapping_sub(1) as u32,
            )),
            zone,
        );
        i = i.wrapping_add(2);
    }
}

pub unsafe fn add_class_negated(elmv: Ptr<i32>, mut elmc: i32, ranges: Ptr<ZoneList<CharacterRange>>, zone: Ptr<Zone>) {
    elmc = elmc.wrapping_sub(1);
    rt::dcheck!(RANGE_END_MARKER as i128 == *elmv.offset(elmc as isize) as i128);
    rt::dcheck!(0 != *elmv.add(0));
    rt::dcheck!(MAX_CODE_POINT as i128 != *elmv.offset(elmc.wrapping_sub(1) as isize) as i128);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < elmc {
        rt::dcheck!(last as i32 <= (*elmv.offset(i as isize)).wrapping_sub(1));
        rt::dcheck!(*elmv.offset(i as isize) < *elmv.offset((i + 1) as isize));
        (*ranges).add(
            Ptr::to(&mut CharacterRange::range(last as u32, (*elmv.offset(i as isize)).wrapping_sub(1) as u32)),
            zone,
        );
        last = *elmv.offset((i + 1) as isize) as u16;
        i = i.wrapping_add(2);
    }
    (*ranges).add(Ptr::to(&mut CharacterRange::range(last as u32, MAX_CODE_POINT)), zone);
}

impl CharacterRange {
    pub unsafe fn add_class_escape(
        standard_character_set: StandardCharacterSet,
        ranges: Ptr<ZoneList<Self>>,
        add_unicode_case_equivalents: bool,
        zone: Ptr<Zone>,
    ) {
        if add_unicode_case_equivalents
            && (standard_character_set == standard_character_set::WORD
                || standard_character_set == standard_character_set::NOT_WORD)
        {
            // See
            // https://tc39.es/ecma262/#sec-runtime-semantics-wordcharacters-abstract-operation
            // In case of unicode and ignore_case, we need to create the closure over
            // case equivalent characters before negating.
            let mut new_ranges = zone.make(ZoneList::<Self>::new(2, zone));
            add_class(WORD_RANGES.p().cast(), WORD_RANGE_COUNT, new_ranges, zone);
            Self::add_unicode_case_equivalents(new_ranges, zone);
            if standard_character_set == standard_character_set::NOT_WORD {
                let negated = zone.make(ZoneList::<Self>::new(2, zone));
                Self::negate(new_ranges, negated, zone);
                new_ranges = negated;
            }
            ranges.add_all(new_ranges, zone);
            return;
        }
        match standard_character_set {
            standard_character_set::WHITESPACE => {
                add_class(SPACE_RANGES.p().cast(), SPACE_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_WHITESPACE => {
                add_class_negated(SPACE_RANGES.p().cast(), SPACE_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::WORD => {
                add_class(WORD_RANGES.p().cast(), WORD_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_WORD => {
                add_class_negated(WORD_RANGES.p().cast(), WORD_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::DIGIT => {
                add_class(DIGIT_RANGES.p().cast(), DIGIT_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_DIGIT => {
                add_class_negated(DIGIT_RANGES.p().cast(), DIGIT_RANGE_COUNT, ranges, zone);
            }
            // This is the set of characters matched by the $ and ^ symbols
            // in multiline mode.
            standard_character_set::LINE_TERMINATOR => {
                add_class(LINE_TERMINATOR_RANGES.p().cast(), LINE_TERMINATOR_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_LINE_TERMINATOR => {
                add_class_negated(LINE_TERMINATOR_RANGES.p().cast(), LINE_TERMINATOR_RANGE_COUNT, ranges, zone);
            }
            // This is not a character range as defined by the spec but a
            // convenient shorthand for a character class that matches any
            // character.
            standard_character_set::EVERYTHING => {
                (*ranges).add(Ptr::to(&mut Self::everything()), zone);
            }
            _ => {}
        }
    }

    /// Only for /i, not for /ui or /vi.
    pub unsafe fn add_case_equivalents(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        ranges: Ptr<ZoneList<Self>>,
        is_one_byte: bool,
    ) {
        Self::canonicalize(ranges);
        let range_count = ranges.length();
        rt::local!(others, UnicodeSet);
        construct_4(others.raw());
        let _others = rt::guard(others);
        for i in 0..range_count {
            let range = *ranges.at(i);
            let from = range.from();
            if from > MAX_UTF16_CODE_UNIT as u32 {
                continue;
            }
            let mut to = range.to().min(MAX_UTF16_CODE_UNIT_U);
            // Nothing to be done for surrogates.
            if from >= LEAD_SURROGATE_START && to <= TRAIL_SURROGATE_END {
                continue;
            }
            if is_one_byte && !range_contains_latin1_equivalents(range) {
                if from > String::MAX_ONE_BYTE_CHAR_CODE as u32 {
                    continue;
                }
                if to > String::MAX_ONE_BYTE_CHAR_CODE as u32 {
                    to = String::MAX_ONE_BYTE_CHAR_CODE as u32;
                }
            }
            add_with_end(others.raw(), from as i32, to as i32);
        }
        rt::local!(already_added, UnicodeSet);
        construct_copy_unicode_set(already_added.raw(), others.raw());
        let _already_added = rt::guard(already_added);
        CaseFolding::close_over(others, CaseFoldingMode::NonUnicode);
        remove_all(others.raw(), already_added.raw());
        // Add others to the ranges
        let mut i: i32 = 0;
        while i < get_range_count(others.raw()) {
            let from = get_range_start(others.raw(), i);
            let mut to = get_range_end(others.raw(), i);
            if from == to {
                (*ranges).add(Ptr::to(&mut Self::singleton(from as u32)), zone);
            } else {
                (*ranges).add(Ptr::to(&mut Self::range(from as u32, to as u32)), zone);
            }
            i += 1;
        }
    }

    pub unsafe fn is_canonical(ranges: Ptr<ZoneList<Self>>) -> bool {
        rt::dcheck!(!ranges.is_null());
        let n = ranges.length();
        if n <= 1 {
            return true;
        }
        let mut max = ranges.at(0).to();
        for i in 1..n {
            let next_range = *ranges.at(i);
            if next_range.from() <= max.wrapping_add(1) {
                return false;
            }
            max = next_range.to();
        }
        true
    }
}

impl CharacterSet {
    pub unsafe fn ranges(&self, zone: Ptr<Zone>) -> Ptr<ZoneList<CharacterRange>> {
        if self.ranges.is_null() {
            self.m().ranges = zone.make(ZoneList::<CharacterRange>::new(2, zone));
            CharacterRange::add_class_escape(*self.standard_set_type.value_mut(), self.ranges, false, zone);
        }
        self.ranges
    }
}

/// Move a number of elements in a zonelist to another position
/// in the same list. Handles overlapping source and target areas.
pub unsafe fn move_ranges(list: Ptr<ZoneList<CharacterRange>>, from: i32, to: i32, count: i32) {
    // Ranges are potentially overlapping.
    if from < to {
        let mut i = count.wrapping_sub(1);
        while i >= 0 {
            *list.at(to.wrapping_add(i)).m() = *list.at(from.wrapping_add(i));
            i -= 1;
        }
    } else {
        for i in 0..count {
            *list.at(to.wrapping_add(i)).m() = *list.at(from.wrapping_add(i));
        }
    }
}

pub unsafe fn insert_range_in_canonical_list(
    list: Ptr<ZoneList<CharacterRange>>,
    count: i32,
    insert: CharacterRange,
) -> i32 {
    // Inserts a range into list[0..count[, which must be sorted
    // by from value and non-overlapping and non-adjacent, using at most
    // list[0..count] for the result. Returns the number of resulting
    // canonicalized ranges. Inserting a range may collapse existing ranges into
    // fewer ranges, so the return value can be anything in the range 1..count+1.
    let from = insert.from();
    let to = insert.to();
    let mut start_pos: i32 = 0;
    let mut end_pos = count;
    let mut i = count.wrapping_sub(1);
    while i >= 0 {
        let current = *list.at(i);
        if current.from() > to.wrapping_add(1) {
            end_pos = i;
        } else if current.to().wrapping_add(1) < from {
            start_pos = i.wrapping_add(1);
            break;
        }
        i -= 1;
    }
    // Inserted range overlaps, or is adjacent to, ranges at positions
    // [start_pos..end_pos[. Ranges before start_pos or at or after end_pos are
    // not affected by the insertion.
    // If start_pos == end_pos, the range must be inserted before start_pos.
    // if start_pos < end_pos, the entire range from start_pos to end_pos
    // must be merged with the insert range.

    if start_pos == end_pos {
        // Insert between existing ranges at position start_pos.
        if start_pos < count {
            move_ranges(list, start_pos, start_pos + 1, count.wrapping_sub(start_pos));
        }
        *list.at(start_pos).m() = insert;
        return count.wrapping_add(1);
    }
    if start_pos.wrapping_add(1) == end_pos {
        // Replace single existing range at position start_pos.
        let to_replace = *list.at(start_pos);
        let new_from = to_replace.from().min(from) as i32;
        let new_to = to_replace.to().max(to) as i32;
        *list.at(start_pos).m() = CharacterRange::range(new_from as u32, new_to as u32);
        return count;
    }
    // Replace a number of existing ranges from start_pos to end_pos - 1.
    // Move the remaining ranges down.

    let new_from = list.at(start_pos).from().min(from) as i32;
    let new_to = list.at(end_pos.wrapping_sub(1)).to().max(to) as i32;
    if end_pos < count {
        move_ranges(list, end_pos, start_pos.wrapping_add(1), count.wrapping_sub(end_pos));
    }
    *list.at(start_pos).m() = CharacterRange::range(new_from as u32, new_to as u32);
    count.wrapping_sub(end_pos.wrapping_sub(start_pos)).wrapping_add(1)
}

impl CharacterSet {
    pub unsafe fn canonicalize(&self) {
        // Special/default classes are always considered canonical. The result
        // of calling ranges() will be sorted.
        if self.ranges.is_null() {
            return;
        }
        CharacterRange::canonicalize(self.ranges);
    }
}

impl CharacterRange {
    /// Convert range list to canonical form. The characters covered by the ranges
    /// will still be the same, but no character is in more than one range, and
    /// adjacent ranges are merged. The resulting list may be shorter than the
    /// original, but cannot be longer.
    pub unsafe fn canonicalize(character_ranges: Ptr<ZoneList<Self>>) {
        if character_ranges.length() <= 1 {
            return;
        }
        // Check whether ranges are already canonical (increasing, non-overlapping,
        // non-adjacent).
        let n = character_ranges.length();
        let mut max = character_ranges.at(0).to();
        let mut i: i32 = 1;
        while i < n {
            let current = *character_ranges.at(i);
            if current.from() <= max.wrapping_add(1) {
                break;
            }
            max = current.to();
            i += 1;
        }
        // Canonical until the i'th range. If that's all of them, we are done.
        if i == n {
            return;
        }
        // The ranges at index i and forward are not canonicalized. Make them so by
        // doing the equivalent of insertion sort (inserting each into the previous
        // list, in order).
        // Notice that inserting a range can reduce the number of ranges in the
        // result due to combining of adjacent and overlapping ranges.
        let mut read = i; // Range to insert.
        let mut num_canonical = i; // Length of canonicalized part of list.
        loop {
            num_canonical = insert_range_in_canonical_list(character_ranges, num_canonical, *character_ranges.at(read));
            read = read.wrapping_add(1);
            if read >= n {
                break;
            }
        }
        character_ranges.rewind(num_canonical);
        rt::dcheck!(Self::is_canonical(character_ranges));
    }

    /// Negate the contents of a character range in canonical form.
    pub unsafe fn negate(ranges: Ptr<ZoneList<Self>>, negated_ranges: Ptr<ZoneList<Self>>, zone: Ptr<Zone>) {
        rt::dcheck!(Self::is_canonical(ranges));
        // DCHECK_EQ(0, negated_ranges->length());
        let range_count = ranges.length();
        let mut from: u32 = 0;
        let mut i: i32 = 0;
        if range_count > 0 && ranges.at(0).from() == 0 {
            from = ranges.at(0).to().wrapping_add(1);
            i = 1;
        }
        while i < range_count {
            let range = *ranges.at(i);
            (*negated_ranges).add(Ptr::to(&mut Self::range(from, range.from().wrapping_sub(1))), zone);
            from = range.to().wrapping_add(1);
            i += 1;
        }
        if from < Self::MAX_CODE_POINT as u32 {
            (*negated_ranges).add(Ptr::to(&mut Self::range(from, Self::MAX_CODE_POINT as u32)), zone);
        }
    }

    /// Intersect the contents of two character ranges in canonical form.
    pub unsafe fn intersect(
        lhs: Ptr<ZoneList<Self>>,
        rhs: Ptr<ZoneList<Self>>,
        intersection: Ptr<ZoneList<Self>>,
        zone: Ptr<Zone>,
    ) {
        rt::dcheck!(Self::is_canonical(lhs));
        rt::dcheck!(Self::is_canonical(rhs));
        // DCHECK_EQ(0, intersection->length());
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < lhs.length() && rhs_index < rhs.length() {
            // Skip non-overlapping ranges.
            if lhs.at(lhs_index).to() < rhs.at(rhs_index).from() {
                lhs_index += 1;
                continue;
            }
            if rhs.at(rhs_index).to() < lhs.at(lhs_index).from() {
                rhs_index += 1;
                continue;
            }
            let from = lhs.at(lhs_index).from().max(rhs.at(rhs_index).from());
            let to = lhs.at(lhs_index).to().min(rhs.at(rhs_index).to());
            (*intersection).add(Ptr::to(&mut Self::range(from, to)), zone);
            if to == lhs.at(lhs_index).to() {
                lhs_index = lhs_index.wrapping_add(1);
            } else {
                rhs_index = rhs_index.wrapping_add(1);
            }
        }
        rt::dcheck!(Self::is_canonical(intersection));
    }

    /// Whether two character ranges in canonical form intersect.
    pub unsafe fn intersects(lhs: Ptr<ZoneList<Self>>, rhs: Ptr<ZoneList<Self>>) -> bool {
        rt::dcheck!(Self::is_canonical(lhs));
        rt::dcheck!(Self::is_canonical(rhs));
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < lhs.length() && rhs_index < rhs.length() {
            let lhs_range = lhs.at(lhs_index);
            let rhs_range = rhs.at(rhs_index);
            if lhs_range.to() < rhs_range.from() {
                lhs_index += 1;
            } else if rhs_range.to() < lhs_range.from() {
                rhs_index += 1;
            } else {
                return true;
            }
        }
        false
    }
}

/// Advance |index| and set |from| and |to| to the new range, if not out of
/// bounds of |range|, otherwise |from| is set to a code point beyond the legal
/// unicode character range.
pub unsafe fn safe_advance_range(range: Ptr<ZoneList<CharacterRange>>, index: Ptr<i32>, from: Ptr<u32>, to: Ptr<u32>) {
    *index.m() = (*index).wrapping_add(1);
    if *index < range.length() {
        *from.m() = range.at(*index).from();
        *to.m() = range.at(*index).to();
    } else {
        *from.m() = MAX_CODE_POINT + 1;
    }
}

impl CharacterRange {
    /// Subtract the contents of |to_remove| from the contents of |src|.
    pub unsafe fn subtract(
        src: Ptr<ZoneList<Self>>,
        to_remove: Ptr<ZoneList<Self>>,
        result: Ptr<ZoneList<Self>>,
        zone: Ptr<Zone>,
    ) {
        rt::dcheck!(Self::is_canonical(src));
        rt::dcheck!(Self::is_canonical(to_remove));
        // DCHECK_EQ(0, result->length());
        if src.is_empty() {
            return;
        }
        let mut src_index: i32 = 0;
        let mut to_remove_index: i32 = 0;
        let mut from = src.at(src_index).from();
        let mut to = src.at(src_index).to();
        while src_index < src.length() && to_remove_index < to_remove.length() {
            let remove_range = *to_remove.at(to_remove_index);
            if remove_range.to() < from {
                // (a) Non-overlapping case, ignore current to_remove range.
                //            |-------|
                // |-------|
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if to < remove_range.from() {
                // (b) Non-overlapping case, add full current range to result.
                // |-------|
                //            |-------|
                (*result).add(Ptr::to(&mut Self::range(from, to)), zone);
                safe_advance_range(src, src_index.p(), from.p(), to.p());
            } else if from >= remove_range.from() && to <= remove_range.to() {
                // (c) Current to_remove range fully covers current range.
                //   |---|
                // |-------|
                safe_advance_range(src, src_index.p(), from.p(), to.p());
            } else if from < remove_range.from() && to > remove_range.to() {
                // (d) Split current range.
                // |-------|
                //   |---|
                (*result).add(Ptr::to(&mut Self::range(from, remove_range.from().wrapping_sub(1))), zone);
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if from < remove_range.from() {
                // (e) End current range.
                // |-------|
                //    |-------|
                to = remove_range.from().wrapping_sub(1);
                (*result).add(Ptr::to(&mut Self::range(from, to)), zone);
                safe_advance_range(src, src_index.p(), from.p(), to.p());
            } else if to > remove_range.to() {
                // (f) Modify start of current range.
                //    |-------|
                // |-------|
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else {
                unreachable!();
            }
        }
        // The last range needs special treatment after |to_remove| is exhausted, as
        // |from| might have been modified by the last |to_remove| range and |to| was
        // not yet known (i.e. cases d and f).
        if from <= to {
            (*result).add(Ptr::to(&mut Self::range(from, to)), zone);
        }
        src_index = src_index.wrapping_add(1);
        // Add remaining ranges after |to_remove| is exhausted.
        while src_index < src.length() {
            (*result).add(src.at(src_index), zone);
            src_index = src_index.wrapping_add(1);
        }
        rt::dcheck!(Self::is_canonical(result));
    }

    /// Remove all ranges outside the one-byte range.
    pub unsafe fn clamp_to_one_byte(ranges: Ptr<ZoneList<Self>>) {
        rt::dcheck!(Self::is_canonical(ranges));
        // Drop all ranges that don't contain one-byte code units, and clamp the last
        // range s.t. it likewise only contains one-byte code units. Note this relies
        // on `ranges` being canonicalized, i.e. sorted and non-overlapping.

        let mut n = ranges.length();
        while n > 0 {
            let r = ranges.at(n - 1);
            if r.from() <= MAX_CHAR {
                r.m().to = r.to.min(MAX_CHAR);
                break;
            }
            n -= 1;
        }
        ranges.rewind(n);
    }
}

// Drop all ranges that don't contain one-byte code units, and clamp the last
// range s.t. it likewise only contains one-byte code units. Note this relies
// on `ranges` being canonicalized, i.e. sorted and non-overlapping.

pub const MAX_CHAR: u32 = String::MAX_ONE_BYTE_CHAR_CODE_U;

impl CharacterRange {
    /// Checks if two ranges (both need to be canonical) are equal.
    pub unsafe fn equals(lhs: Ptr<ZoneList<Self>>, rhs: Ptr<ZoneList<Self>>) -> bool {
        rt::dcheck!(Self::is_canonical(lhs));
        rt::dcheck!(Self::is_canonical(rhs));
        if lhs.length() != rhs.length() {
            return false;
        }
        for i in 0..lhs.length() {
            if regexp_ast::ne(*lhs.at(i), *rhs.at(i)) {
                return false;
            }
        }
        true
    }
}

/// Scoped object to keep track of how much we unroll quantifier loops in the
/// regexp graph generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpansionLimiter {
    pub compiler: Ptr<Compiler>,
    pub saved_expansion_factor: i32,
    pub ok_to_expand: bool,
}

impl ExpansionLimiter {
    pub const MAX_EXPANSION_FACTOR: i32 = 6;

    #[inline]
    pub unsafe fn new(compiler: Ptr<Compiler>, factor: i32) -> Self {
        let mut this =
            Self { compiler, saved_expansion_factor: compiler.current_expansion_factor(), ok_to_expand: false };
        this.ok_to_expand = this.saved_expansion_factor <= Self::MAX_EXPANSION_FACTOR;
        rt::dcheck!(0 < factor);
        if this.ok_to_expand {
            if factor > Self::MAX_EXPANSION_FACTOR {
                // Avoid integer overflow of the current expansion factor.
                this.ok_to_expand = false;
                compiler.set_current_expansion_factor(Self::MAX_EXPANSION_FACTOR + 1);
            } else {
                let new_factor = this.saved_expansion_factor.wrapping_mul(factor);
                this.ok_to_expand = new_factor <= Self::MAX_EXPANSION_FACTOR;
                compiler.set_current_expansion_factor(new_factor);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.compiler.set_current_expansion_factor(self.saved_expansion_factor); }

    #[inline]
    pub unsafe fn ok_to_expand(&self) -> bool { self.ok_to_expand }
}

impl rt::Destroy for ExpansionLimiter {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpansionLimiter) { ExpansionLimiter::destroy(&*this) }
}

impl Quantifier {
    pub unsafe fn to_node(
        min: i32,
        max: i32,
        is_greedy: bool,
        body: Ptr<Tree>,
        compiler: Ptr<Compiler>,
        on_success: Ptr<Node>,
        not_at_start: bool,
    ) -> Ptr<Node> {
        // x{f, t} becomes this:
        //
        //             (r++)<-.
        //               |     `
        //               |     (x)
        //               v     ^
        //      (r=0)-->(?)---/ [if r < t]
        //               |
        //   [if r >= f] \----> ...
        //

        // 15.10.2.5 RepeatMatcher algorithm.
        // The parser has already eliminated the case where max is 0.  In the case
        // where max_match is zero the parser has removed the quantifier if min was
        // > 0 and removed the atom if min was 0.  See add_quantifier_to_atom.

        // If we know that we cannot match zero length then things are a little
        // simpler since we don't need to make the special zero length match check
        // from step 2.1.  If the min and max are small we can unroll a little in
        // this case.
        if max == 0 {
            // This can happen due to recursion.
            return on_success;
        }
        let body_can_be_empty = body.min_match() == 0;
        let mut body_start_reg = Compiler::NO_REGISTER;
        let zone = compiler.zone();
        let capture_registers = body.dyn_capture_registers(Ptr::to(&mut StackLimiter::new(Node::RECURSION_BUDGET)));
        if !capture_registers.is_valid() {
            compiler.set_regexp_too_big();
            return zone.make_end_node(EndNodeAction::BACKTRACK, compiler.flags(), zone).cast();
        }
        // At the start of the next iteration of a quantifier the captures must be
        // cleared, so that /(?:x(.)?z){2}/ when applied to "xyzxz" captures ""
        // (rather than "y" from the first repeat). However, if the max number of
        // iterations is 1 then there is no 'next repeat' so we don't need to do this.
        let needs_capture_clearing = !capture_registers.is_empty() && max != 1;
        let want_unroll = compiler.optimize() && V8_FLAGS.regexp_unroll.to_value();
        if body_can_be_empty {
            body_start_reg = compiler.allocate_register();
        } else if want_unroll && !needs_capture_clearing {
            // Only unroll if there are no captures and the body can't be
            // empty.
            {
                rt::scoped!(
                    ExpansionLimiter,
                    limiter = ExpansionLimiter::new(compiler, min.wrapping_add(if max != min { 1 } else { 0 }))
                );
                if min > 0 && min <= MAX_UNROLLED_MIN_MATCHES && limiter.ok_to_expand() {
                    let new_max: i32 = if max == Tree::INFINITY { max } else { max.wrapping_sub(min) };
                    // Recurse once to get the loop or optional matches after the fixed
                    // ones.
                    let mut answer = Self::to_node(0, new_max, is_greedy, body, compiler, on_success, true);
                    // Unroll the forced matches from 0 to min.  This can cause chains of
                    // TextNodes (which the parser does not generate).  These should be
                    // combined if it turns out they hinder good code generation.
                    for _ in 0..min {
                        answer = body.to_node(compiler, answer);
                    }
                    return answer;
                }
            }
            if max <= MAX_UNROLLED_MAX_MATCHES && min == 0 {
                rt::dcheck!(0 < max); // Due to the 'if' above.
                rt::scoped!(ExpansionLimiter, limiter = ExpansionLimiter::new(compiler, max));
                if limiter.ok_to_expand() {
                    // Unroll the optional matches up to max.
                    let mut answer = on_success;
                    for _ in 0..max {
                        let alternation = zone.make(ChoiceNode::new(2, compiler.flags(), zone));
                        if is_greedy {
                            alternation.add_alternative(GuardedAlternative::new(body.to_node(compiler, answer)));
                            alternation.add_alternative(GuardedAlternative::new(on_success));
                        } else {
                            alternation.add_alternative(GuardedAlternative::new(on_success));
                            alternation.add_alternative(GuardedAlternative::new(body.to_node(compiler, answer)));
                        }
                        answer = alternation.cast();
                        if not_at_start && !compiler.read_backward() {
                            alternation.set_not_at_start();
                        }
                    }
                    return answer;
                }
            }
        }
        let has_min = min > 0;
        let has_max = max < Tree::INFINITY;
        let needs_counter = has_min || has_max;
        let reg_ctr: i32 = if needs_counter { compiler.allocate_register() } else { Compiler::NO_REGISTER };
        let center =
            zone.make(LoopChoiceNode::new(body.min_match() == 0, compiler.read_backward(), compiler.flags(), zone));
        if not_at_start && !compiler.read_backward() {
            center.set_not_at_start();
        }
        let mut loop_return = center.cast::<Node>();
        if needs_counter {
            loop_return = ActionNode::increment_register(reg_ctr, loop_return, compiler.flags()).cast();
        }
        if body_can_be_empty {
            // If the body can be empty we need to check if it was and then
            // backtrack.
            loop_return =
                ActionNode::empty_match_check(body_start_reg, reg_ctr, min, loop_return, compiler.flags()).cast();
        }
        let mut body_node = body.to_node(compiler, loop_return);
        if body_node.dyn_is_backtrack() {
            // Body can never match. If there is a minimum number of iterations that
            // means this whole part of the regexp can't match, so we just return the
            // never-match (backtrack) node.
            if has_min {
                return body_node;
            }
            // Since there is no minimum number of iterations and the body can't match
            // we can go straight to whatever comes after the quantifier.
            return on_success;
        }
        if body_can_be_empty {
            // If the body can be empty we need to store the start position
            // so we can bail out if it was empty.
            body_node = ActionNode::restore_position(body_start_reg, body_node, compiler.flags()).cast();
        }
        if needs_capture_clearing {
            // Before entering the body of this loop we need to clear captures.
            body_node = ActionNode::clear_captures(capture_registers, body_node, compiler.flags()).cast();
        }
        let body_alt = GuardedAlternative::new(body_node);
        if has_max {
            let body_guard = zone.make(Guard::new(reg_ctr, GuardRelation::LT, max));
            body_alt.add_guard(body_guard, zone);
        }
        let rest_alt = GuardedAlternative::new(on_success);
        if has_min {
            let rest_guard = compiler.zone().make(Guard::new(reg_ctr, GuardRelation::GEQ, min));
            rest_alt.add_guard(rest_guard, zone);
        }
        if is_greedy {
            center.add_loop_alternative(body_alt);
            center.add_continue_alternative(rest_alt);
        } else {
            center.add_continue_alternative(rest_alt);
            center.add_loop_alternative(body_alt);
        }
        let mut result = center.cast::<Node>();
        if min > 0 && body.min_match() > 0 && !compiler.read_backward() {
            let eats = saturated_cast::<
                u8,
                _,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<u8, i32>,
                DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
            >(min.min(256).wrapping_mul(body.min_match().min(256)));
            result = ActionNode::eats_at_least(eats as i32, result, compiler.flags()).cast();
        }
        if needs_counter {
            result = ActionNode::set_register_for_loop(reg_ctr, 0, result, compiler.flags()).cast();
        }
        result
    }
}

// x{f, t} becomes this:
//
//             (r++)<-.
//               |     `
//               |     (x)
//               v     ^
//      (r=0)-->(?)---/ [if r < t]
//               |
//   [if r >= f] \----> ...

// 15.10.2.5 RepeatMatcher algorithm.
// The parser has already eliminated the case where max is 0.  In the case
// where max_match is zero the parser has removed the quantifier if min was
// > 0 and removed the atom if min was 0.  See add_quantifier_to_atom.

/// If we know that we cannot match zero length then things are a little
/// simpler since we don't need to make the special zero length match check
/// from step 2.1.  If the min and max are small we can unroll a little in
/// this case.
/// Unroll (foo)+ and (foo){3,}
pub const MAX_UNROLLED_MIN_MATCHES: i32 = 3;

/// Unroll (foo)? and (foo){x,3}
pub const MAX_UNROLLED_MAX_MATCHES: i32 = 3;

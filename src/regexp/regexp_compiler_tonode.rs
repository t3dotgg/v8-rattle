// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-compiler-tonode.cc

use crate::imports::{
    add_with_end, construct_4, construct_copy_unicode_set, get_range_count, get_range_end, get_range_start, remove_all,
};
use crate::lib::map;
use crate::lib::hash_table::HashIteratorU32HashValueTypeHashNodePtr;
use crate::lib::map::{MapTree, __map_iterator, ne};
use crate::lib::optional::optional;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::tree::{TreeIteratorTree, __tree_node};
use crate::lib::unordered_map::{UnorderedMapCharacterRange, __hash_map_iterator, eq};
use crate::lib::utility::{PairU32ConstCharacterRange, PairU32VectorConst, swap_ref, swap_ref_6};
use crate::opaque::ValueTypeTree;
use crate::src::base::flags::{FlagsFooEnum, FlagsPropertyHandlerFlags};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, saturated_cast};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImplUnsigned;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::string::String;
use crate::src::regexp::regexp_ast;
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, AssertionType, Atom, BackReference, Capture, CharacterRange, CharacterSet, ClassRanges,
    ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround, LookaroundBuilder,
    LookaroundType, OperationType, Quantifier, StackLimiter, StandardCharacterSet, Text, TextElement, Tree, TreeVtable,
    standard_character_set,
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
    LoopChoiceNode, NegativeSubmatchSuccess, Node, NodeVtable, TextNode, UnanchoredAdvanceNode,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::strings::unicode::Utf16;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMapTree, ZoneUnorderedMapCharacterRange};
use crate::src::zone::zone_list::ZoneList;

pub const MAX_CODE_POINT: u32 = 0x10ffff;

pub const MAX_UTF16_CODE_UNIT: i32 = 0xffff;

pub const MAX_UTF16_CODE_UNIT_U: u32 = 0xffff;

impl Tree {
    // -------------------------------------------------------------------
    // Tree to graph conversion

    pub unsafe fn to_node(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        // We try to remove entire subbranches of the node structure that can't
        // succeed by returning backtrack nodes instead of nodes that first match
        // something and then inevitably backtrack.
        if ((**(on_success as *const *const NodeVtable)).is_backtrack)(on_success) {
            return on_success;
        }
        Compiler::to_node_maybe_check_for_stack_overflow(compiler);
        if Compiler::is_regexp_too_big(compiler) {
            // We can always return this even though it may not be the expected
            // subclass because all call sites already have to check for this case.
            let zone = Compiler::zone(compiler);
            return Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
        }
        ((**(this as *const *const TreeVtable)).to_node_impl)(this, compiler, on_success)
    }
}

impl Atom {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let elms = Zone::make::<ZoneList<TextElement>>(zone, ZoneList::<TextElement>::new(1, zone));
        ZoneList::<TextElement>::add(elms, &TextElement::from_atom(this), zone);
        let result = Zone::make::<TextNode>(
            zone,
            TextNode::new(elms, Compiler::read_backward(compiler), on_success, Compiler::flags(compiler)),
        );
        if Compiler::one_byte(compiler) && !TextNode::can_match_latin1(result, compiler) {
            let backtrack =
                Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

impl Text {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let result = Zone::make::<TextNode>(
            zone,
            TextNode::new(
                Self::elements(this),
                Compiler::read_backward(compiler),
                on_success,
                Compiler::flags(compiler),
            ),
        );
        if Compiler::one_byte(compiler) && !TextNode::can_match_latin1(result, compiler) {
            let backtrack =
                Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

pub unsafe fn compare_inverse_ranges(
    ranges: *mut ZoneList<CharacterRange>,
    special_class: *const i32,
    mut length: i32,
) -> bool {
    length = length.wrapping_sub(1); // Remove final marker.
    if ZoneList::<CharacterRange>::length(ranges) != (length >> 1) + 1 {
        return false;
    }
    let mut range = *ZoneList::<CharacterRange>::at(ranges, 0);
    if range.from() != 0 {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        if *special_class.offset(i as isize) as u32 != range.to().wrapping_add(1) {
            return false;
        }
        range = *ZoneList::<CharacterRange>::at(ranges, (i >> 1) + 1);
        if *special_class.offset((i + 1) as isize) as u32 != range.from() {
            return false;
        }
        i = i.wrapping_add(2);
    }
    range.to() == MAX_CODE_POINT
}

pub unsafe fn compare_ranges(
    ranges: *mut ZoneList<CharacterRange>,
    special_class: *const i32,
    mut length: i32,
) -> bool {
    length = length.wrapping_sub(1); // Remove final marker.
    if ZoneList::<CharacterRange>::length(ranges).wrapping_mul(2) != length {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        let range = *ZoneList::<CharacterRange>::at(ranges, i >> 1);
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
    pub unsafe fn is_standard(this: *mut Self, zone: *mut Zone) -> bool {
        // TODO(lrn): Remove need for this function, by not throwing away information
        // along the way.
        if Self::is_negated(this) {
            return false;
        }
        if (*this).set.is_standard() {
            return true;
        }
        if compare_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            SPACE_RANGES.p() as *const i32,
            SPACE_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::WHITESPACE);
            return true;
        }
        if compare_inverse_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            SPACE_RANGES.p() as *const i32,
            SPACE_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::NOT_WHITESPACE);
            return true;
        }
        if compare_inverse_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            LINE_TERMINATOR_RANGES.p() as *const i32,
            LINE_TERMINATOR_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::NOT_LINE_TERMINATOR);
            return true;
        }
        if compare_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            LINE_TERMINATOR_RANGES.p() as *const i32,
            LINE_TERMINATOR_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::LINE_TERMINATOR);
            return true;
        }
        if compare_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            WORD_RANGES.p() as *const i32,
            WORD_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::WORD);
            return true;
        }
        if compare_inverse_ranges(
            CharacterSet::ranges(&raw mut (*this).set, zone),
            WORD_RANGES.p() as *const i32,
            WORD_RANGE_COUNT,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set, standard_character_set::NOT_WORD);
            return true;
        }
        false
    }
}

impl UnicodeRangeSplitter {
    pub unsafe fn construct(this: *mut Self, base: *mut ZoneList<CharacterRange>) {
        <SmallVector<CharacterRange, 8>>::construct_3(&raw mut (*this).bmp);
        <SmallVector<CharacterRange, 8>>::construct_3(&raw mut (*this).lead_surrogates);
        <SmallVector<CharacterRange, 8>>::construct_3(&raw mut (*this).trail_surrogates);
        <SmallVector<CharacterRange, 8>>::construct_3(&raw mut (*this).non_bmp);
        // The unicode range splitter categorizes given character ranges into:
        // - Code points from the BMP representable by one code unit.
        // - Code points outside the BMP that need to be split into
        // surrogate pairs.
        // - Lone lead surrogates.
        // - Lone trail surrogates.
        // Lone surrogates are valid code points, even though no actual characters.
        // They require special matching to make sure we do not split surrogate pairs.

        let mut i: i32 = 0;
        while i < ZoneList::<CharacterRange>::length(base) {
            Self::add_range(this, *ZoneList::<CharacterRange>::at(base, i));
            i += 1;
        }
    }

    pub unsafe fn add_range(this: *mut Self, range: CharacterRange) {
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
        let targets: [*mut SmallVector<CharacterRange, 8>; 5] = [
            &raw mut (*this).bmp,
            &raw mut (*this).lead_surrogates,
            &raw mut (*this).trail_surrogates,
            &raw mut (*this).bmp,
            &raw mut (*this).non_bmp,
        ];
        const { assert!(rt::len(ADD_RANGE_STARTS.p()) as i32 as usize == rt::len(ADD_RANGE_ENDS.p())) };
        const { assert!(rt::len(ADD_RANGE_STARTS.p()) as i32 as usize == size_of::<[i8; 5]>()) };
        for i in 0..ADD_RANGE_COUNT {
            if *(ADD_RANGE_STARTS.p() as *const u32).offset(i as isize) > range.to() {
                break;
            }
            let from = (*(ADD_RANGE_STARTS.p() as *const u32).offset(i as isize)).max(range.from());
            let to = (*(ADD_RANGE_ENDS.p() as *const u32).offset(i as isize)).min(range.to());
            if from > to {
                continue;
            }
            <SmallVector<CharacterRange, 8>>::emplace_back(
                *(&raw const targets as *const *mut SmallVector<CharacterRange, 8>).offset(i as isize),
                &mut CharacterRange::range(from, to),
            );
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
    v: *const SmallVector<CharacterRange, 8>,
    zone: *mut Zone,
) -> *mut ZoneList<CharacterRange> {
    if <SmallVector<CharacterRange, 8>>::empty(v) {
        return std::ptr::null_mut::<ZoneList<CharacterRange>>();
    }
    let result = Zone::make::<ZoneList<CharacterRange>>(
        zone,
        ZoneList::<CharacterRange>::new(<SmallVector<CharacterRange, 8>>::size(v) as i32, zone),
    );
    let mut i: usize = 0;
    while i < <SmallVector<CharacterRange, 8>>::size(v) {
        ZoneList::<CharacterRange>::add(result, <SmallVector<CharacterRange, 8>>::at_const(v, i), zone);
        i += 1;
    }
    CharacterRange::canonicalize(result);
    result
}

pub unsafe fn add_bmp_characters(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let bmp = to_canonical_zone_list(UnicodeRangeSplitter::bmp(splitter), Compiler::zone(compiler));
    if bmp.is_null() {
        return;
    }
    let node = TextNode::create_for_character_ranges(
        Compiler::zone(compiler),
        bmp,
        Compiler::read_backward(compiler),
        on_success,
        Compiler::flags(compiler),
    ) as *mut Node;
    ChoiceNode::add_alternative(result, GuardedAlternative::new(node));
}

#[inline]
pub unsafe fn to_uc16_range(from: u16, to: u16) -> u32 { ((from as u32) << 16) | to as u32 }

#[inline]
pub unsafe fn extract_from(r: u32) -> u16 { (r >> 16) as u16 }

#[inline]
pub unsafe fn extract_to(r: u32) -> u16 { r as u16 }

pub unsafe fn add_non_bmp_surrogate_pairs(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let zone = Compiler::zone(compiler);
    let non_bmp = to_canonical_zone_list(UnicodeRangeSplitter::non_bmp(splitter), zone);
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
    let mut leading_with_full_trailing_range =
        Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(1, zone));
    let add_range = AddNonBmpSurrogatePairsClosure {
        grouped_by_leading,
        leading_with_full_trailing_range: &raw mut leading_with_full_trailing_range,
        zone: &raw const zone,
    };
    // First, create the grouped ranges.
    CharacterRange::canonicalize(non_bmp);
    let mut i: i32 = 0;
    while i < ZoneList::<CharacterRange>::length(non_bmp) {
        'next: {
            // Match surrogate pair.
            // E.g. [\u10005-\u11005] becomes
            //      \ud800[\udc05-\udfff]|
            //      [\ud801-\ud803][\udc00-\udfff]|
            //      \ud804[\udc00-\udc05]
            let from = (*ZoneList::<CharacterRange>::at(non_bmp, i)).from();
            let to = (*ZoneList::<CharacterRange>::at(non_bmp, i)).to();
            let mut from_l = Utf16::lead_surrogate(from);
            let from_t = Utf16::trail_surrogate(from);
            let mut to_l = Utf16::lead_surrogate(to);
            let to_t = Utf16::trail_surrogate(to);
            if from_l == to_l {
                // The lead surrogate is the same.
                AddNonBmpSurrogatePairsClosure::call(&raw const add_range, from_l, to_l, from_t, to_t);
                break 'next;
            }
            if from_t as u32 != TRAIL_SURROGATE_START {
                // Add [from_l][from_t-\udfff].
                AddNonBmpSurrogatePairsClosure::call(
                    &raw const add_range,
                    from_l,
                    from_l,
                    from_t,
                    TRAIL_SURROGATE_END as u16,
                );
                from_l = from_l.wrapping_add(1);
            }
            if to_t as u32 != TRAIL_SURROGATE_END {
                // Add [to_l][\udc00-to_t].
                AddNonBmpSurrogatePairsClosure::call(
                    &raw const add_range,
                    to_l,
                    to_l,
                    TRAIL_SURROGATE_START as u16,
                    to_t,
                );
                to_l = to_l.wrapping_sub(1);
            }
            if from_l <= to_l {
                // Add [from_l-to_l][\udc00-\udfff].
                AddNonBmpSurrogatePairsClosure::call(
                    &raw const add_range,
                    from_l,
                    to_l,
                    TRAIL_SURROGATE_START as u16,
                    TRAIL_SURROGATE_END as u16,
                );
            }
        }
        i += 1;
    }
    // Create the actual TextNode now that ranges are fully grouped.
    if !ZoneList::<CharacterRange>::is_empty(leading_with_full_trailing_range) {
        CharacterRange::canonicalize(leading_with_full_trailing_range);
        let node = TextNode::create_for_surrogate_pair_zone_list(
            zone,
            leading_with_full_trailing_range,
            CharacterRange::range(TRAIL_SURROGATE_START, TRAIL_SURROGATE_END),
            Compiler::read_backward(compiler),
            on_success,
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::add_alternative(result, GuardedAlternative::new(node));
    }
    let mut begin = UnorderedMapCharacterRange::begin(grouped_by_leading as *mut UnorderedMapCharacterRange);
    let end = UnorderedMapCharacterRange::end(grouped_by_leading as *mut UnorderedMapCharacterRange);
    while !eq::<u32, *mut ZoneList<CharacterRange>>(begin, end) {
        let it = begin.deref() as *const PairU32ConstCharacterRange;
        let leading_range = CharacterRange::range(extract_from((*it).first) as u32, extract_to((*it).first) as u32);
        let trailing_ranges = (*it).second;
        CharacterRange::canonicalize(trailing_ranges);
        let node = TextNode::create_for_surrogate_pair(
            zone,
            leading_range,
            trailing_ranges,
            Compiler::read_backward(compiler),
            on_success,
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::add_alternative(result, GuardedAlternative::new(node));
        __hash_map_iterator::<HashIteratorU32HashValueTypeHashNodePtr>::inc(&raw mut begin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNonBmpSurrogatePairsClosure {
    pub grouped_by_leading: *mut ZoneUnorderedMapCharacterRange,
    pub leading_with_full_trailing_range: *mut *mut ZoneList<CharacterRange>,
    pub zone: *const *mut Zone,
}

impl AddNonBmpSurrogatePairsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, from_l: u16, to_l: u16, from_t: u16, to_t: u16) {
        let leading_range = to_uc16_range(from_l, to_l);
        if UnorderedMapCharacterRange::count(
            (*this).grouped_by_leading as *const UnorderedMapCharacterRange,
            &raw const leading_range,
        ) == 0
        {
            if from_t as u32 == TRAIL_SURROGATE_START && to_t as u32 == TRAIL_SURROGATE_END {
                ZoneList::<CharacterRange>::add(
                    *(*this).leading_with_full_trailing_range,
                    &CharacterRange::range(from_l as u32, to_l as u32),
                    *(*this).zone,
                );
                return;
            }
            *UnorderedMapCharacterRange::index(
                (*this).grouped_by_leading as *mut UnorderedMapCharacterRange,
                &raw const leading_range,
            ) = Zone::make::<ZoneList<CharacterRange>>(
                *(*this).zone,
                ZoneList::<CharacterRange>::new(2, *(*this).zone),
            );
        }
        ZoneList::<CharacterRange>::add(
            *UnorderedMapCharacterRange::index(
                (*this).grouped_by_leading as *mut UnorderedMapCharacterRange,
                &raw const leading_range,
            ),
            &CharacterRange::range(from_t as u32, to_t as u32),
            *(*this).zone,
        );
    }
}

pub unsafe fn negative_lookaround_against_read_direction_and_match(
    compiler: *mut Compiler,
    lookbehind: *mut ZoneList<CharacterRange>,
    match_: *mut ZoneList<CharacterRange>,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let match_node =
        TextNode::create_for_character_ranges(zone, match_, read_backward, on_success, Compiler::flags(compiler))
            as *mut Node;
    let stack_register = Compiler::unicode_lookaround_stack_register(compiler);
    let position_register = Compiler::unicode_lookaround_position_register(compiler);
    rt::local!(
        lookaround = LookaroundBuilder::construct(false, match_node, compiler, stack_register, position_register, 0, 0)
    );
    let negative_match = TextNode::create_for_character_ranges(
        zone,
        lookbehind,
        !read_backward,
        LookaroundBuilder::on_match_success(lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    LookaroundBuilder::for_match(lookaround, compiler, negative_match)
}

pub unsafe fn match_and_negative_lookaround_in_read_direction(
    compiler: *mut Compiler,
    match_: *mut ZoneList<CharacterRange>,
    lookahead: *mut ZoneList<CharacterRange>,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let stack_register = Compiler::unicode_lookaround_stack_register(compiler);
    let position_register = Compiler::unicode_lookaround_position_register(compiler);
    rt::local!(
        lookaround = LookaroundBuilder::construct(false, on_success, compiler, stack_register, position_register, 0, 0)
    );
    let negative_match = TextNode::create_for_character_ranges(
        zone,
        lookahead,
        read_backward,
        LookaroundBuilder::on_match_success(lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    let node = TextNode::create_for_character_ranges(
        zone,
        match_,
        read_backward,
        LookaroundBuilder::for_match(lookaround, compiler, negative_match),
        Compiler::flags(compiler),
    ) as *mut Node;
    node
}

pub unsafe fn add_lone_lead_surrogates(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let lead_surrogates =
        to_canonical_zone_list(UnicodeRangeSplitter::lead_surrogates(splitter), Compiler::zone(compiler));
    if lead_surrogates.is_null() {
        return;
    }
    let zone = Compiler::zone(compiler);
    // E.g. \ud801 becomes \ud801(?![\udc00-\udfff]).
    let trail_surrogates =
        CharacterRange::list(zone, CharacterRange::range(TRAIL_SURROGATE_START, TRAIL_SURROGATE_END));
    let match_: *mut Node = if Compiler::read_backward(compiler) {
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
    ChoiceNode::add_alternative(result, GuardedAlternative::new(match_));
}

pub unsafe fn add_lone_trail_surrogates(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let trail_surrogates =
        to_canonical_zone_list(UnicodeRangeSplitter::trail_surrogates(splitter), Compiler::zone(compiler));
    if trail_surrogates.is_null() {
        return;
    }
    let zone = Compiler::zone(compiler);
    // E.g. \udc01 becomes (?<![\ud800-\udbff])\udc01
    let lead_surrogates = CharacterRange::list(zone, CharacterRange::range(LEAD_SURROGATE_START, LEAD_SURROGATE_END));
    let match_: *mut Node = if Compiler::read_backward(compiler) {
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
    ChoiceNode::add_alternative(result, GuardedAlternative::new(match_));
}

pub unsafe fn unanchored_advance(compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
    // This implements ES2015 21.2.5.2.3, AdvanceStringIndex.
    let node = Zone::make::<UnanchoredAdvanceNode>(
        Compiler::zone(compiler),
        UnanchoredAdvanceNode::new(on_success, Compiler::flags(compiler)),
    ) as *mut Node;
    node
}

impl CharacterRange {
    /// Add case equivalent code points to ranges. Only used for /ui and /vi, not
    /// for /i, as the semantics for non-unicode mode are slightly different.
    /// See https://tc39.es/ecma262/#sec-runtime-semantics-canonicalize-ch Note 4.
    /// static
    /// Only for /ui and /vi, not for /i regexps.
    pub unsafe fn add_unicode_case_equivalents(ranges: *mut ZoneList<Self>, zone: *mut Zone) {
        // Micro-optimization to avoid passing large ranges to UnicodeSet::closeOver.
        // See also https://crbug.com/v8/6727.
        // TODO(jgruber): This only covers the special case of the {0,0x10FFFF} range,
        // which we use frequently internally. But large ranges can also easily be
        // created by the user. We might want to have a more general caching mechanism
        // for such ranges.
        if ZoneList::<Self>::length(ranges) == 1 && (*ZoneList::<Self>::at(ranges, 0)).is_everything(NON_BMP_END) {
            return;
        }
        // Use ICU to compute the case fold closure over the ranges.
        rt::object!(UnicodeSet, set = construct_4());
        let mut i: i32 = 0;
        while i < ZoneList::<Self>::length(ranges) {
            add_with_end(
                set,
                (*ZoneList::<Self>::at(ranges, i)).from() as i32,
                (*ZoneList::<Self>::at(ranges, i)).to() as i32,
            );
            i += 1;
        }
        // Clear the ranges list without freeing the backing store.
        ZoneList::<Self>::rewind(ranges, 0);
        CaseFolding::close_over(set, CaseFoldingMode::Unicode);
        let mut i: i32 = 0;
        while i < get_range_count(set) {
            ZoneList::<Self>::add(
                ranges,
                &Self::range(get_range_start(set, i) as u32, get_range_end(set, i) as u32),
                zone,
            );
            i += 1;
        }
        // No errors and everything we collected have been ranges.
        Self::canonicalize(ranges);
    }
}

impl ClassRanges {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        CharacterSet::canonicalize(&raw mut (*this).set);
        let zone = Compiler::zone(compiler);
        let mut ranges = Self::ranges(this, zone);
        let needs_case_folding =
            needs_unicode_case_equivalents(Compiler::flags(compiler)) && !Self::no_case_folding_needed(this);
        if needs_case_folding {
            CharacterRange::add_unicode_case_equivalents(ranges, zone);
        }
        if !is_either_unicode(Compiler::flags(compiler))
            || Compiler::one_byte(compiler)
            || Self::contains_split_surrogate(this)
        {
            let result = Zone::make_text_node(
                zone,
                this,
                Compiler::read_backward(compiler),
                on_success,
                Compiler::flags(compiler),
            );
            if Compiler::one_byte(compiler) && !TextNode::can_match_latin1(result, compiler) {
                let backtrack =
                    Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
                return backtrack;
            }
            return result as *mut Node;
        }
        if Self::is_negated(this) {
            // With /v, character classes are never negated.
            // https://tc39.es/ecma262/#sec-compileatom
            // Atom :: CharacterClass
            //   4. Assert: cc.[[Invert]] is false.
            // Instead the complement is created when evaluating the class set.
            // The only exception is the "nothing range" (negated everything), which is
            // internally created for an empty set.
            let negated = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
            CharacterRange::negate(ranges, negated, zone);
            ranges = negated;
        }
        if ZoneList::<CharacterRange>::length(ranges) == 0 {
            let backtrack =
                Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        if (*this).set.is_standard() && Self::standard_type(this) == standard_character_set::EVERYTHING {
            return unanchored_advance(compiler, on_success);
        }
        // Split ranges in order to handle surrogates correctly:
        // - Surrogate pairs: translate the 32-bit code point into two uc16 code
        //   units (irregexp operates only on code units).
        // - Lone surrogates: these require lookarounds to ensure we don't match in
        //   the middle of a surrogate pair.
        let result = Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
        rt::object!(splitter = UnicodeRangeSplitter::construct(ranges));
        add_bmp_characters(compiler, result, on_success, splitter);
        add_non_bmp_surrogate_pairs(compiler, result, on_success, splitter);
        add_lone_lead_surrogates(compiler, result, on_success, splitter);
        add_lone_trail_surrogates(compiler, result, on_success, splitter);
        if ZoneList::<CharacterRange>::length(ranges) > MAX_RANGES_TO_INLINE {
            Node::set_do_not_inline(result as *mut Node);
        }
        if ZoneList::<GuardedAlternative>::length(ChoiceNode::alternatives(result)) == 1 {
            return (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(result), 0)).node();
        }
        result as *mut Node
    }
}

/// Arbitrary.
pub const MAX_RANGES_TO_INLINE: i32 = 32;

impl ClassSetOperand {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let size: i32 =
            (if Self::has_strings(this) { MapTree::size(Self::strings(this) as *const MapTree) as i32 } else { 0i32 })
                .wrapping_add(if ZoneList::<CharacterRange>::is_empty(Self::ranges(this)) { 0 } else { 1 });
        if size == 0 {
            // If neither ranges nor strings are present, the operand is equal to an
            // empty range (matching nothing).
            let backtrack =
                Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        let alternatives = Zone::make::<ZoneList<*mut Tree>>(zone, ZoneList::<*mut Tree>::new(size, zone));
        // Strings are sorted by length first (larger strings before shorter ones).
        // See the comment on CharacterClassStrings.
        // Empty strings (if present) are added after character ranges.
        let mut empty_string: *mut Tree = std::ptr::null_mut::<Tree>();
        if Self::has_strings(this) {
            let range = Self::strings(this);
            let mut begin = MapTree::begin(range as *mut MapTree);
            let end = MapTree::end(range as *mut MapTree);
            while ne::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(begin, end) {
                let string = *__map_iterator::<TreeIteratorTree>::deref(&raw const begin);
                if ((**(string.second as *const *const TreeVtable)).is_empty)(string.second) {
                    empty_string = string.second;
                } else {
                    ZoneList::<*mut Tree>::add_2(alternatives, string.second, zone);
                }
                __map_iterator::<TreeIteratorTree>::inc(&raw mut begin);
            }
        }
        if !ZoneList::<CharacterRange>::is_empty(Self::ranges(this)) {
            // In unicode sets mode case folding has to be done at precise locations
            // (e.g. before building complements).
            // It is therefore the parsers responsibility to case fold (sub-) ranges
            // before creating ClassSetOperands.
            ZoneList::<*mut Tree>::add_2(
                alternatives,
                Zone::make_class_ranges(
                    zone,
                    zone,
                    Self::ranges(this),
                    FlagsFooEnum::from_flag(ClassRanges::NO_CASE_FOLDING_NEEDED),
                ) as *mut Tree,
                zone,
            );
        }
        if !empty_string.is_null() {
            ZoneList::<*mut Tree>::add_2(alternatives, empty_string, zone);
        }
        let tree: *mut Tree = if size == 1 {
            *ZoneList::<*mut Tree>::first(alternatives)
        } else {
            Zone::make_disjunction(zone, alternatives) as *mut Tree
        };
        let node = Tree::to_node(tree, compiler, on_success);
        node
    }
}

impl ClassSetExpression {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let temp_ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(4, zone));
        let root = Self::compute_expression(this as *mut Tree, temp_ranges, zone);
        let node = Tree::to_node(root as *mut Tree, compiler, on_success);
        node
    }
}

impl ClassSetOperand {
    pub unsafe fn union_(this: *mut Self, other: *mut Self, zone: *mut Zone) {
        ZoneList::<CharacterRange>::add_all(Self::ranges(this), Self::ranges(other), zone);
        if Self::has_strings(other) {
            if (*this).strings.is_null() {
                (*this).strings = Zone::make_zone::<ZoneMapTree>(zone, zone);
            }
            MapTree::insert_with_last::<__map_iterator<TreeIteratorTree>>(
                Self::strings(this) as *mut MapTree,
                MapTree::begin(Self::strings(other) as *mut MapTree),
                MapTree::end(Self::strings(other) as *mut MapTree),
            );
        }
    }

    pub unsafe fn intersect(
        this: *mut Self,
        other: *mut Self,
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) {
        CharacterRange::intersect(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ref_6::<ZoneList<CharacterRange>>(Self::ranges(this), temp_ranges);
        ZoneList::<CharacterRange>::rewind(temp_ranges, 0);
        if Self::has_strings(this) {
            if !Self::has_strings(other) {
                MapTree::clear(Self::strings(this) as *mut MapTree);
            } else {
                let mut iter = MapTree::begin(Self::strings(this) as *mut MapTree);
                while ne::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(
                    iter,
                    MapTree::end(Self::strings(this) as *mut MapTree),
                ) {
                    if map::eq::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(
                        MapTree::find(
                            Self::strings(other) as *mut MapTree,
                            &raw const (*__map_iterator::<TreeIteratorTree>::arrow(&raw const iter)).first,
                        ),
                        MapTree::end(Self::strings(other) as *mut MapTree),
                    ) {
                        iter = MapTree::erase(Self::strings(this) as *mut MapTree, iter);
                    } else {
                        __map_iterator::<TreeIteratorTree>::post_inc(&raw mut iter, 0);
                    }
                }
            }
        }
    }

    pub unsafe fn subtract(
        this: *mut Self,
        other: *mut Self,
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) {
        CharacterRange::subtract(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ref_6::<ZoneList<CharacterRange>>(Self::ranges(this), temp_ranges);
        ZoneList::<CharacterRange>::rewind(temp_ranges, 0);
        if Self::has_strings(this) && Self::has_strings(other) {
            let mut iter = MapTree::begin(Self::strings(this) as *mut MapTree);
            while ne::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(
                iter,
                MapTree::end(Self::strings(this) as *mut MapTree),
            ) {
                if ne::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(
                    MapTree::find(
                        Self::strings(other) as *mut MapTree,
                        &raw const (*__map_iterator::<TreeIteratorTree>::arrow(&raw const iter)).first,
                    ),
                    MapTree::end(Self::strings(other) as *mut MapTree),
                ) {
                    iter = MapTree::erase(Self::strings(this) as *mut MapTree, iter);
                } else {
                    __map_iterator::<TreeIteratorTree>::post_inc(&raw mut iter, 0);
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
        root: *mut Tree,
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) -> *mut ClassSetOperand {
        if ((**(root as *const *const TreeVtable)).is_class_set_operand)(root) {
            return ((**(root as *const *const TreeVtable)).as_class_set_operand)(root);
        }
        let node: *mut Self = ((**(root as *const *const TreeVtable)).as_class_set_expression)(root);
        let result = Self::compute_expression(*ZoneList::<*mut Tree>::at(Self::operands(node), 0), temp_ranges, zone);
        match Self::operation(node) {
            OperationType::Union => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op = Self::compute_expression(
                        *ZoneList::<*mut Tree>::at(Self::operands(node), i),
                        temp_ranges,
                        zone,
                    );
                    ClassSetOperand::union_(result, op, zone);
                    i += 1;
                }
                CharacterRange::canonicalize(ClassSetOperand::ranges(result));
            }
            OperationType::Intersection => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op = Self::compute_expression(
                        *ZoneList::<*mut Tree>::at(Self::operands(node), i),
                        temp_ranges,
                        zone,
                    );
                    ClassSetOperand::intersect(result, op, temp_ranges, zone);
                    i += 1;
                }
            }
            OperationType::Subtraction => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op = Self::compute_expression(
                        *ZoneList::<*mut Tree>::at(Self::operands(node), i),
                        temp_ranges,
                        zone,
                    );
                    ClassSetOperand::subtract(result, op, temp_ranges, zone);
                    i += 1;
                }
            }
        }
        if Self::is_negated(node) {
            CharacterRange::negate(ClassSetOperand::ranges(result), temp_ranges, zone);
            swap_ref_6::<ZoneList<CharacterRange>>(ClassSetOperand::ranges(result), temp_ranges);
            ZoneList::<CharacterRange>::rewind(temp_ranges, 0);
            (*node).is_negated = false;
        }
        // Store the result as single operand of the current node.
        ZoneList::<*mut Tree>::set(Self::operands(node), 0, result as *mut Tree);
        ZoneList::<*mut Tree>::rewind(Self::operands(node), 1);
        result
    }
}

pub unsafe fn starts_with_atom(tree: *mut Tree) -> bool {
    if ((**(tree as *const *const TreeVtable)).is_atom)(tree) {
        return true;
    }
    ((**(tree as *const *const TreeVtable)).is_text)(tree)
        && Text::starts_with_atom(((**(tree as *const *const TreeVtable)).as_text)(tree))
}

pub unsafe fn first_atom(tree: *mut Tree) -> *mut Atom {
    if ((**(tree as *const *const TreeVtable)).is_atom)(tree) {
        return ((**(tree as *const *const TreeVtable)).as_atom)(tree);
    }
    Text::first_atom(((**(tree as *const *const TreeVtable)).as_text)(tree))
}

pub unsafe fn compare_first_char(a: *const *mut Tree, b: *const *mut Tree) -> i32 {
    let atom1 = first_atom(*a);
    let atom2 = first_atom(*b);
    let character1 = *Atom::data(atom1).at(0);
    let character2 = *Atom::data(atom2).at(0);
    if character1 < character2 {
        return -1;
    }
    if character1 > character2 {
        return 1;
    }
    0
}

pub unsafe fn case_folding_mode(flags: FlagsPropertyHandlerFlags) -> CaseFoldingMode {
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

pub unsafe fn compare_first_char_case_insensitive(
    mode: CaseFoldingMode,
    a: *const *mut Tree,
    b: *const *mut Tree,
) -> i32 {
    let atom1 = first_atom(*a);
    let atom2 = first_atom(*b);
    compare_case_insensitive(mode, *Atom::data(atom1).at(0), *Atom::data(atom2).at(0))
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

pub unsafe fn char_at_equals(
    ignore_case: bool,
    mode: CaseFoldingMode,
    index: i32,
    a: *const Atom,
    b: *const Atom,
) -> bool {
    equals(ignore_case, mode, *Atom::data(a).at(index as usize), *Atom::data(b).at(index as usize))
}

impl Disjunction {
    /// We can stable sort runs of atoms, since the order does not matter if they
    /// start with different characters.
    /// Returns true if any consecutive atoms were found.
    pub unsafe fn sort_consecutive_atoms(this: *mut Self, compiler: *mut Compiler) -> bool {
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let mut found_consecutive_atoms = false;
        let mut i: i32 = 0;
        while i < length {
            while i < length {
                let alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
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
                let alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if !starts_with_atom(alternative) {
                    break;
                }
                i += 1;
            }
            // Sort atoms to bring common prefixes together. A case-insensitive sort
            // must preserve the order of alternatives whose first characters are
            // equivalent: changing /is|I/ to /I|is/ would change the match result.
            if is_ignore_case(Compiler::flags(compiler)) {
                let mode = case_folding_mode(Compiler::flags(compiler));
                let compare_closure = SortConsecutiveAtomsClosure { mode };
                ZoneList::<*mut Tree>::stable_sort::<SortConsecutiveAtomsClosure>(
                    alternatives,
                    compare_closure,
                    first_atom as usize,
                    i.wrapping_sub(first_atom) as usize,
                );
            } else {
                ZoneList::<*mut Tree>::stable_sort::<Option<unsafe fn(*const *mut Tree, *const *mut Tree) -> i32>>(
                    alternatives,
                    Some(compare_first_char),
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
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> i32 {
        compare_first_char_case_insensitive((*this).mode, a, b)
    }
}

impl Disjunction {
    /// Optimizes ab|ac|az to a(?:b|c|d).
    pub unsafe fn rationalize_consecutive_atoms(this: *mut Self, compiler: *mut Compiler) {
        let zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let ignore_case = is_ignore_case(Compiler::flags(compiler));
        let mode = case_folding_mode(Compiler::flags(compiler));
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !starts_with_atom(alternative) {
                let v = write_posn;
                write_posn = v.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v) = *ZoneList::<*mut Tree>::at(alternatives, i);
                i += 1;
                continue;
            }
            let atom = first_atom(alternative);
            let common_prefix = *Atom::data(atom).at(0);
            let first_with_prefix = i;
            let mut prefix_length = Atom::length(atom);
            i = i.wrapping_add(1);
            while i < length {
                alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if !starts_with_atom(alternative) {
                    break;
                }
                let alt_atom = first_atom(alternative);
                let new_prefix = *Atom::data(alt_atom).at(0);
                if !equals(ignore_case, mode, new_prefix, common_prefix) {
                    break;
                }
                prefix_length = prefix_length.min(Atom::length(alt_atom));
                i += 1;
            }
            if i > first_with_prefix.wrapping_add(2) {
                // Found worthwhile run of alternatives with common prefix of at least one
                // character.  The sorting function above did not sort on more than one
                // character for reasons of correctness, but there may still be a longer
                // common prefix if the terms were similar or presorted in the input.
                // Find out how long the common prefix is.
                let run_length = i.wrapping_sub(first_with_prefix);
                let alt_atom = first_atom(*ZoneList::<*mut Tree>::at(alternatives, first_with_prefix));
                let object = *ZoneList::<*mut Tree>::at(alternatives, first_with_prefix);
                ((**(object as *const *const TreeVtable)).as_atom)(object);
                let mut j: i32 = 1;
                while j < run_length && prefix_length > 1 {
                    let old_atom =
                        first_atom(*ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix)));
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
                let prefix =
                    Zone::make::<Atom>(zone, Atom::new(Atom::data(alt_atom).sub_vector(0, prefix_length as usize)));
                let pair = Zone::make::<ZoneList<*mut Tree>>(zone, ZoneList::<*mut Tree>::new(2, zone));
                ZoneList::<*mut Tree>::add_2(pair, prefix as *mut Tree, zone);
                let suffixes = Zone::make::<ZoneList<*mut Tree>>(zone, ZoneList::<*mut Tree>::new(run_length, zone));
                for j in 0..run_length {
                    let object_2 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                    if ((**(object_2 as *const *const TreeVtable)).is_atom)(object_2) {
                        let object_3 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_atom: *mut Atom = ((**(object_3 as *const *const TreeVtable)).as_atom)(object_3);
                        let len = Atom::length(old_atom);
                        if len == prefix_length {
                            ZoneList::<*mut Tree>::add_2(
                                suffixes,
                                Zone::make::<Empty>(zone, Empty::new()) as *mut Tree,
                                zone,
                            );
                        } else {
                            let suffix = Zone::make::<Atom>(
                                zone,
                                Atom::new(Atom::data(old_atom).sub_vector(prefix_length as usize, len as usize)),
                            ) as *mut Tree;
                            ZoneList::<*mut Tree>::add_2(suffixes, suffix, zone);
                        }
                    } else {
                        let new_text = Zone::make::<Text>(zone, Text::new(zone));
                        let object_3 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_text: *mut Text = ((**(object_3 as *const *const TreeVtable)).as_text)(object_3);
                        let old_atom = Text::first_atom(old_text);
                        let len = Atom::length(old_atom);
                        if len != prefix_length {
                            let suffix = Zone::make::<Atom>(
                                zone,
                                Atom::new(Atom::data(old_atom).sub_vector(prefix_length as usize, len as usize)),
                            );
                            Text::add_element(new_text, TextElement::from_atom(suffix), zone);
                        }
                        let mut k: i32 = 1;
                        while k < ZoneList::<TextElement>::length(Text::elements(old_text)) {
                            Text::add_element(
                                new_text,
                                *ZoneList::<TextElement>::at(Text::elements(old_text), k),
                                zone,
                            );
                            k += 1;
                        }
                        if ZoneList::<TextElement>::length(Text::elements(new_text)) != 0 {
                            ZoneList::<*mut Tree>::add_2(suffixes, new_text as *mut Tree, zone);
                        } else {
                            ZoneList::<*mut Tree>::add_2(
                                suffixes,
                                Zone::make::<Empty>(zone, Empty::new()) as *mut Tree,
                                zone,
                            );
                        }
                    }
                }
                ZoneList::<*mut Tree>::add_2(pair, Zone::make_disjunction(zone, suffixes) as *mut Tree, zone);
                *ZoneList::<*mut Tree>::at(alternatives, {
                    let v = write_posn;
                    write_posn = v.wrapping_add(1);
                    v
                }) = Zone::make_alternative(zone, pair) as *mut Tree;
            } else {
                // Just copy any non-worthwhile alternatives.
                for j in first_with_prefix..i {
                    let v = write_posn;
                    write_posn = v.wrapping_add(1);
                    *ZoneList::<*mut Tree>::at(alternatives, v) = *ZoneList::<*mut Tree>::at(alternatives, j);
                }
            }
        }
        ZoneList::<*mut Tree>::rewind(alternatives, write_posn); // Trim end of array.
    }

    /// Optimizes b|c|z to [bcz].
    pub unsafe fn fix_single_character_disjunctions(this: *mut Self, compiler: *mut Compiler) {
        let zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !((**(alternative as *const *const TreeVtable)).is_atom)(alternative) {
                let v = write_posn;
                write_posn = v.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v) = *ZoneList::<*mut Tree>::at(alternatives, i);
                i += 1;
                continue;
            }
            let atom: *mut Atom = ((**(alternative as *const *const TreeVtable)).as_atom)(alternative);
            if Atom::length(atom) != 1 {
                let v = write_posn;
                write_posn = v.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v) = *ZoneList::<*mut Tree>::at(alternatives, i);
                i = i.wrapping_add(1);
                continue;
            }
            let flags = Compiler::flags(compiler);
            let mut contains_trail_surrogate = Utf16::is_trail_surrogate(*Atom::data(atom).at(0) as i32);
            let first_in_run = i;
            i = i.wrapping_add(1);
            // Find a run of single-character atom alternatives that have identical
            // flags (case independence and unicode-ness).
            while i < length {
                alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if !((**(alternative as *const *const TreeVtable)).is_atom)(alternative) {
                    break;
                }
                let alt_atom: *mut Atom = ((**(alternative as *const *const TreeVtable)).as_atom)(alternative);
                if Atom::length(alt_atom) != 1 {
                    break;
                }
                contains_trail_surrogate |= Utf16::is_trail_surrogate(*Atom::data(alt_atom).at(0) as i32);
                i += 1;
            }
            if i > first_in_run.wrapping_add(1) {
                // Found non-trivial run of single-character alternatives.
                let run_length = i.wrapping_sub(first_in_run);
                let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
                for j in 0..run_length {
                    let object = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_in_run));
                    let old_atom: *mut Atom = ((**(object as *const *const TreeVtable)).as_atom)(object);
                    ZoneList::<CharacterRange>::add(
                        ranges,
                        &CharacterRange::singleton(*Atom::data(old_atom).at(0) as u32),
                        zone,
                    );
                }
                let mut class_ranges_flags = FlagsFooEnum::new();
                if is_either_unicode(flags) && contains_trail_surrogate {
                    class_ranges_flags = FlagsFooEnum::from_flag(ClassRanges::CONTAINS_SPLIT_SURROGATE);
                }
                *ZoneList::<*mut Tree>::at(alternatives, {
                    let v = write_posn;
                    write_posn = v.wrapping_add(1);
                    v
                }) = Zone::make_class_ranges(zone, zone, ranges, class_ranges_flags) as *mut Tree;
            } else {
                // Just copy any trivial alternatives.
                for j in first_in_run..i {
                    let v = write_posn;
                    write_posn = v.wrapping_add(1);
                    *ZoneList::<*mut Tree>::at(alternatives, v) = *ZoneList::<*mut Tree>::at(alternatives, j);
                }
            }
        }
        ZoneList::<*mut Tree>::rewind(alternatives, write_posn); // Trim end of array.
    }

    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let alternatives = Self::alternatives(this);
        if ZoneList::<*mut Tree>::length(alternatives) > 2 {
            if !Compiler::read_backward(compiler) && (*V8_FLAGS.p()).regexp_optimization.to_bool() {
                // We deliberately disable sort_consecutive_atoms and
                // rationalize_consecutive_atoms in lookbehinds rather than keep
                // rationalizing already-adjacent runs. Lookbehind disjunctions must keep
                // source order. The code generator already turns off quick checks,
                // Boyer-Moore and first-char dispatch when reading backward, so the
                // passes buy almost nothing there.
                let found_consecutive_atoms = Self::sort_consecutive_atoms(this, compiler);
                if found_consecutive_atoms {
                    Self::rationalize_consecutive_atoms(this, compiler);
                }
            }
            Self::fix_single_character_disjunctions(this, compiler);
            if ZoneList::<*mut Tree>::length(alternatives) == 1 {
                return Tree::to_node(*ZoneList::<*mut Tree>::at(alternatives, 0), compiler, on_success);
            }
        }
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let result = Zone::make::<ChoiceNode>(
            Compiler::zone(compiler),
            ChoiceNode::new(length, Compiler::flags(compiler), Compiler::zone(compiler)),
        );
        for i in 0..length {
            let alternative = GuardedAlternative::new(Tree::to_node(
                *ZoneList::<*mut Tree>::at(alternatives, i),
                compiler,
                on_success,
            ));
            let object = alternative.node() as *const Node;
            if !((**(object as *const *const NodeVtable)).is_backtrack)(object) {
                ChoiceNode::add_alternative(result, alternative);
            }
        }
        let node_length = ZoneList::<GuardedAlternative>::length(ChoiceNode::alternatives(result));
        if node_length >= 2 {
            return result as *mut Node;
        }
        if node_length == 1 {
            return (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(result), 0)).node();
        }
        let zone = Node::zone(on_success);
        let backtrack =
            Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
        backtrack
    }
}

impl Quantifier {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        Self::to_node(
            Self::min(this),
            Self::max(this),
            Self::is_greedy(this),
            Self::body(this),
            compiler,
            on_success,
            false,
        )
    }
}

/// Desugar \b to (?<=\w)(?=\W)|(?<=\W)(?=\w) and
///         \B to (?<=\w)(?=\w)|(?<=\W)(?=\W)
pub unsafe fn boundary_assertion_as_lookaround(
    compiler: *mut Compiler,
    on_success: *mut Node,
    type_: AssertionType,
) -> *mut Node {
    check!(
        needs_unicode_case_equivalents(Compiler::flags(compiler)),
        c"NeedsUnicodeCaseEquivalents(compiler->flags())"
    );
    let zone = Compiler::zone(compiler);
    let word_range = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
    CharacterRange::add_class_escape(standard_character_set::WORD, word_range, true, zone);
    let stack_register = Compiler::unicode_lookaround_stack_register(compiler);
    let position_register = Compiler::unicode_lookaround_position_register(compiler);
    let result = Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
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
            LookaroundBuilder::on_match_success(lookbehind),
            Compiler::flags(compiler),
        ) as *mut Node;
        // Look to the right.
        rt::local!(
            lookahead = LookaroundBuilder::construct(
                lookahead_for_word,
                LookaroundBuilder::for_match(lookbehind, compiler, backward),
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
            LookaroundBuilder::on_match_success(lookahead),
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::add_alternative(
            result,
            GuardedAlternative::new(LookaroundBuilder::for_match(lookahead, compiler, forward)),
        );
    }
    result as *mut Node
}

impl Assertion {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        match Self::assertion_type(this) {
            AssertionType::START_OF_LINE => {
                let node = AssertionNode::after_newline(on_success, Compiler::flags(compiler)) as *mut Node;
                node
            }
            AssertionType::START_OF_INPUT => {
                let node = AssertionNode::at_start(on_success, Compiler::flags(compiler)) as *mut Node;
                node
            }
            AssertionType::BOUNDARY => {
                let node: *mut Node = if needs_unicode_case_equivalents(Compiler::flags(compiler)) {
                    boundary_assertion_as_lookaround(compiler, on_success, AssertionType::BOUNDARY)
                } else {
                    AssertionNode::at_boundary(on_success, Compiler::flags(compiler)) as *mut Node
                };
                node
            }
            AssertionType::NON_BOUNDARY => {
                let node: *mut Node = if needs_unicode_case_equivalents(Compiler::flags(compiler)) {
                    boundary_assertion_as_lookaround(compiler, on_success, AssertionType::NON_BOUNDARY)
                } else {
                    AssertionNode::at_non_boundary(on_success, Compiler::flags(compiler)) as *mut Node
                };
                node
            }
            AssertionType::END_OF_INPUT => {
                let node = AssertionNode::at_end(on_success, Compiler::flags(compiler)) as *mut Node;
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
                let stack_pointer_register = Compiler::allocate_register(compiler);
                let position_register = Compiler::allocate_register(compiler);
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
                let submatch_success = LookaroundBuilder::on_match_success(lookahead);
                // Alt A: \r\n atom then AT_END (inside the lookahead).
                let crlf_atom = Zone::make::<Atom>(
                    zone,
                    Atom::new(
                        Zone::clone_vector_const::<u16>(zone, array_vector_const::<u16, 2>(TO_NODE_IMPL_CRLF.p()))
                            .to_u16_vector(),
                    ),
                );
                let crlf_elms = Zone::make::<ZoneList<TextElement>>(zone, ZoneList::<TextElement>::new(1, zone));
                ZoneList::<TextElement>::add(crlf_elms, &TextElement::from_atom(crlf_atom), zone);
                let crlf_at_end = AssertionNode::at_end(submatch_success, Compiler::flags(compiler));
                let crlf_matcher = Zone::make::<TextNode>(
                    zone,
                    TextNode::new(crlf_elms, false, crlf_at_end as *mut Node, Compiler::flags(compiler)),
                );
                // Alt B: [LF CR LS PS] then AT_END.
                let lt_atom =
                    Zone::make::<ClassRanges>(zone, ClassRanges::new(standard_character_set::LINE_TERMINATOR));
                let lt_at_end = AssertionNode::at_end(submatch_success, Compiler::flags(compiler));
                let lt_matcher =
                    Zone::make_text_node(zone, lt_atom, false, lt_at_end as *mut Node, Compiler::flags(compiler));
                // Inner choice: CRLF first, then single LT.
                let inner_choice = Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
                ChoiceNode::add_alternative(inner_choice, GuardedAlternative::new(crlf_matcher as *mut Node));
                ChoiceNode::add_alternative(inner_choice, GuardedAlternative::new(lt_matcher as *mut Node));
                // Wrap inner choice in a positive lookahead.
                let lookahead_node = LookaroundBuilder::for_match(lookahead, compiler, inner_choice as *mut Node);
                // Outer choice: either the trailing-terminator lookahead matches, or
                // we're already at end-of-input.
                let result = Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
                ChoiceNode::add_alternative(result, GuardedAlternative::new(lookahead_node));
                ChoiceNode::add_alternative(
                    result,
                    GuardedAlternative::new(AssertionNode::at_end(on_success, Compiler::flags(compiler)) as *mut Node),
                );
                result as *mut Node
            }
            AssertionType::END_OF_LINE => {
                // Compile $ in multiline regexps as an alternation with a positive
                // lookahead in one side and an end-of-input on the other side.
                // We need two registers for the lookahead.
                let stack_pointer_register = Compiler::allocate_register(compiler);
                let position_register = Compiler::allocate_register(compiler);
                // The ChoiceNode to distinguish between a newline and end-of-input.
                let result = Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
                // Create a newline atom.
                let newline_ranges =
                    Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(3, zone));
                CharacterRange::add_class_escape(standard_character_set::LINE_TERMINATOR, newline_ranges, false, zone);
                let submatch_success = ActionNode::positive_submatch_success(
                    stack_pointer_register,
                    position_register,
                    /* No captures inside. */ 0,
                    /* Ignored if no captures. */ -1,
                    on_success,
                    Compiler::flags(compiler),
                );
                let newline_atom =
                    Zone::make::<ClassRanges>(zone, ClassRanges::new(standard_character_set::LINE_TERMINATOR));
                let newline_matcher = Zone::make_text_node(
                    zone,
                    newline_atom,
                    false,
                    submatch_success as *mut Node,
                    Compiler::flags(compiler),
                );
                // Create an end-of-input matcher.
                let end_of_line = ActionNode::begin_positive_submatch(
                    stack_pointer_register,
                    position_register,
                    newline_matcher as *mut Node,
                    submatch_success,
                    Compiler::flags(compiler),
                ) as *mut Node;
                // Add the two alternatives to the ChoiceNode.
                let eol_alternative = GuardedAlternative::new(end_of_line);
                ChoiceNode::add_alternative(result, eol_alternative);
                let end_alternative =
                    GuardedAlternative::new(AssertionNode::at_end(on_success, Compiler::flags(compiler)) as *mut Node);
                ChoiceNode::add_alternative(result, end_alternative);
                result as *mut Node
            }
        }
    }
}

/// Alt A: \r\n atom then AT_END (inside the lookahead).
pub static TO_NODE_IMPL_CRLF: rt::Const<[u16; 2]> = rt::Const::new([13, b'\n' as u16]);

impl BackReference {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut backref_node = on_success;
        // Only one of the captures in the list can actually match. Since
        // back-references to unmatched captures are treated as empty, we can simply
        // create back-references to all possible captures.
        let range = Self::captures(this);
        for capture in
            rt::values(ZoneList::<*mut Capture>::begin_const(range), ZoneList::<*mut Capture>::end_const(range))
        {
            Capture::set_is_backreferenced(capture);
            backref_node = Zone::make::<BackReferenceNode>(
                Compiler::zone(compiler),
                BackReferenceNode::new(
                    Capture::start_register(Capture::index(capture)),
                    Capture::end_register(Capture::index(capture)),
                    Compiler::read_backward(compiler),
                    backref_node,
                    Compiler::flags(compiler),
                ),
            ) as *mut Node;
        }
        backref_node
    }
}

impl Empty {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        on_success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModifiersScope {
    pub compiler: *mut Compiler,
    pub previous_flags: FlagsPropertyHandlerFlags,
}

impl ModifiersScope {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, flags: FlagsPropertyHandlerFlags) -> Self {
        let this = Self { compiler, previous_flags: Compiler::flags(compiler) };
        Compiler::set_flags(compiler, flags);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Compiler::set_flags((*this).compiler, (*this).previous_flags); }
}

impl rt::Destroy for ModifiersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModifiersScope) { ModifiersScope::destroy(this) }
}

impl Group {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let _modifiers_scope = rt::scoped(ModifiersScope::new(compiler, Self::flags(this)));
        Tree::to_node((*this).body, compiler, on_success)
    }
}

impl LookaroundBuilder {
    pub unsafe fn construct(
        this: *mut Self,
        is_positive: bool,
        on_success: *mut Node,
        compiler: *mut Compiler,
        stack_pointer_register: i32,
        position_register: i32,
        capture_register_count: i32,
        capture_register_start: i32,
    ) {
        (*this).is_positive = is_positive;
        (*this).on_success = on_success;
        (*this).stack_pointer_register = stack_pointer_register;
        (*this).position_register = position_register;
        if (*this).is_positive {
            (*this).on_match_success = ActionNode::positive_submatch_success(
                stack_pointer_register,
                position_register,
                capture_register_count,
                capture_register_start,
                (*this).on_success,
                Compiler::flags(compiler),
            ) as *mut Node;
        } else {
            let zone = Node::zone((*this).on_success);
            (*this).on_match_success = Zone::make::<NegativeSubmatchSuccess>(
                zone,
                NegativeSubmatchSuccess::new(
                    stack_pointer_register,
                    position_register,
                    capture_register_count,
                    capture_register_start,
                    Compiler::flags(compiler),
                    zone,
                ),
            ) as *mut Node;
        }
    }

    pub unsafe fn for_match(this: *mut Self, compiler: *mut Compiler, match_: *mut Node) -> *mut Node {
        if (*this).is_positive {
            let on_match_success: *mut ActionNode =
                ((**((*this).on_match_success as *const *const NodeVtable)).as_action_node)((*this).on_match_success);
            let node = ActionNode::begin_positive_submatch(
                (*this).stack_pointer_register,
                (*this).position_register,
                match_,
                on_match_success,
                Compiler::flags(compiler),
            ) as *mut Node;
            node
        } else {
            let zone = Node::zone((*this).on_success);
            // We use a ChoiceNode to represent the negative lookaround. The first
            // alternative is the negative match. On success, the end node backtracks.
            // On failure, the second alternative is tried and leads to success.
            // NegativeLookaroundChoiceNode is a special ChoiceNode that ignores the
            // first exit when calculating quick checks.
            let choice_node = Zone::make_negative_lookaround_choice_node(
                zone,
                GuardedAlternative::new(match_),
                GuardedAlternative::new((*this).on_success),
                Compiler::flags(compiler),
                zone,
            ) as *mut ChoiceNode;
            let node = ActionNode::begin_negative_submatch(
                (*this).stack_pointer_register,
                (*this).position_register,
                choice_node as *mut Node,
                Compiler::flags(compiler),
            ) as *mut Node;
            node
        }
    }
}

impl Lookaround {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let stack_pointer_register = Compiler::allocate_register(compiler);
        let position_register = Compiler::allocate_register(compiler);
        let registers_per_capture: i32 = 2;
        let register_of_first_capture: i32 = 2;
        let register_count = (*this).capture_count.wrapping_mul(registers_per_capture);
        let register_start =
            register_of_first_capture.wrapping_add((*this).capture_from.wrapping_mul(registers_per_capture));
        let was_reading_backward = Compiler::read_backward(compiler);
        Compiler::set_read_backward(compiler, matches!(Self::type_(this), LookaroundType::LOOKBEHIND));
        rt::local!(
            builder = LookaroundBuilder::construct(
                Self::is_positive(this),
                on_success,
                compiler,
                stack_pointer_register,
                position_register,
                register_count,
                register_start
            )
        );
        let match_ = Tree::to_node((*this).body, compiler, LookaroundBuilder::on_match_success(builder));
        if ((**(match_ as *const *const NodeVtable)).is_backtrack)(match_)
            && (Self::is_positive(this) || Compiler::is_regexp_too_big(compiler))
        {
            Compiler::set_read_backward(compiler, was_reading_backward);
            return match_;
        }
        let result = LookaroundBuilder::for_match(builder, compiler, match_);
        Compiler::set_read_backward(compiler, was_reading_backward);
        result
    }
}

impl Capture {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        Self::to_node(Self::body(this), compiler, on_success, this)
    }

    pub unsafe fn to_node(
        body: *mut Tree,
        compiler: *mut Compiler,
        on_success: *mut Node,
        capture: *const Self,
    ) -> *mut Node {
        let index: i32 = if capture.is_null() { 0 } else { Self::index(capture) };
        let mut start_reg = Self::start_register(index);
        let mut end_reg = Self::end_register(index);
        if Compiler::read_backward(compiler) {
            swap_ref::<i32>(&raw mut start_reg, &raw mut end_reg);
        }
        let store_end =
            ActionNode::store_position(end_reg, on_success, Compiler::flags(compiler), capture) as *mut Node;
        let body_node = Tree::to_node(body, compiler, store_end);
        if ((**(body_node as *const *const NodeVtable)).is_backtrack)(body_node) {
            return body_node;
        }
        let node = ActionNode::store_position(start_reg, body_node, Compiler::flags(compiler), capture) as *mut Node;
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
    pub unsafe fn maybe_rewrite(terms: *mut ZoneList<*mut Tree>, compiler: *mut Compiler) -> *mut ZoneList<*mut Tree> {
        let zone = Compiler::zone(compiler);
        let flags = Compiler::flags(compiler);
        let mut has_assertion = false;
        let mut needs_flattening = false;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(terms) {
            let t = *ZoneList::<*mut Tree>::at(terms, i);
            if ((**(t as *const *const TreeVtable)).is_assertion)(t) {
                has_assertion = true;
            } else if ((**(t as *const *const TreeVtable)).is_alternative)(t)
                || (((**(t as *const *const TreeVtable)).is_group)(t)
                    && Group::flags(((**(t as *const *const TreeVtable)).as_group)(t)).eq_flag(flags))
            {
                needs_flattening = true;
            }
            i += 1;
        }
        if !has_assertion && !needs_flattening {
            return terms;
        }
        let flattened = Zone::make::<ZoneList<*mut Tree>>(
            zone,
            ZoneList::<*mut Tree>::new(ZoneList::<*mut Tree>::length(terms), zone),
        );
        let mut seen_assertions: u32 = 0;
        let mut sequence_start_idx: i32 = -1;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(terms) {
            Self::append_flattened_and_fold(
                flattened,
                *ZoneList::<*mut Tree>::at(terms, i),
                flags,
                zone,
                &raw mut seen_assertions,
                &raw mut sequence_start_idx,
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
        list: *mut ZoneList<*mut Tree>,
        term: *mut Tree,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
        seen_assertions: *mut u32,
        sequence_start_idx: *mut i32,
    ) {
        if ((**(term as *const *const TreeVtable)).is_assertion)(term) {
            let assertion: *mut Assertion = ((**(term as *const *const TreeVtable)).as_assertion)(term);
            let bit = 1i32.wrapping_shl(Assertion::assertion_type(assertion) as u32) as u32;
            if (*seen_assertions & bit) != 0 {
                // Duplicate assertion! Skip adding it to the list.
                return;
            }
            *seen_assertions |= bit;
            let always_fails_mask =
                ((1i32 << AssertionType::BOUNDARY as i32) | (1 << AssertionType::NON_BOUNDARY as i32)) as u32;
            if (*seen_assertions & always_fails_mask) == always_fails_mask {
                // Replace the current assertion sequence with a single node that always
                // fails.
                ZoneList::<*mut Tree>::rewind(list, *sequence_start_idx);
                let ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(0, zone));
                ZoneList::<*mut Tree>::add_2(
                    list,
                    Zone::make_class_ranges(zone, zone, ranges, FlagsFooEnum::new()) as *mut Tree,
                    zone,
                );
                return;
            }
            if *sequence_start_idx == -1 {
                *sequence_start_idx = ZoneList::<*mut Tree>::length(list);
            }
            ZoneList::<*mut Tree>::add_2(list, term, zone);
        } else if ((**(term as *const *const TreeVtable)).is_alternative)(term) {
            let alternative: *mut Alternative = ((**(term as *const *const TreeVtable)).as_alternative)(term);
            let nodes = Alternative::nodes(alternative);
            let mut i: i32 = 0;
            while i < ZoneList::<*mut Tree>::length(nodes) {
                Self::append_flattened_and_fold(
                    list,
                    *ZoneList::<*mut Tree>::at(nodes, i),
                    flags,
                    zone,
                    seen_assertions,
                    sequence_start_idx,
                );
                i += 1;
            }
        } else if ((**(term as *const *const TreeVtable)).is_group)(term) {
            let group: *mut Group = ((**(term as *const *const TreeVtable)).as_group)(term);
            if Group::flags(group).eq_flag(flags) {
                Self::append_flattened_and_fold(
                    list,
                    Group::body(group),
                    flags,
                    zone,
                    seen_assertions,
                    sequence_start_idx,
                );
            } else {
                *seen_assertions = 0;
                *sequence_start_idx = -1;
                ZoneList::<*mut Tree>::add_2(list, term, zone);
            }
        } else {
            *seen_assertions = 0;
            *sequence_start_idx = -1;
            ZoneList::<*mut Tree>::add_2(list, term, zone);
        }
    }
}

impl Alternative {
    pub unsafe fn to_node_impl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let children = AssertionSequenceRewriter::maybe_rewrite(Self::nodes(this), compiler);
        let mut current = on_success;
        if Compiler::read_backward(compiler) {
            let mut i: i32 = 0;
            while i < ZoneList::<*mut Tree>::length(children) {
                current = Tree::to_node(*ZoneList::<*mut Tree>::at(children, i), compiler, current);
                i += 1;
            }
        } else {
            let mut i = ZoneList::<*mut Tree>::length(children).wrapping_sub(1);
            while i >= 0 {
                current = Tree::to_node(*ZoneList::<*mut Tree>::at(children, i), compiler, current);
                i -= 1;
            }
        }
        current
    }
}

pub unsafe fn add_class(elmv: *const i32, mut elmc: i32, ranges: *mut ZoneList<CharacterRange>, zone: *mut Zone) {
    elmc = elmc.wrapping_sub(1);
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList::<CharacterRange>::add(
            ranges,
            &CharacterRange::range(
                *elmv.offset(i as isize) as u32,
                (*elmv.offset((i + 1) as isize)).wrapping_sub(1) as u32,
            ),
            zone,
        );
        i = i.wrapping_add(2);
    }
}

pub unsafe fn add_class_negated(
    elmv: *const i32,
    mut elmc: i32,
    ranges: *mut ZoneList<CharacterRange>,
    zone: *mut Zone,
) {
    elmc = elmc.wrapping_sub(1);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList::<CharacterRange>::add(
            ranges,
            &CharacterRange::range(last as u32, (*elmv.offset(i as isize)).wrapping_sub(1) as u32),
            zone,
        );
        last = *elmv.offset((i + 1) as isize) as u16;
        i = i.wrapping_add(2);
    }
    ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(last as u32, MAX_CODE_POINT), zone);
}

impl CharacterRange {
    pub unsafe fn add_class_escape(
        standard_character_set: StandardCharacterSet,
        ranges: *mut ZoneList<Self>,
        add_unicode_case_equivalents: bool,
        zone: *mut Zone,
    ) {
        if add_unicode_case_equivalents
            && (standard_character_set == standard_character_set::WORD
                || standard_character_set == standard_character_set::NOT_WORD)
        {
            // See
            // https://tc39.es/ecma262/#sec-runtime-semantics-wordcharacters-abstract-operation
            // In case of unicode and ignore_case, we need to create the closure over
            // case equivalent characters before negating.
            let mut new_ranges = Zone::make::<ZoneList<Self>>(zone, ZoneList::<Self>::new(2, zone));
            add_class(WORD_RANGES.p() as *const i32, WORD_RANGE_COUNT, new_ranges, zone);
            Self::add_unicode_case_equivalents(new_ranges, zone);
            if standard_character_set == standard_character_set::NOT_WORD {
                let negated = Zone::make::<ZoneList<Self>>(zone, ZoneList::<Self>::new(2, zone));
                Self::negate(new_ranges, negated, zone);
                new_ranges = negated;
            }
            ZoneList::<Self>::add_all(ranges, new_ranges, zone);
            return;
        }
        match standard_character_set {
            standard_character_set::WHITESPACE => {
                add_class(SPACE_RANGES.p() as *const i32, SPACE_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_WHITESPACE => {
                add_class_negated(SPACE_RANGES.p() as *const i32, SPACE_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::WORD => {
                add_class(WORD_RANGES.p() as *const i32, WORD_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_WORD => {
                add_class_negated(WORD_RANGES.p() as *const i32, WORD_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::DIGIT => {
                add_class(DIGIT_RANGES.p() as *const i32, DIGIT_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_DIGIT => {
                add_class_negated(DIGIT_RANGES.p() as *const i32, DIGIT_RANGE_COUNT, ranges, zone);
            }
            // This is the set of characters matched by the $ and ^ symbols
            // in multiline mode.
            standard_character_set::LINE_TERMINATOR => {
                add_class(LINE_TERMINATOR_RANGES.p() as *const i32, LINE_TERMINATOR_RANGE_COUNT, ranges, zone);
            }
            standard_character_set::NOT_LINE_TERMINATOR => {
                add_class_negated(LINE_TERMINATOR_RANGES.p() as *const i32, LINE_TERMINATOR_RANGE_COUNT, ranges, zone);
            }
            // This is not a character range as defined by the spec but a
            // convenient shorthand for a character class that matches any
            // character.
            standard_character_set::EVERYTHING => {
                ZoneList::<Self>::add(ranges, &Self::everything(), zone);
            }
            _ => {}
        }
    }

    /// static
    /// Only for /i, not for /ui or /vi.
    pub unsafe fn add_case_equivalents(
        isolate: *mut Isolate,
        zone: *mut Zone,
        ranges: *mut ZoneList<Self>,
        is_one_byte: bool,
    ) {
        Self::canonicalize(ranges);
        let range_count = ZoneList::<Self>::length(ranges);
        rt::object!(UnicodeSet, others = construct_4());
        for i in 0..range_count {
            let range = *ZoneList::<Self>::at(ranges, i);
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
            add_with_end(others, from as i32, to as i32);
        }
        rt::object!(UnicodeSet, already_added = construct_copy_unicode_set(others));
        CaseFolding::close_over(others, CaseFoldingMode::NonUnicode);
        remove_all(others, already_added);
        // Add others to the ranges
        let mut i: i32 = 0;
        while i < get_range_count(others) {
            let from = get_range_start(others, i);
            let mut to = get_range_end(others, i);
            if from == to {
                ZoneList::<Self>::add(ranges, &Self::singleton(from as u32), zone);
            } else {
                ZoneList::<Self>::add(ranges, &Self::range(from as u32, to as u32), zone);
            }
            i += 1;
        }
    }

    pub unsafe fn is_canonical(ranges: *const ZoneList<Self>) -> bool {
        let n = ZoneList::<Self>::length(ranges);
        if n <= 1 {
            return true;
        }
        let mut max = (*ZoneList::<Self>::at(ranges, 0)).to();
        for i in 1..n {
            let next_range = *ZoneList::<Self>::at(ranges, i);
            if next_range.from() <= max.wrapping_add(1) {
                return false;
            }
            max = next_range.to();
        }
        true
    }
}

impl CharacterSet {
    pub unsafe fn ranges(this: *mut Self, zone: *mut Zone) -> *mut ZoneList<CharacterRange> {
        if (*this).ranges.is_null() {
            (*this).ranges = Zone::make::<ZoneList<CharacterRange>>(zone, ZoneList::<CharacterRange>::new(2, zone));
            CharacterRange::add_class_escape(
                *optional::<i8>::value_mut(&raw mut (*this).standard_set_type),
                (*this).ranges,
                false,
                zone,
            );
        }
        (*this).ranges
    }
}

/// Move a number of elements in a zonelist to another position
/// in the same list. Handles overlapping source and target areas.
pub unsafe fn move_ranges(list: *mut ZoneList<CharacterRange>, from: i32, to: i32, count: i32) {
    // Ranges are potentially overlapping.
    if from < to {
        let mut i = count.wrapping_sub(1);
        while i >= 0 {
            *ZoneList::<CharacterRange>::at(list, to.wrapping_add(i)) =
                *ZoneList::<CharacterRange>::at(list, from.wrapping_add(i));
            i -= 1;
        }
    } else {
        for i in 0..count {
            *ZoneList::<CharacterRange>::at(list, to.wrapping_add(i)) =
                *ZoneList::<CharacterRange>::at(list, from.wrapping_add(i));
        }
    }
}

pub unsafe fn insert_range_in_canonical_list(
    list: *mut ZoneList<CharacterRange>,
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
        let current = *ZoneList::<CharacterRange>::at(list, i);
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
        *ZoneList::<CharacterRange>::at(list, start_pos) = insert;
        return count.wrapping_add(1);
    }
    if start_pos.wrapping_add(1) == end_pos {
        // Replace single existing range at position start_pos.
        let to_replace = *ZoneList::<CharacterRange>::at(list, start_pos);
        let new_from = to_replace.from().min(from) as i32;
        let new_to = to_replace.to().max(to) as i32;
        *ZoneList::<CharacterRange>::at(list, start_pos) = CharacterRange::range(new_from as u32, new_to as u32);
        return count;
    }
    // Replace a number of existing ranges from start_pos to end_pos - 1.
    // Move the remaining ranges down.

    let new_from = (*ZoneList::<CharacterRange>::at(list, start_pos)).from().min(from) as i32;
    let new_to = (*ZoneList::<CharacterRange>::at(list, end_pos.wrapping_sub(1))).to().max(to) as i32;
    if end_pos < count {
        move_ranges(list, end_pos, start_pos.wrapping_add(1), count.wrapping_sub(end_pos));
    }
    *ZoneList::<CharacterRange>::at(list, start_pos) = CharacterRange::range(new_from as u32, new_to as u32);
    count.wrapping_sub(end_pos.wrapping_sub(start_pos)).wrapping_add(1)
}

impl CharacterSet {
    pub unsafe fn canonicalize(this: *mut Self) {
        // Special/default classes are always considered canonical. The result
        // of calling ranges() will be sorted.
        if (*this).ranges.is_null() {
            return;
        }
        CharacterRange::canonicalize((*this).ranges);
    }
}

impl CharacterRange {
    /// Convert range list to canonical form. The characters covered by the ranges
    /// will still be the same, but no character is in more than one range, and
    /// adjacent ranges are merged. The resulting list may be shorter than the
    /// original, but cannot be longer.
    pub unsafe fn canonicalize(character_ranges: *mut ZoneList<Self>) {
        if ZoneList::<Self>::length(character_ranges) <= 1 {
            return;
        }
        // Check whether ranges are already canonical (increasing, non-overlapping,
        // non-adjacent).
        let n = ZoneList::<Self>::length(character_ranges);
        let mut max = (*ZoneList::<Self>::at(character_ranges, 0)).to();
        let mut i: i32 = 1;
        while i < n {
            let current = *ZoneList::<Self>::at(character_ranges, i);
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
            num_canonical = insert_range_in_canonical_list(
                character_ranges,
                num_canonical,
                *ZoneList::<Self>::at(character_ranges, read),
            );
            read = read.wrapping_add(1);
            if read >= n {
                break;
            }
        }
        ZoneList::<Self>::rewind(character_ranges, num_canonical);
    }

    /// Negate the contents of a character range in canonical form.
    pub unsafe fn negate(ranges: *const ZoneList<Self>, negated_ranges: *mut ZoneList<Self>, zone: *mut Zone) {
        let range_count = ZoneList::<Self>::length(ranges);
        let mut from: u32 = 0;
        let mut i: i32 = 0;
        if range_count > 0 && (*ZoneList::<Self>::at(ranges, 0)).from() == 0 {
            from = (*ZoneList::<Self>::at(ranges, 0)).to().wrapping_add(1);
            i = 1;
        }
        while i < range_count {
            let range = *ZoneList::<Self>::at(ranges, i);
            ZoneList::<Self>::add(negated_ranges, &Self::range(from, range.from().wrapping_sub(1)), zone);
            from = range.to().wrapping_add(1);
            i += 1;
        }
        if from < Self::MAX_CODE_POINT as u32 {
            ZoneList::<Self>::add(negated_ranges, &Self::range(from, Self::MAX_CODE_POINT as u32), zone);
        }
    }

    /// Intersect the contents of two character ranges in canonical form.
    pub unsafe fn intersect(
        lhs: *const ZoneList<Self>,
        rhs: *const ZoneList<Self>,
        intersection: *mut ZoneList<Self>,
        zone: *mut Zone,
    ) {
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < ZoneList::<Self>::length(lhs) && rhs_index < ZoneList::<Self>::length(rhs) {
            // Skip non-overlapping ranges.
            if (*ZoneList::<Self>::at(lhs, lhs_index)).to() < (*ZoneList::<Self>::at(rhs, rhs_index)).from() {
                lhs_index += 1;
                continue;
            }
            if (*ZoneList::<Self>::at(rhs, rhs_index)).to() < (*ZoneList::<Self>::at(lhs, lhs_index)).from() {
                rhs_index += 1;
                continue;
            }
            let from =
                (*ZoneList::<Self>::at(lhs, lhs_index)).from().max((*ZoneList::<Self>::at(rhs, rhs_index)).from());
            let to = (*ZoneList::<Self>::at(lhs, lhs_index)).to().min((*ZoneList::<Self>::at(rhs, rhs_index)).to());
            ZoneList::<Self>::add(intersection, &Self::range(from, to), zone);
            if to == (*ZoneList::<Self>::at(lhs, lhs_index)).to() {
                lhs_index = lhs_index.wrapping_add(1);
            } else {
                rhs_index = rhs_index.wrapping_add(1);
            }
        }
    }

    /// Whether two character ranges in canonical form intersect.
    pub unsafe fn intersects(lhs: *const ZoneList<Self>, rhs: *const ZoneList<Self>) -> bool {
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < ZoneList::<Self>::length(lhs) && rhs_index < ZoneList::<Self>::length(rhs) {
            let lhs_range = ZoneList::<Self>::at(lhs, lhs_index) as *const Self;
            let rhs_range = ZoneList::<Self>::at(rhs, rhs_index) as *const Self;
            if (*lhs_range).to() < (*rhs_range).from() {
                lhs_index += 1;
            } else if (*rhs_range).to() < (*lhs_range).from() {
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
pub unsafe fn safe_advance_range(
    range: *const ZoneList<CharacterRange>,
    index: *mut i32,
    from: *mut u32,
    to: *mut u32,
) {
    *index = (*index).wrapping_add(1);
    if *index < ZoneList::<CharacterRange>::length(range) {
        *from = (*ZoneList::<CharacterRange>::at(range, *index)).from();
        *to = (*ZoneList::<CharacterRange>::at(range, *index)).to();
    } else {
        *from = MAX_CODE_POINT + 1;
    }
}

impl CharacterRange {
    /// Subtract the contents of |to_remove| from the contents of |src|.
    pub unsafe fn subtract(
        src: *const ZoneList<Self>,
        to_remove: *const ZoneList<Self>,
        result: *mut ZoneList<Self>,
        zone: *mut Zone,
    ) {
        if ZoneList::<Self>::is_empty(src) {
            return;
        }
        let mut src_index: i32 = 0;
        let mut to_remove_index: i32 = 0;
        let mut from = (*ZoneList::<Self>::at(src, src_index)).from();
        let mut to = (*ZoneList::<Self>::at(src, src_index)).to();
        while src_index < ZoneList::<Self>::length(src) && to_remove_index < ZoneList::<Self>::length(to_remove) {
            let remove_range = *ZoneList::<Self>::at(to_remove, to_remove_index);
            if remove_range.to() < from {
                // (a) Non-overlapping case, ignore current to_remove range.
                //            |-------|
                // |-------|
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if to < remove_range.from() {
                // (b) Non-overlapping case, add full current range to result.
                // |-------|
                //            |-------|
                ZoneList::<Self>::add(result, &Self::range(from, to), zone);
                safe_advance_range(src, &raw mut src_index, &raw mut from, &raw mut to);
            } else if from >= remove_range.from() && to <= remove_range.to() {
                // (c) Current to_remove range fully covers current range.
                //   |---|
                // |-------|
                safe_advance_range(src, &raw mut src_index, &raw mut from, &raw mut to);
            } else if from < remove_range.from() && to > remove_range.to() {
                // (d) Split current range.
                // |-------|
                //   |---|
                ZoneList::<Self>::add(result, &Self::range(from, remove_range.from().wrapping_sub(1)), zone);
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if from < remove_range.from() {
                // (e) End current range.
                // |-------|
                //    |-------|
                to = remove_range.from().wrapping_sub(1);
                ZoneList::<Self>::add(result, &Self::range(from, to), zone);
                safe_advance_range(src, &raw mut src_index, &raw mut from, &raw mut to);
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
            ZoneList::<Self>::add(result, &Self::range(from, to), zone);
        }
        src_index = src_index.wrapping_add(1);
        // Add remaining ranges after |to_remove| is exhausted.
        while src_index < ZoneList::<Self>::length(src) {
            ZoneList::<Self>::add(result, ZoneList::<Self>::at(src, src_index), zone);
            src_index = src_index.wrapping_add(1);
        }
    }

    /// Remove all ranges outside the one-byte range.
    pub unsafe fn clamp_to_one_byte(ranges: *mut ZoneList<Self>) {
        // Drop all ranges that don't contain one-byte code units, and clamp the last
        // range s.t. it likewise only contains one-byte code units. Note this relies
        // on `ranges` being canonicalized, i.e. sorted and non-overlapping.

        let mut n = ZoneList::<Self>::length(ranges);
        while n > 0 {
            let r = ZoneList::<Self>::at(ranges, n - 1);
            if (*r).from() <= MAX_CHAR {
                (*r).to = (*r).to.min(MAX_CHAR);
                break;
            }
            n -= 1;
        }
        ZoneList::<Self>::rewind(ranges, n);
    }
}

// Drop all ranges that don't contain one-byte code units, and clamp the last
// range s.t. it likewise only contains one-byte code units. Note this relies
// on `ranges` being canonicalized, i.e. sorted and non-overlapping.

pub const MAX_CHAR: u32 = String::MAX_ONE_BYTE_CHAR_CODE_U;

impl CharacterRange {
    /// Checks if two ranges (both need to be canonical) are equal.
    pub unsafe fn equals(lhs: *const ZoneList<Self>, rhs: *const ZoneList<Self>) -> bool {
        if ZoneList::<Self>::length(lhs) != ZoneList::<Self>::length(rhs) {
            return false;
        }
        for i in 0..ZoneList::<Self>::length(lhs) {
            if regexp_ast::ne(*ZoneList::<Self>::at(lhs, i), *ZoneList::<Self>::at(rhs, i)) {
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
    pub compiler: *mut Compiler,
    pub saved_expansion_factor: i32,
    pub ok_to_expand: bool,
}

impl ExpansionLimiter {
    pub const MAX_EXPANSION_FACTOR: i32 = 6;

    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, factor: i32) -> Self {
        let mut this = Self {
            compiler,
            saved_expansion_factor: Compiler::current_expansion_factor(compiler),
            ok_to_expand: false,
        };
        this.ok_to_expand = this.saved_expansion_factor <= Self::MAX_EXPANSION_FACTOR;
        if this.ok_to_expand {
            if factor > Self::MAX_EXPANSION_FACTOR {
                // Avoid integer overflow of the current expansion factor.
                this.ok_to_expand = false;
                Compiler::set_current_expansion_factor(compiler, Self::MAX_EXPANSION_FACTOR + 1);
            } else {
                let new_factor = this.saved_expansion_factor.wrapping_mul(factor);
                this.ok_to_expand = new_factor <= Self::MAX_EXPANSION_FACTOR;
                Compiler::set_current_expansion_factor(compiler, new_factor);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Compiler::set_current_expansion_factor((*this).compiler, (*this).saved_expansion_factor);
    }

    #[inline]
    pub unsafe fn ok_to_expand(this: *mut Self) -> bool { (*this).ok_to_expand }
}

impl rt::Destroy for ExpansionLimiter {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpansionLimiter) { ExpansionLimiter::destroy(this) }
}

impl Quantifier {
    pub unsafe fn to_node(
        min: i32,
        max: i32,
        is_greedy: bool,
        body: *mut Tree,
        compiler: *mut Compiler,
        on_success: *mut Node,
        not_at_start: bool,
    ) -> *mut Node {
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
        let body_can_be_empty = ((**(body as *const *const TreeVtable)).min_match)(body) == 0;
        let mut body_start_reg = Compiler::NO_REGISTER;
        let zone = Compiler::zone(compiler);
        let capture_registers: Interval = ((**(body as *const *const TreeVtable)).capture_registers)(
            body,
            &mut StackLimiter::new(Node::RECURSION_BUDGET),
        );
        if !capture_registers.is_valid() {
            Compiler::set_regexp_too_big(compiler);
            return Zone::make_end_node(zone, EndNodeAction::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
        }
        // At the start of the next iteration of a quantifier the captures must be
        // cleared, so that /(?:x(.)?z){2}/ when applied to "xyzxz" captures ""
        // (rather than "y" from the first repeat). However, if the max number of
        // iterations is 1 then there is no 'next repeat' so we don't need to do this.
        let needs_capture_clearing = !capture_registers.is_empty() && max != 1;
        let want_unroll = Compiler::optimize(compiler) && (*V8_FLAGS.p()).regexp_unroll.to_bool();
        if body_can_be_empty {
            body_start_reg = Compiler::allocate_register(compiler);
        } else if want_unroll && !needs_capture_clearing {
            // Only unroll if there are no captures and the body can't be
            // empty.
            {
                rt::scoped!(
                    ExpansionLimiter,
                    limiter = ExpansionLimiter::new(compiler, min.wrapping_add(if max != min { 1 } else { 0 }))
                );
                if min > 0 && min <= MAX_UNROLLED_MIN_MATCHES && ExpansionLimiter::ok_to_expand(&raw mut limiter) {
                    let new_max: i32 = if max == Tree::INFINITY { max } else { max.wrapping_sub(min) };
                    // Recurse once to get the loop or optional matches after the fixed
                    // ones.
                    let mut answer = Self::to_node(0, new_max, is_greedy, body, compiler, on_success, true);
                    // Unroll the forced matches from 0 to min.  This can cause chains of
                    // TextNodes (which the parser does not generate).  These should be
                    // combined if it turns out they hinder good code generation.
                    for _ in 0..min {
                        answer = Tree::to_node(body, compiler, answer);
                    }
                    return answer;
                }
            }
            if max <= MAX_UNROLLED_MAX_MATCHES && min == 0 {
                rt::scoped!(ExpansionLimiter, limiter = ExpansionLimiter::new(compiler, max));
                if ExpansionLimiter::ok_to_expand(&raw mut limiter) {
                    // Unroll the optional matches up to max.
                    let mut answer = on_success;
                    for _ in 0..max {
                        let alternation =
                            Zone::make::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
                        if is_greedy {
                            ChoiceNode::add_alternative(
                                alternation,
                                GuardedAlternative::new(Tree::to_node(body, compiler, answer)),
                            );
                            ChoiceNode::add_alternative(alternation, GuardedAlternative::new(on_success));
                        } else {
                            ChoiceNode::add_alternative(alternation, GuardedAlternative::new(on_success));
                            ChoiceNode::add_alternative(
                                alternation,
                                GuardedAlternative::new(Tree::to_node(body, compiler, answer)),
                            );
                        }
                        answer = alternation as *mut Node;
                        if not_at_start && !Compiler::read_backward(compiler) {
                            ChoiceNode::set_not_at_start(alternation);
                        }
                    }
                    return answer;
                }
            }
        }
        let has_min = min > 0;
        let has_max = max < Tree::INFINITY;
        let needs_counter = has_min || has_max;
        let reg_ctr: i32 = if needs_counter { Compiler::allocate_register(compiler) } else { Compiler::NO_REGISTER };
        let center = Zone::make::<LoopChoiceNode>(
            zone,
            LoopChoiceNode::new(
                ((**(body as *const *const TreeVtable)).min_match)(body) == 0,
                Compiler::read_backward(compiler),
                Compiler::flags(compiler),
                zone,
            ),
        );
        if not_at_start && !Compiler::read_backward(compiler) {
            ChoiceNode::set_not_at_start(center as *mut ChoiceNode);
        }
        let mut loop_return = center as *mut Node;
        if needs_counter {
            loop_return = ActionNode::increment_register(reg_ctr, loop_return, Compiler::flags(compiler)) as *mut Node;
        }
        if body_can_be_empty {
            // If the body can be empty we need to check if it was and then
            // backtrack.
            loop_return =
                ActionNode::empty_match_check(body_start_reg, reg_ctr, min, loop_return, Compiler::flags(compiler))
                    as *mut Node;
        }
        let mut body_node = Tree::to_node(body, compiler, loop_return);
        if ((**(body_node as *const *const NodeVtable)).is_backtrack)(body_node) {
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
            body_node = ActionNode::restore_position(body_start_reg, body_node, Compiler::flags(compiler)) as *mut Node;
        }
        if needs_capture_clearing {
            // Before entering the body of this loop we need to clear captures.
            body_node =
                ActionNode::clear_captures(capture_registers, body_node, Compiler::flags(compiler)) as *mut Node;
        }
        let mut body_alt = GuardedAlternative::new(body_node);
        if has_max {
            let body_guard = Zone::make::<Guard>(zone, Guard::new(reg_ctr, GuardRelation::LT, max));
            GuardedAlternative::add_guard(&raw mut body_alt, body_guard, zone);
        }
        let mut rest_alt = GuardedAlternative::new(on_success);
        if has_min {
            let rest_guard =
                Zone::make::<Guard>(Compiler::zone(compiler), Guard::new(reg_ctr, GuardRelation::GEQ, min));
            GuardedAlternative::add_guard(&raw mut rest_alt, rest_guard, zone);
        }
        if is_greedy {
            LoopChoiceNode::add_loop_alternative(center, body_alt);
            LoopChoiceNode::add_continue_alternative(center, rest_alt);
        } else {
            LoopChoiceNode::add_continue_alternative(center, rest_alt);
            LoopChoiceNode::add_loop_alternative(center, body_alt);
        }
        let mut result = center as *mut Node;
        if min > 0 && ((**(body as *const *const TreeVtable)).min_match)(body) > 0 && !Compiler::read_backward(compiler)
        {
            let eats = saturated_cast::<
                i32,
                u8,
                { SATURATE_FAST_OP_IS_SUPPORTED_2 },
                SaturateFastOp<u8, i32>,
                DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
            >(
                min.min(256).wrapping_mul(((**(body as *const *const TreeVtable)).min_match)(body).min(256))
            );
            result = ActionNode::eats_at_least(eats as i32, result, Compiler::flags(compiler)) as *mut Node;
        }
        if needs_counter {
            result = ActionNode::set_register_for_loop(reg_ctr, 0, result, Compiler::flags(compiler)) as *mut Node;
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
//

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

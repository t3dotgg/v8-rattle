// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-compiler-tonode.cc

use crate::imports::{
    add_i32, getRangeCount, getRangeEnd, getRangeStart, icu_78_ctor_UnicodeSet_ref_8a0f8, icu_78_ctor_cbc22, removeAll,
};
use crate::lib::__utility::swap::__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::saturated_cast_u8_SaturationDefaultLimits_i32;
use crate::src::base::small_vector::SmallVector_CharacterRange_8;
use crate::src::base::vector::ArrayVector_const_u16_2;
use crate::src::copies::base::flags::{Flags, base_Flags_Flag_u32_2f761};
use crate::src::copies::lib::__optional::optional::optional_StandardCharacterSet;
use crate::src::copies::lib::__utility::pair::pair_const_u32_acfb;
use crate::src::copies::lib::__utility::swap::swap_ZoneList_CharacterRange;
use crate::src::copies::lib::map::{
    __map_iterator_3db5, map_Vector_const_u32_40d0, op_eq___map_iterator_3db5_ref, op_ne___map_iterator_3db5_ref,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_36d3, op_eq___hash_map_iterator_36d3_ref, unordered_map_u32_5c9f,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::string::String_;
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, Assertion_Type, Atom, BackReference, Capture, CharacterRange, CharacterSet, ClassRanges,
    ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround, Lookaround_Builder,
    Quantifier, StackLimiter, StandardCharacterSet, Text, TextElement, Tree, Tree_vtable, assertion_type,
    class_set_expression_operation_type, op_ne, standard_character_set,
};
use crate::src::regexp::regexp_compiler::{
    Compiler, NeedsUnicodeCaseEquivalents, RangeContainsLatin1Equivalents, UnicodeRangeSplitter, kDigitRangeCount,
    kDigitRanges, kLineTerminatorRangeCount, kLineTerminatorRanges, kSpaceRangeCount, kSpaceRanges, kWordRangeCount,
    kWordRanges,
};
use crate::src::regexp::regexp_flags::{IsEitherUnicode, IsIgnoreCase};
use crate::src::regexp::regexp_macro_assembler::{
    kLeadSurrogateEnd, kLeadSurrogateStart, kNonBmpEnd, kNonBmpStart, kTrailSurrogateEnd, kTrailSurrogateStart,
};
use crate::src::regexp::regexp_nodes::{
    ActionNode, AssertionNode, ChoiceNode, EndNode, Guard, GuardedAlternative, LoopChoiceNode, Node, Node_vtable,
    TextNode,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFolding_Mode, case_folding_mode};
use crate::src::strings::unicode::Utf16;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{CharacterClassStrings, ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr};
use crate::src::zone::zone_list::{
    ZoneList_Capture_ptr, ZoneList_CharacterRange, ZoneList_GuardedAlternative, ZoneList_TextElement, ZoneList_Tree_ptr,
};

pub const kMaxCodePoint: u32 = 0x10ffff;

pub const kMaxUtf16CodeUnit: i32 = 0xffff;

pub const kMaxUtf16CodeUnitU: u32 = 0xffff;

impl Tree {
    pub unsafe fn ToNode(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        // We try to remove entire subbranches of the node structure that can't
        // succeed by returning backtrack nodes instead of nodes that first match
        // something and then inevitably backtrack.
        if ((**(on_success as *const *const Node_vtable)).IsBacktrack)(on_success) {
            return on_success;
        }
        Compiler::ToNodeMaybeCheckForStackOverflow(compiler);
        if Compiler::IsRegExpTooBig(compiler) {
            // We can always return this even though it may not be the expected
            // subclass because all call sites already have to check for this case.
            let mut zone = Compiler::zone(compiler);
            return Zone::New_EndNode_Action_40f4(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
        }
        ((**(this as *const *const Tree_vtable)).ToNodeImpl)(this, compiler, on_success)
    }
}

impl Atom {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, mut on_success: *mut Node) -> *mut Node {
        let mut zone = Compiler::zone(compiler);
        let mut elms = Zone::New_de5e(zone, &mut 1, &raw mut zone);
        ZoneList_TextElement::Add(elms, &TextElement::FromAtom(this), zone);
        let result = Zone::New_TextNode_67ac(
            zone,
            &raw mut elms,
            &mut Compiler::read_backward(compiler),
            &raw mut on_success,
            &mut Compiler::flags(compiler),
        );
        if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
            let backtrack = Zone::New_EndNode_Action_40f4(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

impl Text {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, mut on_success: *mut Node) -> *mut Node {
        let mut zone = Compiler::zone(compiler);
        let result = Zone::New_TextNode_8470(
            zone,
            &mut Self::elements(this),
            &mut Compiler::read_backward(compiler),
            &raw mut on_success,
            &mut Compiler::flags(compiler),
        );
        if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
            let backtrack = Zone::New_EndNode_Action_40f4(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

pub unsafe fn CompareInverseRanges(
    ranges: *mut ZoneList_CharacterRange,
    special_class: *const i32,
    mut length: i32,
) -> bool {
    length = length.wrapping_sub(1);
    if ZoneList_CharacterRange::length(ranges) != (length >> 1).wrapping_add(1) {
        return false;
    }
    let mut range = *ZoneList_CharacterRange::at(ranges, 0);
    if range.from() != 0 {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        if *special_class.offset(i as isize) as u32 != range.to().wrapping_add(1) {
            return false;
        }
        range = *ZoneList_CharacterRange::at(ranges, (i >> 1).wrapping_add(1));
        if *special_class.offset(i.wrapping_add(1) as isize) as u32 != range.from() {
            return false;
        }
        i = i.wrapping_add(2);
    }
    range.to() == kMaxCodePoint
}

pub unsafe fn CompareRanges(ranges: *mut ZoneList_CharacterRange, special_class: *const i32, mut length: i32) -> bool {
    length = length.wrapping_sub(1);
    if ZoneList_CharacterRange::length(ranges).wrapping_mul(2) != length {
        return false;
    }
    let mut i: i32 = 0;
    while i < length {
        let range = *ZoneList_CharacterRange::at(ranges, i >> 1);
        if range.from() != *special_class.offset(i as isize) as u32
            || range.to() != (*special_class.offset(i.wrapping_add(1) as isize)).wrapping_sub(1) as u32
        {
            return false;
        }
        i = i.wrapping_add(2);
    }
    true
}

impl ClassRanges {
    pub unsafe fn is_standard(this: *mut Self, zone: *mut Zone) -> bool {
        // TODO(lrn): Remove need for this function, by not throwing away information
        // along the way.
        if Self::is_negated(this) {
            return false;
        }
        if (*this).set_.is_standard() {
            return true;
        }
        if CompareRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kSpaceRanges.p() as *const i32,
            kSpaceRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kWhitespace);
            return true;
        }
        if CompareInverseRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kSpaceRanges.p() as *const i32,
            kSpaceRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kNotWhitespace);
            return true;
        }
        if CompareInverseRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kLineTerminatorRanges.p() as *const i32,
            kLineTerminatorRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kNotLineTerminator);
            return true;
        }
        if CompareRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kLineTerminatorRanges.p() as *const i32,
            kLineTerminatorRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kLineTerminator);
            return true;
        }
        if CompareRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kWordRanges.p() as *const i32,
            kWordRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kWord);
            return true;
        }
        if CompareInverseRanges(
            CharacterSet::ranges(&raw mut (*this).set_, zone),
            kWordRanges.p() as *const i32,
            kWordRangeCount,
        ) {
            CharacterSet::set_standard_set_type(&raw mut (*this).set_, standard_character_set::kNotWord);
            return true;
        }
        false
    }
}

impl UnicodeRangeSplitter {
    pub unsafe fn ctor(this: *mut Self, base: *mut ZoneList_CharacterRange) {
        SmallVector_CharacterRange_8::ctor(&raw mut (*this).bmp_);
        SmallVector_CharacterRange_8::ctor(&raw mut (*this).lead_surrogates_);
        SmallVector_CharacterRange_8::ctor(&raw mut (*this).trail_surrogates_);
        SmallVector_CharacterRange_8::ctor(&raw mut (*this).non_bmp_);
        let mut i: i32 = 0;
        while i < ZoneList_CharacterRange::length(base) {
            Self::AddRange(this, *ZoneList_CharacterRange::at(base, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn AddRange(this: *mut Self, range: CharacterRange) {
        // Ends are all inclusive.
        let kTargets: [*mut SmallVector_CharacterRange_8; 5] = [
            &raw mut (*this).bmp_,
            &raw mut (*this).lead_surrogates_,
            &raw mut (*this).trail_surrogates_,
            &raw mut (*this).bmp_,
            &raw mut (*this).non_bmp_,
        ];
        for i in 0..UnicodeRangeSplitter_AddRange_kCount {
            if *(UnicodeRangeSplitter_AddRange_kStarts.p() as *const u32).offset(i as isize) > range.to() {
                break;
            }
            let from: u32 =
                (*(UnicodeRangeSplitter_AddRange_kStarts.p() as *const u32).offset(i as isize)).max(range.from());
            let to: u32 = (*(UnicodeRangeSplitter_AddRange_kEnds.p() as *const u32).offset(i as isize)).min(range.to());
            if from > to {
                continue;
            }
            SmallVector_CharacterRange_8::emplace_back_CharacterRange(
                *(&raw const kTargets as *const *mut SmallVector_CharacterRange_8).offset(i as isize),
                &mut CharacterRange::Range(from, to),
            );
        }
    }
}

pub const UnicodeRangeSplitter_AddRange_kBmp1Start: u32 = 0;

pub const UnicodeRangeSplitter_AddRange_kBmp1End: u32 = kLeadSurrogateStart - 1;

pub const UnicodeRangeSplitter_AddRange_kBmp2Start: u32 = kTrailSurrogateEnd + 1;

pub const UnicodeRangeSplitter_AddRange_kBmp2End: u32 = kNonBmpStart - 1;

pub static UnicodeRangeSplitter_AddRange_kStarts: rt::Const<[u32; 5]> = rt::Const::new([
    UnicodeRangeSplitter_AddRange_kBmp1Start,
    kLeadSurrogateStart,
    kTrailSurrogateStart,
    UnicodeRangeSplitter_AddRange_kBmp2Start,
    kNonBmpStart,
]);

pub static UnicodeRangeSplitter_AddRange_kEnds: rt::Const<[u32; 5]> = rt::Const::new([
    UnicodeRangeSplitter_AddRange_kBmp1End,
    kLeadSurrogateEnd,
    kTrailSurrogateEnd,
    UnicodeRangeSplitter_AddRange_kBmp2End,
    kNonBmpEnd,
]);

pub const UnicodeRangeSplitter_AddRange_kCount: i32 = size_of::<[i8; 5]>() as i32;

// Translates between new and old V8-isms (SmallVector, ZoneList).
pub unsafe fn ToCanonicalZoneList(
    v: *const SmallVector_CharacterRange_8,
    mut zone: *mut Zone,
) -> *mut ZoneList_CharacterRange {
    if SmallVector_CharacterRange_8::empty(v) {
        return std::ptr::null_mut::<ZoneList_CharacterRange>();
    }
    let result = Zone::New_706b(zone, &mut (SmallVector_CharacterRange_8::size(v) as i32), &raw mut zone);
    let mut i: usize = 0;
    while i < SmallVector_CharacterRange_8::size(v) {
        ZoneList_CharacterRange::Add(result, SmallVector_CharacterRange_8::at(v, i), zone);
        i = i.wrapping_add(1);
    }
    CharacterRange::Canonicalize(result);
    result
}

pub unsafe fn AddBmpCharacters(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let bmp = ToCanonicalZoneList(UnicodeRangeSplitter::bmp(splitter), Compiler::zone(compiler));
    if bmp.is_null() {
        return;
    }
    let node = TextNode::CreateForCharacterRanges(
        Compiler::zone(compiler),
        bmp,
        Compiler::read_backward(compiler),
        on_success,
        Compiler::flags(compiler),
    ) as *mut Node;
    ChoiceNode::AddAlternative(result, GuardedAlternative::new(node));
}

#[inline]
pub unsafe fn ToUC16Range(from: u16, to: u16) -> u32 { ((from as u32) << 16) | to as u32 }

#[inline]
pub unsafe fn ExtractFrom(r: u32) -> u16 { (r >> 16) as u16 }

#[inline]
pub unsafe fn ExtractTo(r: u32) -> u16 { r as u16 }

pub unsafe fn AddNonBmpSurrogatePairs(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let zone = Compiler::zone(compiler);
    let non_bmp = ToCanonicalZoneList(UnicodeRangeSplitter::non_bmp(splitter), zone);
    if non_bmp.is_null() {
        return;
    }
    let mut grouped_by_leading = rt::room!(ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr);
    ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr::ctor(&raw mut grouped_by_leading, zone, 0);
    let _grouped_by_leading = rt::guard(&raw mut grouped_by_leading);
    let mut leading_with_full_trailing_range = Zone::New_4a02(zone, &mut 1, &raw const zone);
    let AddRange = AddNonBmpSurrogatePairs_Lambda {
        grouped_by_leading: &raw mut grouped_by_leading,
        leading_with_full_trailing_range: &raw mut leading_with_full_trailing_range,
        zone: &raw const zone,
    };
    // First, create the grouped ranges.
    CharacterRange::Canonicalize(non_bmp);
    let mut i: i32 = 0;
    while i < ZoneList_CharacterRange::length(non_bmp) {
        'next: {
            // Match surrogate pair.
            // E.g. [\u10005-\u11005] becomes
            //      \ud800[\udc05-\udfff]|
            //      [\ud801-\ud803][\udc00-\udfff]|
            //      \ud804[\udc00-\udc05]
            let from: u32 = (*ZoneList_CharacterRange::at(non_bmp, i)).from();
            let to: u32 = (*ZoneList_CharacterRange::at(non_bmp, i)).to();
            let mut from_l = Utf16::LeadSurrogate(from);
            let from_t = Utf16::TrailSurrogate(from);
            let mut to_l = Utf16::LeadSurrogate(to);
            let to_t = Utf16::TrailSurrogate(to);
            if from_l == to_l {
                // The lead surrogate is the same.
                AddNonBmpSurrogatePairs_Lambda::call(&raw const AddRange, from_l, to_l, from_t, to_t);
                break 'next;
            }
            if from_t as u32 != kTrailSurrogateStart {
                // Add [from_l][from_t-\udfff].
                AddNonBmpSurrogatePairs_Lambda::call(
                    &raw const AddRange,
                    from_l,
                    from_l,
                    from_t,
                    kTrailSurrogateEnd as u16,
                );
                from_l = from_l.wrapping_add(1);
            }
            if to_t as u32 != kTrailSurrogateEnd {
                // Add [to_l][\udc00-to_t].
                AddNonBmpSurrogatePairs_Lambda::call(
                    &raw const AddRange,
                    to_l,
                    to_l,
                    kTrailSurrogateStart as u16,
                    to_t,
                );
                to_l = to_l.wrapping_sub(1);
            }
            if from_l <= to_l {
                // Add [from_l-to_l][\udc00-\udfff].
                AddNonBmpSurrogatePairs_Lambda::call(
                    &raw const AddRange,
                    from_l,
                    to_l,
                    kTrailSurrogateStart as u16,
                    kTrailSurrogateEnd as u16,
                );
            }
        }
        i = i.wrapping_add(1);
    }
    // Create the actual TextNode now that ranges are fully grouped.
    if !ZoneList_CharacterRange::is_empty(leading_with_full_trailing_range) {
        CharacterRange::Canonicalize(leading_with_full_trailing_range);
        let node = TextNode::CreateForSurrogatePair_ZoneList_CharacterRange_ptr(
            zone,
            leading_with_full_trailing_range,
            CharacterRange::Range(kTrailSurrogateStart, kTrailSurrogateEnd),
            Compiler::read_backward(compiler),
            on_success,
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::AddAlternative(result, GuardedAlternative::new(node));
    }
    let mut begin_1 = unordered_map_u32_5c9f::begin(&raw mut grouped_by_leading.base);
    let end_1 = unordered_map_u32_5c9f::end(&raw mut grouped_by_leading.base);
    while !op_eq___hash_map_iterator_36d3_ref(begin_1, end_1) {
        let it: *const pair_const_u32_acfb = begin_1.op_deref();
        let leading_range = CharacterRange::Range(ExtractFrom((*it).first) as u32, ExtractTo((*it).first) as u32);
        let trailing_ranges = (*it).second;
        CharacterRange::Canonicalize(trailing_ranges);
        let node = TextNode::CreateForSurrogatePair(
            zone,
            leading_range,
            trailing_ranges,
            Compiler::read_backward(compiler),
            on_success,
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::AddAlternative(result, GuardedAlternative::new(node));
        __hash_map_iterator_36d3::op_inc(&raw mut begin_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNonBmpSurrogatePairs_Lambda {
    pub grouped_by_leading: *mut ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr,
    pub leading_with_full_trailing_range: *mut *mut ZoneList_CharacterRange,
    pub zone: *const *mut Zone,
}

impl AddNonBmpSurrogatePairs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, from_l: u16, to_l: u16, from_t: u16, to_t: u16) {
        let leading_range = ToUC16Range(from_l, to_l);
        if unordered_map_u32_5c9f::count(
            (*this).grouped_by_leading as *const unordered_map_u32_5c9f,
            &raw const leading_range,
        ) == 0
        {
            if from_t as u32 == kTrailSurrogateStart && to_t as u32 == kTrailSurrogateEnd {
                ZoneList_CharacterRange::Add(
                    *(*this).leading_with_full_trailing_range,
                    &CharacterRange::Range(from_l as u32, to_l as u32),
                    *(*this).zone,
                );
                return;
            }
            *unordered_map_u32_5c9f::op_index(
                (*this).grouped_by_leading as *mut unordered_map_u32_5c9f,
                &raw const leading_range,
            ) = Zone::New_4a02(*(*this).zone, &mut 2, (*this).zone);
        }
        ZoneList_CharacterRange::Add(
            *unordered_map_u32_5c9f::op_index(
                (*this).grouped_by_leading as *mut unordered_map_u32_5c9f,
                &raw const leading_range,
            ),
            &CharacterRange::Range(from_t as u32, to_t as u32),
            *(*this).zone,
        );
    }
}

pub unsafe fn NegativeLookaroundAgainstReadDirectionAndMatch(
    compiler: *mut Compiler,
    lookbehind: *mut ZoneList_CharacterRange,
    match_: *mut ZoneList_CharacterRange,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let match_node =
        TextNode::CreateForCharacterRanges(zone, match_, read_backward, on_success, Compiler::flags(compiler))
            as *mut Node;
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    let mut lookaround = rt::room!(Lookaround_Builder);
    Lookaround_Builder::ctor(&raw mut lookaround, false, match_node, compiler, stack_register, position_register, 0, 0);
    let negative_match = TextNode::CreateForCharacterRanges(
        zone,
        lookbehind,
        !read_backward,
        Lookaround_Builder::on_match_success(&raw const lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    Lookaround_Builder::ForMatch(&raw mut lookaround, compiler, negative_match)
}

pub unsafe fn MatchAndNegativeLookaroundInReadDirection(
    compiler: *mut Compiler,
    match_: *mut ZoneList_CharacterRange,
    lookahead: *mut ZoneList_CharacterRange,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    let mut lookaround = rt::room!(Lookaround_Builder);
    Lookaround_Builder::ctor(&raw mut lookaround, false, on_success, compiler, stack_register, position_register, 0, 0);
    let negative_match = TextNode::CreateForCharacterRanges(
        zone,
        lookahead,
        read_backward,
        Lookaround_Builder::on_match_success(&raw const lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    let node = TextNode::CreateForCharacterRanges(
        zone,
        match_,
        read_backward,
        Lookaround_Builder::ForMatch(&raw mut lookaround, compiler, negative_match),
        Compiler::flags(compiler),
    ) as *mut Node;
    node
}

pub unsafe fn AddLoneLeadSurrogates(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let lead_surrogates =
        ToCanonicalZoneList(UnicodeRangeSplitter::lead_surrogates(splitter), Compiler::zone(compiler));
    if lead_surrogates.is_null() {
        return;
    }
    let zone = Compiler::zone(compiler);
    // E.g. \ud801 becomes \ud801(?![\udc00-\udfff]).
    let trail_surrogates = CharacterRange::List(zone, CharacterRange::Range(kTrailSurrogateStart, kTrailSurrogateEnd));
    let mut match_ = std::ptr::null_mut::<Node>();
    if Compiler::read_backward(compiler) {
        // Reading backward. Assert that reading forward, there is no trail
        // surrogate, and then backward match the lead surrogate.
        match_ = NegativeLookaroundAgainstReadDirectionAndMatch(
            compiler,
            trail_surrogates,
            lead_surrogates,
            on_success,
            true,
        );
    } else {
        // Reading forward. Forward match the lead surrogate and assert that
        // no trail surrogate follows.
        match_ =
            MatchAndNegativeLookaroundInReadDirection(compiler, lead_surrogates, trail_surrogates, on_success, false);
    }
    ChoiceNode::AddAlternative(result, GuardedAlternative::new(match_));
}

pub unsafe fn AddLoneTrailSurrogates(
    compiler: *mut Compiler,
    result: *mut ChoiceNode,
    on_success: *mut Node,
    splitter: *mut UnicodeRangeSplitter,
) {
    let trail_surrogates =
        ToCanonicalZoneList(UnicodeRangeSplitter::trail_surrogates(splitter), Compiler::zone(compiler));
    if trail_surrogates.is_null() {
        return;
    }
    let zone = Compiler::zone(compiler);
    // E.g. \udc01 becomes (?<![\ud800-\udbff])\udc01
    let lead_surrogates = CharacterRange::List(zone, CharacterRange::Range(kLeadSurrogateStart, kLeadSurrogateEnd));
    let mut match_ = std::ptr::null_mut::<Node>();
    if Compiler::read_backward(compiler) {
        // Reading backward. Backward match the trail surrogate and assert that no
        // lead surrogate precedes it.
        match_ =
            MatchAndNegativeLookaroundInReadDirection(compiler, trail_surrogates, lead_surrogates, on_success, true);
    } else {
        // Reading forward. Assert that reading backward, there is no lead
        // surrogate, and then forward match the trail surrogate.
        match_ = NegativeLookaroundAgainstReadDirectionAndMatch(
            compiler,
            lead_surrogates,
            trail_surrogates,
            on_success,
            false,
        );
    }
    ChoiceNode::AddAlternative(result, GuardedAlternative::new(match_));
}

pub unsafe fn UnanchoredAdvance(compiler: *mut Compiler, mut on_success: *mut Node) -> *mut Node {
    let node =
        Zone::New_f388(Compiler::zone(compiler), &raw mut on_success, &mut Compiler::flags(compiler)) as *mut Node;
    node
}

impl CharacterRange {
    // static
    // Only for /ui and /vi, not for /i regexps.
    pub unsafe fn AddUnicodeCaseEquivalents(ranges: *mut ZoneList_CharacterRange, zone: *mut Zone) {
        // Micro-optimization to avoid passing large ranges to UnicodeSet::closeOver.
        // See also https://crbug.com/v8/6727.
        // TODO(jgruber): This only covers the special case of the {0,0x10FFFF} range,
        // which we use frequently internally. But large ranges can also easily be
        // created by the user. We might want to have a more general caching mechanism
        // for such ranges.
        if ZoneList_CharacterRange::length(ranges) == 1
            && (*ZoneList_CharacterRange::at(ranges, 0)).IsEverything(kNonBmpEnd)
        {
            return;
        }
        // Use ICU to compute the case fold closure over the ranges.
        rt::large!(set, UnicodeSet);
        icu_78_ctor_cbc22(set);
        let _set = rt::guard(set);
        let mut i: i32 = 0;
        while i < ZoneList_CharacterRange::length(ranges) {
            add_i32(
                set,
                (*ZoneList_CharacterRange::at(ranges, i)).from() as i32,
                (*ZoneList_CharacterRange::at(ranges, i)).to() as i32,
            );
            i = i.wrapping_add(1);
        }
        // Clear the ranges list without freeing the backing store.
        ZoneList_CharacterRange::Rewind(ranges, 0);
        CaseFolding::CloseOver(set, case_folding_mode::kUnicode);
        let mut i: i32 = 0;
        while i < getRangeCount(set) {
            ZoneList_CharacterRange::Add(
                ranges,
                &Self::Range(getRangeStart(set, i) as u32, getRangeEnd(set, i) as u32),
                zone,
            );
            i = i.wrapping_add(1);
        }
        // No errors and everything we collected have been ranges.
        Self::Canonicalize(ranges);
    }
}

impl ClassRanges {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, mut on_success: *mut Node) -> *mut Node {
        CharacterSet::Canonicalize(&raw mut (*this).set_);
        let zone = Compiler::zone(compiler);
        let mut ranges = Self::ranges(this, zone);
        let needs_case_folding: bool =
            NeedsUnicodeCaseEquivalents(Compiler::flags(compiler)) && !Self::no_case_folding_needed(this);
        if needs_case_folding {
            CharacterRange::AddUnicodeCaseEquivalents(ranges, zone);
        }
        if !IsEitherUnicode(Compiler::flags(compiler))
            || Compiler::one_byte(compiler)
            || Self::contains_split_surrogate(this)
        {
            let result = Zone::New_TextNode_c7ee(
                zone,
                &mut { this },
                &mut Compiler::read_backward(compiler),
                &raw mut on_success,
                &mut Compiler::flags(compiler),
            );
            if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
                let backtrack = Zone::New_EndNode_Action_48a2(
                    zone,
                    &mut EndNode::BACKTRACK,
                    &mut Compiler::flags(compiler),
                    &raw const zone,
                ) as *mut Node;
                return backtrack;
            }
            return result as *mut Node;
        }
        if Self::is_negated(this) {
            let negated = Zone::New_4a02(zone, &mut 2, &raw const zone);
            CharacterRange::Negate(ranges, negated, zone);
            ranges = negated;
        }
        if ZoneList_CharacterRange::length(ranges) == 0 {
            let backtrack = Zone::New_EndNode_Action_48a2(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw const zone,
            ) as *mut Node;
            return backtrack;
        }
        if (*this).set_.is_standard() && Self::standard_type(this) == standard_character_set::kEverything {
            return UnanchoredAdvance(compiler, on_success);
        }
        // Split ranges in order to handle surrogates correctly:
        // - Surrogate pairs: translate the 32-bit code point into two uc16 code
        //   units (irregexp operates only on code units).
        // - Lone surrogates: these require lookarounds to ensure we don't match in
        //   the middle of a surrogate pair.
        let result = Zone::New_ChoiceNode_i32_c8b5(zone, &mut 2, &mut Compiler::flags(compiler), &raw const zone);
        rt::large!(splitter, UnicodeRangeSplitter);
        UnicodeRangeSplitter::ctor(splitter, ranges);
        let _splitter = rt::guard(splitter);
        AddBmpCharacters(compiler, result, on_success, splitter);
        AddNonBmpSurrogatePairs(compiler, result, on_success, splitter);
        AddLoneLeadSurrogates(compiler, result, on_success, splitter);
        AddLoneTrailSurrogates(compiler, result, on_success, splitter);
        if ZoneList_CharacterRange::length(ranges) > ClassRanges_ToNodeImpl_kMaxRangesToInline {
            Node::SetDoNotInline(result as *mut Node);
        }
        if ZoneList_GuardedAlternative::length(ChoiceNode::alternatives(result)) == 1 {
            return (*ZoneList_GuardedAlternative::at(ChoiceNode::alternatives(result), 0)).node();
        }
        result as *mut Node
    }
}

pub const ClassRanges_ToNodeImpl_kMaxRangesToInline: i32 = 32;

impl ClassSetOperand {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut zone = Compiler::zone(compiler);
        let size: i32 = (if Self::has_strings(this) {
            map_Vector_const_u32_40d0::size(Self::strings(this) as *const map_Vector_const_u32_40d0) as i32
        } else {
            0i32
        })
        .wrapping_add(if ZoneList_CharacterRange::is_empty(Self::ranges(this)) { 0 } else { 1 });
        if size == 0 {
            // If neither ranges nor strings are present, the operand is equal to an
            // empty range (matching nothing).
            let backtrack = Zone::New_EndNode_Action_40f4(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
            return backtrack;
        }
        let mut alternatives = Zone::New_af83(zone, &raw const size, &raw mut zone);
        // Strings are sorted by length first (larger strings before shorter ones).
        // See the comment on CharacterClassStrings.
        // Empty strings (if present) are added after character ranges.
        let mut empty_string: *mut Tree = std::ptr::null_mut::<Tree>();
        if Self::has_strings(this) {
            let range_1: *mut CharacterClassStrings = Self::strings(this);
            let mut begin_1 = map_Vector_const_u32_40d0::begin(range_1 as *mut map_Vector_const_u32_40d0);
            let end_1 = map_Vector_const_u32_40d0::end(range_1 as *mut map_Vector_const_u32_40d0);
            while op_ne___map_iterator_3db5_ref(begin_1, end_1) {
                let string = *__map_iterator_3db5::op_deref(&raw const begin_1);
                if ((**(string.second as *const *const Tree_vtable)).IsEmpty)(string.second) {
                    empty_string = string.second;
                } else {
                    ZoneList_Tree_ptr::Add(alternatives, string.second, zone);
                }
                __map_iterator_3db5::op_inc(&raw mut begin_1);
            }
        }
        if !ZoneList_CharacterRange::is_empty(Self::ranges(this)) {
            // In unicode sets mode case folding has to be done at precise locations
            // (e.g. before building complements).
            // It is therefore the parsers responsibility to case fold (sub-) ranges
            // before creating ClassSetOperands.
            ZoneList_Tree_ptr::Add(
                alternatives,
                Zone::New_ClassRanges_63b3(
                    zone,
                    &raw mut zone,
                    &mut Self::ranges(this),
                    &mut ClassRanges::NO_CASE_FOLDING_NEEDED,
                ) as *mut Tree,
                zone,
            );
        }
        if !empty_string.is_null() {
            ZoneList_Tree_ptr::Add(alternatives, empty_string, zone);
        }
        let mut tree: *mut Tree = std::ptr::null_mut::<Tree>();
        if size == 1 {
            tree = *ZoneList_Tree_ptr::first(alternatives);
        } else {
            tree = Zone::New_Disjunction_1932(zone, &raw mut alternatives) as *mut Tree;
        }
        let node = Tree::ToNode(tree, compiler, on_success);
        node
    }
}

impl ClassSetExpression {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut zone = Compiler::zone(compiler);
        let temp_ranges = Zone::New_706b(zone, &mut 4, &raw mut zone);
        let root = Self::ComputeExpression(this as *mut Tree, temp_ranges, zone);
        let node = Tree::ToNode(root as *mut Tree, compiler, on_success);
        node
    }
}

impl ClassSetOperand {
    pub unsafe fn Union(this: *mut Self, other: *mut Self, mut zone: *mut Zone) {
        ZoneList_CharacterRange::AddAll_ZoneList_CharacterRange_ref(Self::ranges(this), Self::ranges(other), zone);
        if Self::has_strings(other) {
            if (*this).strings_.is_null() {
                (*this).strings_ = Zone::New_a5e2(zone, &raw mut zone);
            }
            map_Vector_const_u32_40d0::insert_f076(
                Self::strings(this) as *mut map_Vector_const_u32_40d0,
                map_Vector_const_u32_40d0::begin(Self::strings(other) as *mut map_Vector_const_u32_40d0),
                map_Vector_const_u32_40d0::end(Self::strings(other) as *mut map_Vector_const_u32_40d0),
            );
        }
    }

    pub unsafe fn Intersect(
        this: *mut Self,
        other: *mut Self,
        temp_ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) {
        CharacterRange::Intersect(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ZoneList_CharacterRange(Self::ranges(this), temp_ranges);
        ZoneList_CharacterRange::Rewind(temp_ranges, 0);
        if Self::has_strings(this) {
            if !Self::has_strings(other) {
                map_Vector_const_u32_40d0::clear(Self::strings(this) as *mut map_Vector_const_u32_40d0);
            } else {
                let mut iter = map_Vector_const_u32_40d0::begin(Self::strings(this) as *mut map_Vector_const_u32_40d0);
                while op_ne___map_iterator_3db5_ref(
                    iter,
                    map_Vector_const_u32_40d0::end(Self::strings(this) as *mut map_Vector_const_u32_40d0),
                ) {
                    if op_eq___map_iterator_3db5_ref(
                        map_Vector_const_u32_40d0::find(
                            Self::strings(other) as *mut map_Vector_const_u32_40d0,
                            &raw const (*__map_iterator_3db5::op_arrow(&raw const iter)).first,
                        ),
                        map_Vector_const_u32_40d0::end(Self::strings(other) as *mut map_Vector_const_u32_40d0),
                    ) {
                        iter = map_Vector_const_u32_40d0::erase(
                            Self::strings(this) as *mut map_Vector_const_u32_40d0,
                            iter,
                        );
                    } else {
                        __map_iterator_3db5::op_post_inc(&raw mut iter, 0);
                    }
                }
            }
        }
    }

    pub unsafe fn Subtract(
        this: *mut Self,
        other: *mut Self,
        temp_ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) {
        CharacterRange::Subtract(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ZoneList_CharacterRange(Self::ranges(this), temp_ranges);
        ZoneList_CharacterRange::Rewind(temp_ranges, 0);
        if Self::has_strings(this) && Self::has_strings(other) {
            let mut iter = map_Vector_const_u32_40d0::begin(Self::strings(this) as *mut map_Vector_const_u32_40d0);
            while op_ne___map_iterator_3db5_ref(
                iter,
                map_Vector_const_u32_40d0::end(Self::strings(this) as *mut map_Vector_const_u32_40d0),
            ) {
                if op_ne___map_iterator_3db5_ref(
                    map_Vector_const_u32_40d0::find(
                        Self::strings(other) as *mut map_Vector_const_u32_40d0,
                        &raw const (*__map_iterator_3db5::op_arrow(&raw const iter)).first,
                    ),
                    map_Vector_const_u32_40d0::end(Self::strings(other) as *mut map_Vector_const_u32_40d0),
                ) {
                    iter =
                        map_Vector_const_u32_40d0::erase(Self::strings(this) as *mut map_Vector_const_u32_40d0, iter);
                } else {
                    __map_iterator_3db5::op_post_inc(&raw mut iter, 0);
                }
            }
        }
    }
}

impl ClassSetExpression {
    // static
    pub unsafe fn ComputeExpression(
        root: *mut Tree,
        temp_ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) -> *mut ClassSetOperand {
        if ((**(root as *const *const Tree_vtable)).IsClassSetOperand)(root) {
            return ((**(root as *const *const Tree_vtable)).AsClassSetOperand)(root);
        }
        let node: *mut Self = ((**(root as *const *const Tree_vtable)).AsClassSetExpression)(root);
        let result = Self::ComputeExpression(*ZoneList_Tree_ptr::at(Self::operands(node), 0), temp_ranges, zone);
        match Self::operation(node) {
            class_set_expression_operation_type::kUnion => {
                let mut i: i32 = 1;
                while i < ZoneList_Tree_ptr::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList_Tree_ptr::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Union(result, op, zone);
                    i = i.wrapping_add(1);
                }
                CharacterRange::Canonicalize(ClassSetOperand::ranges(result));
            }
            class_set_expression_operation_type::kIntersection => {
                let mut i: i32 = 1;
                while i < ZoneList_Tree_ptr::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList_Tree_ptr::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Intersect(result, op, temp_ranges, zone);
                    i = i.wrapping_add(1);
                }
            }
            class_set_expression_operation_type::kSubtraction => {
                let mut i: i32 = 1;
                while i < ZoneList_Tree_ptr::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList_Tree_ptr::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Subtract(result, op, temp_ranges, zone);
                    i = i.wrapping_add(1);
                }
            }
            _ => {}
        }
        if Self::is_negated(node) {
            CharacterRange::Negate(ClassSetOperand::ranges(result), temp_ranges, zone);
            swap_ZoneList_CharacterRange(ClassSetOperand::ranges(result), temp_ranges);
            ZoneList_CharacterRange::Rewind(temp_ranges, 0);
            (*node).is_negated_ = false;
        }
        // Store the result as single operand of the current node.
        ZoneList_Tree_ptr::Set(Self::operands(node), 0, result as *mut Tree);
        ZoneList_Tree_ptr::Rewind(Self::operands(node), 1);
        result
    }
}

pub unsafe fn StartsWithAtom(tree: *mut Tree) -> bool {
    if ((**(tree as *const *const Tree_vtable)).IsAtom)(tree) {
        return true;
    }
    ((**(tree as *const *const Tree_vtable)).IsText)(tree)
        && Text::StartsWithAtom(((**(tree as *const *const Tree_vtable)).AsText)(tree))
}

pub unsafe fn FirstAtom(tree: *mut Tree) -> *mut Atom {
    if ((**(tree as *const *const Tree_vtable)).IsAtom)(tree) {
        return ((**(tree as *const *const Tree_vtable)).AsAtom)(tree);
    }
    Text::FirstAtom(((**(tree as *const *const Tree_vtable)).AsText)(tree))
}

pub unsafe fn CompareFirstChar(a: *const *mut Tree, b: *const *mut Tree) -> i32 {
    let atom1 = FirstAtom(*a);
    let atom2 = FirstAtom(*b);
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

pub unsafe fn CaseFoldingMode(flags: Flags) -> CaseFolding_Mode {
    if IsEitherUnicode(flags) { case_folding_mode::kUnicode } else { case_folding_mode::kNonUnicode }
}

// Use the matcher's case equivalence (see
// TextNode::GetCaseIndependentLetters). Full case folding would, for example,
// conflate U+017F and 's' under /i.
pub unsafe fn CompareCaseInsensitive(mode: CaseFolding_Mode, a: u16, b: u16) -> i32 {
    if a == b {
        return 0;
    }
    CaseFolding::EquivalenceKey(a as i32, mode).wrapping_sub(CaseFolding::EquivalenceKey(b as i32, mode))
}

pub unsafe fn CompareFirstCharCaseInsensitive(mode: CaseFolding_Mode, a: *const *mut Tree, b: *const *mut Tree) -> i32 {
    let atom1 = FirstAtom(*a);
    let atom2 = FirstAtom(*b);
    CompareCaseInsensitive(mode, *Atom::data(atom1).at(0), *Atom::data(atom2).at(0))
}

pub unsafe fn Equals(ignore_case: bool, mode: CaseFolding_Mode, a: u16, b: u16) -> bool {
    if a == b {
        return true;
    }
    if ignore_case {
        return CompareCaseInsensitive(mode, a, b) == 0;
    }
    false
}

pub unsafe fn CharAtEquals(
    ignore_case: bool,
    mode: CaseFolding_Mode,
    index: i32,
    a: *const Atom,
    b: *const Atom,
) -> bool {
    Equals(ignore_case, mode, *Atom::data(a).at(index as usize), *Atom::data(b).at(index as usize))
}

impl Disjunction {
    // We can stable sort runs of atoms, since the order does not matter if they
    // start with different characters.
    // Returns true if any consecutive atoms were found.
    pub unsafe fn SortConsecutiveAtoms(this: *mut Self, compiler: *mut Compiler) -> bool {
        let alternatives = Self::alternatives(this);
        let length = ZoneList_Tree_ptr::length(alternatives);
        let mut found_consecutive_atoms: bool = false;
        let mut i: i32 = 0;
        while i < length {
            while i < length {
                let alternative = *ZoneList_Tree_ptr::at(alternatives, i);
                if StartsWithAtom(alternative) {
                    break;
                }
                i = i.wrapping_add(1);
            }
            // i is length or it is the index of an atom.
            if i == length {
                break;
            }
            let first_atom = i;
            i = i.wrapping_add(1);
            while i < length {
                let alternative = *ZoneList_Tree_ptr::at(alternatives, i);
                if !StartsWithAtom(alternative) {
                    break;
                }
                i = i.wrapping_add(1);
            }
            if IsIgnoreCase(Compiler::flags(compiler)) {
                let mode = CaseFoldingMode(Compiler::flags(compiler));
                let compare_closure = Disjunction_SortConsecutiveAtoms_Lambda { mode };
                ZoneList_Tree_ptr::StableSort_Lambda(
                    alternatives,
                    compare_closure,
                    first_atom as usize,
                    i.wrapping_sub(first_atom) as usize,
                );
            } else {
                ZoneList_Tree_ptr::StableSort_fn(
                    alternatives,
                    Some(CompareFirstChar),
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
pub struct Disjunction_SortConsecutiveAtoms_Lambda {
    pub mode: CaseFolding_Mode,
}

impl Disjunction_SortConsecutiveAtoms_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const *mut Tree, b: *const *mut Tree) -> i32 {
        CompareFirstCharCaseInsensitive((*this).mode, a, b)
    }
}

impl Disjunction {
    // Optimizes ab|ac|az to a(?:b|c|d).
    pub unsafe fn RationalizeConsecutiveAtoms(this: *mut Self, compiler: *mut Compiler) {
        let mut zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList_Tree_ptr::length(alternatives);
        let ignore_case = IsIgnoreCase(Compiler::flags(compiler));
        let mode = CaseFoldingMode(Compiler::flags(compiler));
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList_Tree_ptr::at(alternatives, i);
            if !StartsWithAtom(alternative) {
                let v_1 = write_posn;
                write_posn = v_1.wrapping_add(1);
                *ZoneList_Tree_ptr::at(alternatives, v_1) = *ZoneList_Tree_ptr::at(alternatives, i);
                i = i.wrapping_add(1);
                continue;
            }
            let atom = FirstAtom(alternative);
            let common_prefix = *Atom::data(atom).at(0);
            let first_with_prefix = i;
            let mut prefix_length = Atom::length(atom);
            i = i.wrapping_add(1);
            while i < length {
                alternative = *ZoneList_Tree_ptr::at(alternatives, i);
                if !StartsWithAtom(alternative) {
                    break;
                }
                let alt_atom = FirstAtom(alternative);
                let new_prefix = *Atom::data(alt_atom).at(0);
                if !Equals(ignore_case, mode, new_prefix, common_prefix) {
                    break;
                }
                prefix_length = prefix_length.min(Atom::length(alt_atom));
                i = i.wrapping_add(1);
            }
            if i > first_with_prefix.wrapping_add(2) {
                // Found worthwhile run of alternatives with common prefix of at least one
                // character.  The sorting function above did not sort on more than one
                // character for reasons of correctness, but there may still be a longer
                // common prefix if the terms were similar or presorted in the input.
                // Find out how long the common prefix is.
                let mut run_length: i32 = i.wrapping_sub(first_with_prefix);
                let alt_atom = FirstAtom(*ZoneList_Tree_ptr::at(alternatives, first_with_prefix));
                let this_2 = *ZoneList_Tree_ptr::at(alternatives, first_with_prefix);
                ((**(this_2 as *const *const Tree_vtable)).AsAtom)(this_2);
                let mut j: i32 = 1;
                while j < run_length && prefix_length > 1 {
                    let old_atom = FirstAtom(*ZoneList_Tree_ptr::at(alternatives, j.wrapping_add(first_with_prefix)));
                    let mut k: i32 = 1;
                    while k < prefix_length {
                        if !CharAtEquals(ignore_case, mode, k, alt_atom, old_atom) {
                            prefix_length = k;
                            break;
                        }
                        k = k.wrapping_add(1);
                    }
                    j = j.wrapping_add(1);
                }
                let prefix = Zone::New_Atom_Vector_const_u16(
                    zone,
                    &mut Atom::data(alt_atom).SubVector(0, prefix_length as usize),
                );
                let mut pair = Zone::New_31e4(zone, &mut 2, &raw mut zone);
                ZoneList_Tree_ptr::Add(pair, prefix as *mut Tree, zone);
                let mut suffixes = Zone::New_f6fd(zone, &raw mut run_length, &raw mut zone);
                let mut j: i32 = 0;
                while j < run_length {
                    let this_3 = *ZoneList_Tree_ptr::at(alternatives, j.wrapping_add(first_with_prefix));
                    if ((**(this_3 as *const *const Tree_vtable)).IsAtom)(this_3) {
                        let this_4 = *ZoneList_Tree_ptr::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_atom: *mut Atom = ((**(this_4 as *const *const Tree_vtable)).AsAtom)(this_4);
                        let len = Atom::length(old_atom);
                        if len == prefix_length {
                            ZoneList_Tree_ptr::Add(suffixes, Zone::New_Empty(zone) as *mut Tree, zone);
                        } else {
                            let suffix = Zone::New_Atom_Vector_const_u16(
                                zone,
                                &mut Atom::data(old_atom).SubVector(prefix_length as usize, len as usize),
                            ) as *mut Tree;
                            ZoneList_Tree_ptr::Add(suffixes, suffix, zone);
                        }
                    } else {
                        let new_text = Zone::New_Text_Zone_ptr_ref(zone, &raw mut zone);
                        let this_5 = *ZoneList_Tree_ptr::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_text: *mut Text = ((**(this_5 as *const *const Tree_vtable)).AsText)(this_5);
                        let old_atom = Text::FirstAtom(old_text);
                        let len = Atom::length(old_atom);
                        if len != prefix_length {
                            let suffix = Zone::New_Atom_Vector_const_u16(
                                zone,
                                &mut Atom::data(old_atom).SubVector(prefix_length as usize, len as usize),
                            );
                            Text::AddElement(new_text, TextElement::FromAtom(suffix), zone);
                        }
                        let mut k: i32 = 1;
                        while k < ZoneList_TextElement::length(Text::elements(old_text)) {
                            Text::AddElement(new_text, *ZoneList_TextElement::at(Text::elements(old_text), k), zone);
                            k = k.wrapping_add(1);
                        }
                        if ZoneList_TextElement::length(Text::elements(new_text)) != 0 {
                            ZoneList_Tree_ptr::Add(suffixes, new_text as *mut Tree, zone);
                        } else {
                            ZoneList_Tree_ptr::Add(suffixes, Zone::New_Empty(zone) as *mut Tree, zone);
                        }
                    }
                    j = j.wrapping_add(1);
                }
                ZoneList_Tree_ptr::Add(pair, Zone::New_Disjunction_1932(zone, &raw mut suffixes) as *mut Tree, zone);
                *ZoneList_Tree_ptr::at(alternatives, {
                    let v_6 = write_posn;
                    write_posn = v_6.wrapping_add(1);
                    v_6
                }) = Zone::New_Alternative_b021(zone, &raw mut pair) as *mut Tree;
            } else {
                // Just copy any non-worthwhile alternatives.
                for j in first_with_prefix..i {
                    let v_7 = write_posn;
                    write_posn = v_7.wrapping_add(1);
                    *ZoneList_Tree_ptr::at(alternatives, v_7) = *ZoneList_Tree_ptr::at(alternatives, j);
                }
            }
        }
        ZoneList_Tree_ptr::Rewind(alternatives, write_posn);
    }

    // Optimizes b|c|z to [bcz].
    pub unsafe fn FixSingleCharacterDisjunctions(this: *mut Self, compiler: *mut Compiler) {
        let mut zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList_Tree_ptr::length(alternatives);
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList_Tree_ptr::at(alternatives, i);
            if !((**(alternative as *const *const Tree_vtable)).IsAtom)(alternative) {
                let v_1 = write_posn;
                write_posn = v_1.wrapping_add(1);
                *ZoneList_Tree_ptr::at(alternatives, v_1) = *ZoneList_Tree_ptr::at(alternatives, i);
                i = i.wrapping_add(1);
                continue;
            }
            let atom: *mut Atom = ((**(alternative as *const *const Tree_vtable)).AsAtom)(alternative);
            if Atom::length(atom) != 1 {
                let v_2 = write_posn;
                write_posn = v_2.wrapping_add(1);
                *ZoneList_Tree_ptr::at(alternatives, v_2) = *ZoneList_Tree_ptr::at(alternatives, i);
                i = i.wrapping_add(1);
                continue;
            }
            let flags = Compiler::flags(compiler);
            let mut contains_trail_surrogate = Utf16::IsTrailSurrogate(*Atom::data(atom).at(0) as i32);
            let first_in_run = i;
            i = i.wrapping_add(1);
            // Find a run of single-character atom alternatives that have identical
            // flags (case independence and unicode-ness).
            while i < length {
                alternative = *ZoneList_Tree_ptr::at(alternatives, i);
                if !((**(alternative as *const *const Tree_vtable)).IsAtom)(alternative) {
                    break;
                }
                let alt_atom: *mut Atom = ((**(alternative as *const *const Tree_vtable)).AsAtom)(alternative);
                if Atom::length(alt_atom) != 1 {
                    break;
                }
                contains_trail_surrogate |= Utf16::IsTrailSurrogate(*Atom::data(alt_atom).at(0) as i32);
                i = i.wrapping_add(1);
            }
            if i > first_in_run.wrapping_add(1) {
                // Found non-trivial run of single-character alternatives.
                let run_length: i32 = i.wrapping_sub(first_in_run);
                let mut ranges = Zone::New_706b(zone, &mut 2, &raw mut zone);
                for j in 0..run_length {
                    let this_3 = *ZoneList_Tree_ptr::at(alternatives, j.wrapping_add(first_in_run));
                    let old_atom: *mut Atom = ((**(this_3 as *const *const Tree_vtable)).AsAtom)(this_3);
                    ZoneList_CharacterRange::Add(
                        ranges,
                        &CharacterRange::Singleton(*Atom::data(old_atom).at(0) as u32),
                        zone,
                    );
                }
                let mut class_ranges_flags = base_Flags_Flag_u32_2f761::new();
                if IsEitherUnicode(flags) && contains_trail_surrogate {
                    class_ranges_flags = base_Flags_Flag_u32_2f761::new_Flag(ClassRanges::CONTAINS_SPLIT_SURROGATE);
                }
                *ZoneList_Tree_ptr::at(alternatives, {
                    let v_4 = write_posn;
                    write_posn = v_4.wrapping_add(1);
                    v_4
                }) = Zone::New_ClassRanges_4266(zone, &raw mut zone, &raw mut ranges, &raw mut class_ranges_flags)
                    as *mut Tree;
            } else {
                // Just copy any trivial alternatives.
                for j in first_in_run..i {
                    let v_5 = write_posn;
                    write_posn = v_5.wrapping_add(1);
                    *ZoneList_Tree_ptr::at(alternatives, v_5) = *ZoneList_Tree_ptr::at(alternatives, j);
                }
            }
        }
        ZoneList_Tree_ptr::Rewind(alternatives, write_posn);
    }

    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let alternatives = Self::alternatives(this);
        if ZoneList_Tree_ptr::length(alternatives) > 2 {
            if !Compiler::read_backward(compiler) && (*v8_flags.p()).regexp_optimization.to_bool() {
                // We deliberately disable SortConsecutiveAtoms and
                // RationalizeConsecutiveAtoms in lookbehinds rather than keep
                // rationalizing already-adjacent runs. Lookbehind disjunctions must keep
                // source order. The code generator already turns off quick checks,
                // Boyer-Moore and first-char dispatch when reading backward, so the
                // passes buy almost nothing there.
                let found_consecutive_atoms = Self::SortConsecutiveAtoms(this, compiler);
                if found_consecutive_atoms {
                    Self::RationalizeConsecutiveAtoms(this, compiler);
                }
            }
            Self::FixSingleCharacterDisjunctions(this, compiler);
            if ZoneList_Tree_ptr::length(alternatives) == 1 {
                return Tree::ToNode(*ZoneList_Tree_ptr::at(alternatives, 0), compiler, on_success);
            }
        }
        let mut length = ZoneList_Tree_ptr::length(alternatives);
        let result = Zone::New_ChoiceNode_d2ad(
            Compiler::zone(compiler),
            &raw mut length,
            &mut Compiler::flags(compiler),
            &mut Compiler::zone(compiler),
        );
        let mut i: i32 = 0;
        while i < length {
            let alternative =
                GuardedAlternative::new(Tree::ToNode(*ZoneList_Tree_ptr::at(alternatives, i), compiler, on_success));
            let this_1 = alternative.node() as *const Node;
            if !((**(this_1 as *const *const Node_vtable)).IsBacktrack)(this_1) {
                ChoiceNode::AddAlternative(result, alternative);
            }
            i = i.wrapping_add(1);
        }
        let node_length = ZoneList_GuardedAlternative::length(ChoiceNode::alternatives(result));
        if node_length >= 2 {
            return result as *mut Node;
        }
        if node_length == 1 {
            return (*ZoneList_GuardedAlternative::at(ChoiceNode::alternatives(result), 0)).node();
        }
        let mut zone = Node::zone(on_success);
        let backtrack =
            Zone::New_EndNode_Action_40f4(zone, &mut EndNode::BACKTRACK, &mut Compiler::flags(compiler), &raw mut zone)
                as *mut Node;
        backtrack
    }
}

impl Quantifier {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        Self::ToNode(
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

// Desugar \b to (?<=\w)(?=\W)|(?<=\W)(?=\w) and
//         \B to (?<=\w)(?=\w)|(?<=\W)(?=\W)
pub unsafe fn BoundaryAssertionAsLookaround(
    compiler: *mut Compiler,
    on_success: *mut Node,
    type_: Assertion_Type,
) -> *mut Node {
    rt::check!(
        NeedsUnicodeCaseEquivalents(Compiler::flags(compiler)),
        V8_Fatal,
        c"NeedsUnicodeCaseEquivalents(compiler->flags())"
    );
    let mut zone = Compiler::zone(compiler);
    let word_range = Zone::New_706b(zone, &mut 2, &raw mut zone);
    CharacterRange::AddClassEscape(standard_character_set::kWord, word_range, true, zone);
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    let result = Zone::New_ChoiceNode_i32_19eb(zone, &mut 2, &mut Compiler::flags(compiler), &raw mut zone);
    // Add two choices. The (non-)boundary could start with a word or
    // a non-word-character.
    for i in 0..2i32 {
        let lookbehind_for_word: bool = i == 0;
        let lookahead_for_word: bool = (type_ == assertion_type::BOUNDARY) ^ lookbehind_for_word;
        // Look to the left.
        let mut lookbehind = rt::room!(Lookaround_Builder);
        Lookaround_Builder::ctor(
            &raw mut lookbehind,
            lookbehind_for_word,
            on_success,
            compiler,
            stack_register,
            position_register,
            0,
            0,
        );
        let backward = TextNode::CreateForCharacterRanges(
            zone,
            word_range,
            true,
            Lookaround_Builder::on_match_success(&raw const lookbehind),
            Compiler::flags(compiler),
        ) as *mut Node;
        // Look to the right.
        let mut lookahead = rt::room!(Lookaround_Builder);
        Lookaround_Builder::ctor(
            &raw mut lookahead,
            lookahead_for_word,
            Lookaround_Builder::ForMatch(&raw mut lookbehind, compiler, backward),
            compiler,
            stack_register,
            position_register,
            0,
            0,
        );
        let forward = TextNode::CreateForCharacterRanges(
            zone,
            word_range,
            false,
            Lookaround_Builder::on_match_success(&raw const lookahead),
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::AddAlternative(
            result,
            GuardedAlternative::new(Lookaround_Builder::ForMatch(&raw mut lookahead, compiler, forward)),
        );
    }
    result as *mut Node
}

impl Assertion {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut zone = Compiler::zone(compiler);
        match Self::assertion_type(this) {
            assertion_type::START_OF_LINE => {
                let node = AssertionNode::AfterNewline(on_success, Compiler::flags(compiler)) as *mut Node;
                node
            }
            assertion_type::START_OF_INPUT => {
                let node = AssertionNode::AtStart(on_success, Compiler::flags(compiler)) as *mut Node;
                node
            }
            assertion_type::BOUNDARY => {
                let node: *mut Node = if NeedsUnicodeCaseEquivalents(Compiler::flags(compiler)) {
                    BoundaryAssertionAsLookaround(compiler, on_success, assertion_type::BOUNDARY)
                } else {
                    AssertionNode::AtBoundary(on_success, Compiler::flags(compiler)) as *mut Node
                };
                node
            }
            assertion_type::NON_BOUNDARY => {
                let node: *mut Node = if NeedsUnicodeCaseEquivalents(Compiler::flags(compiler)) {
                    BoundaryAssertionAsLookaround(compiler, on_success, assertion_type::NON_BOUNDARY)
                } else {
                    AssertionNode::AtNonBoundary(on_success, Compiler::flags(compiler)) as *mut Node
                };
                node
            }
            assertion_type::END_OF_INPUT => {
                let node = AssertionNode::AtEnd(on_success, Compiler::flags(compiler)) as *mut Node;
                node
            }
            assertion_type::END_OF_BUFFER => {
                // \Z matches at end-of-input, OR end-of-input preceded by a single
                // line terminator, OR end-of-input preceded by a trailing \r\n.
                // Desugar as:
                //   (?: (?:\r\n | [LF CR LS PS]) AT_END ) | AT_END
                // wrapped so that the inner consumption is a positive lookahead
                // (state is restored on success). The CRLF alternative is listed
                // first so that a trailing "\r\n" takes the two-char branch
                // without first trying the single-char branch and backtracking.
                let stack_pointer_register = Compiler::AllocateRegister(compiler);
                let position_register = Compiler::AllocateRegister(compiler);
                let mut lookahead = rt::room!(Lookaround_Builder);
                Lookaround_Builder::ctor(
                    &raw mut lookahead,
                    true,
                    on_success,
                    compiler,
                    stack_pointer_register,
                    position_register,
                    0,
                    0,
                );
                let mut submatch_success = Lookaround_Builder::on_match_success(&raw const lookahead);
                // Alt A: \r\n atom then AT_END (inside the lookahead).
                let crlf_atom = Zone::New_Atom_Vector_u16(
                    zone,
                    &mut Zone::CloneVector_const_u16_u16_array(
                        zone,
                        ArrayVector_const_u16_2(Assertion_ToNodeImpl_kCrlf.p()),
                    ),
                );
                let mut crlf_elms = Zone::New_de5e(zone, &mut 1, &raw mut zone);
                ZoneList_TextElement::Add(crlf_elms, &TextElement::FromAtom(crlf_atom), zone);
                let mut crlf_at_end = AssertionNode::AtEnd(submatch_success, Compiler::flags(compiler));
                let crlf_matcher = Zone::New_TextNode_b69d(
                    zone,
                    &raw mut crlf_elms,
                    &mut false,
                    &raw mut crlf_at_end,
                    &mut Compiler::flags(compiler),
                );
                // Alt B: [LF CR LS PS] then AT_END.
                let mut lt_atom =
                    Zone::New_ClassRanges_StandardCharacterSet(zone, &mut standard_character_set::kLineTerminator);
                let mut lt_at_end = AssertionNode::AtEnd(submatch_success, Compiler::flags(compiler));
                let lt_matcher = Zone::New_TextNode_1a62(
                    zone,
                    &raw mut lt_atom,
                    &mut false,
                    &raw mut lt_at_end,
                    &mut Compiler::flags(compiler),
                );
                // Inner choice: CRLF first, then single LT.
                let inner_choice =
                    Zone::New_ChoiceNode_i32_19eb(zone, &mut 2, &mut Compiler::flags(compiler), &raw mut zone);
                ChoiceNode::AddAlternative(inner_choice, GuardedAlternative::new(crlf_matcher as *mut Node));
                ChoiceNode::AddAlternative(inner_choice, GuardedAlternative::new(lt_matcher as *mut Node));
                // Wrap inner choice in a positive lookahead.
                let lookahead_node =
                    Lookaround_Builder::ForMatch(&raw mut lookahead, compiler, inner_choice as *mut Node);
                // Outer choice: either the trailing-terminator lookahead matches, or
                // we're already at end-of-input.
                let result = Zone::New_ChoiceNode_i32_19eb(zone, &mut 2, &mut Compiler::flags(compiler), &raw mut zone);
                ChoiceNode::AddAlternative(result, GuardedAlternative::new(lookahead_node));
                ChoiceNode::AddAlternative(
                    result,
                    GuardedAlternative::new(AssertionNode::AtEnd(on_success, Compiler::flags(compiler)) as *mut Node),
                );
                result as *mut Node
            }
            assertion_type::END_OF_LINE => {
                // Compile $ in multiline regexps as an alternation with a positive
                // lookahead in one side and an end-of-input on the other side.
                // We need two registers for the lookahead.
                let stack_pointer_register = Compiler::AllocateRegister(compiler);
                let position_register = Compiler::AllocateRegister(compiler);
                // The ChoiceNode to distinguish between a newline and end-of-input.
                let result = Zone::New_ChoiceNode_i32_19eb(zone, &mut 2, &mut Compiler::flags(compiler), &raw mut zone);
                // Create a newline atom.
                let newline_ranges = Zone::New_706b(zone, &mut 3, &raw mut zone);
                CharacterRange::AddClassEscape(standard_character_set::kLineTerminator, newline_ranges, false, zone);
                let mut submatch_success = ActionNode::PositiveSubmatchSuccess(
                    stack_pointer_register,
                    position_register,
                    0,
                    -1,
                    on_success,
                    Compiler::flags(compiler),
                );
                let mut newline_atom =
                    Zone::New_ClassRanges_StandardCharacterSet(zone, &mut standard_character_set::kLineTerminator);
                let newline_matcher = Zone::New_TextNode_48b3(
                    zone,
                    &raw mut newline_atom,
                    &mut false,
                    &raw mut submatch_success,
                    &mut Compiler::flags(compiler),
                );
                // Create an end-of-input matcher.
                let end_of_line = ActionNode::BeginPositiveSubmatch(
                    stack_pointer_register,
                    position_register,
                    newline_matcher as *mut Node,
                    submatch_success,
                    Compiler::flags(compiler),
                ) as *mut Node;
                // Add the two alternatives to the ChoiceNode.
                let eol_alternative = GuardedAlternative::new(end_of_line);
                ChoiceNode::AddAlternative(result, eol_alternative);
                let end_alternative =
                    GuardedAlternative::new(AssertionNode::AtEnd(on_success, Compiler::flags(compiler)) as *mut Node);
                ChoiceNode::AddAlternative(result, end_alternative);
                result as *mut Node
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

// Alt A: \r\n atom then AT_END (inside the lookahead).
pub static Assertion_ToNodeImpl_kCrlf: rt::Const<[u16; 2]> = rt::Const::new([13, b'\n' as u16]);

impl BackReference {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut backref_node = on_success;
        // Only one of the captures in the list can actually match. Since
        // back-references to unmatched captures are treated as empty, we can simply
        // create back-references to all possible captures.
        let range_1: *const ZoneList_Capture_ptr = Self::captures(this);
        for capture in rt::values(ZoneList_Capture_ptr::begin(range_1), ZoneList_Capture_ptr::end(range_1)) {
            Capture::set_is_backreferenced(capture);
            backref_node = Zone::New_7182(
                Compiler::zone(compiler),
                &mut Capture::StartRegister(Capture::index(capture)),
                &mut Capture::EndRegister(Capture::index(capture)),
                &mut Compiler::read_backward(compiler),
                &raw mut backref_node,
                &mut Compiler::flags(compiler),
            ) as *mut Node;
        }
        backref_node
    }
}

impl Empty {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        on_success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModifiersScope {
    pub compiler_: *mut Compiler,
    pub previous_flags_: Flags,
}

impl rt::Destroy for ModifiersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModifiersScope) { ModifiersScope::dtor(this) }
}

impl ModifiersScope {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, flags: Flags) -> Self {
        let this = Self { compiler_: compiler, previous_flags_: Compiler::flags(compiler) };
        Compiler::set_flags(compiler, flags);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Compiler::set_flags((*this).compiler_, (*this).previous_flags_); }
}

impl Group {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let _modifiers_scope = rt::scoped(ModifiersScope::new(compiler, Self::flags(this)));
        Tree::ToNode((*this).body_, compiler, on_success)
    }
}

impl Lookaround_Builder {
    pub unsafe fn ctor(
        this: *mut Self,
        is_positive: bool,
        on_success: *mut Node,
        compiler: *mut Compiler,
        mut stack_pointer_register: i32,
        mut position_register: i32,
        mut capture_register_count: i32,
        mut capture_register_start: i32,
    ) {
        (*this).is_positive_ = is_positive;
        (*this).on_success_ = on_success;
        (*this).stack_pointer_register_ = stack_pointer_register;
        (*this).position_register_ = position_register;
        if (*this).is_positive_ {
            (*this).on_match_success_ = ActionNode::PositiveSubmatchSuccess(
                stack_pointer_register,
                position_register,
                capture_register_count,
                capture_register_start,
                (*this).on_success_,
                Compiler::flags(compiler),
            ) as *mut Node;
        } else {
            let mut zone = Node::zone((*this).on_success_);
            (*this).on_match_success_ = Zone::New_3e7f(
                zone,
                &raw mut stack_pointer_register,
                &raw mut position_register,
                &raw mut capture_register_count,
                &raw mut capture_register_start,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
        }
    }

    pub unsafe fn ForMatch(this: *mut Self, compiler: *mut Compiler, match_: *mut Node) -> *mut Node {
        if (*this).is_positive_ {
            let on_match_success: *mut ActionNode =
                ((**((*this).on_match_success_ as *const *const Node_vtable)).AsActionNode)((*this).on_match_success_);
            let node = ActionNode::BeginPositiveSubmatch(
                (*this).stack_pointer_register_,
                (*this).position_register_,
                match_,
                on_match_success,
                Compiler::flags(compiler),
            ) as *mut Node;
            node
        } else {
            let mut zone = Node::zone((*this).on_success_);
            // We use a ChoiceNode to represent the negative lookaround. The first
            // alternative is the negative match. On success, the end node backtracks.
            // On failure, the second alternative is tried and leads to success.
            // NegativeLookaroundChoiceNode is a special ChoiceNode that ignores the
            // first exit when calculating quick checks.
            let choice_node = Zone::New_7f2c(
                zone,
                &mut GuardedAlternative::new(match_),
                &mut GuardedAlternative::new((*this).on_success_),
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut ChoiceNode;
            let node = ActionNode::BeginNegativeSubmatch(
                (*this).stack_pointer_register_,
                (*this).position_register_,
                choice_node as *mut Node,
                Compiler::flags(compiler),
            ) as *mut Node;
            node
        }
    }
}

impl Lookaround {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let stack_pointer_register = Compiler::AllocateRegister(compiler);
        let position_register = Compiler::AllocateRegister(compiler);
        let registers_per_capture: i32 = 2;
        let register_of_first_capture: i32 = 2;
        let register_count: i32 = (*this).capture_count_.wrapping_mul(registers_per_capture);
        let register_start: i32 =
            register_of_first_capture.wrapping_add((*this).capture_from_.wrapping_mul(registers_per_capture));
        let was_reading_backward = Compiler::read_backward(compiler);
        Compiler::set_read_backward(compiler, Self::type_(this) as i32 == Self::LOOKBEHIND as i32);
        let mut builder = rt::room!(Lookaround_Builder);
        Lookaround_Builder::ctor(
            &raw mut builder,
            Self::is_positive(this),
            on_success,
            compiler,
            stack_pointer_register,
            position_register,
            register_count,
            register_start,
        );
        let match_ = Tree::ToNode((*this).body_, compiler, Lookaround_Builder::on_match_success(&raw const builder));
        if ((**(match_ as *const *const Node_vtable)).IsBacktrack)(match_)
            && (Self::is_positive(this) || Compiler::IsRegExpTooBig(compiler))
        {
            Compiler::set_read_backward(compiler, was_reading_backward);
            return match_;
        }
        let result: *mut Node = Lookaround_Builder::ForMatch(&raw mut builder, compiler, match_);
        Compiler::set_read_backward(compiler, was_reading_backward);
        result
    }
}

impl Capture {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        Self::ToNode(Self::body(this), compiler, on_success, this)
    }

    // static
    pub unsafe fn ToNode(
        body: *mut Tree,
        compiler: *mut Compiler,
        on_success: *mut Node,
        capture: *const Self,
    ) -> *mut Node {
        let index: i32 = if capture.is_null() { 0 } else { Self::index(capture) };
        let mut start_reg = Self::StartRegister(index);
        let mut end_reg = Self::EndRegister(index);
        if Compiler::read_backward(compiler) {
            __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(&raw mut start_reg, &raw mut end_reg);
        }
        let store_end = ActionNode::StorePosition(end_reg, on_success, Compiler::flags(compiler), capture) as *mut Node;
        let body_node = Tree::ToNode(body, compiler, store_end);
        if ((**(body_node as *const *const Node_vtable)).IsBacktrack)(body_node) {
            return body_node;
        }
        let node = ActionNode::StorePosition(start_reg, body_node, Compiler::flags(compiler), capture) as *mut Node;
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertionSequenceRewriter {
    pub _empty: u8,
}

impl AssertionSequenceRewriter {
    // TODO(jgruber): Consider moving this to a separate AST tree rewriter pass
    // instead of sprinkling rewrites into the AST->Node conversion process.
    #[inline]
    pub unsafe fn MaybeRewrite(terms: *mut ZoneList_Tree_ptr, compiler: *mut Compiler) -> *mut ZoneList_Tree_ptr {
        let mut zone = Compiler::zone(compiler);
        let flags = Compiler::flags(compiler);
        let mut has_assertion: bool = false;
        let mut needs_flattening: bool = false;
        let mut i: i32 = 0;
        while i < ZoneList_Tree_ptr::length(terms) {
            let t = *ZoneList_Tree_ptr::at(terms, i);
            if ((**(t as *const *const Tree_vtable)).IsAssertion)(t) {
                has_assertion = true;
            } else if ((**(t as *const *const Tree_vtable)).IsAlternative)(t)
                || (((**(t as *const *const Tree_vtable)).IsGroup)(t)
                    && Group::flags(((**(t as *const *const Tree_vtable)).AsGroup)(t)).op_eq(flags))
            {
                needs_flattening = true;
            }
            i = i.wrapping_add(1);
        }
        if !has_assertion && !needs_flattening {
            return terms;
        }
        let flattened = Zone::New_31e4(zone, &mut ZoneList_Tree_ptr::length(terms), &raw mut zone);
        let mut seen_assertions: u32 = 0;
        let mut sequence_start_idx: i32 = -1;
        let mut i: i32 = 0;
        while i < ZoneList_Tree_ptr::length(terms) {
            Self::AppendFlattenedAndFold(
                flattened,
                *ZoneList_Tree_ptr::at(terms, i),
                flags,
                zone,
                &raw mut seen_assertions,
                &raw mut sequence_start_idx,
            );
            i = i.wrapping_add(1);
        }
        flattened
    }

    // Appends a term to the flattened list, unwrapping same-flag Groups and
    // Alternatives while folding consecutive assertions in a single pass.
    //
    // All assertions are zero width, so a consecutive sequence of assertions is
    // order-independent. We optimize consecutive assertions by:
    // 1. Folding all identical assertions (e.g. \b\b -> \b). Duplicate assertions
    //    are skipped during list construction without creating Empty AST nodes.
    // 2. Collapsing conflicting assertion combinations (e.g. \b\B) into a single
    //    failure node (ClassRanges).
    //
    // Note some crucial safety invariants:
    // 1. Concatenation is associative, so nested Alternatives are completely
    //    redundant and can be flattened: A(BC)D -> ABCD.
    // 2. Only same-flags groups are flattened (ensuring flag scoping is
    //    correct).
    // 3. Quantified groups, capturing groups, and lookarounds are represented
    //    by Quantifier, Capture, and Lookaround nodes respectively. Since they
    //    are not Group nodes, they are naturally shielded from flattening here,
    //    preserving correct syntax and quantifier bindings.
    #[inline]
    pub unsafe fn AppendFlattenedAndFold(
        list: *mut ZoneList_Tree_ptr,
        term: *mut Tree,
        flags: Flags,
        mut zone: *mut Zone,
        seen_assertions: *mut u32,
        sequence_start_idx: *mut i32,
    ) {
        if ((**(term as *const *const Tree_vtable)).IsAssertion)(term) {
            let assertion: *mut Assertion = ((**(term as *const *const Tree_vtable)).AsAssertion)(term);
            let bit = 1i32.wrapping_shl(Assertion::assertion_type(assertion) as u32) as u32;
            if (*seen_assertions & bit) != 0 {
                // Duplicate assertion! Skip adding it to the list.
                return;
            }
            *seen_assertions |= bit;
            let always_fails_mask = ((1i32 << assertion_type::BOUNDARY) | (1 << assertion_type::NON_BOUNDARY)) as u32;
            if (*seen_assertions & always_fails_mask) == always_fails_mask {
                ZoneList_Tree_ptr::Rewind(list, *sequence_start_idx);
                let mut ranges = Zone::New_706b(zone, &mut 0, &raw mut zone);
                ZoneList_Tree_ptr::Add(
                    list,
                    Zone::New_ClassRanges_4302(zone, &raw mut zone, &raw mut ranges) as *mut Tree,
                    zone,
                );
                return;
            }
            if *sequence_start_idx == -1 {
                *sequence_start_idx = ZoneList_Tree_ptr::length(list);
            }
            ZoneList_Tree_ptr::Add(list, term, zone);
        } else if ((**(term as *const *const Tree_vtable)).IsAlternative)(term) {
            let alternative: *mut Alternative = ((**(term as *const *const Tree_vtable)).AsAlternative)(term);
            let nodes = Alternative::nodes(alternative);
            let mut i: i32 = 0;
            while i < ZoneList_Tree_ptr::length(nodes) {
                Self::AppendFlattenedAndFold(
                    list,
                    *ZoneList_Tree_ptr::at(nodes, i),
                    flags,
                    zone,
                    seen_assertions,
                    sequence_start_idx,
                );
                i = i.wrapping_add(1);
            }
        } else if ((**(term as *const *const Tree_vtable)).IsGroup)(term) {
            let group: *mut Group = ((**(term as *const *const Tree_vtable)).AsGroup)(term);
            if Group::flags(group).op_eq(flags) {
                Self::AppendFlattenedAndFold(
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
                ZoneList_Tree_ptr::Add(list, term, zone);
            }
        } else {
            *seen_assertions = 0;
            *sequence_start_idx = -1;
            ZoneList_Tree_ptr::Add(list, term, zone);
        }
    }
}

impl Alternative {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let children = AssertionSequenceRewriter::MaybeRewrite(Self::nodes(this), compiler);
        let mut current = on_success;
        if Compiler::read_backward(compiler) {
            let mut i: i32 = 0;
            while i < ZoneList_Tree_ptr::length(children) {
                current = Tree::ToNode(*ZoneList_Tree_ptr::at(children, i), compiler, current);
                i = i.wrapping_add(1);
            }
        } else {
            let mut i: i32 = ZoneList_Tree_ptr::length(children).wrapping_sub(1);
            while i >= 0 {
                current = Tree::ToNode(*ZoneList_Tree_ptr::at(children, i), compiler, current);
                i = i.wrapping_sub(1);
            }
        }
        current
    }
}

pub unsafe fn AddClass(elmv: *const i32, mut elmc: i32, ranges: *mut ZoneList_CharacterRange, zone: *mut Zone) {
    elmc = elmc.wrapping_sub(1);
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList_CharacterRange::Add(
            ranges,
            &CharacterRange::Range(
                *elmv.offset(i as isize) as u32,
                (*elmv.offset(i.wrapping_add(1) as isize)).wrapping_sub(1) as u32,
            ),
            zone,
        );
        i = i.wrapping_add(2);
    }
}

pub unsafe fn AddClassNegated(elmv: *const i32, mut elmc: i32, ranges: *mut ZoneList_CharacterRange, zone: *mut Zone) {
    elmc = elmc.wrapping_sub(1);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList_CharacterRange::Add(
            ranges,
            &CharacterRange::Range(last as u32, (*elmv.offset(i as isize)).wrapping_sub(1) as u32),
            zone,
        );
        last = *elmv.offset(i.wrapping_add(1) as isize) as u16;
        i = i.wrapping_add(2);
    }
    ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(last as u32, kMaxCodePoint), zone);
}

impl CharacterRange {
    pub unsafe fn AddClassEscape(
        standard_character_set: StandardCharacterSet,
        ranges: *mut ZoneList_CharacterRange,
        add_unicode_case_equivalents: bool,
        mut zone: *mut Zone,
    ) {
        if add_unicode_case_equivalents
            && (standard_character_set == standard_character_set::kWord
                || standard_character_set == standard_character_set::kNotWord)
        {
            // See
            // https://tc39.es/ecma262/#sec-runtime-semantics-wordcharacters-abstract-operation
            // In case of unicode and ignore_case, we need to create the closure over
            // case equivalent characters before negating.
            let mut new_ranges = Zone::New_706b(zone, &mut 2, &raw mut zone);
            AddClass(kWordRanges.p() as *const i32, kWordRangeCount, new_ranges, zone);
            Self::AddUnicodeCaseEquivalents(new_ranges, zone);
            if standard_character_set == standard_character_set::kNotWord {
                let negated = Zone::New_706b(zone, &mut 2, &raw mut zone);
                Self::Negate(new_ranges, negated, zone);
                new_ranges = negated;
            }
            ZoneList_CharacterRange::AddAll_ZoneList_CharacterRange_ref(ranges, new_ranges, zone);
            return;
        }
        match standard_character_set {
            standard_character_set::kWhitespace => {
                AddClass(kSpaceRanges.p() as *const i32, kSpaceRangeCount, ranges, zone);
            }
            standard_character_set::kNotWhitespace => {
                AddClassNegated(kSpaceRanges.p() as *const i32, kSpaceRangeCount, ranges, zone);
            }
            standard_character_set::kWord => {
                AddClass(kWordRanges.p() as *const i32, kWordRangeCount, ranges, zone);
            }
            standard_character_set::kNotWord => {
                AddClassNegated(kWordRanges.p() as *const i32, kWordRangeCount, ranges, zone);
            }
            standard_character_set::kDigit => {
                AddClass(kDigitRanges.p() as *const i32, kDigitRangeCount, ranges, zone);
            }
            standard_character_set::kNotDigit => {
                AddClassNegated(kDigitRanges.p() as *const i32, kDigitRangeCount, ranges, zone);
            }
            standard_character_set::kLineTerminator => {
                AddClass(kLineTerminatorRanges.p() as *const i32, kLineTerminatorRangeCount, ranges, zone);
            }
            standard_character_set::kNotLineTerminator => {
                AddClassNegated(kLineTerminatorRanges.p() as *const i32, kLineTerminatorRangeCount, ranges, zone);
            }
            standard_character_set::kEverything => {
                ZoneList_CharacterRange::Add(ranges, &Self::Everything(), zone);
            }
            _ => {}
        }
    }

    // static
    // Only for /i, not for /ui or /vi.
    pub unsafe fn AddCaseEquivalents(
        isolate: *mut Isolate,
        zone: *mut Zone,
        ranges: *mut ZoneList_CharacterRange,
        is_one_byte: bool,
    ) {
        Self::Canonicalize(ranges);
        let range_count = ZoneList_CharacterRange::length(ranges);
        rt::large!(others, UnicodeSet);
        icu_78_ctor_cbc22(others);
        let _others = rt::guard(others);
        for i in 0..range_count {
            let range = *ZoneList_CharacterRange::at(ranges, i);
            let from: u32 = range.from();
            if from > kMaxUtf16CodeUnit as u32 {
                continue;
            }
            let mut to: u32 = range.to().min(kMaxUtf16CodeUnitU);
            // Nothing to be done for surrogates.
            if from >= kLeadSurrogateStart && to <= kTrailSurrogateEnd {
                continue;
            }
            if is_one_byte && !RangeContainsLatin1Equivalents(range) {
                if from > String_::kMaxOneByteCharCode as u32 {
                    continue;
                }
                if to > String_::kMaxOneByteCharCode as u32 {
                    to = String_::kMaxOneByteCharCode as u32;
                }
            }
            add_i32(others, from as i32, to as i32);
        }
        rt::large!(already_added, UnicodeSet);
        icu_78_ctor_UnicodeSet_ref_8a0f8(already_added, others);
        let _already_added = rt::guard(already_added);
        CaseFolding::CloseOver(others, case_folding_mode::kNonUnicode);
        removeAll(others, already_added);
        // Add others to the ranges
        let mut i: i32 = 0;
        while i < getRangeCount(others) {
            let from = getRangeStart(others, i);
            let mut to = getRangeEnd(others, i);
            if from == to {
                ZoneList_CharacterRange::Add(ranges, &Self::Singleton(from as u32), zone);
            } else {
                ZoneList_CharacterRange::Add(ranges, &Self::Range(from as u32, to as u32), zone);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn IsCanonical(ranges: *const ZoneList_CharacterRange) -> bool {
        let n = ZoneList_CharacterRange::length(ranges);
        if n <= 1 {
            return true;
        }
        let mut max: u32 = (*ZoneList_CharacterRange::at(ranges, 0)).to();
        for i in 1..n {
            let next_range = *ZoneList_CharacterRange::at(ranges, i);
            if next_range.from() <= max.wrapping_add(1) {
                return false;
            }
            max = next_range.to();
        }
        true
    }
}

impl CharacterSet {
    pub unsafe fn ranges(this: *mut Self, mut zone: *mut Zone) -> *mut ZoneList_CharacterRange {
        if (*this).ranges_.is_null() {
            (*this).ranges_ = Zone::New_706b(zone, &mut 2, &raw mut zone);
            CharacterRange::AddClassEscape(
                *optional_StandardCharacterSet::value(&raw mut (*this).standard_set_type_),
                (*this).ranges_,
                false,
                zone,
            );
        }
        (*this).ranges_
    }
}

// Move a number of elements in a zonelist to another position
// in the same list. Handles overlapping source and target areas.
pub unsafe fn MoveRanges(list: *mut ZoneList_CharacterRange, from: i32, to: i32, count: i32) {
    // Ranges are potentially overlapping.
    if from < to {
        let mut i: i32 = count.wrapping_sub(1);
        while i >= 0 {
            *ZoneList_CharacterRange::at(list, to.wrapping_add(i)) =
                *ZoneList_CharacterRange::at(list, from.wrapping_add(i));
            i = i.wrapping_sub(1);
        }
    } else {
        for i in 0..count {
            *ZoneList_CharacterRange::at(list, to.wrapping_add(i)) =
                *ZoneList_CharacterRange::at(list, from.wrapping_add(i));
        }
    }
}

pub unsafe fn InsertRangeInCanonicalList(
    list: *mut ZoneList_CharacterRange,
    count: i32,
    insert: CharacterRange,
) -> i32 {
    // Inserts a range into list[0..count[, which must be sorted
    // by from value and non-overlapping and non-adjacent, using at most
    // list[0..count] for the result. Returns the number of resulting
    // canonicalized ranges. Inserting a range may collapse existing ranges into
    // fewer ranges, so the return value can be anything in the range 1..count+1.
    let from: u32 = insert.from();
    let to: u32 = insert.to();
    let mut start_pos: i32 = 0;
    let mut end_pos = count;
    let mut i: i32 = count.wrapping_sub(1);
    while i >= 0 {
        let current = *ZoneList_CharacterRange::at(list, i);
        if current.from() > to.wrapping_add(1) {
            end_pos = i;
        } else if current.to().wrapping_add(1) < from {
            start_pos = i.wrapping_add(1);
            break;
        }
        i = i.wrapping_sub(1);
    }
    if start_pos == end_pos {
        // Insert between existing ranges at position start_pos.
        if start_pos < count {
            MoveRanges(list, start_pos, start_pos.wrapping_add(1), count.wrapping_sub(start_pos));
        }
        *ZoneList_CharacterRange::at(list, start_pos) = insert;
        return count.wrapping_add(1);
    }
    if start_pos.wrapping_add(1) == end_pos {
        // Replace single existing range at position start_pos.
        let to_replace = *ZoneList_CharacterRange::at(list, start_pos);
        let new_from = to_replace.from().min(from) as i32;
        let new_to = to_replace.to().max(to) as i32;
        *ZoneList_CharacterRange::at(list, start_pos) = CharacterRange::Range(new_from as u32, new_to as u32);
        return count;
    }
    let new_from = (*ZoneList_CharacterRange::at(list, start_pos)).from().min(from) as i32;
    let new_to = (*ZoneList_CharacterRange::at(list, end_pos.wrapping_sub(1))).to().max(to) as i32;
    if end_pos < count {
        MoveRanges(list, end_pos, start_pos.wrapping_add(1), count.wrapping_sub(end_pos));
    }
    *ZoneList_CharacterRange::at(list, start_pos) = CharacterRange::Range(new_from as u32, new_to as u32);
    count.wrapping_sub(end_pos.wrapping_sub(start_pos)).wrapping_add(1)
}

impl CharacterSet {
    pub unsafe fn Canonicalize(this: *mut Self) {
        // Special/default classes are always considered canonical. The result
        // of calling ranges() will be sorted.
        if (*this).ranges_.is_null() {
            return;
        }
        CharacterRange::Canonicalize((*this).ranges_);
    }
}

impl CharacterRange {
    // static
    pub unsafe fn Canonicalize(character_ranges: *mut ZoneList_CharacterRange) {
        if ZoneList_CharacterRange::length(character_ranges) <= 1 {
            return;
        }
        // Check whether ranges are already canonical (increasing, non-overlapping,
        // non-adjacent).
        let n = ZoneList_CharacterRange::length(character_ranges);
        let mut max: u32 = (*ZoneList_CharacterRange::at(character_ranges, 0)).to();
        let mut i: i32 = 1;
        while i < n {
            let current = *ZoneList_CharacterRange::at(character_ranges, i);
            if current.from() <= max.wrapping_add(1) {
                break;
            }
            max = current.to();
            i = i.wrapping_add(1);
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
        let mut read = i;
        let mut num_canonical = i;
        loop {
            num_canonical = InsertRangeInCanonicalList(
                character_ranges,
                num_canonical,
                *ZoneList_CharacterRange::at(character_ranges, read),
            );
            read = read.wrapping_add(1);
            if read >= n {
                break;
            }
        }
        ZoneList_CharacterRange::Rewind(character_ranges, num_canonical);
    }

    // static
    pub unsafe fn Negate(
        ranges: *const ZoneList_CharacterRange,
        negated_ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) {
        let range_count = ZoneList_CharacterRange::length(ranges);
        let mut from: u32 = 0;
        let mut i: i32 = 0;
        if range_count > 0 && (*ZoneList_CharacterRange::at(ranges, 0)).from() == 0 {
            from = (*ZoneList_CharacterRange::at(ranges, 0)).to().wrapping_add(1);
            i = 1;
        }
        while i < range_count {
            let range = *ZoneList_CharacterRange::at(ranges, i);
            ZoneList_CharacterRange::Add(negated_ranges, &Self::Range(from, range.from().wrapping_sub(1)), zone);
            from = range.to().wrapping_add(1);
            i = i.wrapping_add(1);
        }
        if from < Self::kMaxCodePoint as u32 {
            ZoneList_CharacterRange::Add(negated_ranges, &Self::Range(from, Self::kMaxCodePoint as u32), zone);
        }
    }

    // static
    pub unsafe fn Intersect(
        lhs: *const ZoneList_CharacterRange,
        rhs: *const ZoneList_CharacterRange,
        intersection: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) {
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < ZoneList_CharacterRange::length(lhs) && rhs_index < ZoneList_CharacterRange::length(rhs) {
            // Skip non-overlapping ranges.
            if (*ZoneList_CharacterRange::at(lhs, lhs_index)).to()
                < (*ZoneList_CharacterRange::at(rhs, rhs_index)).from()
            {
                lhs_index = lhs_index.wrapping_add(1);
                continue;
            }
            if (*ZoneList_CharacterRange::at(rhs, rhs_index)).to()
                < (*ZoneList_CharacterRange::at(lhs, lhs_index)).from()
            {
                rhs_index = rhs_index.wrapping_add(1);
                continue;
            }
            let from: u32 = (*ZoneList_CharacterRange::at(lhs, lhs_index))
                .from()
                .max((*ZoneList_CharacterRange::at(rhs, rhs_index)).from());
            let to: u32 = (*ZoneList_CharacterRange::at(lhs, lhs_index))
                .to()
                .min((*ZoneList_CharacterRange::at(rhs, rhs_index)).to());
            ZoneList_CharacterRange::Add(intersection, &Self::Range(from, to), zone);
            if to == (*ZoneList_CharacterRange::at(lhs, lhs_index)).to() {
                lhs_index = lhs_index.wrapping_add(1);
            } else {
                rhs_index = rhs_index.wrapping_add(1);
            }
        }
    }

    // static
    pub unsafe fn Intersects(lhs: *const ZoneList_CharacterRange, rhs: *const ZoneList_CharacterRange) -> bool {
        let mut lhs_index: i32 = 0;
        let mut rhs_index: i32 = 0;
        while lhs_index < ZoneList_CharacterRange::length(lhs) && rhs_index < ZoneList_CharacterRange::length(rhs) {
            let lhs_range: *const Self = ZoneList_CharacterRange::at(lhs, lhs_index);
            let rhs_range: *const Self = ZoneList_CharacterRange::at(rhs, rhs_index);
            if (*lhs_range).to() < (*rhs_range).from() {
                lhs_index = lhs_index.wrapping_add(1);
            } else if (*rhs_range).to() < (*lhs_range).from() {
                rhs_index = rhs_index.wrapping_add(1);
            } else {
                return true;
            }
        }
        false
    }
}

// Advance |index| and set |from| and |to| to the new range, if not out of
// bounds of |range|, otherwise |from| is set to a code point beyond the legal
// unicode character range.
pub unsafe fn SafeAdvanceRange(range: *const ZoneList_CharacterRange, index: *mut i32, from: *mut u32, to: *mut u32) {
    *index = (*index).wrapping_add(1);
    if *index < ZoneList_CharacterRange::length(range) {
        *from = (*ZoneList_CharacterRange::at(range, *index)).from();
        *to = (*ZoneList_CharacterRange::at(range, *index)).to();
    } else {
        *from = kMaxCodePoint + 1;
    }
}

impl CharacterRange {
    // static
    pub unsafe fn Subtract(
        src: *const ZoneList_CharacterRange,
        to_remove: *const ZoneList_CharacterRange,
        result: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
    ) {
        if ZoneList_CharacterRange::is_empty(src) {
            return;
        }
        let mut src_index: i32 = 0;
        let mut to_remove_index: i32 = 0;
        let mut from: u32 = (*ZoneList_CharacterRange::at(src, src_index)).from();
        let mut to: u32 = (*ZoneList_CharacterRange::at(src, src_index)).to();
        while src_index < ZoneList_CharacterRange::length(src)
            && to_remove_index < ZoneList_CharacterRange::length(to_remove)
        {
            let remove_range = *ZoneList_CharacterRange::at(to_remove, to_remove_index);
            if remove_range.to() < from {
                // (a) Non-overlapping case, ignore current to_remove range.
                //            |-------|
                // |-------|
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if to < remove_range.from() {
                // (b) Non-overlapping case, add full current range to result.
                // |-------|
                //            |-------|
                ZoneList_CharacterRange::Add(result, &Self::Range(from, to), zone);
                SafeAdvanceRange(src, &raw mut src_index, &raw mut from, &raw mut to);
            } else if from >= remove_range.from() && to <= remove_range.to() {
                // (c) Current to_remove range fully covers current range.
                //   |---|
                // |-------|
                SafeAdvanceRange(src, &raw mut src_index, &raw mut from, &raw mut to);
            } else if from < remove_range.from() && to > remove_range.to() {
                // (d) Split current range.
                // |-------|
                //   |---|
                ZoneList_CharacterRange::Add(result, &Self::Range(from, remove_range.from().wrapping_sub(1)), zone);
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if from < remove_range.from() {
                // (e) End current range.
                // |-------|
                //    |-------|
                to = remove_range.from().wrapping_sub(1);
                ZoneList_CharacterRange::Add(result, &Self::Range(from, to), zone);
                SafeAdvanceRange(src, &raw mut src_index, &raw mut from, &raw mut to);
            } else if to > remove_range.to() {
                // (f) Modify start of current range.
                //    |-------|
                // |-------|
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        // The last range needs special treatment after |to_remove| is exhausted, as
        // |from| might have been modified by the last |to_remove| range and |to| was
        // not yet known (i.e. cases d and f).
        if from <= to {
            ZoneList_CharacterRange::Add(result, &Self::Range(from, to), zone);
        }
        src_index = src_index.wrapping_add(1);
        // Add remaining ranges after |to_remove| is exhausted.
        while src_index < ZoneList_CharacterRange::length(src) {
            ZoneList_CharacterRange::Add(result, ZoneList_CharacterRange::at(src, src_index), zone);
            src_index = src_index.wrapping_add(1);
        }
    }

    // static
    pub unsafe fn ClampToOneByte(ranges: *mut ZoneList_CharacterRange) {
        let mut n = ZoneList_CharacterRange::length(ranges);
        while n > 0 {
            let r: *mut Self = ZoneList_CharacterRange::at(ranges, n.wrapping_sub(1));
            if (*r).from() <= CharacterRange_ClampToOneByte_max_char {
                (*r).to_ = (*r).to_.min(CharacterRange_ClampToOneByte_max_char);
                break;
            }
            n = n.wrapping_sub(1);
        }
        ZoneList_CharacterRange::Rewind(ranges, n);
    }
}

pub const CharacterRange_ClampToOneByte_max_char: u32 = String_::kMaxOneByteCharCodeU;

impl CharacterRange {
    // static
    pub unsafe fn Equals(lhs: *const ZoneList_CharacterRange, rhs: *const ZoneList_CharacterRange) -> bool {
        if ZoneList_CharacterRange::length(lhs) != ZoneList_CharacterRange::length(rhs) {
            return false;
        }
        for i in 0..ZoneList_CharacterRange::length(lhs) {
            if op_ne(*ZoneList_CharacterRange::at(lhs, i), *ZoneList_CharacterRange::at(rhs, i)) {
                return false;
            }
        }
        true
    }
}

// Scoped object to keep track of how much we unroll quantifier loops in the
// regexp graph generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpansionLimiter {
    pub compiler_: *mut Compiler,
    pub saved_expansion_factor_: i32,
    pub ok_to_expand_: bool,
}

impl rt::Destroy for ExpansionLimiter {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpansionLimiter) { ExpansionLimiter::dtor(this) }
}

impl ExpansionLimiter {
    pub const kMaxExpansionFactor: i32 = 6;

    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, factor: i32) -> Self {
        let mut this = Self {
            compiler_: compiler,
            saved_expansion_factor_: Compiler::current_expansion_factor(compiler),
            ok_to_expand_: false,
        };
        this.ok_to_expand_ = this.saved_expansion_factor_ <= Self::kMaxExpansionFactor;
        if this.ok_to_expand_ {
            if factor > Self::kMaxExpansionFactor {
                // Avoid integer overflow of the current expansion factor.
                this.ok_to_expand_ = false;
                Compiler::set_current_expansion_factor(compiler, Self::kMaxExpansionFactor + 1);
            } else {
                let new_factor: i32 = this.saved_expansion_factor_.wrapping_mul(factor);
                this.ok_to_expand_ = new_factor <= Self::kMaxExpansionFactor;
                Compiler::set_current_expansion_factor(compiler, new_factor);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Compiler::set_current_expansion_factor((*this).compiler_, (*this).saved_expansion_factor_);
    }

    #[inline]
    pub unsafe fn ok_to_expand(this: *mut Self) -> bool { (*this).ok_to_expand_ }
}

impl Quantifier {
    // static
    pub unsafe fn ToNode(
        mut min: i32,
        mut max: i32,
        is_greedy: bool,
        body: *mut Tree,
        compiler: *mut Compiler,
        on_success: *mut Node,
        not_at_start: bool,
    ) -> *mut Node {
        // If we know that we cannot match zero length then things are a little
        // simpler since we don't need to make the special zero length match check
        // from step 2.1.  If the min and max are small we can unroll a little in
        // this case.
        if max == 0 {
            return on_success;
        }
        let body_can_be_empty: bool = ((**(body as *const *const Tree_vtable)).min_match)(body) == 0;
        let mut body_start_reg: i32 = Compiler::kNoRegister;
        let mut zone = Compiler::zone(compiler);
        let capture_registers: Interval = ((**(body as *const *const Tree_vtable)).CaptureRegisters)(
            body,
            &mut StackLimiter::new(Node::kRecursionBudget),
        );
        if !capture_registers.is_valid() {
            Compiler::SetRegExpTooBig(compiler);
            return Zone::New_EndNode_Action_40f4(
                zone,
                &mut EndNode::BACKTRACK,
                &mut Compiler::flags(compiler),
                &raw mut zone,
            ) as *mut Node;
        }
        // At the start of the next iteration of a quantifier the captures must be
        // cleared, so that /(?:x(.)?z){2}/ when applied to "xyzxz" captures ""
        // (rather than "y" from the first repeat). However, if the max number of
        // iterations is 1 then there is no 'next repeat' so we don't need to do this.
        let needs_capture_clearing: bool = !capture_registers.is_empty() && max != 1;
        let want_unroll: bool = Compiler::optimize(compiler) && (*v8_flags.p()).regexp_unroll.to_bool();
        if body_can_be_empty {
            body_start_reg = Compiler::AllocateRegister(compiler);
        } else if want_unroll && !needs_capture_clearing {
            // Only unroll if there are no captures and the body can't be
            // empty.
            {
                let mut limiter = ExpansionLimiter::new(compiler, min.wrapping_add(if max != min { 1 } else { 0 }));
                let _limiter = rt::guard(&raw mut limiter);
                if min > 0
                    && min <= Quantifier_ToNode_kMaxUnrolledMinMatches
                    && ExpansionLimiter::ok_to_expand(&raw mut limiter)
                {
                    let new_max: i32 = if max == Tree::kInfinity { max } else { max.wrapping_sub(min) };
                    // Recurse once to get the loop or optional matches after the fixed
                    // ones.
                    let mut answer = Self::ToNode(0, new_max, is_greedy, body, compiler, on_success, true);
                    let mut i: i32 = 0;
                    while i < min {
                        answer = Tree::ToNode(body, compiler, answer);
                        i = i.wrapping_add(1);
                    }
                    return answer;
                }
            }
            if max <= Quantifier_ToNode_kMaxUnrolledMaxMatches && min == 0 {
                let mut limiter = ExpansionLimiter::new(compiler, max);
                let _limiter_2 = rt::guard(&raw mut limiter);
                if ExpansionLimiter::ok_to_expand(&raw mut limiter) {
                    // Unroll the optional matches up to max.
                    let mut answer = on_success;
                    let mut i: i32 = 0;
                    while i < max {
                        let alternation =
                            Zone::New_ChoiceNode_i32_19eb(zone, &mut 2, &mut Compiler::flags(compiler), &raw mut zone);
                        if is_greedy {
                            ChoiceNode::AddAlternative(
                                alternation,
                                GuardedAlternative::new(Tree::ToNode(body, compiler, answer)),
                            );
                            ChoiceNode::AddAlternative(alternation, GuardedAlternative::new(on_success));
                        } else {
                            ChoiceNode::AddAlternative(alternation, GuardedAlternative::new(on_success));
                            ChoiceNode::AddAlternative(
                                alternation,
                                GuardedAlternative::new(Tree::ToNode(body, compiler, answer)),
                            );
                        }
                        answer = alternation as *mut Node;
                        if not_at_start && !Compiler::read_backward(compiler) {
                            ChoiceNode::set_not_at_start(alternation);
                        }
                        i = i.wrapping_add(1);
                    }
                    return answer;
                }
            }
        }
        let has_min: bool = min > 0;
        let has_max: bool = max < Tree::kInfinity;
        let needs_counter: bool = has_min || has_max;
        let mut reg_ctr: i32 = if needs_counter { Compiler::AllocateRegister(compiler) } else { Compiler::kNoRegister };
        let center = Zone::New_LoopChoiceNode_3bfe(
            zone,
            &mut (((**(body as *const *const Tree_vtable)).min_match)(body) == 0),
            &mut Compiler::read_backward(compiler),
            &mut Compiler::flags(compiler),
            &raw mut zone,
        );
        if not_at_start && !Compiler::read_backward(compiler) {
            ChoiceNode::set_not_at_start(center as *mut ChoiceNode);
        }
        let mut loop_return = center as *mut Node;
        if needs_counter {
            loop_return = ActionNode::IncrementRegister(reg_ctr, loop_return, Compiler::flags(compiler)) as *mut Node;
        }
        if body_can_be_empty {
            // If the body can be empty we need to check if it was and then
            // backtrack.
            loop_return =
                ActionNode::EmptyMatchCheck(body_start_reg, reg_ctr, min, loop_return, Compiler::flags(compiler))
                    as *mut Node;
        }
        let mut body_node = Tree::ToNode(body, compiler, loop_return);
        if ((**(body_node as *const *const Node_vtable)).IsBacktrack)(body_node) {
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
            body_node = ActionNode::RestorePosition(body_start_reg, body_node, Compiler::flags(compiler)) as *mut Node;
        }
        if needs_capture_clearing {
            // Before entering the body of this loop we need to clear captures.
            body_node = ActionNode::ClearCaptures(capture_registers, body_node, Compiler::flags(compiler)) as *mut Node;
        }
        let mut body_alt = GuardedAlternative::new(body_node);
        if has_max {
            let body_guard =
                Zone::New_Guard_i32_ref_Relation_i32_ref(zone, &raw mut reg_ctr, &mut Guard::LT, &raw mut max);
            GuardedAlternative::AddGuard(&raw mut body_alt, body_guard, zone);
        }
        let mut rest_alt = GuardedAlternative::new(on_success);
        if has_min {
            let rest_guard = Zone::New_Guard_i32_ref_Relation_i32_ref(
                Compiler::zone(compiler),
                &raw mut reg_ctr,
                &mut Guard::GEQ,
                &raw mut min,
            );
            GuardedAlternative::AddGuard(&raw mut rest_alt, rest_guard, zone);
        }
        if is_greedy {
            LoopChoiceNode::AddLoopAlternative(center, body_alt);
            LoopChoiceNode::AddContinueAlternative(center, rest_alt);
        } else {
            LoopChoiceNode::AddContinueAlternative(center, rest_alt);
            LoopChoiceNode::AddLoopAlternative(center, body_alt);
        }
        let mut result = center as *mut Node;
        if min > 0
            && ((**(body as *const *const Tree_vtable)).min_match)(body) > 0
            && !Compiler::read_backward(compiler)
        {
            let eats = saturated_cast_u8_SaturationDefaultLimits_i32(
                min.min(256).wrapping_mul(((**(body as *const *const Tree_vtable)).min_match)(body).min(256)),
            );
            result = ActionNode::EatsAtLeast(eats as i32, result, Compiler::flags(compiler)) as *mut Node;
        }
        if needs_counter {
            result = ActionNode::SetRegisterForLoop(reg_ctr, 0, result, Compiler::flags(compiler)) as *mut Node;
        }
        result
    }
}

// If we know that we cannot match zero length then things are a little
// simpler since we don't need to make the special zero length match check
// from step 2.1.  If the min and max are small we can unroll a little in
// this case.
pub const Quantifier_ToNode_kMaxUnrolledMinMatches: i32 = 3;

pub const Quantifier_ToNode_kMaxUnrolledMaxMatches: i32 = 3;

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-compiler-tonode.cc

use crate::imports::{
    add_i32, getRangeCount, getRangeEnd, getRangeStart, icu_78_ctor_UnicodeSet_ref_8a0f8, icu_78_ctor_cbc22, removeAll,
};
use crate::lib::__hash_table::__hash_iterator_88c8;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_8fad};
use crate::lib::__utility::pair::{pair_const_Vector_const_u32_Tree_ptr, pair_const_u32_acfb};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_Vector_const_u32_40d0};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_u32_5c9f};
use crate::opaque::__value_type_Vector_const_u32_Tree_ptr;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::saturated_cast_u8_SaturationDefaultLimits_i32;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ff5f3};
use crate::src::base::vector::{base_ArrayVector_T_243_66e3b, base_Vector_d161b};
use crate::src::copies::lib::__utility::swap::swap_ZoneList_CharacterRange;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::string::String_;
use crate::src::regexp::regexp_ast::{
    Alternative, Assertion, Assertion_Type, Atom, BackReference, Capture, CharacterClassStringLess, CharacterRange,
    CharacterSet, ClassRanges, ClassSetExpression, ClassSetOperand, Disjunction, Empty, Group, Interval, Lookaround,
    Lookaround_Builder, Quantifier, StackLimiter, StandardCharacterSet, Text, TextElement, Tree, Tree_vtable,
    assertion_type, class_set_expression_operation_type, op_ne, standard_character_set,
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
    ActionNode, AssertionNode, BackReferenceNode, ChoiceNode, EndNode, Guard, GuardedAlternative, LoopChoiceNode,
    NegativeSubmatchSuccess, Node, Node_vtable, TextNode, UnanchoredAdvanceNode,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFolding_Mode, case_folding_mode};
use crate::src::strings::unicode::Utf16;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr;
use crate::src::zone::zone_list::ZoneList;

pub const kMaxCodePoint: u32 = 0x10ffff;

pub const kMaxUtf16CodeUnit: i32 = 0xffff;

pub const kMaxUtf16CodeUnitU: u32 = 0xffff;

impl Tree {
    // -------------------------------------------------------------------
    // Tree to graph conversion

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
            let zone = Compiler::zone(compiler);
            return Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
        }
        ((**(this as *const *const Tree_vtable)).ToNodeImpl)(this, compiler, on_success)
    }
}

impl Atom {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let elms = Zone::internal_New_T_102_41a51::<ZoneList<TextElement>>(
            zone,
            ZoneList::<TextElement>::internal_new_i32_Zone_ptr_73e29(1, zone),
        );
        ZoneList::<TextElement>::internal_Add_T_Zone_ptr_a1ac3(elms, &TextElement::FromAtom(this), zone);
        let result = Zone::internal_New_T_102_41a51::<TextNode>(
            zone,
            TextNode::new(elms, Compiler::read_backward(compiler), on_success, Compiler::flags(compiler)),
        );
        if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
            let backtrack = Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

impl Text {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let result = Zone::internal_New_T_102_41a51::<TextNode>(
            zone,
            TextNode::new(
                Self::elements(this),
                Compiler::read_backward(compiler),
                on_success,
                Compiler::flags(compiler),
            ),
        );
        if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
            let backtrack = Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        result as *mut Node
    }
}

pub unsafe fn CompareInverseRanges(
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
    range.to() == kMaxCodePoint
}

pub unsafe fn CompareRanges(ranges: *mut ZoneList<CharacterRange>, special_class: *const i32, mut length: i32) -> bool {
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
    /// recognizes a mangled standard set and just do { return set_.is_special(); }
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
    pub unsafe fn ctor(this: *mut Self, base: *mut ZoneList<CharacterRange>) {
        <base_SmallVector_fb147<CharacterRange, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).bmp_);
        <base_SmallVector_fb147<CharacterRange, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).lead_surrogates_,
        );
        <base_SmallVector_fb147<CharacterRange, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).trail_surrogates_,
        );
        <base_SmallVector_fb147<CharacterRange, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).non_bmp_);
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
            Self::AddRange(this, *ZoneList::<CharacterRange>::at(base, i));
            i += 1;
        }
    }

    pub unsafe fn AddRange(this: *mut Self, range: CharacterRange) {
        // Ends are all inclusive.
        const { assert!(0 < kLeadSurrogateStart - 1) };
        const { assert!(kLeadSurrogateStart - 1 + 1 == kLeadSurrogateStart) };
        const { assert!(kLeadSurrogateStart < kLeadSurrogateEnd) };
        const { assert!(kLeadSurrogateEnd + 1 == kTrailSurrogateStart) };
        const { assert!(kTrailSurrogateStart < kTrailSurrogateEnd) };
        const { assert!(kTrailSurrogateEnd + 1 == kTrailSurrogateEnd + 1) };
        const { assert!(kTrailSurrogateEnd + 1 < kNonBmpStart - 1) };
        const { assert!(kNonBmpStart - 1 + 1 == kNonBmpStart) };
        const { assert!(kNonBmpStart < kNonBmpEnd) };
        let kTargets: [*mut base_SmallVector_fb147<CharacterRange, 8>; 5] = [
            &raw mut (*this).bmp_,
            &raw mut (*this).lead_surrogates_,
            &raw mut (*this).trail_surrogates_,
            &raw mut (*this).bmp_,
            &raw mut (*this).non_bmp_,
        ];
        const {
            assert!(
                rt::len(UnicodeRangeSplitter_AddRange_kStarts.p()) as i32 as usize
                    == rt::len(UnicodeRangeSplitter_AddRange_kEnds.p())
            )
        };
        const { assert!(rt::len(UnicodeRangeSplitter_AddRange_kStarts.p()) as i32 as usize == size_of::<[i8; 5]>()) };
        for i in 0..UnicodeRangeSplitter_AddRange_kCount {
            if *(UnicodeRangeSplitter_AddRange_kStarts.p() as *const u32).offset(i as isize) > range.to() {
                break;
            }
            let from =
                (*(UnicodeRangeSplitter_AddRange_kStarts.p() as *const u32).offset(i as isize)).max(range.from());
            let to = (*(UnicodeRangeSplitter_AddRange_kEnds.p() as *const u32).offset(i as isize)).min(range.to());
            if from > to {
                continue;
            }
            <base_SmallVector_fb147<CharacterRange, 8>>::base_emplace_back_T_219_b70d1(
                *(&raw const kTargets as *const *mut base_SmallVector_fb147<CharacterRange, 8>).offset(i as isize),
                &mut CharacterRange::Range(from, to),
            );
        }
    }
}

pub static UnicodeRangeSplitter_AddRange_kStarts: rt::Const<[u32; 5]> =
    rt::Const::new([0, kLeadSurrogateStart, kTrailSurrogateStart, kTrailSurrogateEnd + 1, kNonBmpStart]);

pub static UnicodeRangeSplitter_AddRange_kEnds: rt::Const<[u32; 5]> =
    rt::Const::new([kLeadSurrogateStart - 1, kLeadSurrogateEnd, kTrailSurrogateEnd, kNonBmpStart - 1, kNonBmpEnd]);

pub const UnicodeRangeSplitter_AddRange_kCount: i32 = rt::len(UnicodeRangeSplitter_AddRange_kStarts.p()) as i32;

/// Translates between new and old V8-isms (SmallVector, ZoneList).
pub unsafe fn ToCanonicalZoneList(
    v: *const base_SmallVector_fb147<CharacterRange, 8>,
    zone: *mut Zone,
) -> *mut ZoneList<CharacterRange> {
    if <base_SmallVector_fb147<CharacterRange, 8>>::empty(v) {
        return std::ptr::null_mut::<ZoneList<CharacterRange>>();
    }
    let result = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
        zone,
        ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(
            <base_SmallVector_fb147<CharacterRange, 8>>::size(v) as i32,
            zone,
        ),
    );
    let mut i: usize = 0;
    while i < <base_SmallVector_fb147<CharacterRange, 8>>::size(v) {
        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
            result,
            <base_SmallVector_fb147<CharacterRange, 8>>::at_const(v, i),
            zone,
        );
        i += 1;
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
    rt::local!(grouped_by_leading, ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr);
    ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr::ctor_Zone_ptr(grouped_by_leading, zone, 0);
    let _grouped_by_leading = rt::guard(grouped_by_leading);
    let mut leading_with_full_trailing_range = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
        zone,
        ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(1, zone),
    );
    let AddRange = AddNonBmpSurrogatePairs_Lambda {
        grouped_by_leading,
        leading_with_full_trailing_range: &raw mut leading_with_full_trailing_range,
        zone: &raw const zone,
    };
    // First, create the grouped ranges.
    CharacterRange::Canonicalize(non_bmp);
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
        i += 1;
    }
    // Create the actual TextNode now that ranges are fully grouped.
    if !ZoneList::<CharacterRange>::is_empty(leading_with_full_trailing_range) {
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
    let mut begin_1 = unordered_map_u32_5c9f::begin(grouped_by_leading as *mut unordered_map_u32_5c9f);
    let end_1 = unordered_map_u32_5c9f::end(grouped_by_leading as *mut unordered_map_u32_5c9f);
    while !__Cr_op_eq_T_T_95895::<u32, *mut ZoneList<CharacterRange>>(begin_1, end_1) {
        let it = begin_1.op_deref() as *const pair_const_u32_acfb;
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
        __hash_map_iterator::<__hash_iterator_88c8>::op_inc(&raw mut begin_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNonBmpSurrogatePairs_Lambda {
    pub grouped_by_leading: *mut ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr,
    pub leading_with_full_trailing_range: *mut *mut ZoneList<CharacterRange>,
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
                ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                    *(*this).leading_with_full_trailing_range,
                    &CharacterRange::Range(from_l as u32, to_l as u32),
                    *(*this).zone,
                );
                return;
            }
            *unordered_map_u32_5c9f::op_index_u32_ref(
                (*this).grouped_by_leading as *mut unordered_map_u32_5c9f,
                &raw const leading_range,
            ) = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                *(*this).zone,
                ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, *(*this).zone),
            );
        }
        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
            *unordered_map_u32_5c9f::op_index_u32_ref(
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
    lookbehind: *mut ZoneList<CharacterRange>,
    match_: *mut ZoneList<CharacterRange>,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let match_node =
        TextNode::CreateForCharacterRanges(zone, match_, read_backward, on_success, Compiler::flags(compiler))
            as *mut Node;
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    rt::local!(lookaround, Lookaround_Builder);
    Lookaround_Builder::ctor(lookaround, false, match_node, compiler, stack_register, position_register, 0, 0);
    let negative_match = TextNode::CreateForCharacterRanges(
        zone,
        lookbehind,
        !read_backward,
        Lookaround_Builder::on_match_success(lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    Lookaround_Builder::ForMatch(lookaround, compiler, negative_match)
}

pub unsafe fn MatchAndNegativeLookaroundInReadDirection(
    compiler: *mut Compiler,
    match_: *mut ZoneList<CharacterRange>,
    lookahead: *mut ZoneList<CharacterRange>,
    on_success: *mut Node,
    read_backward: bool,
) -> *mut Node {
    let zone = Compiler::zone(compiler);
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    rt::local!(lookaround, Lookaround_Builder);
    Lookaround_Builder::ctor(lookaround, false, on_success, compiler, stack_register, position_register, 0, 0);
    let negative_match = TextNode::CreateForCharacterRanges(
        zone,
        lookahead,
        read_backward,
        Lookaround_Builder::on_match_success(lookaround),
        Compiler::flags(compiler),
    ) as *mut Node;
    let node = TextNode::CreateForCharacterRanges(
        zone,
        match_,
        read_backward,
        Lookaround_Builder::ForMatch(lookaround, compiler, negative_match),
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
    let match_: *mut Node = if Compiler::read_backward(compiler) {
        // Reading backward. Assert that reading forward, there is no trail
        // surrogate, and then backward match the lead surrogate.
        NegativeLookaroundAgainstReadDirectionAndMatch(compiler, trail_surrogates, lead_surrogates, on_success, true)
    } else {
        // Reading forward. Forward match the lead surrogate and assert that
        // no trail surrogate follows.
        MatchAndNegativeLookaroundInReadDirection(compiler, lead_surrogates, trail_surrogates, on_success, false)
    };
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
    let match_: *mut Node = if Compiler::read_backward(compiler) {
        // Reading backward. Backward match the trail surrogate and assert that no
        // lead surrogate precedes it.
        MatchAndNegativeLookaroundInReadDirection(compiler, trail_surrogates, lead_surrogates, on_success, true)
    } else {
        // Reading forward. Assert that reading backward, there is no lead
        // surrogate, and then forward match the trail surrogate.
        NegativeLookaroundAgainstReadDirectionAndMatch(compiler, lead_surrogates, trail_surrogates, on_success, false)
    };
    ChoiceNode::AddAlternative(result, GuardedAlternative::new(match_));
}

pub unsafe fn UnanchoredAdvance(compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
    // This implements ES2015 21.2.5.2.3, AdvanceStringIndex.
    let node = Zone::internal_New_T_102_41a51::<UnanchoredAdvanceNode>(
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
    pub unsafe fn AddUnicodeCaseEquivalents(ranges: *mut ZoneList<Self>, zone: *mut Zone) {
        // Micro-optimization to avoid passing large ranges to UnicodeSet::closeOver.
        // See also https://crbug.com/v8/6727.
        // TODO(jgruber): This only covers the special case of the {0,0x10FFFF} range,
        // which we use frequently internally. But large ranges can also easily be
        // created by the user. We might want to have a more general caching mechanism
        // for such ranges.
        if ZoneList::<Self>::length(ranges) == 1 && (*ZoneList::<Self>::at(ranges, 0)).IsEverything(kNonBmpEnd) {
            return;
        }
        // Use ICU to compute the case fold closure over the ranges.
        rt::local!(set, UnicodeSet);
        icu_78_ctor_cbc22(set);
        let _set = rt::guard(set);
        let mut i: i32 = 0;
        while i < ZoneList::<Self>::length(ranges) {
            add_i32(
                set,
                (*ZoneList::<Self>::at(ranges, i)).from() as i32,
                (*ZoneList::<Self>::at(ranges, i)).to() as i32,
            );
            i += 1;
        }
        // Clear the ranges list without freeing the backing store.
        ZoneList::<Self>::Rewind(ranges, 0);
        CaseFolding::CloseOver(set, case_folding_mode::kUnicode);
        let mut i: i32 = 0;
        while i < getRangeCount(set) {
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(
                ranges,
                &Self::Range(getRangeStart(set, i) as u32, getRangeEnd(set, i) as u32),
                zone,
            );
            i += 1;
        }
        // No errors and everything we collected have been ranges.
        Self::Canonicalize(ranges);
    }
}

impl ClassRanges {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        CharacterSet::Canonicalize(&raw mut (*this).set_);
        let zone = Compiler::zone(compiler);
        let mut ranges = Self::ranges(this, zone);
        let needs_case_folding =
            NeedsUnicodeCaseEquivalents(Compiler::flags(compiler)) && !Self::no_case_folding_needed(this);
        if needs_case_folding {
            CharacterRange::AddUnicodeCaseEquivalents(ranges, zone);
        }
        if !IsEitherUnicode(Compiler::flags(compiler))
            || Compiler::one_byte(compiler)
            || Self::contains_split_surrogate(this)
        {
            let result = Zone::New_TextNode(
                zone,
                this,
                Compiler::read_backward(compiler),
                on_success,
                Compiler::flags(compiler),
            );
            if Compiler::one_byte(compiler) && !TextNode::CanMatchLatin1(result, compiler) {
                let backtrack =
                    Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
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
            let negated = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                zone,
                ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, zone),
            );
            CharacterRange::Negate(ranges, negated, zone);
            ranges = negated;
        }
        if ZoneList::<CharacterRange>::length(ranges) == 0 {
            let backtrack = Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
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
        let result =
            Zone::internal_New_T_102_41a51::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
        rt::local!(splitter, UnicodeRangeSplitter);
        UnicodeRangeSplitter::ctor(splitter, ranges);
        let _splitter = rt::guard(splitter);
        AddBmpCharacters(compiler, result, on_success, splitter);
        AddNonBmpSurrogatePairs(compiler, result, on_success, splitter);
        AddLoneLeadSurrogates(compiler, result, on_success, splitter);
        AddLoneTrailSurrogates(compiler, result, on_success, splitter);
        if ZoneList::<CharacterRange>::length(ranges) > ClassRanges_ToNodeImpl_kMaxRangesToInline {
            Node::SetDoNotInline(result as *mut Node);
        }
        if ZoneList::<GuardedAlternative>::length(ChoiceNode::alternatives(result)) == 1 {
            return (*ZoneList::<GuardedAlternative>::at(ChoiceNode::alternatives(result), 0)).node();
        }
        result as *mut Node
    }
}

/// Arbitrary.
pub const ClassRanges_ToNodeImpl_kMaxRangesToInline: i32 = 32;

impl ClassSetOperand {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let size: i32 = (if Self::has_strings(this) {
            map_Vector_const_u32_40d0::size(Self::strings(this) as *const map_Vector_const_u32_40d0) as i32
        } else {
            0i32
        })
        .wrapping_add(if ZoneList::<CharacterRange>::is_empty(Self::ranges(this)) { 0 } else { 1 });
        if size == 0 {
            // If neither ranges nor strings are present, the operand is equal to an
            // empty range (matching nothing).
            let backtrack = Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
            return backtrack;
        }
        let alternatives = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            zone,
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(size, zone),
        );
        // Strings are sorted by length first (larger strings before shorter ones).
        // See the comment on CharacterClassStrings.
        // Empty strings (if present) are added after character ranges.
        let mut empty_string: *mut Tree = std::ptr::null_mut::<Tree>();
        if Self::has_strings(this) {
            let range_1 = Self::strings(this);
            let mut begin_1 = map_Vector_const_u32_40d0::begin(range_1 as *mut map_Vector_const_u32_40d0);
            let end_1 = map_Vector_const_u32_40d0::end(range_1 as *mut map_Vector_const_u32_40d0);
            while __Cr_op_ne_T_T_c0603::<
                base_Vector_d161b<u32>,
                *mut Tree,
                __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
            >(begin_1, end_1)
            {
                let string = *__map_iterator::<__tree_iterator_8fad>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
                if ((**(string.second as *const *const Tree_vtable)).IsEmpty)(string.second) {
                    empty_string = string.second;
                } else {
                    ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(alternatives, string.second, zone);
                }
                __map_iterator::<__tree_iterator_8fad>::op_inc(&raw mut begin_1);
            }
        }
        if !ZoneList::<CharacterRange>::is_empty(Self::ranges(this)) {
            // In unicode sets mode case folding has to be done at precise locations
            // (e.g. before building complements).
            // It is therefore the parsers responsibility to case fold (sub-) ranges
            // before creating ClassSetOperands.
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                alternatives,
                Zone::New_ClassRanges(
                    zone,
                    zone,
                    Self::ranges(this),
                    <Flags<u32>>::base_new_T_a7beb(ClassRanges::NO_CASE_FOLDING_NEEDED),
                ) as *mut Tree,
                zone,
            );
        }
        if !empty_string.is_null() {
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(alternatives, empty_string, zone);
        }
        let tree: *mut Tree = if size == 1 {
            *ZoneList::<*mut Tree>::first(alternatives)
        } else {
            Zone::New_Disjunction(zone, alternatives) as *mut Tree
        };
        let node = Tree::ToNode(tree, compiler, on_success);
        node
    }
}

impl ClassSetExpression {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
        let temp_ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            zone,
            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(4, zone),
        );
        let root = Self::ComputeExpression(this as *mut Tree, temp_ranges, zone);
        let node = Tree::ToNode(root as *mut Tree, compiler, on_success);
        node
    }
}

impl ClassSetOperand {
    pub unsafe fn Union(this: *mut Self, other: *mut Self, zone: *mut Zone) {
        ZoneList::<CharacterRange>::AddAll_ZoneList_CharacterRange_ref(Self::ranges(this), Self::ranges(other), zone);
        if Self::has_strings(other) {
            if (*this).strings_.is_null() {
                (*this).strings_ = Zone::internal_New_Zone_ptr_102_01757::<
                    base_Vector_d161b<u32>,
                    *mut Tree,
                    CharacterClassStringLess,
                >(zone, zone);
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
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) {
        CharacterRange::Intersect(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ZoneList_CharacterRange(Self::ranges(this), temp_ranges);
        ZoneList::<CharacterRange>::Rewind(temp_ranges, 0);
        if Self::has_strings(this) {
            if !Self::has_strings(other) {
                map_Vector_const_u32_40d0::clear(Self::strings(this) as *mut map_Vector_const_u32_40d0);
            } else {
                let mut iter = map_Vector_const_u32_40d0::begin(Self::strings(this) as *mut map_Vector_const_u32_40d0);
                while __Cr_op_ne_T_T_c0603::<
                    base_Vector_d161b<u32>,
                    *mut Tree,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >(
                    iter, map_Vector_const_u32_40d0::end(Self::strings(this) as *mut map_Vector_const_u32_40d0)
                ) {
                    if __Cr_op_eq_T_T_414b9::<
                        base_Vector_d161b<u32>,
                        *mut Tree,
                        __Cr___tree_node_c55ed<
                            __value_type_Vector_const_u32_Tree_ptr,
                            pair_const_Vector_const_u32_Tree_ptr,
                        >,
                    >(
                        map_Vector_const_u32_40d0::find_Vector_const_u32_ref(
                            Self::strings(other) as *mut map_Vector_const_u32_40d0,
                            &raw const (*__map_iterator::<__tree_iterator_8fad>::__Cr_op_arrow_const_f7497(
                                &raw const iter,
                            ))
                            .first,
                        ),
                        map_Vector_const_u32_40d0::end(Self::strings(other) as *mut map_Vector_const_u32_40d0),
                    ) {
                        iter = map_Vector_const_u32_40d0::erase(
                            Self::strings(this) as *mut map_Vector_const_u32_40d0,
                            iter,
                        );
                    } else {
                        __map_iterator::<__tree_iterator_8fad>::op_post_inc(&raw mut iter, 0);
                    }
                }
            }
        }
    }

    pub unsafe fn Subtract(
        this: *mut Self,
        other: *mut Self,
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) {
        CharacterRange::Subtract(Self::ranges(this), Self::ranges(other), temp_ranges, zone);
        swap_ZoneList_CharacterRange(Self::ranges(this), temp_ranges);
        ZoneList::<CharacterRange>::Rewind(temp_ranges, 0);
        if Self::has_strings(this) && Self::has_strings(other) {
            let mut iter = map_Vector_const_u32_40d0::begin(Self::strings(this) as *mut map_Vector_const_u32_40d0);
            while __Cr_op_ne_T_T_c0603::<
                base_Vector_d161b<u32>,
                *mut Tree,
                __Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>,
            >(
                iter, map_Vector_const_u32_40d0::end(Self::strings(this) as *mut map_Vector_const_u32_40d0)
            ) {
                if __Cr_op_ne_T_T_c0603::<
                    base_Vector_d161b<u32>,
                    *mut Tree,
                    __Cr___tree_node_c55ed<
                        __value_type_Vector_const_u32_Tree_ptr,
                        pair_const_Vector_const_u32_Tree_ptr,
                    >,
                >(
                    map_Vector_const_u32_40d0::find_Vector_const_u32_ref(
                        Self::strings(other) as *mut map_Vector_const_u32_40d0,
                        &raw const (*__map_iterator::<__tree_iterator_8fad>::__Cr_op_arrow_const_f7497(
                            &raw const iter,
                        ))
                        .first,
                    ),
                    map_Vector_const_u32_40d0::end(Self::strings(other) as *mut map_Vector_const_u32_40d0),
                ) {
                    iter =
                        map_Vector_const_u32_40d0::erase(Self::strings(this) as *mut map_Vector_const_u32_40d0, iter);
                } else {
                    __map_iterator::<__tree_iterator_8fad>::op_post_inc(&raw mut iter, 0);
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
    pub unsafe fn ComputeExpression(
        root: *mut Tree,
        temp_ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
    ) -> *mut ClassSetOperand {
        if ((**(root as *const *const Tree_vtable)).IsClassSetOperand)(root) {
            return ((**(root as *const *const Tree_vtable)).AsClassSetOperand)(root);
        }
        let node: *mut Self = ((**(root as *const *const Tree_vtable)).AsClassSetExpression)(root);
        let result = Self::ComputeExpression(*ZoneList::<*mut Tree>::at(Self::operands(node), 0), temp_ranges, zone);
        match Self::operation(node) {
            class_set_expression_operation_type::kUnion => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList::<*mut Tree>::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Union(result, op, zone);
                    i += 1;
                }
                CharacterRange::Canonicalize(ClassSetOperand::ranges(result));
            }
            class_set_expression_operation_type::kIntersection => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList::<*mut Tree>::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Intersect(result, op, temp_ranges, zone);
                    i += 1;
                }
            }
            class_set_expression_operation_type::kSubtraction => {
                let mut i: i32 = 1;
                while i < ZoneList::<*mut Tree>::length(Self::operands(node)) {
                    let op =
                        Self::ComputeExpression(*ZoneList::<*mut Tree>::at(Self::operands(node), i), temp_ranges, zone);
                    ClassSetOperand::Subtract(result, op, temp_ranges, zone);
                    i += 1;
                }
            }
            _ => {}
        }
        if Self::is_negated(node) {
            CharacterRange::Negate(ClassSetOperand::ranges(result), temp_ranges, zone);
            swap_ZoneList_CharacterRange(ClassSetOperand::ranges(result), temp_ranges);
            ZoneList::<CharacterRange>::Rewind(temp_ranges, 0);
            (*node).is_negated_ = false;
        }
        // Store the result as single operand of the current node.
        ZoneList::<*mut Tree>::Set(Self::operands(node), 0, result as *mut Tree);
        ZoneList::<*mut Tree>::Rewind(Self::operands(node), 1);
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

pub unsafe fn CaseFoldingMode(flags: Flags<i32>) -> CaseFolding_Mode {
    if IsEitherUnicode(flags) { case_folding_mode::kUnicode } else { case_folding_mode::kNonUnicode }
}

/// Use the matcher's case equivalence (see
/// TextNode::GetCaseIndependentLetters). Full case folding would, for example,
/// conflate U+017F and 's' under /i.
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
    // Case-sensitive equality already checked above.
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
    /// We can stable sort runs of atoms, since the order does not matter if they
    /// start with different characters.
    /// Returns true if any consecutive atoms were found.
    pub unsafe fn SortConsecutiveAtoms(this: *mut Self, compiler: *mut Compiler) -> bool {
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let mut found_consecutive_atoms = false;
        let mut i: i32 = 0;
        while i < length {
            while i < length {
                let alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if StartsWithAtom(alternative) {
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
                if !StartsWithAtom(alternative) {
                    break;
                }
                i += 1;
            }
            // Sort atoms to bring common prefixes together. A case-insensitive sort
            // must preserve the order of alternatives whose first characters are
            // equivalent: changing /is|I/ to /I|is/ would change the match result.
            if IsIgnoreCase(Compiler::flags(compiler)) {
                let mode = CaseFoldingMode(Compiler::flags(compiler));
                let compare_closure = Disjunction_SortConsecutiveAtoms_Lambda { mode };
                ZoneList::<*mut Tree>::StableSort_Lambda(
                    alternatives,
                    compare_closure,
                    first_atom as usize,
                    i.wrapping_sub(first_atom) as usize,
                );
            } else {
                ZoneList::<*mut Tree>::StableSort_fn(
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
    /// Optimizes ab|ac|az to a(?:b|c|d).
    pub unsafe fn RationalizeConsecutiveAtoms(this: *mut Self, compiler: *mut Compiler) {
        let zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let ignore_case = IsIgnoreCase(Compiler::flags(compiler));
        let mode = CaseFoldingMode(Compiler::flags(compiler));
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !StartsWithAtom(alternative) {
                let v_1 = write_posn;
                write_posn = v_1.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v_1) = *ZoneList::<*mut Tree>::at(alternatives, i);
                i += 1;
                continue;
            }
            let atom = FirstAtom(alternative);
            let common_prefix = *Atom::data(atom).at(0);
            let first_with_prefix = i;
            let mut prefix_length = Atom::length(atom);
            i = i.wrapping_add(1);
            while i < length {
                alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if !StartsWithAtom(alternative) {
                    break;
                }
                let alt_atom = FirstAtom(alternative);
                let new_prefix = *Atom::data(alt_atom).at(0);
                if !Equals(ignore_case, mode, new_prefix, common_prefix) {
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
                let alt_atom = FirstAtom(*ZoneList::<*mut Tree>::at(alternatives, first_with_prefix));
                let this_2 = *ZoneList::<*mut Tree>::at(alternatives, first_with_prefix);
                ((**(this_2 as *const *const Tree_vtable)).AsAtom)(this_2);
                let mut j: i32 = 1;
                while j < run_length && prefix_length > 1 {
                    let old_atom =
                        FirstAtom(*ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix)));
                    let mut k: i32 = 1;
                    while k < prefix_length {
                        if !CharAtEquals(ignore_case, mode, k, alt_atom, old_atom) {
                            prefix_length = k;
                            break;
                        }
                        k += 1;
                    }
                    j += 1;
                }
                let prefix = Zone::internal_New_T_102_41a51::<Atom>(
                    zone,
                    Atom::new(Atom::data(alt_atom).SubVector(0, prefix_length as usize)),
                );
                let pair = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
                    zone,
                    ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, zone),
                );
                ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(pair, prefix as *mut Tree, zone);
                let suffixes = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
                    zone,
                    ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(run_length, zone),
                );
                for j in 0..run_length {
                    let this_3 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                    if ((**(this_3 as *const *const Tree_vtable)).IsAtom)(this_3) {
                        let this_4 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_atom: *mut Atom = ((**(this_4 as *const *const Tree_vtable)).AsAtom)(this_4);
                        let len = Atom::length(old_atom);
                        if len == prefix_length {
                            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                                suffixes,
                                Zone::internal_New_T_102_41a51::<Empty>(zone, Empty::new()) as *mut Tree,
                                zone,
                            );
                        } else {
                            let suffix = Zone::internal_New_T_102_41a51::<Atom>(
                                zone,
                                Atom::new(Atom::data(old_atom).SubVector(prefix_length as usize, len as usize)),
                            ) as *mut Tree;
                            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(suffixes, suffix, zone);
                        }
                    } else {
                        let new_text = Zone::internal_New_T_102_41a51::<Text>(zone, Text::new(zone));
                        let this_5 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_with_prefix));
                        let old_text: *mut Text = ((**(this_5 as *const *const Tree_vtable)).AsText)(this_5);
                        let old_atom = Text::FirstAtom(old_text);
                        let len = Atom::length(old_atom);
                        if len != prefix_length {
                            let suffix = Zone::internal_New_T_102_41a51::<Atom>(
                                zone,
                                Atom::new(Atom::data(old_atom).SubVector(prefix_length as usize, len as usize)),
                            );
                            Text::AddElement(new_text, TextElement::FromAtom(suffix), zone);
                        }
                        let mut k: i32 = 1;
                        while k < ZoneList::<TextElement>::length(Text::elements(old_text)) {
                            Text::AddElement(new_text, *ZoneList::<TextElement>::at(Text::elements(old_text), k), zone);
                            k += 1;
                        }
                        if ZoneList::<TextElement>::length(Text::elements(new_text)) != 0 {
                            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(suffixes, new_text as *mut Tree, zone);
                        } else {
                            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                                suffixes,
                                Zone::internal_New_T_102_41a51::<Empty>(zone, Empty::new()) as *mut Tree,
                                zone,
                            );
                        }
                    }
                }
                ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                    pair,
                    Zone::New_Disjunction(zone, suffixes) as *mut Tree,
                    zone,
                );
                *ZoneList::<*mut Tree>::at(alternatives, {
                    let v_6 = write_posn;
                    write_posn = v_6.wrapping_add(1);
                    v_6
                }) = Zone::New_Alternative(zone, pair) as *mut Tree;
            } else {
                // Just copy any non-worthwhile alternatives.
                for j in first_with_prefix..i {
                    let v_7 = write_posn;
                    write_posn = v_7.wrapping_add(1);
                    *ZoneList::<*mut Tree>::at(alternatives, v_7) = *ZoneList::<*mut Tree>::at(alternatives, j);
                }
            }
        }
        ZoneList::<*mut Tree>::Rewind(alternatives, write_posn); // Trim end of array.
    }

    /// Optimizes b|c|z to [bcz].
    pub unsafe fn FixSingleCharacterDisjunctions(this: *mut Self, compiler: *mut Compiler) {
        let zone = Compiler::zone(compiler);
        let alternatives = Self::alternatives(this);
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let mut write_posn: i32 = 0;
        let mut i: i32 = 0;
        while i < length {
            let mut alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
            if !((**(alternative as *const *const Tree_vtable)).IsAtom)(alternative) {
                let v_1 = write_posn;
                write_posn = v_1.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v_1) = *ZoneList::<*mut Tree>::at(alternatives, i);
                i += 1;
                continue;
            }
            let atom: *mut Atom = ((**(alternative as *const *const Tree_vtable)).AsAtom)(alternative);
            if Atom::length(atom) != 1 {
                let v_2 = write_posn;
                write_posn = v_2.wrapping_add(1);
                *ZoneList::<*mut Tree>::at(alternatives, v_2) = *ZoneList::<*mut Tree>::at(alternatives, i);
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
                alternative = *ZoneList::<*mut Tree>::at(alternatives, i);
                if !((**(alternative as *const *const Tree_vtable)).IsAtom)(alternative) {
                    break;
                }
                let alt_atom: *mut Atom = ((**(alternative as *const *const Tree_vtable)).AsAtom)(alternative);
                if Atom::length(alt_atom) != 1 {
                    break;
                }
                contains_trail_surrogate |= Utf16::IsTrailSurrogate(*Atom::data(alt_atom).at(0) as i32);
                i += 1;
            }
            if i > first_in_run.wrapping_add(1) {
                // Found non-trivial run of single-character alternatives.
                let run_length = i.wrapping_sub(first_in_run);
                let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                    zone,
                    ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, zone),
                );
                for j in 0..run_length {
                    let this_3 = *ZoneList::<*mut Tree>::at(alternatives, j.wrapping_add(first_in_run));
                    let old_atom: *mut Atom = ((**(this_3 as *const *const Tree_vtable)).AsAtom)(this_3);
                    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                        ranges,
                        &CharacterRange::Singleton(*Atom::data(old_atom).at(0) as u32),
                        zone,
                    );
                }
                let mut class_ranges_flags = <Flags<u32>>::base_new_fa6b1();
                if IsEitherUnicode(flags) && contains_trail_surrogate {
                    class_ranges_flags = <Flags<u32>>::base_new_T_a7beb(ClassRanges::CONTAINS_SPLIT_SURROGATE);
                }
                *ZoneList::<*mut Tree>::at(alternatives, {
                    let v_4 = write_posn;
                    write_posn = v_4.wrapping_add(1);
                    v_4
                }) = Zone::New_ClassRanges(zone, zone, ranges, class_ranges_flags) as *mut Tree;
            } else {
                // Just copy any trivial alternatives.
                for j in first_in_run..i {
                    let v_5 = write_posn;
                    write_posn = v_5.wrapping_add(1);
                    *ZoneList::<*mut Tree>::at(alternatives, v_5) = *ZoneList::<*mut Tree>::at(alternatives, j);
                }
            }
        }
        ZoneList::<*mut Tree>::Rewind(alternatives, write_posn); // Trim end of array.
    }

    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let alternatives = Self::alternatives(this);
        if ZoneList::<*mut Tree>::length(alternatives) > 2 {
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
            if ZoneList::<*mut Tree>::length(alternatives) == 1 {
                return Tree::ToNode(*ZoneList::<*mut Tree>::at(alternatives, 0), compiler, on_success);
            }
        }
        let length = ZoneList::<*mut Tree>::length(alternatives);
        let result = Zone::internal_New_T_102_41a51::<ChoiceNode>(
            Compiler::zone(compiler),
            ChoiceNode::new(length, Compiler::flags(compiler), Compiler::zone(compiler)),
        );
        for i in 0..length {
            let alternative = GuardedAlternative::new(Tree::ToNode(
                *ZoneList::<*mut Tree>::at(alternatives, i),
                compiler,
                on_success,
            ));
            let this_1 = alternative.node() as *const Node;
            if !((**(this_1 as *const *const Node_vtable)).IsBacktrack)(this_1) {
                ChoiceNode::AddAlternative(result, alternative);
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
        let backtrack = Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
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

/// Desugar \b to (?<=\w)(?=\W)|(?<=\W)(?=\w) and
///         \B to (?<=\w)(?=\w)|(?<=\W)(?=\W)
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
    let zone = Compiler::zone(compiler);
    let word_range = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
        zone,
        ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, zone),
    );
    CharacterRange::AddClassEscape(standard_character_set::kWord, word_range, true, zone);
    let stack_register = Compiler::UnicodeLookaroundStackRegister(compiler);
    let position_register = Compiler::UnicodeLookaroundPositionRegister(compiler);
    let result =
        Zone::internal_New_T_102_41a51::<ChoiceNode>(zone, ChoiceNode::new(2, Compiler::flags(compiler), zone));
    // Add two choices. The (non-)boundary could start with a word or
    // a non-word-character.
    for i in 0..2i32 {
        let lookbehind_for_word = i == 0;
        let lookahead_for_word = (type_ == assertion_type::BOUNDARY) ^ lookbehind_for_word;
        // Look to the left.
        rt::local!(lookbehind, Lookaround_Builder);
        Lookaround_Builder::ctor(
            lookbehind,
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
            Lookaround_Builder::on_match_success(lookbehind),
            Compiler::flags(compiler),
        ) as *mut Node;
        // Look to the right.
        rt::local!(lookahead, Lookaround_Builder);
        Lookaround_Builder::ctor(
            lookahead,
            lookahead_for_word,
            Lookaround_Builder::ForMatch(lookbehind, compiler, backward),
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
            Lookaround_Builder::on_match_success(lookahead),
            Compiler::flags(compiler),
        ) as *mut Node;
        ChoiceNode::AddAlternative(
            result,
            GuardedAlternative::new(Lookaround_Builder::ForMatch(lookahead, compiler, forward)),
        );
    }
    result as *mut Node
}

impl Assertion {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let zone = Compiler::zone(compiler);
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
                rt::local!(lookahead, Lookaround_Builder);
                Lookaround_Builder::ctor(
                    lookahead,
                    true,
                    on_success,
                    compiler,
                    stack_pointer_register,
                    position_register,
                    0,
                    0,
                );
                let submatch_success = Lookaround_Builder::on_match_success(lookahead);
                // Alt A: \r\n atom then AT_END (inside the lookahead).
                let crlf_atom = Zone::internal_New_T_102_41a51::<Atom>(
                    zone,
                    Atom::new(
                        Zone::internal_CloneVector_T_149_8f0eb::<u16>(
                            zone,
                            base_ArrayVector_T_243_66e3b::<u16, 2>(Assertion_ToNodeImpl_kCrlf.p()),
                        )
                        .to_Vector_const_u16_u16(),
                    ),
                );
                let crlf_elms = Zone::internal_New_T_102_41a51::<ZoneList<TextElement>>(
                    zone,
                    ZoneList::<TextElement>::internal_new_i32_Zone_ptr_73e29(1, zone),
                );
                ZoneList::<TextElement>::internal_Add_T_Zone_ptr_a1ac3(
                    crlf_elms,
                    &TextElement::FromAtom(crlf_atom),
                    zone,
                );
                let crlf_at_end = AssertionNode::AtEnd(submatch_success, Compiler::flags(compiler));
                let crlf_matcher = Zone::internal_New_T_102_41a51::<TextNode>(
                    zone,
                    TextNode::new(crlf_elms, false, crlf_at_end as *mut Node, Compiler::flags(compiler)),
                );
                // Alt B: [LF CR LS PS] then AT_END.
                let lt_atom = Zone::internal_New_T_102_41a51::<ClassRanges>(
                    zone,
                    ClassRanges::new(standard_character_set::kLineTerminator),
                );
                let lt_at_end = AssertionNode::AtEnd(submatch_success, Compiler::flags(compiler));
                let lt_matcher =
                    Zone::New_TextNode(zone, lt_atom, false, lt_at_end as *mut Node, Compiler::flags(compiler));
                // Inner choice: CRLF first, then single LT.
                let inner_choice = Zone::internal_New_T_102_41a51::<ChoiceNode>(
                    zone,
                    ChoiceNode::new(2, Compiler::flags(compiler), zone),
                );
                ChoiceNode::AddAlternative(inner_choice, GuardedAlternative::new(crlf_matcher as *mut Node));
                ChoiceNode::AddAlternative(inner_choice, GuardedAlternative::new(lt_matcher as *mut Node));
                // Wrap inner choice in a positive lookahead.
                let lookahead_node = Lookaround_Builder::ForMatch(lookahead, compiler, inner_choice as *mut Node);
                // Outer choice: either the trailing-terminator lookahead matches, or
                // we're already at end-of-input.
                let result = Zone::internal_New_T_102_41a51::<ChoiceNode>(
                    zone,
                    ChoiceNode::new(2, Compiler::flags(compiler), zone),
                );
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
                let result = Zone::internal_New_T_102_41a51::<ChoiceNode>(
                    zone,
                    ChoiceNode::new(2, Compiler::flags(compiler), zone),
                );
                // Create a newline atom.
                let newline_ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                    zone,
                    ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(3, zone),
                );
                CharacterRange::AddClassEscape(standard_character_set::kLineTerminator, newline_ranges, false, zone);
                let submatch_success = ActionNode::PositiveSubmatchSuccess(
                    stack_pointer_register,
                    position_register,
                    /* No captures inside. */ 0,
                    /* Ignored if no captures. */ -1,
                    on_success,
                    Compiler::flags(compiler),
                );
                let newline_atom = Zone::internal_New_T_102_41a51::<ClassRanges>(
                    zone,
                    ClassRanges::new(standard_character_set::kLineTerminator),
                );
                let newline_matcher = Zone::New_TextNode(
                    zone,
                    newline_atom,
                    false,
                    submatch_success as *mut Node,
                    Compiler::flags(compiler),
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

/// Alt A: \r\n atom then AT_END (inside the lookahead).
pub static Assertion_ToNodeImpl_kCrlf: rt::Const<[u16; 2]> = rt::Const::new([13, b'\n' as u16]);

impl BackReference {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let mut backref_node = on_success;
        // Only one of the captures in the list can actually match. Since
        // back-references to unmatched captures are treated as empty, we can simply
        // create back-references to all possible captures.
        let range_1 = Self::captures(this);
        for capture in
            rt::values(ZoneList::<*mut Capture>::begin_const(range_1), ZoneList::<*mut Capture>::end_const(range_1))
        {
            Capture::set_is_backreferenced(capture);
            backref_node = Zone::internal_New_T_102_41a51::<BackReferenceNode>(
                Compiler::zone(compiler),
                BackReferenceNode::new(
                    Capture::StartRegister(Capture::index(capture)),
                    Capture::EndRegister(Capture::index(capture)),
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
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        on_success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModifiersScope {
    pub compiler_: *mut Compiler,
    pub previous_flags_: Flags<i32>,
}

impl rt::Destroy for ModifiersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModifiersScope) { ModifiersScope::dtor(this) }
}

impl ModifiersScope {
    #[inline]
    pub unsafe fn new(compiler: *mut Compiler, flags: Flags<i32>) -> Self {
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
        stack_pointer_register: i32,
        position_register: i32,
        capture_register_count: i32,
        capture_register_start: i32,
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
            let zone = Node::zone((*this).on_success_);
            (*this).on_match_success_ = Zone::internal_New_T_102_41a51::<NegativeSubmatchSuccess>(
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
            let zone = Node::zone((*this).on_success_);
            // We use a ChoiceNode to represent the negative lookaround. The first
            // alternative is the negative match. On success, the end node backtracks.
            // On failure, the second alternative is tried and leads to success.
            // NegativeLookaroundChoiceNode is a special ChoiceNode that ignores the
            // first exit when calculating quick checks.
            let choice_node = Zone::New_NegativeLookaroundChoiceNode(
                zone,
                GuardedAlternative::new(match_),
                GuardedAlternative::new((*this).on_success_),
                Compiler::flags(compiler),
                zone,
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
        let register_count = (*this).capture_count_.wrapping_mul(registers_per_capture);
        let register_start =
            register_of_first_capture.wrapping_add((*this).capture_from_.wrapping_mul(registers_per_capture));
        let was_reading_backward = Compiler::read_backward(compiler);
        Compiler::set_read_backward(compiler, Self::type_(this) == Self::LOOKBEHIND);
        rt::local!(builder, Lookaround_Builder);
        Lookaround_Builder::ctor(
            builder,
            Self::is_positive(this),
            on_success,
            compiler,
            stack_pointer_register,
            position_register,
            register_count,
            register_start,
        );
        let match_ = Tree::ToNode((*this).body_, compiler, Lookaround_Builder::on_match_success(builder));
        if ((**(match_ as *const *const Node_vtable)).IsBacktrack)(match_)
            && (Self::is_positive(this) || Compiler::IsRegExpTooBig(compiler))
        {
            Compiler::set_read_backward(compiler, was_reading_backward);
            return match_;
        }
        let result = Lookaround_Builder::ForMatch(builder, compiler, match_);
        Compiler::set_read_backward(compiler, was_reading_backward);
        result
    }
}

impl Capture {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        Self::ToNode(Self::body(this), compiler, on_success, this)
    }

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
            __Cr_swap_T_T_41_4e003::<i32>(&raw mut start_reg, &raw mut end_reg);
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
    /// TODO(jgruber): Consider moving this to a separate AST tree rewriter pass
    /// instead of sprinkling rewrites into the AST->Node conversion process.
    #[inline]
    pub unsafe fn MaybeRewrite(terms: *mut ZoneList<*mut Tree>, compiler: *mut Compiler) -> *mut ZoneList<*mut Tree> {
        let zone = Compiler::zone(compiler);
        let flags = Compiler::flags(compiler);
        let mut has_assertion = false;
        let mut needs_flattening = false;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(terms) {
            let t = *ZoneList::<*mut Tree>::at(terms, i);
            if ((**(t as *const *const Tree_vtable)).IsAssertion)(t) {
                has_assertion = true;
            } else if ((**(t as *const *const Tree_vtable)).IsAlternative)(t)
                || (((**(t as *const *const Tree_vtable)).IsGroup)(t)
                    && Group::flags(((**(t as *const *const Tree_vtable)).AsGroup)(t)).op_eq_Flags_ref(flags))
            {
                needs_flattening = true;
            }
            i += 1;
        }
        if !has_assertion && !needs_flattening {
            return terms;
        }
        let flattened = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            zone,
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(ZoneList::<*mut Tree>::length(terms), zone),
        );
        let mut seen_assertions: u32 = 0;
        let mut sequence_start_idx: i32 = -1;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Tree>::length(terms) {
            Self::AppendFlattenedAndFold(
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
    pub unsafe fn AppendFlattenedAndFold(
        list: *mut ZoneList<*mut Tree>,
        term: *mut Tree,
        flags: Flags<i32>,
        zone: *mut Zone,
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
                // Replace the current assertion sequence with a single node that always
                // fails.
                ZoneList::<*mut Tree>::Rewind(list, *sequence_start_idx);
                let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                    zone,
                    ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(0, zone),
                );
                ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                    list,
                    Zone::New_ClassRanges(zone, zone, ranges, <Flags<u32>>::base_new_fa6b1()) as *mut Tree,
                    zone,
                );
                return;
            }
            if *sequence_start_idx == -1 {
                *sequence_start_idx = ZoneList::<*mut Tree>::length(list);
            }
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(list, term, zone);
        } else if ((**(term as *const *const Tree_vtable)).IsAlternative)(term) {
            let alternative: *mut Alternative = ((**(term as *const *const Tree_vtable)).AsAlternative)(term);
            let nodes = Alternative::nodes(alternative);
            let mut i: i32 = 0;
            while i < ZoneList::<*mut Tree>::length(nodes) {
                Self::AppendFlattenedAndFold(
                    list,
                    *ZoneList::<*mut Tree>::at(nodes, i),
                    flags,
                    zone,
                    seen_assertions,
                    sequence_start_idx,
                );
                i += 1;
            }
        } else if ((**(term as *const *const Tree_vtable)).IsGroup)(term) {
            let group: *mut Group = ((**(term as *const *const Tree_vtable)).AsGroup)(term);
            if Group::flags(group).op_eq_Flags_ref(flags) {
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
                ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(list, term, zone);
            }
        } else {
            *seen_assertions = 0;
            *sequence_start_idx = -1;
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(list, term, zone);
        }
    }
}

impl Alternative {
    pub unsafe fn ToNodeImpl(this: *mut Self, compiler: *mut Compiler, on_success: *mut Node) -> *mut Node {
        let children = AssertionSequenceRewriter::MaybeRewrite(Self::nodes(this), compiler);
        let mut current = on_success;
        if Compiler::read_backward(compiler) {
            let mut i: i32 = 0;
            while i < ZoneList::<*mut Tree>::length(children) {
                current = Tree::ToNode(*ZoneList::<*mut Tree>::at(children, i), compiler, current);
                i += 1;
            }
        } else {
            let mut i = ZoneList::<*mut Tree>::length(children).wrapping_sub(1);
            while i >= 0 {
                current = Tree::ToNode(*ZoneList::<*mut Tree>::at(children, i), compiler, current);
                i -= 1;
            }
        }
        current
    }
}

pub unsafe fn AddClass(elmv: *const i32, mut elmc: i32, ranges: *mut ZoneList<CharacterRange>, zone: *mut Zone) {
    elmc = elmc.wrapping_sub(1);
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
            ranges,
            &CharacterRange::Range(
                *elmv.offset(i as isize) as u32,
                (*elmv.offset((i + 1) as isize)).wrapping_sub(1) as u32,
            ),
            zone,
        );
        i = i.wrapping_add(2);
    }
}

pub unsafe fn AddClassNegated(elmv: *const i32, mut elmc: i32, ranges: *mut ZoneList<CharacterRange>, zone: *mut Zone) {
    elmc = elmc.wrapping_sub(1);
    let mut last: u16 = 0;
    let mut i: i32 = 0;
    while i < elmc {
        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
            ranges,
            &CharacterRange::Range(last as u32, (*elmv.offset(i as isize)).wrapping_sub(1) as u32),
            zone,
        );
        last = *elmv.offset((i + 1) as isize) as u16;
        i = i.wrapping_add(2);
    }
    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
        ranges,
        &CharacterRange::Range(last as u32, kMaxCodePoint),
        zone,
    );
}

impl CharacterRange {
    pub unsafe fn AddClassEscape(
        standard_character_set: StandardCharacterSet,
        ranges: *mut ZoneList<Self>,
        add_unicode_case_equivalents: bool,
        zone: *mut Zone,
    ) {
        if add_unicode_case_equivalents
            && (standard_character_set == standard_character_set::kWord
                || standard_character_set == standard_character_set::kNotWord)
        {
            // See
            // https://tc39.es/ecma262/#sec-runtime-semantics-wordcharacters-abstract-operation
            // In case of unicode and ignore_case, we need to create the closure over
            // case equivalent characters before negating.
            let mut new_ranges = Zone::internal_New_T_102_41a51::<ZoneList<Self>>(
                zone,
                ZoneList::<Self>::internal_new_i32_Zone_ptr_73e29(2, zone),
            );
            AddClass(kWordRanges.p() as *const i32, kWordRangeCount, new_ranges, zone);
            Self::AddUnicodeCaseEquivalents(new_ranges, zone);
            if standard_character_set == standard_character_set::kNotWord {
                let negated = Zone::internal_New_T_102_41a51::<ZoneList<Self>>(
                    zone,
                    ZoneList::<Self>::internal_new_i32_Zone_ptr_73e29(2, zone),
                );
                Self::Negate(new_ranges, negated, zone);
                new_ranges = negated;
            }
            ZoneList::<Self>::AddAll_ZoneList_CharacterRange_ref(ranges, new_ranges, zone);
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
            // This is the set of characters matched by the $ and ^ symbols
            // in multiline mode.
            standard_character_set::kLineTerminator => {
                AddClass(kLineTerminatorRanges.p() as *const i32, kLineTerminatorRangeCount, ranges, zone);
            }
            standard_character_set::kNotLineTerminator => {
                AddClassNegated(kLineTerminatorRanges.p() as *const i32, kLineTerminatorRangeCount, ranges, zone);
            }
            // This is not a character range as defined by the spec but a
            // convenient shorthand for a character class that matches any
            // character.
            standard_character_set::kEverything => {
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(ranges, &Self::Everything(), zone);
            }
            _ => {}
        }
    }

    /// static
    /// Only for /i, not for /ui or /vi.
    pub unsafe fn AddCaseEquivalents(
        isolate: *mut Isolate,
        zone: *mut Zone,
        ranges: *mut ZoneList<Self>,
        is_one_byte: bool,
    ) {
        Self::Canonicalize(ranges);
        let range_count = ZoneList::<Self>::length(ranges);
        rt::local!(others, UnicodeSet);
        icu_78_ctor_cbc22(others);
        let _others = rt::guard(others);
        for i in 0..range_count {
            let range = *ZoneList::<Self>::at(ranges, i);
            let from = range.from();
            if from > kMaxUtf16CodeUnit as u32 {
                continue;
            }
            let mut to = range.to().min(kMaxUtf16CodeUnitU);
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
        rt::local!(already_added, UnicodeSet);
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
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(ranges, &Self::Singleton(from as u32), zone);
            } else {
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(ranges, &Self::Range(from as u32, to as u32), zone);
            }
            i += 1;
        }
    }

    pub unsafe fn IsCanonical(ranges: *const ZoneList<Self>) -> bool {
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
        if (*this).ranges_.is_null() {
            (*this).ranges_ = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                zone,
                ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, zone),
            );
            CharacterRange::AddClassEscape(
                *__Cr_optional_15d95::<i8>::__Cr_value_f7c19(&raw mut (*this).standard_set_type_),
                (*this).ranges_,
                false,
                zone,
            );
        }
        (*this).ranges_
    }
}

/// Move a number of elements in a zonelist to another position
/// in the same list. Handles overlapping source and target areas.
pub unsafe fn MoveRanges(list: *mut ZoneList<CharacterRange>, from: i32, to: i32, count: i32) {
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

pub unsafe fn InsertRangeInCanonicalList(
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
            MoveRanges(list, start_pos, start_pos + 1, count.wrapping_sub(start_pos));
        }
        *ZoneList::<CharacterRange>::at(list, start_pos) = insert;
        return count.wrapping_add(1);
    }
    if start_pos.wrapping_add(1) == end_pos {
        // Replace single existing range at position start_pos.
        let to_replace = *ZoneList::<CharacterRange>::at(list, start_pos);
        let new_from = to_replace.from().min(from) as i32;
        let new_to = to_replace.to().max(to) as i32;
        *ZoneList::<CharacterRange>::at(list, start_pos) = CharacterRange::Range(new_from as u32, new_to as u32);
        return count;
    }
    // Replace a number of existing ranges from start_pos to end_pos - 1.
    // Move the remaining ranges down.

    let new_from = (*ZoneList::<CharacterRange>::at(list, start_pos)).from().min(from) as i32;
    let new_to = (*ZoneList::<CharacterRange>::at(list, end_pos.wrapping_sub(1))).to().max(to) as i32;
    if end_pos < count {
        MoveRanges(list, end_pos, start_pos.wrapping_add(1), count.wrapping_sub(end_pos));
    }
    *ZoneList::<CharacterRange>::at(list, start_pos) = CharacterRange::Range(new_from as u32, new_to as u32);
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
    /// Convert range list to canonical form. The characters covered by the ranges
    /// will still be the same, but no character is in more than one range, and
    /// adjacent ranges are merged. The resulting list may be shorter than the
    /// original, but cannot be longer.
    pub unsafe fn Canonicalize(character_ranges: *mut ZoneList<Self>) {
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
            num_canonical = InsertRangeInCanonicalList(
                character_ranges,
                num_canonical,
                *ZoneList::<Self>::at(character_ranges, read),
            );
            read = read.wrapping_add(1);
            if read >= n {
                break;
            }
        }
        ZoneList::<Self>::Rewind(character_ranges, num_canonical);
    }

    /// Negate the contents of a character range in canonical form.
    pub unsafe fn Negate(ranges: *const ZoneList<Self>, negated_ranges: *mut ZoneList<Self>, zone: *mut Zone) {
        let range_count = ZoneList::<Self>::length(ranges);
        let mut from: u32 = 0;
        let mut i: i32 = 0;
        if range_count > 0 && (*ZoneList::<Self>::at(ranges, 0)).from() == 0 {
            from = (*ZoneList::<Self>::at(ranges, 0)).to().wrapping_add(1);
            i = 1;
        }
        while i < range_count {
            let range = *ZoneList::<Self>::at(ranges, i);
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(
                negated_ranges,
                &Self::Range(from, range.from().wrapping_sub(1)),
                zone,
            );
            from = range.to().wrapping_add(1);
            i += 1;
        }
        if from < Self::kMaxCodePoint as u32 {
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(
                negated_ranges,
                &Self::Range(from, Self::kMaxCodePoint as u32),
                zone,
            );
        }
    }

    /// Intersect the contents of two character ranges in canonical form.
    pub unsafe fn Intersect(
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
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(intersection, &Self::Range(from, to), zone);
            if to == (*ZoneList::<Self>::at(lhs, lhs_index)).to() {
                lhs_index = lhs_index.wrapping_add(1);
            } else {
                rhs_index = rhs_index.wrapping_add(1);
            }
        }
    }

    /// Whether two character ranges in canonical form intersect.
    pub unsafe fn Intersects(lhs: *const ZoneList<Self>, rhs: *const ZoneList<Self>) -> bool {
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
pub unsafe fn SafeAdvanceRange(range: *const ZoneList<CharacterRange>, index: *mut i32, from: *mut u32, to: *mut u32) {
    *index = (*index).wrapping_add(1);
    if *index < ZoneList::<CharacterRange>::length(range) {
        *from = (*ZoneList::<CharacterRange>::at(range, *index)).from();
        *to = (*ZoneList::<CharacterRange>::at(range, *index)).to();
    } else {
        *from = kMaxCodePoint + 1;
    }
}

impl CharacterRange {
    /// Subtract the contents of |to_remove| from the contents of |src|.
    pub unsafe fn Subtract(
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
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(result, &Self::Range(from, to), zone);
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
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(
                    result,
                    &Self::Range(from, remove_range.from().wrapping_sub(1)),
                    zone,
                );
                from = remove_range.to().wrapping_add(1);
                to_remove_index = to_remove_index.wrapping_add(1);
            } else if from < remove_range.from() {
                // (e) End current range.
                // |-------|
                //    |-------|
                to = remove_range.from().wrapping_sub(1);
                ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(result, &Self::Range(from, to), zone);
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
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(result, &Self::Range(from, to), zone);
        }
        src_index = src_index.wrapping_add(1);
        // Add remaining ranges after |to_remove| is exhausted.
        while src_index < ZoneList::<Self>::length(src) {
            ZoneList::<Self>::internal_Add_T_Zone_ptr_a1ac3(result, ZoneList::<Self>::at(src, src_index), zone);
            src_index = src_index.wrapping_add(1);
        }
    }

    /// Remove all ranges outside the one-byte range.
    pub unsafe fn ClampToOneByte(ranges: *mut ZoneList<Self>) {
        // Drop all ranges that don't contain one-byte code units, and clamp the last
        // range s.t. it likewise only contains one-byte code units. Note this relies
        // on `ranges` being canonicalized, i.e. sorted and non-overlapping.

        let mut n = ZoneList::<Self>::length(ranges);
        while n > 0 {
            let r = ZoneList::<Self>::at(ranges, n - 1);
            if (*r).from() <= CharacterRange_ClampToOneByte_max_char {
                (*r).to_ = (*r).to_.min(CharacterRange_ClampToOneByte_max_char);
                break;
            }
            n -= 1;
        }
        ZoneList::<Self>::Rewind(ranges, n);
    }
}

// Drop all ranges that don't contain one-byte code units, and clamp the last
// range s.t. it likewise only contains one-byte code units. Note this relies
// on `ranges` being canonicalized, i.e. sorted and non-overlapping.

pub const CharacterRange_ClampToOneByte_max_char: u32 = String_::kMaxOneByteCharCodeU;

impl CharacterRange {
    /// Checks if two ranges (both need to be canonical) are equal.
    pub unsafe fn Equals(lhs: *const ZoneList<Self>, rhs: *const ZoneList<Self>) -> bool {
        if ZoneList::<Self>::length(lhs) != ZoneList::<Self>::length(rhs) {
            return false;
        }
        for i in 0..ZoneList::<Self>::length(lhs) {
            if op_ne(*ZoneList::<Self>::at(lhs, i), *ZoneList::<Self>::at(rhs, i)) {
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
                let new_factor = this.saved_expansion_factor_.wrapping_mul(factor);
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
    pub unsafe fn ToNode(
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
        // > 0 and removed the atom if min was 0.  See AddQuantifierToAtom.

        // If we know that we cannot match zero length then things are a little
        // simpler since we don't need to make the special zero length match check
        // from step 2.1.  If the min and max are small we can unroll a little in
        // this case.
        if max == 0 {
            // This can happen due to recursion.
            return on_success;
        }
        let body_can_be_empty = ((**(body as *const *const Tree_vtable)).min_match)(body) == 0;
        let mut body_start_reg = Compiler::kNoRegister;
        let zone = Compiler::zone(compiler);
        let capture_registers: Interval = ((**(body as *const *const Tree_vtable)).CaptureRegisters)(
            body,
            &mut StackLimiter::new(Node::kRecursionBudget),
        );
        if !capture_registers.is_valid() {
            Compiler::SetRegExpTooBig(compiler);
            return Zone::New_EndNode(zone, EndNode::BACKTRACK, Compiler::flags(compiler), zone) as *mut Node;
        }
        // At the start of the next iteration of a quantifier the captures must be
        // cleared, so that /(?:x(.)?z){2}/ when applied to "xyzxz" captures ""
        // (rather than "y" from the first repeat). However, if the max number of
        // iterations is 1 then there is no 'next repeat' so we don't need to do this.
        let needs_capture_clearing = !capture_registers.is_empty() && max != 1;
        let want_unroll = Compiler::optimize(compiler) && (*v8_flags.p()).regexp_unroll.to_bool();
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
                    // Unroll the forced matches from 0 to min.  This can cause chains of
                    // TextNodes (which the parser does not generate).  These should be
                    // combined if it turns out they hinder good code generation.
                    for _ in 0..min {
                        answer = Tree::ToNode(body, compiler, answer);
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
                    for _ in 0..max {
                        let alternation = Zone::internal_New_T_102_41a51::<ChoiceNode>(
                            zone,
                            ChoiceNode::new(2, Compiler::flags(compiler), zone),
                        );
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
                    }
                    return answer;
                }
            }
        }
        let has_min = min > 0;
        let has_max = max < Tree::kInfinity;
        let needs_counter = has_min || has_max;
        let reg_ctr: i32 = if needs_counter { Compiler::AllocateRegister(compiler) } else { Compiler::kNoRegister };
        let center = Zone::internal_New_T_102_41a51::<LoopChoiceNode>(
            zone,
            LoopChoiceNode::new(
                ((**(body as *const *const Tree_vtable)).min_match)(body) == 0,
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
            let body_guard = Zone::internal_New_T_102_41a51::<Guard>(zone, Guard::new(reg_ctr, Guard::LT, max));
            GuardedAlternative::AddGuard(&raw mut body_alt, body_guard, zone);
        }
        let mut rest_alt = GuardedAlternative::new(on_success);
        if has_min {
            let rest_guard =
                Zone::internal_New_T_102_41a51::<Guard>(Compiler::zone(compiler), Guard::new(reg_ctr, Guard::GEQ, min));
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
// > 0 and removed the atom if min was 0.  See AddQuantifierToAtom.

/// If we know that we cannot match zero length then things are a little
/// simpler since we don't need to make the special zero length match check
/// from step 2.1.  If the min and max are small we can unroll a little in
/// this case.
/// Unroll (foo)+ and (foo){3,}
pub const Quantifier_ToNode_kMaxUnrolledMinMatches: i32 = 3;

/// Unroll (foo)? and (foo){x,3}
pub const Quantifier_ToNode_kMaxUnrolledMaxMatches: i32 = 3;

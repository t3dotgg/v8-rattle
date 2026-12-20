// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-parser.cc, src/regexp/regexp-parser.h

use crate::imports::{
    applyIntPropertyValue, closeOver, complement, ctor_i32_i32, getRangeCount, getRangeEnd, getRangeStart, getString,
    hasStrings, icu_78_ctor_UnicodeSet_ref_5b1ac, icu_78_ctor_cbc22, icu_78_size_const, isEmpty, next,
    removeAllStrings, strcmp, strncmp, u_foldCase_78, u_getPropertyEnum_78, u_getPropertyName_78,
    u_getPropertyValueEnum_78, u_getPropertyValueName_78,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_42b5};
use crate::lib::__utility::pair::pair_6a94;
use crate::lib::map::{
    __Cr_map_70abd, __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_Vector_const_u32_40d0,
};
use crate::lib::third_party::icu::source::common::unicode::uchar::{
    UCHAR_ALPHABETIC, UCHAR_ASCII_HEX_DIGIT, UCHAR_BASIC_EMOJI, UCHAR_BIDI_CONTROL, UCHAR_BIDI_MIRRORED, UCHAR_CASED,
    UCHAR_CASE_IGNORABLE, UCHAR_CHANGES_WHEN_CASEFOLDED, UCHAR_CHANGES_WHEN_CASEMAPPED, UCHAR_CHANGES_WHEN_LOWERCASED,
    UCHAR_CHANGES_WHEN_NFKC_CASEFOLDED, UCHAR_CHANGES_WHEN_TITLECASED, UCHAR_CHANGES_WHEN_UPPERCASED, UCHAR_DASH,
    UCHAR_DEFAULT_IGNORABLE_CODE_POINT, UCHAR_DEPRECATED, UCHAR_DIACRITIC, UCHAR_EMOJI, UCHAR_EMOJI_COMPONENT,
    UCHAR_EMOJI_KEYCAP_SEQUENCE, UCHAR_EMOJI_MODIFIER, UCHAR_EMOJI_MODIFIER_BASE, UCHAR_EMOJI_PRESENTATION,
    UCHAR_EXTENDED_PICTOGRAPHIC, UCHAR_EXTENDER, UCHAR_GENERAL_CATEGORY, UCHAR_GENERAL_CATEGORY_MASK,
    UCHAR_GRAPHEME_BASE, UCHAR_GRAPHEME_EXTEND, UCHAR_HEX_DIGIT, UCHAR_IDEOGRAPHIC, UCHAR_IDS_BINARY_OPERATOR,
    UCHAR_IDS_TRINARY_OPERATOR, UCHAR_ID_CONTINUE, UCHAR_ID_START, UCHAR_INVALID_CODE, UCHAR_JOIN_CONTROL,
    UCHAR_LOGICAL_ORDER_EXCEPTION, UCHAR_LOWERCASE, UCHAR_MATH, UCHAR_NONCHARACTER_CODE_POINT, UCHAR_PATTERN_SYNTAX,
    UCHAR_PATTERN_WHITE_SPACE, UCHAR_QUOTATION_MARK, UCHAR_RADICAL, UCHAR_REGIONAL_INDICATOR, UCHAR_RGI_EMOJI,
    UCHAR_RGI_EMOJI_FLAG_SEQUENCE, UCHAR_RGI_EMOJI_MODIFIER_SEQUENCE, UCHAR_RGI_EMOJI_TAG_SEQUENCE,
    UCHAR_RGI_EMOJI_ZWJ_SEQUENCE, UCHAR_SCRIPT, UCHAR_SCRIPT_EXTENSIONS, UCHAR_SOFT_DOTTED, UCHAR_S_TERM,
    UCHAR_TERMINAL_PUNCTUATION, UCHAR_UNIFIED_IDEOGRAPH, UCHAR_UPPERCASE, UCHAR_VARIATION_SELECTOR, UCHAR_WHITE_SPACE,
    UCHAR_XID_CONTINUE, UCHAR_XID_START, UProperty, UPropertyNameChoice, U_LONG_PROPERTY_NAME, U_SHORT_PROPERTY_NAME,
};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::third_party::icu::source::common::unicode::usetiter::UnicodeSetIterator;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_ZERO_ERROR};
use crate::opaque::__value_type_Capture_ptr_ZoneList_i32_ptr;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_kInlineSize_d423a, base_kInlineSize_ff5f3};
use crate::src::base::strings::HexValue;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::regexp::regexp::CompileData;
use crate::src::regexp::regexp_ast::{
    Assertion, Assertion_Type, Atom, BackReference, Capture, CharacterClassStringLess, CharacterRange, ClassRanges,
    ClassSetExpression, Empty, Group, Interval, Lookaround, Lookaround_Type, Quantifier, Quantifier_QuantifierType,
    StandardCharacterSet, Text, Tree, Tree_vtable, assertion_type, class_set_expression_operation_type,
    standard_character_set,
};
use crate::src::regexp::regexp_error::{Error, error};
use crate::src::regexp::regexp_flags::{IsDotAll, IsIgnoreCase, IsMultiline, IsUnicode, IsUnicodeSets, TryFlagFromChar};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler, kLeadSurrogateStart, kNonBmpStart, kTrailSurrogateEnd,
};
use crate::src::regexp::special_case::{CaseFolding, case_folding_mode};
use crate::src::strings::char_predicates::{IsDecimalDigit, IsIdentifierPart, IsIdentifierStart};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    CharacterClassStrings, SmallZoneVector, ZoneVector, internal_ZoneMap_b5bd3, op_eq_u16, op_lt_u16,
};
use crate::src::zone::zone_list::ZoneList;

/// Whether we're currently inside the ClassEscape production
/// (tc39.es/ecma262/#prod-annexB-CharacterEscape).
pub type InClassEscapeState = i32;
pub mod in_class_escape_state {
    pub const kInClass: i32 = 0;
    pub const kNotInClass: i32 = 1;
}

/// The production used to derive ClassSetOperand.
pub type ClassSetOperandType = i32;
pub mod class_set_operand_type {
    pub const kClassSetCharacter: i32 = 0;
    pub const kClassStringDisjunction: i32 = 1;
    pub const kNestedClass: i32 = 2;
    /// \ CharacterClassEscape is a special nested class,
    /// as we can fold it directly into another range.
    pub const kCharacterClassEscape: i32 = 3;
    pub const kClassSetRange: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilder_0 {
    pub zone_: *mut Zone,
    pub flags_: Flags<i32>,
    pub characters_: *mut ZoneList<u16>,
    pub terms_: *mut SmallZoneVector<*mut Tree, 8>,
    pub text_: SmallZoneVector<*mut Tree, 8>,
}

impl TextBuilder_0 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        terms_storage: *mut SmallZoneVector<*mut Tree, 8>,
        flags: Flags<i32>,
    ) {
        (*this).zone_ = zone;
        (*this).flags_ = flags;
        (*this).characters_ = std::ptr::null_mut::<ZoneList<u16>>();
        (*this).terms_ = terms_storage;
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).text_, zone);
    }

    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase((*this).flags_) }

    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode((*this).flags_) || IsUnicodeSets((*this).flags_)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    pub unsafe fn FlushCharacters(this: *mut Self) {
        if !(*this).characters_.is_null() {
            let mut atom = Zone::internal_New_T_102_41a51::<Atom>(
                Self::zone(this),
                Atom::new(ZoneList::<u16>::ToConstVector((*this).characters_)),
            ) as *mut Tree;
            (*this).characters_ = std::ptr::null_mut::<ZoneList<u16>>();
            base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
                &raw mut (*this).text_.base,
                &raw mut atom,
            );
        }
    }

    pub unsafe fn FlushText(this: *mut Self) {
        Self::FlushCharacters(this);
        let num_text = base_SmallVector_cb3a9::<*mut Tree, 8>::size(&raw const (*this).text_.base);
        if num_text == 0 {
            return;
        } else if num_text == 1 {
            base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
                (*this).terms_ as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                base_SmallVector_cb3a9::<*mut Tree, 8>::back(&raw mut (*this).text_.base),
            );
        } else {
            let mut text = Zone::internal_New_T_102_41a51::<Text>(Self::zone(this), Text::new(Self::zone(this)));
            for i in 0..num_text {
                let this_1 = *base_SmallVector_cb3a9::<*mut Tree, 8>::op_index(&raw mut (*this).text_.base, i);
                ((**(this_1 as *const *const Tree_vtable)).AppendToText)(this_1, text, Self::zone(this));
            }
            base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_3beb1::<Text>(
                (*this).terms_ as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                &raw mut text,
            );
        }
        base_SmallVector_cb3a9::<*mut Tree, 8>::clear(&raw mut (*this).text_.base);
    }

    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        if Self::NeedsDesugaringForIgnoreCase(this, c as u32) {
            Self::AddClassRangesForDesugaring(this, c as u32);
            return;
        }
        if (*this).characters_.is_null() {
            (*this).characters_ = Zone::internal_New_T_102_41a51::<ZoneList<u16>>(
                Self::zone(this),
                ZoneList::<u16>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
            );
        }
        ZoneList::<u16>::internal_Add_T_Zone_ptr_b3f8d((*this).characters_, c, Self::zone(this));
    }

    pub unsafe fn AddUnicodeCharacter(this: *mut Self, c: u32) {
        if c > Utf16::kMaxNonSurrogateCharCode {
            if Self::NeedsDesugaringForIgnoreCase(this, c) {
                Self::AddClassRangesForDesugaring(this, c);
            } else {
                let mut surrogate_pair = ZoneList::<u16>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this));
                ZoneList::<u16>::internal_Add_T_Zone_ptr_b3f8d(
                    &raw mut surrogate_pair,
                    Utf16::LeadSurrogate(c),
                    Self::zone(this),
                );
                ZoneList::<u16>::internal_Add_T_Zone_ptr_b3f8d(
                    &raw mut surrogate_pair,
                    Utf16::TrailSurrogate(c),
                    Self::zone(this),
                );
                let atom = Zone::internal_New_T_102_41a51::<Atom>(
                    Self::zone(this),
                    Atom::new(ZoneList::<u16>::ToConstVector(&raw const surrogate_pair)),
                );
                Self::AddAtom(this, atom as *mut Tree);
            }
        } else if Self::IsUnicodeMode(this) && (Utf16::IsLeadSurrogate(c as i32) || Utf16::IsTrailSurrogate(c as i32)) {
            Self::AddClassRangesForDesugaring(this, c);
        } else {
            Self::AddCharacter(this, c as u16);
        }
    }

    pub unsafe fn AddClassRanges(this: *mut Self, cr: *mut ClassRanges) {
        if Self::NeedsDesugaringForUnicode(this, cr) {
            // With /u or /v, character class needs to be desugared, so it
            // must be a standalone term instead of being part of a Text.
            Self::AddTerm(this, cr as *mut Tree);
        } else {
            Self::AddAtom(this, cr as *mut Tree);
        }
    }

    pub unsafe fn AddClassRangesForDesugaring(this: *mut Self, c: u32) {
        Self::AddTerm(
            this,
            Zone::New_ClassRanges(
                Self::zone(this),
                Self::zone(this),
                CharacterRange::List(Self::zone(this), CharacterRange::Singleton(c)),
                <Flags<u32>>::base_new_fa6b1(),
            ) as *mut Tree,
        );
    }

    pub unsafe fn AddAtom(this: *mut Self, mut atom: *mut Tree) {
        Self::FlushCharacters(this);
        base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
            &raw mut (*this).text_.base,
            &raw mut atom,
        );
    }

    pub unsafe fn AddTerm(this: *mut Self, mut term: *mut Tree) {
        Self::FlushText(this);
        base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
            (*this).terms_ as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
            &raw mut term,
        );
    }

    pub unsafe fn NeedsDesugaringForUnicode(this: *mut Self, cc: *mut ClassRanges) -> bool {
        if !Self::IsUnicodeMode(this) {
            return false;
        }
        // TODO(yangguo): we could be smarter than this. Case-insensitivity does not
        // necessarily mean that we need to desugar. It's probably nicer to have a
        // separate pass to figure out unicode desugarings.
        if Self::ignore_case(this) {
            return true;
        }
        let mut ranges = ClassRanges::ranges(cc, Self::zone(this));
        CharacterRange::Canonicalize(ranges);
        if ClassRanges::is_negated(cc) {
            let negated_ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                Self::zone(this),
                ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(
                    ZoneList::<CharacterRange>::length(ranges),
                    Self::zone(this),
                ),
            );
            CharacterRange::Negate(ranges, negated_ranges, Self::zone(this));
            ranges = negated_ranges;
        }
        let mut i = ZoneList::<CharacterRange>::length(ranges).wrapping_sub(1);
        while i >= 0 {
            let from = (*ZoneList::<CharacterRange>::at(ranges, i)).from();
            let to = (*ZoneList::<CharacterRange>::at(ranges, i)).to();
            // Check for non-BMP characters.
            if to >= kNonBmpStart {
                return true;
            }
            // Check for lone surrogates.
            if from <= kTrailSurrogateEnd && to >= kLeadSurrogateStart {
                return true;
            }
            i -= 1;
        }
        false
    }

    /// Desugar supplementary characters with case equivalents and BMP characters
    /// with supplementary equivalents. Other atoms are folded during code
    /// generation.
    pub unsafe fn NeedsDesugaringForIgnoreCase(this: *mut Self, c: u32) -> bool {
        if Self::IsUnicodeMode(this) && Self::ignore_case(this) {
            if c <= Utf16::kMaxNonSurrogateCharCode {
                return CaseFolding::HasSupplementaryEquivalents(c as u16);
            }
            rt::local!(set, UnicodeSet);
            ctor_i32_i32(set, c as i32, c as i32);
            let _set = rt::guard(set);
            CaseFolding::CloseOver(set, case_folding_mode::kUnicode);
            return icu_78_size_const(set) > 1;
        }
        // In the case where ICU is not included, we act as if the unicode flag is
        // not set, and do not desugar.
        false
    }

    pub unsafe fn PopLastAtom(this: *mut Self) -> *mut Tree {
        let mut atom = std::ptr::null_mut::<Tree>();
        if !(*this).characters_.is_null() {
            let mut char_vector = ZoneList::<u16>::ToConstVector((*this).characters_);
            let num_chars = char_vector.length();
            if num_chars > 1 {
                let prefix = char_vector.SubVector(0, (num_chars - 1) as usize);
                base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_3beb1::<Atom>(
                    &raw mut (*this).text_.base,
                    &mut Zone::internal_New_T_102_41a51::<Atom>(Self::zone(this), Atom::new(prefix)),
                );
                char_vector = char_vector.SubVector((num_chars - 1) as usize, num_chars as usize);
            }
            (*this).characters_ = std::ptr::null_mut::<ZoneList<u16>>();
            atom = Zone::internal_New_T_102_41a51::<Atom>(Self::zone(this), Atom::new(char_vector)) as *mut Tree;
            return atom;
        } else if !base_SmallVector_cb3a9::<*mut Tree, 8>::empty(&raw const (*this).text_.base) {
            atom = *base_SmallVector_cb3a9::<*mut Tree, 8>::back(&raw mut (*this).text_.base);
            base_SmallVector_cb3a9::<*mut Tree, 8>::pop_back(&raw mut (*this).text_.base, 1);
            return atom;
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree {
        Self::FlushText(this);
        let number_of_terms =
            base_SmallVector_cb3a9::<*mut Tree, 8>::size((*this).terms_ as *const base_SmallVector_cb3a9<*mut Tree, 8>);
        if number_of_terms == 0 {
            return Zone::internal_New_T_102_41a51::<Empty>(Self::zone(this), Empty::new()) as *mut Tree;
        }
        if number_of_terms == 1 {
            return *base_SmallVector_cb3a9::<*mut Tree, 8>::back(
                (*this).terms_ as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
            );
        }
        Zone::New_Alternative(
            Self::zone(this),
            Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
                Self::zone(this),
                ZoneList::<*mut Tree>::new(
                    base_VectorOf_T_usize_249_a1b3f::<*mut Tree>(
                        base_SmallVector_cb3a9::<*mut Tree, 8>::begin(
                            (*this).terms_ as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                        ),
                        base_SmallVector_cb3a9::<*mut Tree, 8>::size(
                            (*this).terms_ as *const base_SmallVector_cb3a9<*mut Tree, 8>,
                        ),
                    )
                    .to_Vector_const_Tree_ptr_Tree_ptr(),
                    Self::zone(this),
                ),
            ),
        ) as *mut Tree
    }
}

/// In Verify Syntax mode, all TextBuilder functions are a no-op.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilder_1 {
    pub _empty: u8,
}

impl TextBuilder_1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, terms_storage: *mut SmallZoneVector<*mut Tree, 8>, flags: Flags<i32>) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }
}

/// Result type for character class set operation.
/// When mode is kBuildAST, it tracks both the generated AST subtree and whether
/// the class operand/expression may contain multi-character strings.
/// When mode is kVerifySyntax, AST building is skipped completely (`tree` is a
/// `constexpr nullptr`), avoiding allocation of AST nodes while continuing to
/// propagate `may_contain_strings` to enforce early syntax errors (such as
/// forbidding negated character classes containing strings, e.g.
/// `/[^\q{foo}]/v`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetResult_0 {
    pub tree: *mut Tree,
    pub may_contain_strings: bool,
    pub success: bool,
}

impl ClassSetResult_0 {
    /// Allow implicit construction to support ReportError, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(t: *mut Tree, mcs: bool) -> Self { Self { tree: t, may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn Failure() -> Self { Self::new_bool(std::ptr::null_mut::<Tree>(), false, false) }

    #[inline]
    pub unsafe fn new_bool(t: *mut Tree, mcs: bool, succ: bool) -> Self {
        Self { tree: t, may_contain_strings: mcs, success: succ }
    }
}

/// Specialization for mode = kVerifySyntax: avoids AST tree storage entirely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetResult_1 {
    pub may_contain_strings: bool,
    pub success: bool,
}

pub static ClassSetResult_1_tree: rt::Const<*mut Tree> = rt::Const::new(std::ptr::null_mut::<Tree>());

impl ClassSetResult_1 {
    #[inline]
    pub unsafe fn new(mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    /// Allow implicit construction to support ReportError, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_Tree_ptr(t: *mut Tree, mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn Failure() -> Self { Self::new_bool(false, false) }

    #[inline]
    pub unsafe fn new_bool(mcs: bool, succ: bool) -> Self { Self { may_contain_strings: mcs, success: succ } }
}

/// Accumulates RegExp atoms and assertions into lists of terms and alternatives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_0 {
    pub zone_: *mut Zone,
    pub pending_empty_: bool,
    pub flags_: Flags<i32>,
    pub terms_: SmallZoneVector<*mut Tree, 8>,
    pub alternatives_: SmallZoneVector<*mut Tree, 8>,
    pub text_builder_: TextBuilder_0,
}

impl Builder_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, flags: Flags<i32>) {
        (*this).zone_ = zone;
        (*this).pending_empty_ = false;
        (*this).flags_ = flags;
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).terms_, zone);
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).alternatives_, zone);
        TextBuilder_0::ctor(&raw mut (*this).text_builder_, zone, &raw mut (*this).terms_, flags);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32> { (*this).flags_ }

    #[inline]
    pub unsafe fn multiline(this: *const Self) -> bool { IsMultiline((*this).flags_) }

    #[inline]
    pub unsafe fn dotall(this: *const Self) -> bool { IsDotAll((*this).flags_) }

    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode((*this).flags_) || IsUnicodeSets((*this).flags_)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn text_builder(this: *mut Self) -> *mut TextBuilder_0 { &raw mut (*this).text_builder_ }

    pub unsafe fn FlushText(this: *mut Self) { TextBuilder_0::FlushText(Self::text_builder(this)); }

    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        (*this).pending_empty_ = false;
        TextBuilder_0::AddCharacter(Self::text_builder(this), c);
    }

    pub unsafe fn AddUnicodeCharacter(this: *mut Self, c: u32) {
        (*this).pending_empty_ = false;
        TextBuilder_0::AddUnicodeCharacter(Self::text_builder(this), c);
    }

    /// "Adds" an empty expression. Does nothing except consume a
    /// following quantifier
    pub unsafe fn AddEmpty(this: *mut Self) { (*this).pending_empty_ = true; }

    pub unsafe fn AddClassRanges(this: *mut Self, cc: *mut ClassRanges) {
        (*this).pending_empty_ = false;
        TextBuilder_0::AddClassRanges(Self::text_builder(this), cc);
    }

    pub unsafe fn AddAtom(this: *mut Self, mut term: *mut Tree) {
        if !term.is_null() && ((**(term as *const *const Tree_vtable)).IsEmpty)(term) {
            Self::AddEmpty(this);
            return;
        }
        (*this).pending_empty_ = false;
        if ((**(term as *const *const Tree_vtable)).IsTextElement)(term) {
            TextBuilder_0::AddAtom(Self::text_builder(this), term);
        } else {
            Self::FlushText(this);
            base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
                &raw mut (*this).terms_.base,
                &raw mut term,
            );
        }
    }

    pub unsafe fn AddTerm(this: *mut Self, mut term: *mut Tree) {
        (*this).pending_empty_ = false;
        if ((**(term as *const *const Tree_vtable)).IsTextElement)(term) {
            TextBuilder_0::AddTerm(Self::text_builder(this), term);
        } else {
            Self::FlushText(this);
            base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
                &raw mut (*this).terms_.base,
                &raw mut term,
            );
        }
    }

    pub unsafe fn AddAssertion(this: *mut Self, mut assert_: *mut Tree) {
        (*this).pending_empty_ = false;
        Self::FlushText(this);
        base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
            &raw mut (*this).terms_.base,
            &raw mut assert_,
        );
    }

    /// '|'
    pub unsafe fn NewAlternative(this: *mut Self) { Self::FlushTerms(this); }

    pub unsafe fn FlushTerms(this: *mut Self) {
        Self::FlushText(this);
        let num_terms = base_SmallVector_cb3a9::<*mut Tree, 8>::size(&raw const (*this).terms_.base);
        let mut alternative: *mut Tree = if num_terms == 0 {
            Zone::internal_New_T_102_41a51::<Empty>(Self::zone(this), Empty::new()) as *mut Tree
        } else if num_terms == 1 {
            *base_SmallVector_cb3a9::<*mut Tree, 8>::back(&raw mut (*this).terms_.base)
        } else {
            Zone::New_Alternative(
                Self::zone(this),
                Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
                    Self::zone(this),
                    ZoneList::<*mut Tree>::new(
                        base_VectorOf_T_usize_249_a1b3f::<*mut Tree>(
                            base_SmallVector_cb3a9::<*mut Tree, 8>::begin(&raw mut (*this).terms_.base),
                            base_SmallVector_cb3a9::<*mut Tree, 8>::size(&raw const (*this).terms_.base),
                        )
                        .to_Vector_const_Tree_ptr_Tree_ptr(),
                        Self::zone(this),
                    ),
                ),
            ) as *mut Tree
        };
        base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
            &raw mut (*this).alternatives_.base,
            &raw mut alternative,
        );
        base_SmallVector_cb3a9::<*mut Tree, 8>::clear(&raw mut (*this).terms_.base);
    }

    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree {
        Self::FlushTerms(this);
        let num_alternatives = base_SmallVector_cb3a9::<*mut Tree, 8>::size(&raw const (*this).alternatives_.base);
        if num_alternatives == 0 {
            return Zone::internal_New_T_102_41a51::<Empty>(Self::zone(this), Empty::new()) as *mut Tree;
        }
        if num_alternatives == 1 {
            return *base_SmallVector_cb3a9::<*mut Tree, 8>::back(&raw mut (*this).alternatives_.base);
        }
        Zone::New_Disjunction(
            Self::zone(this),
            Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
                Self::zone(this),
                ZoneList::<*mut Tree>::new(
                    base_VectorOf_T_usize_249_a1b3f::<*mut Tree>(
                        base_SmallVector_cb3a9::<*mut Tree, 8>::begin(&raw mut (*this).alternatives_.base),
                        base_SmallVector_cb3a9::<*mut Tree, 8>::size(&raw const (*this).alternatives_.base),
                    )
                    .to_Vector_const_Tree_ptr_Tree_ptr(),
                    Self::zone(this),
                ),
            ),
        ) as *mut Tree
    }

    pub unsafe fn AddQuantifierToAtom(
        this: *mut Self,
        min: i32,
        max: i32,
        index: i32,
        quantifier_type: Quantifier_QuantifierType,
    ) -> bool {
        if (*this).pending_empty_ {
            (*this).pending_empty_ = false;
            return true;
        }
        let mut atom = TextBuilder_0::PopLastAtom(Self::text_builder(this));
        if !atom.is_null() {
            Self::FlushText(this);
        } else if !base_SmallVector_cb3a9::<*mut Tree, 8>::empty(&raw const (*this).terms_.base) {
            atom = *base_SmallVector_cb3a9::<*mut Tree, 8>::back(&raw mut (*this).terms_.base);
            base_SmallVector_cb3a9::<*mut Tree, 8>::pop_back(&raw mut (*this).terms_.base, 1);
            if ((**(atom as *const *const Tree_vtable)).IsLookaround)(atom) {
                // With /u or /v, lookarounds are not quantifiable.
                if Self::IsUnicodeMode(this) {
                    return false;
                }
                // Lookbehinds are not quantifiable.
                if Lookaround::type_(((**(atom as *const *const Tree_vtable)).AsLookaround)(atom))
                    == Lookaround::LOOKBEHIND
                {
                    return false;
                }
            }
            if ((**(atom as *const *const Tree_vtable)).max_match)(atom) == 0 {
                // Guaranteed to only match an empty string.
                if min == 0 {
                    return true;
                }
                base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_08e09(
                    &raw mut (*this).terms_.base,
                    &raw mut atom,
                );
                return true;
            }
        } else {
            // Only call immediately after adding an atom or character!
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        base_SmallVector_cb3a9::<*mut Tree, 8>::base_emplace_back_T_219_3beb1::<Quantifier>(
            &raw mut (*this).terms_.base,
            &mut Zone::internal_New_T_102_41a51::<Quantifier>(
                Self::zone(this),
                Quantifier::new(min, max, quantifier_type, index, atom),
            ),
        );
        true
    }
}

/// Zero-storage Builder specialization for syntax verification mode
/// (ParseMode::kVerifySyntax). Discards AST node construction while maintaining
/// state flags necessary for syntax rules (e.g. tracking quantifiers following
/// lookaround assertions).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_1 {
    /// State tracking to validate quantifier restrictions on lookaround assertions
    /// during syntax verification (ParseMode::kVerifySyntax) when AST terms are
    /// not stored.
    pub last_term_is_lookaround_: bool,
    pub last_lookaround_type_: Lookaround_Type,
    pub flags_: Flags<i32>,
}

impl Builder_1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, flags: Flags<i32>) -> Self {
        Self { last_term_is_lookaround_: false, last_lookaround_type_: Lookaround::LOOKAHEAD, flags_: flags }
    }

    #[inline]
    pub unsafe fn AddCharacter(this: *mut Self, character: u16) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn AddUnicodeCharacter(this: *mut Self, character: u32) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn AddEmpty(this: *mut Self) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn AddClassRanges(this: *mut Self, cc: *mut ClassRanges) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn AddAtom(this: *mut Self, term: *mut Tree) {
        if !term.is_null() && ((**(term as *const *const Tree_vtable)).IsEmpty)(term) {
            Self::AddEmpty(this);
            return;
        }
        // Use AddLookaround in VerifySyntax mode instead of AddAtom for
        // lookarounds.
        (*this).last_term_is_lookaround_ = false;
    }

    #[inline]
    pub unsafe fn AddLookaround(this: *mut Self, type_: Lookaround_Type) {
        (*this).last_term_is_lookaround_ = true;
        (*this).last_lookaround_type_ = type_;
    }

    #[inline]
    pub unsafe fn AddTerm(this: *mut Self, term: *mut Tree) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn AddAssertion(this: *mut Self, assert_: *mut Tree) { (*this).last_term_is_lookaround_ = false; }

    #[inline]
    pub unsafe fn NewAlternative(this: *mut Self) { (*this).last_term_is_lookaround_ = false; }

    /// Used during syntax verification (ParseMode::kVerifySyntax) to enforce
    /// spec-compliant quantifier restrictions on lookaround assertions without AST
    /// node allocations. Lookbehinds are never quantifiable, and lookaheads are
    /// non-quantifiable in unicode mode (/u or /v).
    #[inline]
    pub unsafe fn AddQuantifierToAtom(
        this: *mut Self,
        min: i32,
        max: i32,
        index: i32,
        type_: Quantifier_QuantifierType,
    ) -> bool {
        if (*this).last_term_is_lookaround_ {
            if (*this).IsUnicodeMode() {
                return false;
            }
            if (*this).last_lookaround_type_ == Lookaround::LOOKBEHIND {
                return false;
            }
        }
        (*this).last_term_is_lookaround_ = false;
        true
    }

    #[inline]
    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }

    #[inline]
    pub unsafe fn flags(self) -> Flags<i32> { self.flags_ }

    #[inline]
    pub unsafe fn dotall(self) -> bool { IsDotAll(self.flags_) }

    #[inline]
    pub unsafe fn IsUnicodeMode(self) -> bool { IsUnicode(self.flags_) || IsUnicodeSets(self.flags_) }
}

pub type SubexpressionType = u32;
pub const INITIAL: SubexpressionType = 0;
/// All positive values represent captures.
pub const CAPTURE: SubexpressionType = 1;
pub const POSITIVE_LOOKAROUND: SubexpressionType = 2;
pub const NEGATIVE_LOOKAROUND: SubexpressionType = 3;
pub const __GROUPING: SubexpressionType = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserState<const MODE: i32, T = Builder_0> {
    /// Linked list implementation of stack of states.
    pub previous_state_: *mut ParserState<MODE, T>,
    /// Builder for the stored disjunction.
    pub builder_: T,
    /// Stored disjunction type (capture, look-ahead or grouping), if any.
    pub group_type_: SubexpressionType,
    /// Stored read direction.
    pub lookaround_type_: Lookaround_Type,
    /// Stored disjunction's capture index (if any).
    pub disjunction_capture_index_: i32,
    /// Stored capture name (if any).
    pub capture_name_: *const ZoneVector<u16>,
    /// List of Intervals of (named) capture indices [from, to] that are not
    /// participating in the current state (i.e. they cannot match).
    /// Capture indices are not participating if they were created in a different
    /// alternative.
    pub non_participating_capture_group_intervals_: SmallZoneVector<Interval, 1>,
}

impl ParserState<0> {
    /// Push a state on the stack.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32>,
        zone: *mut Zone,
    ) {
        (*this).previous_state_ = previous_state;
        Builder_0::ctor(&raw mut (*this).builder_, zone, flags);
        (*this).group_type_ = group_type;
        (*this).lookaround_type_ = lookaround_type;
        (*this).disjunction_capture_index_ = disjunction_capture_index;
        (*this).capture_name_ = capture_name;
        SmallZoneVector::<Interval, 1>::ctor::<{ base_kInlineSize_d423a }>(
            &raw mut (*this).non_participating_capture_group_intervals_,
            zone,
        );
        if !previous_state.is_null() {
            base_SmallVector_cb3a9::<Interval, 1>::insert_SmallZoneVector_Interval_1(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                base_SmallVector_cb3a9::<Interval, 1>::begin(
                    &raw mut (*this).non_participating_capture_group_intervals_.base,
                ),
                &raw const (*previous_state).non_participating_capture_group_intervals_,
            );
        }
    }
}

impl ParserState<1, Builder_1> {
    #[inline]
    pub unsafe fn ctor_ParserState_1_ptr(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: Flags<i32>,
        zone: *mut Zone,
    ) {
        (*this).previous_state_ = previous_state;
        (*this).builder_ = Builder_1::new(zone, flags);
        (*this).group_type_ = group_type;
        (*this).lookaround_type_ = lookaround_type;
        (*this).disjunction_capture_index_ = disjunction_capture_index;
        (*this).capture_name_ = capture_name;
        SmallZoneVector::<Interval, 1>::ctor::<{ base_kInlineSize_d423a }>(
            &raw mut (*this).non_participating_capture_group_intervals_,
            zone,
        );
        if !previous_state.is_null() {
            base_SmallVector_cb3a9::<Interval, 1>::insert_SmallZoneVector_Interval_1(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                base_SmallVector_cb3a9::<Interval, 1>::begin(
                    &raw mut (*this).non_participating_capture_group_intervals_.base,
                ),
                &raw const (*previous_state).non_participating_capture_group_intervals_,
            );
        }
    }
}

impl<const MODE: i32, T: Copy> ParserState<MODE, T> {
    /// Parser state of containing expression, if any.
    #[inline]
    pub unsafe fn previous_state(this: *const Self) -> *mut Self { (*this).previous_state_ }

    #[inline]
    pub unsafe fn IsSubexpression(this: *mut Self) -> bool { !(*this).previous_state_.is_null() }

    /// Builder building this regexp's AST.
    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut T { &raw mut (*this).builder_ }

    /// Type of regexp being parsed (parenthesized group or entire regexp).
    #[inline]
    pub unsafe fn group_type(this: *const Self) -> SubexpressionType { (*this).group_type_ }

    /// Lookahead or Lookbehind.
    #[inline]
    pub unsafe fn lookaround_type(this: *const Self) -> Lookaround_Type { (*this).lookaround_type_ }

    /// Index in captures array of first capture in this sub-expression, if any.
    /// Also the capture index of this sub-expression itself, if group_type
    /// is CAPTURE.
    #[inline]
    pub unsafe fn capture_index(this: *const Self) -> i32 { (*this).disjunction_capture_index_ }

    /// The name of the current sub-expression, if group_type is CAPTURE. Only
    /// used for named captures.
    #[inline]
    pub unsafe fn capture_name(this: *const Self) -> *const ZoneVector<u16> { (*this).capture_name_ }

    #[inline]
    pub unsafe fn non_participating_capture_group_intervals(this: *const Self) -> *const SmallZoneVector<Interval, 1> {
        &raw const (*this).non_participating_capture_group_intervals_
    }

    #[inline]
    pub unsafe fn IsNamedCapture(this: *const Self) -> bool { !(*this).capture_name_.is_null() }

    /// Check whether the parser is inside a capture group with the given index.
    #[inline]
    pub unsafe fn IsInsideCaptureGroup(this: *const Self, index: i32) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if Self::group_type(s) != CAPTURE {
                    break 'next;
                }
                // Return true if we found the matching capture index.
                if index == Self::capture_index(s) {
                    return true;
                }
                // Abort if index is larger than what has been parsed up till this state.
                if index > Self::capture_index(s) {
                    return false;
                }
            }
            s = Self::previous_state(s);
        }
        false
    }

    /// Check whether the parser is inside a capture group with the given name.
    #[inline]
    pub unsafe fn IsInsideCaptureGroup_ZoneVector_u16_ptr(this: *const Self, name: *const ZoneVector<u16>) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if Self::capture_name(s).is_null() {
                    break 'next;
                }
                if op_eq_u16(Self::capture_name(s), name) {
                    return true;
                }
            }
            s = Self::previous_state(s);
        }
        false
    }

    #[inline]
    pub unsafe fn NewAlternative(this: *mut Self, captures_started: i32) {
        // Nothing to do if there were no new captures started before the
        // alternative.
        if Self::capture_index(this) == captures_started {
            return;
        }
        // +1 to create a closed interval (capture_index() is exclusive).
        let from = Self::capture_index(this).wrapping_add(1);
        let to = captures_started;
        // Extend the last interval if we increase its range by exactly 1.
        if !base_SmallVector_cb3a9::<Interval, 1>::empty(
            Self::non_participating_capture_group_intervals(this) as *const base_SmallVector_cb3a9<Interval, 1>
        ) && (*base_SmallVector_cb3a9::<Interval, 1>::back_const(Self::non_participating_capture_group_intervals(
            this,
        )
            as *const base_SmallVector_cb3a9<Interval, 1>))
        .to()
        .wrapping_add(1)
            == to
        {
            let interval = base_SmallVector_cb3a9::<Interval, 1>::back(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
            );
            *interval = Interval::Union(interval, Interval::new_i32(from, to));
        } else {
            base_SmallVector_cb3a9::<Interval, 1>::push_back(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                Interval::new_i32(from, to),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl<CharT, const MODE: i32> {
    pub no_gc_: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub zone_: *mut Zone,
    pub error_: Error,
    pub error_pos_: i32,
    pub captures_: *mut ZoneList<*mut Capture>,
    /// Maps capture names to a list of capture indices with this name.
    pub named_captures_:
        *mut internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<CharT, MODE>>,
    pub named_back_references_: *mut ZoneList<*mut BackReference>,
    pub input_: *const CharT,
    pub input_length_: i32,
    pub current_: u32,
    pub flags_: Flags<i32>,
    /// Force parser to act as if unicode were set.
    pub force_unicode_: bool,
    pub next_pos_: i32,
    pub captures_started_: i32,
    /// Only valid after we have scanned for captures.
    pub capture_count_: i32,
    pub quantifier_count_: i32,
    /// Only valid after we have scanned for lookbehinds.
    pub lookaround_count_: i32,
    pub has_more_: bool,
    pub simple_: bool,
    pub contains_anchor_: bool,
    pub is_scanned_for_captures_: bool,
    /// Only valid after we have scanned for captures.
    pub has_named_captures_: bool,
    pub failed_: bool,
    pub stack_limit_: usize,
}

impl<CharT: Copy> ParserImpl<CharT, 0> {
    #[inline]
    pub unsafe fn local_add_unicode_case_equivalents_const_066ef(this: *const Self) -> bool {
        Self::IsUnicodeMode(this) && Self::ignore_case(this)
    }

    /// Reports whether the pattern might be used as a literal search string.
    /// Only use if the result of the parse is a single atom node.
    #[inline]
    pub unsafe fn simple(this: *const Self) -> bool { (*this).simple_ }

    #[inline]
    pub unsafe fn contains_anchor(this: *const Self) -> bool { (*this).contains_anchor_ }

    /// After the initial parsing pass, patch corresponding Capture objects
    /// into all RegExpBackReferences. This is done after initial parsing in order
    /// to avoid complicating cases in which references comes before the capture.
    pub unsafe fn local_PatchNamedBackReferences_2c9b3(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < ZoneList::<*mut BackReference>::length((*this).named_back_references_) {
            let ref_ = *ZoneList::<*mut BackReference>::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::internal_New_T_102_41a51::<Capture>(
                Self::zone(this),
                Capture::new(ParserImpl_PatchNamedBackReferences_kInvalidIndex),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = __Cr_map_70abd::<
                *mut Capture,
                *mut ZoneList<i32>,
                ParserImpl_CaptureNameLess<CharT, 0>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >::find_Capture_ptr_ref(
                (*this).named_captures_
                    as *mut __Cr_map_70abd<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        ParserImpl_CaptureNameLess<CharT, 0>,
                        __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                    >,
                &raw const search_capture,
            );
            if __Cr_op_eq_T_T_414b9::<
                *mut Capture,
                *mut ZoneList<i32>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >(
                capture_it,
                __Cr_map_70abd::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, 0>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >::end(
                    (*this).named_captures_
                        as *mut __Cr_map_70abd<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            ParserImpl_CaptureNameLess<CharT, 0>,
                            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                        >,
                ),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            let range_1 =
                (*__map_iterator::<__tree_iterator_42b5>::__Cr_op_arrow_const_f7497(&raw const capture_it)).second;
            for index in rt::values(ZoneList::<i32>::begin(range_1), ZoneList::<i32>::end(range_1)) {
                BackReference::add_capture(ref_, Self::GetCapture(this, index), Self::zone(this));
            }
            i += 1;
        }
    }

    pub unsafe fn GetNamedCaptures(this: *mut Self) -> *mut ZoneVector<*mut Capture> {
        if (*this).named_captures_.is_null() {
            return std::ptr::null_mut::<ZoneVector<*mut Capture>>();
        }
        let flattened_named_captures = Zone::internal_New_T_102_41a51::<ZoneVector<*mut Capture>>(
            Self::zone(this),
            ZoneVector::<*mut Capture>::new(Self::zone(this)),
        );
        let mut begin_1 = __Cr_map_70abd::<
            *mut Capture,
            *mut ZoneList<i32>,
            ParserImpl_CaptureNameLess<CharT, 0>,
            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
        >::begin(
            (*this).named_captures_
                as *mut __Cr_map_70abd<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, 0>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >,
        );
        let end_1 = __Cr_map_70abd::<
            *mut Capture,
            *mut ZoneList<i32>,
            ParserImpl_CaptureNameLess<CharT, 0>,
            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
        >::end(
            (*this).named_captures_
                as *mut __Cr_map_70abd<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, 0>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >,
        );
        while __Cr_op_ne_T_T_c0603::<
            *mut Capture,
            *mut ZoneList<i32>,
            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
        >(begin_1, end_1)
        {
            let capture = *__map_iterator::<__tree_iterator_42b5>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            for index in rt::values(ZoneList::<i32>::begin(capture.second), ZoneList::<i32>::end(capture.second)) {
                ZoneVector::<*mut Capture>::internal_push_back_T_ed28d(
                    flattened_named_captures,
                    &mut Self::GetCapture(this, index),
                );
            }
            __map_iterator::<__tree_iterator_42b5>::op_inc(&raw mut begin_1);
        }
        flattened_named_captures
    }

    pub unsafe fn local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_4b8a9(
        this: *mut Self,
        add_to_ranges: *mut ZoneList<CharacterRange>,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector<i8>,
        name_2: *const ZoneVector<i8>,
    ) -> ClassSetResult_0 {
        if ZoneVector::<i8>::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector::<i8>::data_const(name_1);
            let result = LookupPropertyValueName_0(
                UCHAR_GENERAL_CATEGORY_MASK,
                name,
                negate,
                add_to_ranges,
                add_to_strings,
                Self::flags(this),
                Self::zone(this),
            );
            if result.success {
                return result;
            }
            // Interpret "Any", "ASCII", and "Assigned".
            if LookupSpecialPropertyValueName_0(name, add_to_ranges, negate, Self::flags(this), Self::zone(this)) {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_getPropertyEnum_78(name);
            if !IsSupportedBinaryProperty(property, Self::unicode_sets(this)) {
                return ClassSetResult_0::Failure();
            }
            if !IsExactPropertyAlias(name, property) {
                return ClassSetResult_0::Failure();
            }
            // Negation of properties with strings is not allowed.
            // See
            // https://tc39.es/ecma262/#sec-static-semantics-maycontainstrings
            if negate && IsBinaryPropertyOfStrings(property) {
                return ClassSetResult_0::Failure();
            }
            if Self::unicode_sets(this) {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                LookupPropertyValueName_0(
                    property,
                    c"Y".as_ptr(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            } else {
                LookupPropertyValueName_0(
                    property,
                    if negate { rt::literal(b"N\0") } else { rt::literal(b"Y\0") } as *const i8,
                    false,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            }
        } else {
            // Both property name and value name are specified. Attempt to interpret
            // the property name as enumerated property.
            let property_name = ZoneVector::<i8>::data_const(name_1);
            let value_name = ZoneVector::<i8>::data_const(name_2);
            let mut property = u_getPropertyEnum_78(property_name);
            if !IsExactPropertyAlias(property_name, property) {
                return ClassSetResult_0::Failure();
            }
            if property == UCHAR_GENERAL_CATEGORY {
                // We want to allow aggregate value names such as "Letter".
                property = UCHAR_GENERAL_CATEGORY_MASK;
            } else if property != UCHAR_SCRIPT && property != UCHAR_SCRIPT_EXTENSIONS {
                return ClassSetResult_0::Failure();
            }
            LookupPropertyValueName_0(
                property,
                value_name,
                negate,
                add_to_ranges,
                add_to_strings,
                Self::flags(this),
                Self::zone(this),
            )
        }
    }

    /// Add |string| to |ranges| if length of |string| == 1, otherwise add |string|
    /// to |strings|. Returns true if a string (length != 1) was added.
    pub unsafe fn local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_193df(
        this: *mut Self,
        normalized_string: *mut ZoneList<u32>,
        mut regexp_string: *mut Tree,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string = ZoneList::<u32>::length(normalized_string) != 1;
        if !is_string {
            Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                this,
                ranges,
                CharacterRange::Singleton(*ZoneList::<u32>::at(normalized_string, 0)),
            );
        } else {
            map_Vector_const_u32_40d0::emplace_Vector_u32_ref::<*mut Tree>(
                strings as *mut map_Vector_const_u32_40d0,
                &mut ZoneList::<u32>::ToVector(normalized_string),
                &raw mut regexp_string,
            );
        }
        is_string
    }

    pub unsafe fn local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        new_range: CharacterRange,
    ) {
        if Self::ignore_case(this) {
            let new_ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                Self::zone(this),
                ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
            );
            ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                new_ranges,
                &raw const new_range,
                Self::zone(this),
            );
            CharacterRange::AddUnicodeCaseEquivalents(new_ranges, Self::zone(this));
            ZoneList::<CharacterRange>::AddAll_ZoneList_CharacterRange_ref(ranges, new_ranges, Self::zone(this));
        } else {
            ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(ranges, &raw const new_range, Self::zone(this));
        }
        CharacterRange::Canonicalize(ranges);
    }
}

impl<CharT: Copy> ParserImpl<CharT, 1> {
    #[inline]
    pub unsafe fn local_add_unicode_case_equivalents_const_b9e5b(this: *const Self) -> bool { false }

    pub unsafe fn local_PatchNamedBackReferences_f93f1(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < ZoneList::<*mut BackReference>::length((*this).named_back_references_) {
            let ref_ = *ZoneList::<*mut BackReference>::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::internal_New_T_102_41a51::<Capture>(
                Self::zone(this),
                Capture::new(ParserImpl_PatchNamedBackReferences_kInvalidIndex),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = __Cr_map_70abd::<
                *mut Capture,
                *mut ZoneList<i32>,
                ParserImpl_CaptureNameLess<CharT, 1>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >::find_Capture_ptr_ref(
                (*this).named_captures_
                    as *mut __Cr_map_70abd<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        ParserImpl_CaptureNameLess<CharT, 1>,
                        __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                    >,
                &raw const search_capture,
            );
            if __Cr_op_eq_T_T_414b9::<
                *mut Capture,
                *mut ZoneList<i32>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >(
                capture_it,
                __Cr_map_70abd::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, 1>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >::end(
                    (*this).named_captures_
                        as *mut __Cr_map_70abd<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            ParserImpl_CaptureNameLess<CharT, 1>,
                            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                        >,
                ),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_624b9(
        this: *mut Self,
        add_to_ranges: *mut ZoneList<CharacterRange>,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector<i8>,
        name_2: *const ZoneVector<i8>,
    ) -> ClassSetResult_1 {
        if ZoneVector::<i8>::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector::<i8>::data_const(name_1);
            let result = LookupPropertyValueName_1(
                UCHAR_GENERAL_CATEGORY_MASK,
                name,
                negate,
                add_to_ranges,
                add_to_strings,
                Self::flags(this),
                Self::zone(this),
            );
            if result.success {
                return result;
            }
            // Interpret "Any", "ASCII", and "Assigned".
            if LookupSpecialPropertyValueName_1(name, add_to_ranges, negate, Self::flags(this), Self::zone(this)) {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_getPropertyEnum_78(name);
            if !IsSupportedBinaryProperty(property, Self::unicode_sets(this)) {
                return ClassSetResult_1::Failure();
            }
            if !IsExactPropertyAlias(name, property) {
                return ClassSetResult_1::Failure();
            }
            // Negation of properties with strings is not allowed.
            // See
            // https://tc39.es/ecma262/#sec-static-semantics-maycontainstrings
            if negate && IsBinaryPropertyOfStrings(property) {
                return ClassSetResult_1::Failure();
            }
            if Self::unicode_sets(this) {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                LookupPropertyValueName_1(
                    property,
                    c"Y".as_ptr(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            } else {
                LookupPropertyValueName_1(
                    property,
                    if negate { rt::literal(b"N\0") } else { rt::literal(b"Y\0") } as *const i8,
                    false,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            }
        } else {
            // Both property name and value name are specified. Attempt to interpret
            // the property name as enumerated property.
            let property_name = ZoneVector::<i8>::data_const(name_1);
            let value_name = ZoneVector::<i8>::data_const(name_2);
            let mut property = u_getPropertyEnum_78(property_name);
            if !IsExactPropertyAlias(property_name, property) {
                return ClassSetResult_1::Failure();
            }
            if property == UCHAR_GENERAL_CATEGORY {
                // We want to allow aggregate value names such as "Letter".
                property = UCHAR_GENERAL_CATEGORY_MASK;
            } else if property != UCHAR_SCRIPT && property != UCHAR_SCRIPT_EXTENSIONS {
                return ClassSetResult_1::Failure();
            }
            LookupPropertyValueName_1(
                property,
                value_name,
                negate,
                add_to_ranges,
                add_to_strings,
                Self::flags(this),
                Self::zone(this),
            )
        }
    }

    pub unsafe fn local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_959f9(
        this: *mut Self,
        normalized_string: *mut ZoneList<u32>,
        regexp_string: *mut Tree,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string = ZoneList::<u32>::length(normalized_string) != 1;
        is_string
    }

    pub unsafe fn local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        new_range: CharacterRange,
    ) {
    }
}

impl<CharT: Copy, const MODE: i32> ParserImpl<CharT, MODE> {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor_ = true; }

    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate =
            Self::current(this) != kEndMarker && Self::current(this) > Utf16::kMaxNonSurrogateCharCode;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos_.wrapping_sub(rewind_bytes)
    }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<i32> { (*this).flags_ }

    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode(Self::flags(this)) || IsUnicodeSets(Self::flags(this)) || (*this).force_unicode_
    }

    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { IsUnicodeSets(Self::flags(this)) }

    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase(Self::flags(this)) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current_ }

    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more_ }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos_ < Self::input_length(this) }

    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> CharT { *(*this).input_.offset(index as isize) }

    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length_ }

    pub unsafe fn IsSyntaxCharacterOrSlash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn IsClassSetSyntaxCharacter(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn IsClassSetReservedPunctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn ReportError(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed_ {
            // Do not overwrite any existing error.
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed_ = true;
        (*this).error_ = error;
        (*this).error_pos_ = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current_ = kEndMarker;
        (*this).next_pos_ = Self::input_length(this);
        (*this).has_more_ = false;
        std::ptr::null_mut::<Tree>()
    }

    /// Creates a new named capture at the specified index. Must be called exactly
    /// once for each named capture. Fails if a capture with the same name is
    /// encountered.
    pub unsafe fn CreateNamedCaptureAtIndex<T: Copy>(
        this: *mut Self,
        state: *const ParserState<MODE, T>,
        index: i32,
    ) -> bool {
        let name = ParserState::<MODE, T>::capture_name(state);
        let non_participating_capture_group_intervals =
            ParserState::<MODE, T>::non_participating_capture_group_intervals(state);
        let capture = Self::GetCapture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures_.is_null() {
            (*this).named_captures_ = Zone::internal_New_Zone_ptr_102_01757::<
                *mut Capture,
                *mut ZoneList<i32>,
                ParserImpl_CaptureNameLess<CharT, MODE>,
            >((*this).zone_, Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it = __Cr_map_70abd::<
                *mut Capture,
                *mut ZoneList<i32>,
                ParserImpl_CaptureNameLess<CharT, MODE>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >::find_Capture_ptr_ref(
                (*this).named_captures_
                    as *mut __Cr_map_70abd<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        ParserImpl_CaptureNameLess<CharT, MODE>,
                        __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                    >,
                &raw const capture,
            );
            if __Cr_op_ne_T_T_c0603::<
                *mut Capture,
                *mut ZoneList<i32>,
                __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
            >(
                named_capture_it,
                __Cr_map_70abd::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, MODE>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >::end(
                    (*this).named_captures_
                        as *mut __Cr_map_70abd<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            ParserImpl_CaptureNameLess<CharT, MODE>,
                            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                        >,
                ),
            ) {
                let named_capture_indices =
                    (*__map_iterator::<__tree_iterator_42b5>::__Cr_op_arrow_const_f7497(&raw const named_capture_it))
                        .second;
                for named_index in rt::values(
                    ZoneList::<i32>::begin(named_capture_indices),
                    ZoneList::<i32>::end(named_capture_indices),
                ) {
                    let mut is_duplicate = true;
                    for interval in rt::values(
                        base_SmallVector_cb3a9::<Interval, 1>::begin_const(
                            non_participating_capture_group_intervals as *const base_SmallVector_cb3a9<Interval, 1>,
                        ),
                        base_SmallVector_cb3a9::<Interval, 1>::end_const(
                            non_participating_capture_group_intervals as *const base_SmallVector_cb3a9<Interval, 1>,
                        ),
                    ) {
                        // We can stop as soon as we are inside one non-participating
                        // interval. There can't be a non-participating and participating
                        // interval, as intervals are never decreasing.
                        if interval.Contains(named_index) {
                            is_duplicate = false;
                            break;
                        }
                        // Intervals are ordered strictly increasing, so we can stop early
                        // when the current interval is past the current index.
                        if named_index <= interval.from() {
                            break;
                        }
                    }
                    if is_duplicate {
                        Self::ReportError(this, error::kDuplicateCaptureGroupName);
                        return false;
                    }
                }
            }
        }
        // Check for nested named captures. This is necessary to find duplicate
        // named captures within the same disjunct.
        let parent_state = ParserState::<MODE, T>::previous_state(state);
        if !parent_state.is_null()
            && ParserState::<MODE, T>::IsInsideCaptureGroup_ZoneVector_u16_ptr(parent_state, name)
        {
            Self::ReportError(this, error::kDuplicateCaptureGroupName);
            return false;
        }
        let entry = __Cr_map_70abd::<
            *mut Capture,
            *mut ZoneList<i32>,
            ParserImpl_CaptureNameLess<CharT, MODE>,
            __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
        >::try_emplace_Capture_ptr_ref(
            (*this).named_captures_
                as *mut __Cr_map_70abd<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    ParserImpl_CaptureNameLess<CharT, MODE>,
                    __Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>,
                >,
            &raw const capture,
            &mut Zone::internal_New_T_102_41a51::<ZoneList<i32>>(
                Self::zone(this),
                ZoneList::<i32>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
            ),
        );
        ZoneList::<i32>::internal_Add_T_Zone_ptr_b3f8d(
            (*__map_iterator::<__tree_iterator_42b5>::__Cr_op_arrow_const_f7497(&raw const entry.first)).second,
            index,
            Self::zone(this),
        );
        true
    }

    /// Return the 1-indexed Capture object, allocate if necessary.
    pub unsafe fn GetCapture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures_ { (*this).capture_count_ } else { (*this).captures_started_ };
        rt::check!(index >= 1 && index <= known_captures, V8_Fatal, c"index >= 1 && index <= known_captures");
        if (*this).captures_.is_null() {
            (*this).captures_ = Zone::internal_New_T_102_41a51::<ZoneList<*mut Capture>>(
                Self::zone(this),
                ZoneList::<*mut Capture>::internal_new_i32_Zone_ptr_73e29(known_captures, Self::zone(this)),
            );
        }
        while ZoneList::<*mut Capture>::length((*this).captures_) < known_captures {
            ZoneList::<*mut Capture>::internal_Add_T_Zone_ptr_b3f8d(
                (*this).captures_,
                Zone::internal_New_T_102_41a51::<Capture>(
                    Self::zone(this),
                    Capture::new(ZoneList::<*mut Capture>::length((*this).captures_).wrapping_add(1)),
                ),
                Self::zone(this),
            );
        }
        *ZoneList::<*mut Capture>::at((*this).captures_, index - 1)
    }
}

pub const kEndMarker: u32 = 1 << 21;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_CaptureNameLess<CharT, const MODE: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CharT>,
}

impl<CharT: Copy, const MODE: i32> ParserImpl_CaptureNameLess<CharT, MODE> {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        op_lt_u16(Capture::name(lhs), Capture::name(rhs))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_ForceUnicodeScope<CharT, const MODE: i32> {
    pub parser_: *mut ParserImpl<CharT, MODE>,
}

impl<CharT: Copy, const MODE: i32> rt::Destroy for ParserImpl_ForceUnicodeScope<CharT, MODE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserImpl_ForceUnicodeScope<CharT, MODE>) {
        ParserImpl_ForceUnicodeScope::<CharT, MODE>::dtor(this)
    }
}

impl<CharT: Copy, const MODE: i32> ParserImpl_ForceUnicodeScope<CharT, MODE> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl<CharT, MODE>) -> Self {
        let this = Self { parser_: parser };
        (*this.parser_).force_unicode_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).force_unicode_ = false; }
}

impl<const MODE: i32> ParserImpl<u8, MODE> {
    pub unsafe fn ctor(
        this: *mut Self,
        input: *const u8,
        input_length: i32,
        flags: Flags<i32>,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList<*mut Capture>>();
        (*this).named_captures_ = std::ptr::null_mut::<
            internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u8, MODE>>,
        >();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList<*mut BackReference>>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = kEndMarker;
        (*this).flags_ = flags;
        (*this).force_unicode_ = false;
        (*this).next_pos_ = 0;
        (*this).captures_started_ = 0;
        (*this).capture_count_ = 0;
        (*this).quantifier_count_ = 0;
        (*this).lookaround_count_ = 0;
        (*this).has_more_ = true;
        (*this).simple_ = false;
        (*this).contains_anchor_ = false;
        (*this).is_scanned_for_captures_ = false;
        (*this).has_named_captures_ = false;
        (*this).failed_ = false;
        (*this).stack_limit_ = stack_limit;
        Self::local_Advance_734ab(this);
    }

    #[inline]
    pub unsafe fn local_ReadNext_828_98a51(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        c0 as u32
    }

    #[inline]
    pub unsafe fn local_ReadNext_828_f791b(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        (*this).next_pos_ = position;
        c0 as u32
    }

    pub unsafe fn local_Next_84f99(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::local_ReadNext_828_98a51(this) } else { kEndMarker }
    }

    pub unsafe fn local_Advance_734ab(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::local_ReadNext_828_f791b(this);
            }
        } else {
            (*this).current_ = kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }

    /// Rewinds to before the previous Advance().
    pub unsafe fn local_RewindByOneCodepoint_b6921(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::local_Advance_i32_6fcaf(this, rewind_by); // Undo the last Advance.
    }

    pub unsafe fn local_Reset_i32_f8477(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::local_Advance_734ab(this);
    }

    pub unsafe fn local_Advance_i32_6fcaf(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::local_Advance_734ab(this);
    }

    pub unsafe fn local_IsClassSetReservedDoublePunctuator_u32_ec99b(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::local_Next_84f99(this) == b'&' as u32,
            33 /* '!' */ => return Self::local_Next_84f99(this) == b'!' as u32,
            35 /* '#' */ => return Self::local_Next_84f99(this) == b'#' as u32,
            36 /* '$' */ => return Self::local_Next_84f99(this) == b'$' as u32,
            37 /* '%' */ => return Self::local_Next_84f99(this) == b'%' as u32,
            42 /* '*' */ => return Self::local_Next_84f99(this) == b'*' as u32,
            43 /* '+' */ => return Self::local_Next_84f99(this) == b'+' as u32,
            44 /* ',' */ => return Self::local_Next_84f99(this) == b',' as u32,
            46 /* '.' */ => return Self::local_Next_84f99(this) == b'.' as u32,
            58 /* ':' */ => return Self::local_Next_84f99(this) == b':' as u32,
            59 /* ';' */ => return Self::local_Next_84f99(this) == b';' as u32,
            60 /* '<' */ => return Self::local_Next_84f99(this) == b'<' as u32,
            61 /* '=' */ => return Self::local_Next_84f99(this) == b'=' as u32,
            62 /* '>' */ => return Self::local_Next_84f99(this) == b'>' as u32,
            63 /* '?' */ => return Self::local_Next_84f99(this) == b'?' as u32,
            64 /* '@' */ => return Self::local_Next_84f99(this) == b'@' as u32,
            94 /* '^' */ => return Self::local_Next_84f99(this) == b'^' as u32,
            96 /* '`' */ => return Self::local_Next_84f99(this) == b'`' as u32,
            126 /* '~' */ => return Self::local_Next_84f99(this) == b'~' as u32,
            _ => {}
        }
        false
    }

    /// In order to know whether an escape is a backreference or not we have to scan
    /// the entire regexp and find the number of capturing parentheses.  However we
    /// don't want to scan the regexp twice unless it is necessary.  This mini-parser
    /// is called when needed.  It can see the difference between capturing and
    /// noncapturing parentheses and can skip character classes and backslash-escaped
    /// characters.
    ///
    /// Important: The scanner has to be in a consistent state when calling
    /// ScanForCaptures, e.g. not in the middle of an escape sequence '\[' or while
    /// parsing a nested class.
    pub unsafe fn local_ScanForCaptures_InClassEscapeState_ef7a1(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            // \k is always invalid within a class in unicode mode, thus we should never
            // call ScanForCaptures within a class.
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != kEndMarker
            {
                Self::local_Advance_734ab(this);
                if c == 92 {
                    Self::local_Advance_734ab(this);
                } else if c == b']' as i32 {
                    break;
                }
            }
        }
        // Add count of captures after this position.
        let mut n: i32 = 0;
        while {
            n = Self::current(this) as i32;
            n
        } as u32
            != kEndMarker
        {
            Self::local_Advance_734ab(this);
            match n {
                92 /* '\\' */ => {
                    Self::local_Advance_734ab(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != kEndMarker {
                        Self::local_Advance_734ab(this);
                        if c == 92 {
                            Self::local_Advance_734ab(this);
                        } else if c == b'[' as i32 {
                            // With /v, '[' inside a class is treated as a nested class.
                            // Without /v, '[' is a normal character.
                            if Self::unicode_sets(this) {
                                class_nest_level = class_nest_level.wrapping_add(1);
                            }
                        } else if c == b']' as i32 {
                            if class_nest_level == 0 {
                                break;
                            }
                            class_nest_level = class_nest_level.wrapping_sub(1);
                        }
                    }
                }
                40 /* '(' */ => 'switch: {
                    if Self::current(this) == b'?' as u32 {
                        // At this point we could be in
                        // * a non-capturing group '(:',
                        // * a lookbehind assertion '(?<=' '(?<!'
                        // * or a named capture '(?<'.
                        //
                        // Of these, only named captures are capturing groups.

                        Self::local_Advance_734ab(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::local_Advance_734ab(this);
                        if Self::current(this) == b'=' as u32 || Self::current(this) == b'!' as u32 {
                            break 'switch;
                        }
                        // Found a possible named capture. It could turn out to be a syntax
                        // error (e.g. an unterminated or invalid name), but that distinction
                        // does not matter for our purposes.
                        (*this).has_named_captures_ = true;
                    }
                    capture_count = capture_count.wrapping_add(1);
                }
                _ => {}
            }
        }
        (*this).capture_count_ = capture_count;
        (*this).is_scanned_for_captures_ = true;
        Self::local_Reset_i32_f8477(this, saved_position);
    }

    /// Tries to parse the input as a back reference.  If successful it
    /// stores the result in the output parameter and returns true.  If
    /// it fails it will push back the characters read so the same characters
    /// can be reparsed.
    pub unsafe fn local_ParseBackReferenceIndex_i32_ptr_113f9(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::local_Next_84f99(this).wrapping_sub(b'0' as u32) as i32;
        Self::local_Advance_i32_6fcaf(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = 10i32.wrapping_mul(value).wrapping_add((c as i32).wrapping_sub(b'0' as i32));
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::local_Reset_i32_f8477(this, start);
                    return false;
                }
                Self::local_Advance_734ab(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::local_ScanForCaptures_InClassEscapeState_ef7a1(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::local_Reset_i32_f8477(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }

    /// Parses the name of a capture group (?<name>pattern). The name must adhere
    /// to IdentifierName in the ECMAScript standard.
    pub unsafe fn local_ParseCaptureGroupName_ece25(this: *mut Self) -> *const ZoneVector<u16> {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::local_RewindByOneCodepoint_b6921(this);
        let name = Zone::internal_New_T_102_41a51::<ZoneVector<u16>>(
            Self::zone(this),
            ZoneVector::<u16>::new(Self::zone(this)),
        );
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_ForceUnicodeScope::<u8, MODE>::new(this));
            let mut at_start = true;
            loop {
                Self::local_Advance_734ab(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::local_Next_84f99(this) == b'u' as u32 {
                    Self::local_Advance_i32_6fcaf(this, 2);
                    if !Self::local_ParseUnicodeEscape_u32_ptr_ae7af(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    Self::local_RewindByOneCodepoint_b6921(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::local_Advance_734ab(this);
        name
    }

    /// Returns true iff the pattern contains named captures. May call
    /// ScanForCaptures to look ahead at the remaining pattern.
    pub unsafe fn local_HasNamedCaptures_InClassEscapeState_0a41b(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::local_ScanForCaptures_InClassEscapeState_ef7a1(this, in_class_escape_state);
        (*this).has_named_captures_
    }

    /// Parses a {...,...} quantifier and stores the range in the given
    /// out parameters.
    /// QuantifierPrefix ::
    ///   { DecimalDigits }
    ///   { DecimalDigits , }
    ///   { DecimalDigits , DecimalDigits }
    ///
    /// Returns true if parsing succeeds, and set the min_out and max_out
    /// values. Values are truncated to Tree::kInfinity if they overflow.
    pub unsafe fn local_ParseIntervalQuantifier_i32_ptr_i32_ptr_ccfd9(
        this: *mut Self,
        min_out: *mut i32,
        max_out: *mut i32,
    ) -> bool {
        let start = Self::position(this);
        Self::local_Advance_734ab(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::local_Reset_i32_f8477(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::local_Advance_734ab(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::local_Advance_734ab(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::local_Advance_734ab(this);
        } else if Self::current(this) == b',' as u32 {
            Self::local_Advance_734ab(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::local_Advance_734ab(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::local_Advance_734ab(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::local_Advance_734ab(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::local_Reset_i32_f8477(this, start);
                    return false;
                }
                Self::local_Advance_734ab(this);
            }
        } else {
            Self::local_Reset_i32_f8477(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }

    pub unsafe fn local_ParseOctalLiteral_7321d(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value = Self::current(this).wrapping_sub(b'0' as u32);
        Self::local_Advance_734ab(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::local_Advance_734ab(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::local_Advance_734ab(this);
            }
        }
        value
    }

    /// Checks whether the following is a length-digit hexadecimal number,
    /// and sets the value if it is.
    pub unsafe fn local_ParseHexEscape_i32_u32_ptr_e93f3(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::local_Reset_i32_f8477(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::local_Advance_734ab(this);
        }
        *value = val;
        true
    }

    /// This parses RegExpUnicodeEscapeSequence as described in ECMA262.
    pub unsafe fn local_ParseUnicodeEscape_u32_ptr_ae7af(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::local_Advance_734ab(this);
            if Self::local_ParseUnlimitedLengthHexNumber_i32_u32_ptr_b7753(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::local_Advance_734ab(this);
                    return true;
                }
            }
            Self::local_Reset_i32_f8477(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::local_ParseHexEscape_i32_u32_ptr_e93f3(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::local_Next_84f99(this) == b'u' as u32 {
                Self::local_Advance_i32_6fcaf(this, 2);
                let mut trail: u32 = 0;
                if Self::local_ParseHexEscape_i32_u32_ptr_e93f3(this, 4, &raw mut trail)
                    && Utf16::IsTrailSurrogate(trail as i32)
                {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::local_Reset_i32_f8477(this, start);
        }
        result
    }

    pub unsafe fn local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_acd47(
        this: *mut Self,
        name_1: *mut ZoneVector<i8>,
        name_2: *mut ZoneVector<i8>,
    ) -> bool {
        // Parse the property class as follows:
        // - In \p{name}, 'name' is interpreted
        //   - either as a general category property value name.
        //   - or as a binary property name.
        // - In \p{name=value}, 'name' is interpreted as an enumerated property name,
        //   and 'value' is interpreted as one of the available property value names.
        // - Aliases in PropertyAlias.txt and PropertyValueAlias.txt can be used.
        // - Loose matching is not applied.
        if Self::current(this) == b'{' as u32 {
            // Parse \p{[PropertyName=]PropertyNameValue}
            Self::local_Advance_734ab(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector::<i8>::internal_push_back_T_6f541(name_1, &mut (Self::current(this) as i8));
                Self::local_Advance_734ab(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::local_Advance_734ab(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector::<i8>::internal_push_back_T_6f541(name_2, &mut (Self::current(this) as i8));
                    Self::local_Advance_734ab(this);
                }
                ZoneVector::<i8>::internal_push_back_T_6f541(name_2, &mut 0); // null-terminate string.
            }
        } else {
            return false;
        }
        Self::local_Advance_734ab(this);
        ZoneVector::<i8>::internal_push_back_T_6f541(name_1, &mut 0); // null-terminate string.
        true
    }

    pub unsafe fn local_ParseUnlimitedLengthHexNumber_i32_u32_ptr_b7753(
        this: *mut Self,
        max_value: i32,
        value: *mut u32,
    ) -> bool {
        let mut x: u32 = 0;
        let mut d = HexValue(Self::current(this));
        if d < 0 {
            return false;
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value as u32 {
                return false;
            }
            Self::local_Advance_734ab(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }

    /// Parses and returns a single escaped character.
    /// https://tc39.es/ecma262/#prod-CharacterEscape
    pub unsafe fn local_ParseCharacterEscape_InClassEscapeState_5e329(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) -> u32 {
        Self::local_Advance_734ab(this);
        let c = Self::current(this);
        match c {
            // CharacterEscape ::
            //   ControlEscape :: one of
            //     f n r t v
            102 /* 'f' */ => {
                Self::local_Advance_734ab(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::local_Advance_734ab(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::local_Advance_734ab(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::local_Advance_734ab(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::local_Advance_734ab(this);
                return 11;
            }
            // CharacterEscape ::
            //   c ControlLetter
            99 /* 'c' */ => {
                let controlLetter = Self::local_Next_84f99(this);
                let letter = controlLetter & !(b'A' as u32 ^ b'a' as u32);
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::local_Advance_i32_6fcaf(this, 2);
                    // Control letters mapped to ASCII control characters in the range
                    // 0x00-0x1F.
                    return controlLetter & 0x1F;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u and /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidUnicodeEscape);
                    return 0;
                }
                if in_class_escape_state == in_class_escape_state::kInClass {
                    // Inside a character class, we also accept digits and underscore as
                    // control characters, unless with /u or /v. See Annex B:
                    // ES#prod-annexB-ClassControlLetter
                    if (controlLetter >= b'0' as u32 && controlLetter <= b'9' as u32) || controlLetter == b'_' as u32 {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            // CharacterEscape ::
            //   0 [lookahead ∉ DecimalDigit]
            //   [~UnicodeMode] LegacyOctalEscapeSequence
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::local_Next_84f99(this) < b'0' as u32 || Self::local_Next_84f99(this) > b'9' as u32 {
                        Self::local_Advance_734ab(this);
                        return 0;
                    }
                }
                // For compatibility, we interpret a decimal escape that isn't
                // a back reference (and therefore either \0 or not valid according
                // to the specification) as a 1..3 digit octal character code.
                // ES#prod-annexB-LegacyOctalEscapeSequence
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, decimal escape is not interpreted as octal character
                    // code.
                    Self::ReportError(this, error::kInvalidDecimalEscape);
                    return 0;
                }
                return Self::local_ParseOctalLiteral_7321d(this);
            }
            // CharacterEscape ::
            //   HexEscapeSequence
            120 /* 'x' */ => {
                Self::local_Advance_734ab(this);
                let mut value: u32 = 0;
                if Self::local_ParseHexEscape_i32_u32_ptr_e93f3(this, 2, &raw mut value) {
                    return value;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidEscape);
                    return 0;
                }
                // If \x is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'x' as u32;
            }
            // CharacterEscape ::
            //   RegExpUnicodeEscapeSequence [?UnicodeMode]
            117 /* 'u' */ => {
                Self::local_Advance_734ab(this);
                let mut value: u32 = 0;
                if Self::local_ParseUnicodeEscape_u32_ptr_ae7af(this, &raw mut value) {
                    return value;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidUnicodeEscape);
                    return 0;
                }
                // If \u is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'u' as u32;
            }
            _ => {}
        }
        // CharacterEscape ::
        //   IdentityEscape[?UnicodeMode, ?N]
        //
        // * With /u, no identity escapes except for syntax characters are
        //   allowed.
        // * With /v, no identity escapes except for syntax characters and
        //   ClassSetReservedPunctuators (if within a class) are allowed.
        // * Without /u or /v:
        //   * '\c' is not an IdentityEscape.
        //   * '\k' is not an IdentityEscape when named captures exist.
        //   * Otherwise, all identity escapes are allowed.
        if Self::unicode_sets(this) && in_class_escape_state == in_class_escape_state::kInClass {
            if Self::IsClassSetReservedPunctuator(c) {
                Self::local_Advance_734ab(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::local_Advance_734ab(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::local_Advance_734ab(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::local_HasNamedCaptures_InClassEscapeState_0a41b(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }

    pub unsafe fn local_ParseClassSetCharacter_e7639(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_84f99(this);
            match next {
                98 /* 'b' */ => {
                    Self::local_Advance_i32_6fcaf(this, 2);
                    return 8;
                }
                kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::local_ParseCharacterEscape_InClassEscapeState_5e329(
                this,
                ParserImpl_ParseClassSetCharacter_kInClassEscape,
            );
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::local_IsClassSetReservedDoublePunctuator_u32_ec99b(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::local_Advance_734ab(this);
        c
    }
}

impl<const MODE: i32> ParserImpl<u16, MODE> {
    pub unsafe fn ctor_u16_ptr(
        this: *mut Self,
        input: *const u16,
        input_length: i32,
        flags: Flags<i32>,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList<*mut Capture>>();
        (*this).named_captures_ = std::ptr::null_mut::<
            internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u16, MODE>>,
        >();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList<*mut BackReference>>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = kEndMarker;
        (*this).flags_ = flags;
        (*this).force_unicode_ = false;
        (*this).next_pos_ = 0;
        (*this).captures_started_ = 0;
        (*this).capture_count_ = 0;
        (*this).quantifier_count_ = 0;
        (*this).lookaround_count_ = 0;
        (*this).has_more_ = true;
        (*this).simple_ = false;
        (*this).contains_anchor_ = false;
        (*this).is_scanned_for_captures_ = false;
        (*this).has_named_captures_ = false;
        (*this).failed_ = false;
        (*this).stack_limit_ = stack_limit;
        Self::local_Advance_0bedf(this);
    }

    #[inline]
    pub unsafe fn local_ReadNext_828_f06d1(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        res
    }

    #[inline]
    pub unsafe fn local_ReadNext_828_22e57(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        (*this).next_pos_ = position;
        res
    }

    pub unsafe fn local_Next_6efc3(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::local_ReadNext_828_f06d1(this) } else { kEndMarker }
    }

    pub unsafe fn local_Advance_0bedf(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::local_ReadNext_828_22e57(this);
            }
        } else {
            (*this).current_ = kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }

    pub unsafe fn local_RewindByOneCodepoint_82977(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::local_Advance_i32_43683(this, rewind_by); // Undo the last Advance.
    }

    pub unsafe fn local_Reset_i32_2abd9(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::local_Advance_0bedf(this);
    }

    pub unsafe fn local_Advance_i32_43683(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::local_Advance_0bedf(this);
    }

    pub unsafe fn local_IsClassSetReservedDoublePunctuator_u32_fb665(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::local_Next_6efc3(this) == b'&' as u32,
            33 /* '!' */ => return Self::local_Next_6efc3(this) == b'!' as u32,
            35 /* '#' */ => return Self::local_Next_6efc3(this) == b'#' as u32,
            36 /* '$' */ => return Self::local_Next_6efc3(this) == b'$' as u32,
            37 /* '%' */ => return Self::local_Next_6efc3(this) == b'%' as u32,
            42 /* '*' */ => return Self::local_Next_6efc3(this) == b'*' as u32,
            43 /* '+' */ => return Self::local_Next_6efc3(this) == b'+' as u32,
            44 /* ',' */ => return Self::local_Next_6efc3(this) == b',' as u32,
            46 /* '.' */ => return Self::local_Next_6efc3(this) == b'.' as u32,
            58 /* ':' */ => return Self::local_Next_6efc3(this) == b':' as u32,
            59 /* ';' */ => return Self::local_Next_6efc3(this) == b';' as u32,
            60 /* '<' */ => return Self::local_Next_6efc3(this) == b'<' as u32,
            61 /* '=' */ => return Self::local_Next_6efc3(this) == b'=' as u32,
            62 /* '>' */ => return Self::local_Next_6efc3(this) == b'>' as u32,
            63 /* '?' */ => return Self::local_Next_6efc3(this) == b'?' as u32,
            64 /* '@' */ => return Self::local_Next_6efc3(this) == b'@' as u32,
            94 /* '^' */ => return Self::local_Next_6efc3(this) == b'^' as u32,
            96 /* '`' */ => return Self::local_Next_6efc3(this) == b'`' as u32,
            126 /* '~' */ => return Self::local_Next_6efc3(this) == b'~' as u32,
            _ => {}
        }
        false
    }

    pub unsafe fn local_ScanForCaptures_InClassEscapeState_51553(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            // \k is always invalid within a class in unicode mode, thus we should never
            // call ScanForCaptures within a class.
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != kEndMarker
            {
                Self::local_Advance_0bedf(this);
                if c == 92 {
                    Self::local_Advance_0bedf(this);
                } else if c == b']' as i32 {
                    break;
                }
            }
        }
        // Add count of captures after this position.
        let mut n: i32 = 0;
        while {
            n = Self::current(this) as i32;
            n
        } as u32
            != kEndMarker
        {
            Self::local_Advance_0bedf(this);
            match n {
                92 /* '\\' */ => {
                    Self::local_Advance_0bedf(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != kEndMarker {
                        Self::local_Advance_0bedf(this);
                        if c == 92 {
                            Self::local_Advance_0bedf(this);
                        } else if c == b'[' as i32 {
                            // With /v, '[' inside a class is treated as a nested class.
                            // Without /v, '[' is a normal character.
                            if Self::unicode_sets(this) {
                                class_nest_level = class_nest_level.wrapping_add(1);
                            }
                        } else if c == b']' as i32 {
                            if class_nest_level == 0 {
                                break;
                            }
                            class_nest_level = class_nest_level.wrapping_sub(1);
                        }
                    }
                }
                40 /* '(' */ => 'switch: {
                    if Self::current(this) == b'?' as u32 {
                        // At this point we could be in
                        // * a non-capturing group '(:',
                        // * a lookbehind assertion '(?<=' '(?<!'
                        // * or a named capture '(?<'.
                        //
                        // Of these, only named captures are capturing groups.

                        Self::local_Advance_0bedf(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::local_Advance_0bedf(this);
                        if Self::current(this) == b'=' as u32 || Self::current(this) == b'!' as u32 {
                            break 'switch;
                        }
                        // Found a possible named capture. It could turn out to be a syntax
                        // error (e.g. an unterminated or invalid name), but that distinction
                        // does not matter for our purposes.
                        (*this).has_named_captures_ = true;
                    }
                    capture_count = capture_count.wrapping_add(1);
                }
                _ => {}
            }
        }
        (*this).capture_count_ = capture_count;
        (*this).is_scanned_for_captures_ = true;
        Self::local_Reset_i32_2abd9(this, saved_position);
    }

    pub unsafe fn local_ParseBackReferenceIndex_i32_ptr_0e13b(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::local_Next_6efc3(this).wrapping_sub(b'0' as u32) as i32;
        Self::local_Advance_i32_43683(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = 10i32.wrapping_mul(value).wrapping_add((c as i32).wrapping_sub(b'0' as i32));
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::local_Reset_i32_2abd9(this, start);
                    return false;
                }
                Self::local_Advance_0bedf(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::local_ScanForCaptures_InClassEscapeState_51553(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::local_Reset_i32_2abd9(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }

    pub unsafe fn local_ParseCaptureGroupName_c7c1b(this: *mut Self) -> *const ZoneVector<u16> {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::local_RewindByOneCodepoint_82977(this);
        let name = Zone::internal_New_T_102_41a51::<ZoneVector<u16>>(
            Self::zone(this),
            ZoneVector::<u16>::new(Self::zone(this)),
        );
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_ForceUnicodeScope::<u16, MODE>::new(this));
            let mut at_start = true;
            loop {
                Self::local_Advance_0bedf(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::local_Next_6efc3(this) == b'u' as u32 {
                    Self::local_Advance_i32_43683(this, 2);
                    if !Self::local_ParseUnicodeEscape_u32_ptr_141d1(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    Self::local_RewindByOneCodepoint_82977(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::local_Advance_0bedf(this);
        name
    }

    pub unsafe fn local_HasNamedCaptures_InClassEscapeState_5cf69(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::local_ScanForCaptures_InClassEscapeState_51553(this, in_class_escape_state);
        (*this).has_named_captures_
    }

    pub unsafe fn local_ParseIntervalQuantifier_i32_ptr_i32_ptr_6b227(
        this: *mut Self,
        min_out: *mut i32,
        max_out: *mut i32,
    ) -> bool {
        let start = Self::position(this);
        Self::local_Advance_0bedf(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::local_Reset_i32_2abd9(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::local_Advance_0bedf(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::local_Advance_0bedf(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::local_Advance_0bedf(this);
        } else if Self::current(this) == b',' as u32 {
            Self::local_Advance_0bedf(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::local_Advance_0bedf(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::local_Advance_0bedf(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::local_Advance_0bedf(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::local_Reset_i32_2abd9(this, start);
                    return false;
                }
                Self::local_Advance_0bedf(this);
            }
        } else {
            Self::local_Reset_i32_2abd9(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }

    pub unsafe fn local_ParseOctalLiteral_0f1c3(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value = Self::current(this).wrapping_sub(b'0' as u32);
        Self::local_Advance_0bedf(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::local_Advance_0bedf(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::local_Advance_0bedf(this);
            }
        }
        value
    }

    pub unsafe fn local_ParseHexEscape_i32_u32_ptr_4c667(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::local_Reset_i32_2abd9(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::local_Advance_0bedf(this);
        }
        *value = val;
        true
    }

    pub unsafe fn local_ParseUnicodeEscape_u32_ptr_141d1(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::local_Advance_0bedf(this);
            if Self::local_ParseUnlimitedLengthHexNumber_i32_u32_ptr_35265(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::local_Advance_0bedf(this);
                    return true;
                }
            }
            Self::local_Reset_i32_2abd9(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::local_ParseHexEscape_i32_u32_ptr_4c667(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::local_Next_6efc3(this) == b'u' as u32 {
                Self::local_Advance_i32_43683(this, 2);
                let mut trail: u32 = 0;
                if Self::local_ParseHexEscape_i32_u32_ptr_4c667(this, 4, &raw mut trail)
                    && Utf16::IsTrailSurrogate(trail as i32)
                {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::local_Reset_i32_2abd9(this, start);
        }
        result
    }

    pub unsafe fn local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_29c95(
        this: *mut Self,
        name_1: *mut ZoneVector<i8>,
        name_2: *mut ZoneVector<i8>,
    ) -> bool {
        // Parse the property class as follows:
        // - In \p{name}, 'name' is interpreted
        //   - either as a general category property value name.
        //   - or as a binary property name.
        // - In \p{name=value}, 'name' is interpreted as an enumerated property name,
        //   and 'value' is interpreted as one of the available property value names.
        // - Aliases in PropertyAlias.txt and PropertyValueAlias.txt can be used.
        // - Loose matching is not applied.
        if Self::current(this) == b'{' as u32 {
            // Parse \p{[PropertyName=]PropertyNameValue}
            Self::local_Advance_0bedf(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector::<i8>::internal_push_back_T_6f541(name_1, &mut (Self::current(this) as i8));
                Self::local_Advance_0bedf(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::local_Advance_0bedf(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector::<i8>::internal_push_back_T_6f541(name_2, &mut (Self::current(this) as i8));
                    Self::local_Advance_0bedf(this);
                }
                ZoneVector::<i8>::internal_push_back_T_6f541(name_2, &mut 0); // null-terminate string.
            }
        } else {
            return false;
        }
        Self::local_Advance_0bedf(this);
        ZoneVector::<i8>::internal_push_back_T_6f541(name_1, &mut 0); // null-terminate string.
        true
    }

    pub unsafe fn local_ParseUnlimitedLengthHexNumber_i32_u32_ptr_35265(
        this: *mut Self,
        max_value: i32,
        value: *mut u32,
    ) -> bool {
        let mut x: u32 = 0;
        let mut d = HexValue(Self::current(this));
        if d < 0 {
            return false;
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value as u32 {
                return false;
            }
            Self::local_Advance_0bedf(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }

    pub unsafe fn local_ParseCharacterEscape_InClassEscapeState_d3ab9(
        this: *mut Self,
        in_class_escape_state: InClassEscapeState,
    ) -> u32 {
        Self::local_Advance_0bedf(this);
        let c = Self::current(this);
        match c {
            // CharacterEscape ::
            //   ControlEscape :: one of
            //     f n r t v
            102 /* 'f' */ => {
                Self::local_Advance_0bedf(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::local_Advance_0bedf(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::local_Advance_0bedf(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::local_Advance_0bedf(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::local_Advance_0bedf(this);
                return 11;
            }
            // CharacterEscape ::
            //   c ControlLetter
            99 /* 'c' */ => {
                let controlLetter = Self::local_Next_6efc3(this);
                let letter = controlLetter & !(b'A' as u32 ^ b'a' as u32);
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::local_Advance_i32_43683(this, 2);
                    // Control letters mapped to ASCII control characters in the range
                    // 0x00-0x1F.
                    return controlLetter & 0x1F;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u and /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidUnicodeEscape);
                    return 0;
                }
                if in_class_escape_state == in_class_escape_state::kInClass {
                    // Inside a character class, we also accept digits and underscore as
                    // control characters, unless with /u or /v. See Annex B:
                    // ES#prod-annexB-ClassControlLetter
                    if (controlLetter >= b'0' as u32 && controlLetter <= b'9' as u32) || controlLetter == b'_' as u32 {
                        Self::local_Advance_i32_43683(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            // CharacterEscape ::
            //   0 [lookahead ∉ DecimalDigit]
            //   [~UnicodeMode] LegacyOctalEscapeSequence
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::local_Next_6efc3(this) < b'0' as u32 || Self::local_Next_6efc3(this) > b'9' as u32 {
                        Self::local_Advance_0bedf(this);
                        return 0;
                    }
                }
                // For compatibility, we interpret a decimal escape that isn't
                // a back reference (and therefore either \0 or not valid according
                // to the specification) as a 1..3 digit octal character code.
                // ES#prod-annexB-LegacyOctalEscapeSequence
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, decimal escape is not interpreted as octal character
                    // code.
                    Self::ReportError(this, error::kInvalidDecimalEscape);
                    return 0;
                }
                return Self::local_ParseOctalLiteral_0f1c3(this);
            }
            // CharacterEscape ::
            //   HexEscapeSequence
            120 /* 'x' */ => {
                Self::local_Advance_0bedf(this);
                let mut value: u32 = 0;
                if Self::local_ParseHexEscape_i32_u32_ptr_4c667(this, 2, &raw mut value) {
                    return value;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidEscape);
                    return 0;
                }
                // If \x is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'x' as u32;
            }
            // CharacterEscape ::
            //   RegExpUnicodeEscapeSequence [?UnicodeMode]
            117 /* 'u' */ => {
                Self::local_Advance_0bedf(this);
                let mut value: u32 = 0;
                if Self::local_ParseUnicodeEscape_u32_ptr_141d1(this, &raw mut value) {
                    return value;
                }
                if Self::IsUnicodeMode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::ReportError(this, error::kInvalidUnicodeEscape);
                    return 0;
                }
                // If \u is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'u' as u32;
            }
            _ => {}
        }
        // CharacterEscape ::
        //   IdentityEscape[?UnicodeMode, ?N]
        //
        // * With /u, no identity escapes except for syntax characters are
        //   allowed.
        // * With /v, no identity escapes except for syntax characters and
        //   ClassSetReservedPunctuators (if within a class) are allowed.
        // * Without /u or /v:
        //   * '\c' is not an IdentityEscape.
        //   * '\k' is not an IdentityEscape when named captures exist.
        //   * Otherwise, all identity escapes are allowed.
        if Self::unicode_sets(this) && in_class_escape_state == in_class_escape_state::kInClass {
            if Self::IsClassSetReservedPunctuator(c) {
                Self::local_Advance_0bedf(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::local_Advance_0bedf(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::local_Advance_0bedf(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::local_HasNamedCaptures_InClassEscapeState_5cf69(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }

    pub unsafe fn local_ParseClassSetCharacter_c9acd(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_6efc3(this);
            match next {
                98 /* 'b' */ => {
                    Self::local_Advance_i32_43683(this, 2);
                    return 8;
                }
                kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::local_ParseCharacterEscape_InClassEscapeState_d3ab9(
                this,
                ParserImpl_ParseClassSetCharacter_kInClassEscape,
            );
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::local_IsClassSetReservedDoublePunctuator_u32_fb665(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::local_Advance_0bedf(this);
        c
    }
}

impl ParserImpl<u8, 0> {
    /// Pattern ::
    ///   Disjunction
    pub unsafe fn local_ParsePattern_54807(this: *mut Self) -> *mut Tree {
        let result = Self::local_ParseDisjunction_ad9f5(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::local_PatchNamedBackReferences_2c9b3(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        // If the result of parsing is a literal string atom, and it has the
        // same length as the input, then the atom is identical to the input.
        if ((**(result as *const *const Tree_vtable)).IsAtom)(result)
            && Atom::length(((**(result as *const *const Tree_vtable)).AsAtom)(result)) == Self::input_length(this)
        {
            (*this).simple_ = true;
        }
        result
    }

    /// Disjunction ::
    ///   Alternative
    ///   Alternative | Disjunction
    /// Alternative ::
    ///   [empty]
    ///   Term Alternative
    /// Term ::
    ///   Assertion
    ///   Atom
    ///   Atom Quantifier
    pub unsafe fn local_ParseDisjunction_ad9f5(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::local!(initial_state, ParserState<0>);
        <ParserState<0>>::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState<0>>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector<u16>>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = <ParserState<0>>::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                kEndMarker => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if <ParserState<0>>::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_0::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !<ParserState<0>>::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::local_Advance_734ab(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = Builder_0::ToRegExp(builder);
                    let end_capture_index = Self::captures_started(this);
                    let capture_index = <ParserState<0>>::capture_index(state);
                    let group_type = <ParserState<0>>::group_type(state);
                    // Build result of subexpression.
                    if group_type == CAPTURE {
                        if <ParserState<0>>::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex::<Builder_0>(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                        let capture = Self::GetCapture(this, capture_index);
                        Capture::set_body(capture, body);
                        body = capture as *mut Tree;
                    } else if group_type == __GROUPING {
                        body = Zone::internal_New_T_102_41a51::<Group>(Self::zone(this), Group::new(body, Builder_0::flags(builder))) as *mut Tree;
                    } else {
                        let is_positive = group_type == POSITIVE_LOOKAROUND;
                        body = Zone::internal_New_T_102_41a51::<Lookaround>(Self::zone(this), Lookaround::new(body, is_positive, end_capture_index.wrapping_sub(capture_index), capture_index, <ParserState<0>>::lookaround_type(state), (*this).lookaround_count_)) as *mut Tree;
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = <ParserState<0>>::previous_state(state);
                    builder = <ParserState<0>>::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    Builder_0::AddAtom(builder, body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::local_Advance_734ab(this);
                    <ParserState<0>>::NewAlternative(state, Self::captures_started(this));
                    Builder_0::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::local_Advance_734ab(this);
                    let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(if Builder_0::multiline(builder) { assertion_type::START_OF_LINE } else { assertion_type::START_OF_INPUT }));
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::local_Advance_734ab(this);
                    let mut assertion_type: Assertion_Type = if Builder_0::multiline(builder) { assertion_type::END_OF_LINE } else { assertion_type::END_OF_INPUT };
                    let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::local_Advance_734ab(this);
                    let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                    if Builder_0::dotall(builder) {
                        // Everything.
                        CharacterRange::AddClassEscape(standard_character_set::kEverything, ranges, false, Self::zone(this));
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::AddClassEscape(standard_character_set::kNotLineTerminator, ranges, false, Self::zone(this));
                    }
                    let cc = Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1());
                    Builder_0::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::local_ParseOpenParenthesis_ParserState_0_ptr_e6cca(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = <ParserState<0>>::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::local_ParseCharacterClass_Builder_0_ptr_a78ca(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ((**(cc.tree as *const *const Tree_vtable)).IsClassRanges)(cc.tree) {
                        Builder_0::AddClassRanges(builder, ((**(cc.tree as *const *const Tree_vtable)).AsClassRanges)(cc.tree));
                    } else {
                        Builder_0::AddTerm(builder, cc.tree);
                    }
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::local_Next_84f99(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = assertion_type::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = assertion_type::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = assertion_type::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = assertion_type::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        // AtomEscape ::
                        //   [+UnicodeMode] DecimalEscape
                        //   [~UnicodeMode] DecimalEscape but only if the CapturingGroupNumber
                        //                  of DecimalEscape is ≤ NcapturingParens
                        //   CharacterEscape (some cases of this mixed in too)
                        //
                        // TODO(jgruber): It may make sense to disentangle all the different
                        // cases and make the structure mirror the spec, e.g. for AtomEscape:
                        //
                        //  if (TryParseDecimalEscape(...)) return;
                        //  if (TryParseCharacterClassEscape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::local_ParseBackReferenceIndex_i32_ptr_113f9(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if <ParserState<0>>::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_0::AddEmpty(builder);
                                    } else {
                                        let capture = Self::GetCapture(this, index);
                                        let atom = Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new_Capture_ptr(capture, Self::zone(this))) as *mut Tree;
                                        Builder_0::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::local_Next_84f99(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_0::AddCharacter(builder, first_digit as u16);
                                    Self::local_Advance_i32_6fcaf(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::local_Advance_734ab(this);
                            if Self::IsUnicodeMode(this) && Self::local_Next_84f99(this) >= b'0' as u32 && Self::local_Next_84f99(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::local_ParseOctalLiteral_7321d(this);
                            Builder_0::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type::BOUNDARY));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type::NON_BOUNDARY));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::local_Next_84f99(this);
                            let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__4b029(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::local_add_unicode_case_equivalents_const_066ef(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc = Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1());
                                Builder_0::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_6fcaf(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::local_Next_84f99(this);
                            let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                            let mut strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            if Self::unicode_sets(this) {
                                strings = Zone::internal_New_Zone_ptr_102_01757::<base_Vector_d161b<u32>, *mut Tree, CharacterClassStringLess>(Self::zone(this), Self::zone(this));
                            }
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__4b029(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::local_add_unicode_case_equivalents_const_066ef(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = if Self::unicode_sets(this) { Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree } else { Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1()) as *mut Tree };
                                Builder_0::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_6fcaf(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        // AtomEscape ::
                        //   k GroupName
                        // AtomEscape ::
                        //   CharacterEscape
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::local_HasNamedCaptures_InClassEscapeState_0a41b(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::local_Advance_i32_6fcaf(this, 2);
                                    Self::local_ParseNamedBackReference_Builder_0_ptr_ParserState_0_ptr_1b3a8(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::local_ParseCharacterEscape_InClassEscapeState_5e329(this, in_class_escape_state::kNotInClass);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            Builder_0::AddUnicodeCharacter(builder, c);
                        }
                    }
                }
                _ => {
                    if on_1 == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_ccfd9(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed_ {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::ReportError(this, error::kNothingToRepeat);
                        }
                    }
                    if matches!(on_1, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::IsUnicodeMode(this) {
                            return Self::ReportError(this, error::kLoneQuantifierBrackets);
                        }
                    }
                    Builder_0::AddUnicodeCharacter(builder, Self::current(this));
                    Self::local_Advance_734ab(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::local_Advance_734ab(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::local_Advance_734ab(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::local_Advance_734ab(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_ccfd9(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::ReportError(this, error::kRangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::IsUnicodeMode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::ReportError(this, error::kIncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::local_Advance_734ab(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::local_Advance_734ab(this);
            }
            if !Builder_0::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }

    pub unsafe fn local_ParseOpenParenthesis_ParserState_0_ptr_e6cca(
        this: *mut Self,
        state: *mut ParserState<0>,
    ) -> *mut ParserState<0> {
        let mut lookaround_type = <ParserState<0>>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = CAPTURE;
        let mut flags = Builder_0::flags(<ParserState<0>>::builder(state));
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = <Flags<i32>>::base_new_c6769();
        Self::local_Advance_734ab(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::local_Next_84f99(this);
                match next {
                    45 /* '-' */ => {
                        Self::local_Advance_734ab(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::local_Advance_734ab(this);
                        parsing_modifiers = true;
                        let flag = *__Cr_optional_15d95::<i32>::__Cr_value_35947(&mut TryFlagFromChar(next as i8));
                        if base_op_and_T_T_10d27(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut modifiers, flag);
                        <Flags<i32>>::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::local_Advance_734ab(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        if Self::local_Next_84f99(this) == b'=' as u32 {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::local_Next_84f99(this) == b'!' as u32 {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::local_Advance_734ab(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState<0>>();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_i32() == 0 {
                Self::ReportError(this, error::kInvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<0>>();
            }
        }
        if subexpr_type == CAPTURE {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState<0>>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::local_ParseCaptureGroupName_ece25(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState<0>>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_0(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started_,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    pub unsafe fn local_ParseNamedBackReference_Builder_0_ptr_ParserState_0_ptr_1b3a8(
        this: *mut Self,
        builder: *mut Builder_0,
        state: *mut ParserState<0>,
    ) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::local_Advance_734ab(this);
        let name = Self::local_ParseCaptureGroupName_ece25(this);
        if name.is_null() {
            return false;
        }
        if <ParserState<0>>::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_0::AddEmpty(builder);
        } else {
            let atom =
                Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new(Self::zone(this)));
            BackReference::set_name(atom, name);
            Builder_0::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::internal_New_T_102_41a51::<ZoneList<*mut BackReference>>(
                    Self::zone(this),
                    ZoneList::<*mut BackReference>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
                );
            }
            ZoneList::<*mut BackReference>::internal_Add_T_Zone_ptr_b3f8d(
                (*this).named_back_references_,
                atom,
                Self::zone(this),
            );
        }
        true
    }

    /// https://tc39.es/ecma262/#prod-ClassRanges
    pub unsafe fn local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_77696(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_389c6(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed_ {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::local_Advance_734ab(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_1),
                            Self::zone(this),
                        );
                    }
                    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                        ranges,
                        &CharacterRange::Singleton(b'-' as u32),
                        Self::zone(this),
                    );
                    break;
                }
                Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_389c6(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed_ {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::IsUnicodeMode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::ReportError(this, error::kInvalidCharacterClass);
                    }
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_1),
                            Self::zone(this),
                        );
                    }
                    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                        ranges,
                        &CharacterRange::Singleton(b'-' as u32),
                        Self::zone(this),
                    );
                    if !is_class_2 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_2),
                            Self::zone(this),
                        );
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
                ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                    ranges,
                    &CharacterRange::Range(char_1, char_2),
                    Self::zone(this),
                );
            } else if !is_class_1 {
                ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                    ranges,
                    &CharacterRange::Singleton(char_1),
                    Self::zone(this),
                );
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    /// Parse inside a class. Either add escaped class to the range, or return
    /// false and pass parsed single character through |char_out|.
    /// https://tc39.es/ecma262/#prod-ClassEscape
    pub unsafe fn local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_389c6(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::local_Advance_734ab(this);
            return;
        }
        let next = Self::local_Next_84f99(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::local_Advance_i32_6fcaf(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::local_Advance_i32_6fcaf(this, 2);
                    return;
                }
            }
            kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape =
            Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__4b029(
                this,
                next,
                ParserImpl_ParseClassEscape_kInClassEscape,
                ranges,
                std::ptr::null_mut::<CharacterClassStrings>(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if Self::failed(this) {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out =
            Self::local_ParseCharacterEscape_InClassEscapeState_5e329(this, ParserImpl_ParseClassEscape_kInClassEscape);
    }

    /// Returns ClassSetResult containing validity and string presence.
    /// https://tc39.es/ecma262/#prod-CharacterClassEscape
    pub unsafe fn local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__4b029(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_0 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::AddClassEscape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                Self::local_Advance_i32_6fcaf(this, 2);
                ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_0::Failure();
                }
                let negate = next == b'P' as u32;
                Self::local_Advance_i32_6fcaf(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_acd47(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                let result = Self::local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_4b8a9(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                result
            }
            _ => ClassSetResult_0::Failure(),
        }
    }

    /// https://tc39.es/ecma262/#prod-ClassStringDisjunction
    pub unsafe fn local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_b231d(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_0 {
        Self::local_Advance_i32_6fcaf(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::local_Advance_734ab(this);
        let mut string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
            Self::zone(this),
            ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
        );
        rt::local!(string_storage, SmallZoneVector<*mut Tree, 8>);
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(string_storage, Self::zone(this));
        rt::local!(string_builder, TextBuilder_0);
        TextBuilder_0::ctor(string_builder, Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_193df(
                    this,
                    string,
                    TextBuilder_0::ToRegExp(string_builder),
                    ranges,
                    strings,
                );
                string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
                    Self::zone(this),
                    ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
                );
                base_SmallVector_cb3a9::<*mut Tree, 8>::clear(
                    string_storage as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                );
                Self::local_Advance_734ab(this);
            } else {
                let mut c = Self::local_ParseClassSetCharacter_e7639(this);
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::internal_Add_T_Zone_ptr_b3f8d(string, c, Self::zone(this));
                TextBuilder_0::AddUnicodeCharacter(string_builder, c);
            }
        }
        contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_193df(
            this,
            string,
            TextBuilder_0::ToRegExp(string_builder),
            ranges,
            strings,
        );
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::local_Advance_734ab(this);
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSetOperand
    /// Tree returned based on type_out:
    ///  * kNestedClass: ClassSetExpression
    ///  * For all other types: ClassSetOperand
    pub unsafe fn local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_4bb22(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
        );
        let strings = Zone::internal_New_Zone_ptr_102_01757::<
            base_Vector_d161b<u32>,
            *mut Tree,
            CharacterClassStringLess,
        >(Self::zone(this), Self::zone(this));
        let mut character: u32 = 0;
        let mut operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__ac6c1(
            this,
            builder,
            type_out,
            ranges,
            strings,
            &raw mut character,
        );
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        // ClassSetRange is only used within ClassSetUnion().
        // There are no restrictions for kCharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if *type_out == class_set_operand_type::kClassSetCharacter {
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                    this,
                    ranges,
                    CharacterRange::Singleton(character),
                );
            }
            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
        }
        operand
    }

    /// https://tc39.es/ecma262/#prod-ClassSetOperand
    /// Based on |type_out| either a tree is returned or
    /// |ranges|/|strings|/|character| modified. If a tree is returned,
    /// ranges/strings are not modified. If |type_out| is kNestedClass, a tree of
    /// type ClassSetExpression is returned. If | type_out| is
    /// kClassSetCharacter, |character| is set and nullptr returned. For all other
    /// types, |ranges|/|strings|/|character| is modified and nullptr is returned.
    pub unsafe fn local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__ac6c1(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_0 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_84f99(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_b231d(
                    this, ranges, strings,
                );
            }
            let escape_result =
                Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__4b029(
                    this,
                    next,
                    ParserImpl_ParseClassSetOperand_kInClassEscape,
                    ranges,
                    strings,
                    Self::zone(this),
                    Self::local_add_unicode_case_equivalents_const_066ef(this),
                );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = class_set_operand_type::kCharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = class_set_operand_type::kNestedClass;
            return Self::local_ParseCharacterClass_Builder_0_ptr_a78ca(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::local_ParseClassSetCharacter_e7639(this);
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
    }

    /// https://tc39.es/ecma262/#prod-ClassUnion
    pub unsafe fn local_ParseClassUnion_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_e9ec7(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
        mut ranges: *mut ZoneList<CharacterRange>,
        mut strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_0 {
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        }
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::local_Next_84f99(this) == b'-' as u32 {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
                }
                Self::local_Advance_734ab(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                }
                // If the lhs and rhs around '-' are both ClassSetCharacters, they
                // represent a character range.
                // In case one of them is not a ClassSetCharacter, it is a syntax error,
                // as '-' can not be used unescaped within a class with /v.
                // See
                // https://tc39.es/ecma262/#prod-ClassSetRange
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterClass), false);
                }
                let from = character;
                Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__ac6c1(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterClass), false);
                }
                if from > character {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kOutOfOrderCharacterClass), false);
                }
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                    this,
                    ranges,
                    CharacterRange::Range(from, character),
                );
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                        this,
                        ranges,
                        CharacterRange::Singleton(character),
                    );
                }
                let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__ac6c1(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= MayContainStrings_0(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
                if !operand.tree.is_null() {
                    if !ZoneList::<CharacterRange>::is_empty(ranges)
                        || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
                    {
                        may_contain_strings |=
                            !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
                        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                            operands,
                            Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree,
                            Self::zone(this),
                        );
                        ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                            Self::zone(this),
                            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
                        );
                        strings = Zone::internal_New_Zone_ptr_102_01757::<
                            base_Vector_d161b<u32>,
                            *mut Tree,
                            CharacterClassStringLess,
                        >(Self::zone(this), Self::zone(this));
                    }
                    ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
                }
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                this,
                ranges,
                CharacterRange::Singleton(character),
            );
        }
        // Add the range we started building as operand.
        if !ZoneList::<CharacterRange>::is_empty(ranges)
            || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
        {
            may_contain_strings |= !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                operands,
                Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree,
                Self::zone(this),
            );
        }
        Self::local_Advance_734ab(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let tree: *mut Tree = if ZoneList::<*mut Tree>::is_empty(operands) {
            // Return empty expression if no operands were added (e.g. [\P{Any}]
            // produces an empty range).
            ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree
        } else {
            Zone::New_ClassSetExpression(
                Self::zone(this),
                class_set_expression_operation_type::kUnion,
                is_negated,
                may_contain_strings,
                operands,
            ) as *mut Tree
        };
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassIntersection
    pub unsafe fn local_ParseClassIntersection_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_da109(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::local_Next_84f99(this) != b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::local_Advance_i32_6fcaf(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_4bb22(
                this,
                builder,
                &raw mut operand_type,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_0(operand_type, operand);
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        Self::local_Advance_734ab(this);
        let tree = Zone::New_ClassSetExpression(
            Self::zone(this),
            class_set_expression_operation_type::kIntersection,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSubtraction
    pub unsafe fn local_ParseClassSubtraction_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_37944(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::local_Next_84f99(this) != b'-' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::local_Advance_i32_6fcaf(this, 2);
            let mut dummy: ClassSetOperandType = 0; // unused
            let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_4bb22(
                this,
                builder,
                &raw mut dummy,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::local_Advance_734ab(this);
        let tree = Zone::New_ClassSetExpression(
            Self::zone(this),
            class_set_expression_operation_type::kSubtraction,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-CharacterClass
    pub unsafe fn local_ParseCharacterClass_Builder_0_ptr_a78ca(
        this: *mut Self,
        builder: *const Builder_0,
    ) -> ClassSetResult_0 {
        Self::local_Advance_734ab(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::local_Advance_734ab(this);
        }
        let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        if Self::current(this) == b']' as u32 {
            Self::local_Advance_734ab(this);
            let tree: *mut Tree = if Self::unicode_sets(this) {
                ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree
            } else {
                let mut class_ranges_flags = <Flags<u32>>::base_new_fa6b1();
                if is_negated {
                    class_ranges_flags = <Flags<u32>>::base_new_T_a7beb(ClassRanges::NEGATED);
                }
                Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, class_ranges_flags) as *mut Tree
            };
            return ClassSetResult_0::new(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_77696(
                this,
                ranges,
                Self::local_add_unicode_case_equivalents_const_066ef(this),
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
            }
            Self::local_Advance_734ab(this);
            let mut character_class_flags = <Flags<u32>>::base_new_fa6b1();
            if is_negated {
                character_class_flags = <Flags<u32>>::base_new_T_a7beb(ClassRanges::NEGATED);
            }
            if !Self::ignore_case(this) {
                <Flags<u32>>::base_op_or_assign_T_1775b(
                    &raw mut character_class_flags,
                    ClassRanges::NO_CASE_FOLDING_NEEDED,
                );
            }
            if !Self::IsUnicodeMode(this) {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                <Flags<u32>>::base_op_or_assign_T_1775b(
                    &raw mut character_class_flags,
                    ClassRanges::IS_CERTAINLY_ONE_CODE_POINT,
                );
            }
            let tree =
                Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, character_class_flags) as *mut Tree;
            ClassSetResult_0::new(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings = Zone::internal_New_Zone_ptr_102_01757::<
                base_Vector_d161b<u32>,
                *mut Tree,
                CharacterClassStringLess,
            >(Self::zone(this), Self::zone(this));
            let mut character: u32 = 0;
            let mut operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__ac6c1(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::local_Next_84f99(this) == b'-' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::local_ParseClassSubtraction_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_37944(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::local_Next_84f99(this) == b'&' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::local_ParseClassIntersection_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_da109(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::local_ParseClassUnion_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_e9ec7(
                this,
                builder,
                is_negated,
                operand,
                operand_type,
                ranges,
                strings,
                character,
            )
        }
    }

    pub unsafe fn local_Parse_CompileData_ptr_c293e(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::local_ParsePattern_54807(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        (*result).tree = tree;
        let capture_count = Self::captures_started(this);
        (*result).simple =
            ((**(tree as *const *const Tree_vtable)).IsAtom)(tree) && Self::simple(this) && capture_count == 0;
        (*result).contains_anchor = Self::contains_anchor(this);
        (*result).capture_count = capture_count;
        (*result).named_captures = Self::GetNamedCaptures(this);
        true
    }
}

impl ParserImpl<u8, 1> {
    pub unsafe fn local_ParsePattern_a433c(this: *mut Self) -> *mut Tree {
        let result = Self::local_ParseDisjunction_4ea70(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::local_PatchNamedBackReferences_f93f1(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        result
    }

    pub unsafe fn local_ParseDisjunction_4ea70(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::local!(initial_state, ParserState<1, Builder_1>);
        ParserState::<1, Builder_1>::ctor_ParserState_1_ptr(
            initial_state,
            std::ptr::null_mut::<ParserState<1, Builder_1>>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector<u16>>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState::<1, Builder_1>::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                kEndMarker => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState::<1, Builder_1>::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_1::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState::<1, Builder_1>::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::local_Advance_734ab(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = ParserState::<1, Builder_1>::capture_index(state);
                    let group_type = ParserState::<1, Builder_1>::group_type(state);
                    // Build result of subexpression.
                    if group_type == CAPTURE {
                        if ParserState::<1, Builder_1>::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex::<Builder_1>(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                    } else if group_type != __GROUPING {
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = ParserState::<1, Builder_1>::lookaround_type(state);
                    state = ParserState::<1, Builder_1>::previous_state(state);
                    builder = ParserState::<1, Builder_1>::builder(state);
                    (*this).flags_ = (*builder).flags();
                    // Lookarounds need special treatment in VerifySyntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::kVerifySyntax>::AddQuantifierToAtom.
                    if group_type == POSITIVE_LOOKAROUND || group_type == NEGATIVE_LOOKAROUND {
                        Builder_1::AddLookaround(builder, prev_lookaround_type);
                    } else {
                        Builder_1::AddAtom(builder, std::ptr::null_mut::<Tree>());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::local_Advance_734ab(this);
                    ParserState::<1, Builder_1>::NewAlternative(state, Self::captures_started(this));
                    Builder_1::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::local_Advance_734ab(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::local_Advance_734ab(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::local_Advance_734ab(this);
                    if (*builder).dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                    Builder_1::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::local_ParseOpenParenthesis_ParserState_1_ptr_6cc96(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState::<1, Builder_1>::builder(state);
                    (*this).flags_ = (*builder).flags();
                    continue;
                }
                91 /* '[' */ => {
                    Self::local_ParseCharacterClass_Builder_1_ptr_acf6c(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    Builder_1::AddClassRanges(builder, std::ptr::null_mut::<ClassRanges>());
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::local_Next_84f99(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = assertion_type::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = assertion_type::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = assertion_type::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = assertion_type::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        // AtomEscape ::
                        //   [+UnicodeMode] DecimalEscape
                        //   [~UnicodeMode] DecimalEscape but only if the CapturingGroupNumber
                        //                  of DecimalEscape is ≤ NcapturingParens
                        //   CharacterEscape (some cases of this mixed in too)
                        //
                        // TODO(jgruber): It may make sense to disentangle all the different
                        // cases and make the structure mirror the spec, e.g. for AtomEscape:
                        //
                        //  if (TryParseDecimalEscape(...)) return;
                        //  if (TryParseCharacterClassEscape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::local_ParseBackReferenceIndex_i32_ptr_113f9(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState::<1, Builder_1>::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_1::AddEmpty(builder);
                                    } else {
                                        let atom: *mut Tree = std::ptr::null_mut::<Tree>();
                                        Builder_1::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::local_Next_84f99(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_1::AddCharacter(builder, first_digit as u16);
                                    Self::local_Advance_i32_6fcaf(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::local_Advance_734ab(this);
                            if Self::IsUnicodeMode(this) && Self::local_Next_84f99(this) >= b'0' as u32 && Self::local_Next_84f99(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::local_ParseOctalLiteral_7321d(this);
                            Builder_1::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::local_Next_84f99(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__0a2a6(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::local_add_unicode_case_equivalents_const_b9e5b(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                                Builder_1::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_6fcaf(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::local_Next_84f99(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__0a2a6(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::local_add_unicode_case_equivalents_const_b9e5b(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = std::ptr::null_mut::<Tree>();
                                Builder_1::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_6fcaf(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        // AtomEscape ::
                        //   k GroupName
                        // AtomEscape ::
                        //   CharacterEscape
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::local_HasNamedCaptures_InClassEscapeState_0a41b(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::local_Advance_i32_6fcaf(this, 2);
                                    Self::local_ParseNamedBackReference_Builder_1_ptr_ParserState_1_ptr_95ed3(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::local_ParseCharacterEscape_InClassEscapeState_5e329(this, in_class_escape_state::kNotInClass);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            Builder_1::AddUnicodeCharacter(builder, c);
                        }
                    }
                }
                _ => {
                    if on_1 == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_ccfd9(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed_ {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::ReportError(this, error::kNothingToRepeat);
                        }
                    }
                    if matches!(on_1, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::IsUnicodeMode(this) {
                            return Self::ReportError(this, error::kLoneQuantifierBrackets);
                        }
                    }
                    Builder_1::AddUnicodeCharacter(builder, Self::current(this));
                    Self::local_Advance_734ab(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::local_Advance_734ab(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::local_Advance_734ab(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::local_Advance_734ab(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_ccfd9(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::ReportError(this, error::kRangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::IsUnicodeMode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::ReportError(this, error::kIncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::local_Advance_734ab(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::local_Advance_734ab(this);
            }
            if !Builder_1::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }

    pub unsafe fn local_ParseOpenParenthesis_ParserState_1_ptr_6cc96(
        this: *mut Self,
        state: *mut ParserState<1, Builder_1>,
    ) -> *mut ParserState<1, Builder_1> {
        let mut lookaround_type = ParserState::<1, Builder_1>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = CAPTURE;
        let mut flags = (*ParserState::<1, Builder_1>::builder(state)).flags();
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = <Flags<i32>>::base_new_c6769();
        Self::local_Advance_734ab(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::local_Next_84f99(this);
                match next {
                    45 /* '-' */ => {
                        Self::local_Advance_734ab(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::local_Advance_734ab(this);
                        parsing_modifiers = true;
                        let flag = *__Cr_optional_15d95::<i32>::__Cr_value_35947(&mut TryFlagFromChar(next as i8));
                        if base_op_and_T_T_10d27(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut modifiers, flag);
                        <Flags<i32>>::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::local_Advance_i32_6fcaf(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::local_Advance_734ab(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        if Self::local_Next_84f99(this) == b'=' as u32 {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::local_Next_84f99(this) == b'!' as u32 {
                            Self::local_Advance_i32_6fcaf(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::local_Advance_734ab(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_i32() == 0 {
                Self::ReportError(this, error::kInvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<1, Builder_1>>();
            }
        }
        if subexpr_type == CAPTURE {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState<1, Builder_1>>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::local_ParseCaptureGroupName_ece25(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_1(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started_,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    pub unsafe fn local_ParseNamedBackReference_Builder_1_ptr_ParserState_1_ptr_95ed3(
        this: *mut Self,
        builder: *mut Builder_1,
        state: *mut ParserState<1, Builder_1>,
    ) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::local_Advance_734ab(this);
        let name = Self::local_ParseCaptureGroupName_ece25(this);
        if name.is_null() {
            return false;
        }
        if ParserState::<1, Builder_1>::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_1::AddEmpty(builder);
        } else {
            let atom =
                Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new(Self::zone(this)));
            BackReference::set_name(atom, name);
            Builder_1::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::internal_New_T_102_41a51::<ZoneList<*mut BackReference>>(
                    Self::zone(this),
                    ZoneList::<*mut BackReference>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
                );
            }
            ZoneList::<*mut BackReference>::internal_Add_T_Zone_ptr_b3f8d(
                (*this).named_back_references_,
                atom,
                Self::zone(this),
            );
        }
        true
    }

    pub unsafe fn local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_df5bd(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_34863(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed_ {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::local_Advance_734ab(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    break;
                }
                Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_34863(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed_ {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::IsUnicodeMode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::ReportError(this, error::kInvalidCharacterClass);
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_34863(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::local_Advance_734ab(this);
            return;
        }
        let next = Self::local_Next_84f99(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::local_Advance_i32_6fcaf(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::local_Advance_i32_6fcaf(this, 2);
                    return;
                }
            }
            kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape =
            Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__0a2a6(
                this,
                next,
                ParserImpl_ParseClassEscape_kInClassEscape,
                ranges,
                std::ptr::null_mut::<CharacterClassStrings>(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if Self::failed(this) {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out =
            Self::local_ParseCharacterEscape_InClassEscapeState_5e329(this, ParserImpl_ParseClassEscape_kInClassEscape);
    }

    pub unsafe fn local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__0a2a6(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_1 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                Self::local_Advance_i32_6fcaf(this, 2);
                ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_1::Failure();
                }
                let negate = next == b'P' as u32;
                Self::local_Advance_i32_6fcaf(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_acd47(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                let result = Self::local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_624b9(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                result
            }
            _ => ClassSetResult_1::Failure(),
        }
    }

    pub unsafe fn local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_b3760(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_1 {
        Self::local_Advance_i32_6fcaf(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::local_Advance_734ab(this);
        let mut string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
            Self::zone(this),
            ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
        );
        rt::local!(string_storage, SmallZoneVector<*mut Tree, 8>);
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(string_storage, Self::zone(this));
        let mut string_builder = TextBuilder_1::new(Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_959f9(
                    this,
                    string,
                    TextBuilder_1::ToRegExp(&raw mut string_builder),
                    ranges,
                    strings,
                );
                string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
                    Self::zone(this),
                    ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
                );
                base_SmallVector_cb3a9::<*mut Tree, 8>::clear(
                    string_storage as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                );
                Self::local_Advance_734ab(this);
            } else {
                let mut c = Self::local_ParseClassSetCharacter_e7639(this);
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::internal_Add_T_Zone_ptr_b3f8d(string, c, Self::zone(this));
            }
        }
        contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_959f9(
            this,
            string,
            TextBuilder_1::ToRegExp(&raw mut string_builder),
            ranges,
            strings,
        );
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::local_Advance_734ab(this);
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_708df(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
        let mut character: u32 = 0;
        let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__c8564(
            this,
            builder,
            type_out,
            ranges,
            strings,
            &raw mut character,
        );
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        operand
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__c8564(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_1 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_84f99(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_b3760(
                    this, ranges, strings,
                );
            }
            let escape_result =
                Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__0a2a6(
                    this,
                    next,
                    ParserImpl_ParseClassSetOperand_kInClassEscape,
                    ranges,
                    strings,
                    Self::zone(this),
                    Self::local_add_unicode_case_equivalents_const_b9e5b(this),
                );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = class_set_operand_type::kCharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = class_set_operand_type::kNestedClass;
            return Self::local_ParseCharacterClass_Builder_1_ptr_acf6c(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::local_ParseClassSetCharacter_e7639(this);
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
    }

    pub unsafe fn local_ParseClassUnion_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_79d30(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_1 {
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::local_Next_84f99(this) == b'-' as u32 {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidClassSetOperation),
                        false,
                    );
                }
                Self::local_Advance_734ab(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                }
                // If the lhs and rhs around '-' are both ClassSetCharacters, they
                // represent a character range.
                // In case one of them is not a ClassSetCharacter, it is a syntax error,
                // as '-' can not be used unescaped within a class with /v.
                // See
                // https://tc39.es/ecma262/#prod-ClassSetRange
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidCharacterClass),
                        false,
                    );
                }
                let from = character;
                Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__c8564(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidCharacterClass),
                        false,
                    );
                }
                if from > character {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kOutOfOrderCharacterClass),
                        false,
                    );
                }
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                    this,
                    ranges,
                    CharacterRange::Range(from, character),
                );
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                        this,
                        ranges,
                        CharacterRange::Singleton(character),
                    );
                }
                let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__c8564(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= MayContainStrings_1(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                this,
                ranges,
                CharacterRange::Singleton(character),
            );
        }
        Self::local_Advance_734ab(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassIntersection_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_a7e00(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::local_Next_84f99(this) != b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::local_Advance_i32_6fcaf(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_708df(
                this,
                builder,
                &raw mut operand_type,
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_1(operand_type, operand);
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        Self::local_Advance_734ab(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassSubtraction_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_ad10c(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::local_Next_84f99(this) != b'-' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::local_Advance_i32_6fcaf(this, 2);
            let mut dummy: ClassSetOperandType = 0; // unused
            Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_708df(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::local_Advance_734ab(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseCharacterClass_Builder_1_ptr_acf6c(
        this: *mut Self,
        builder: *const Builder_1,
    ) -> ClassSetResult_1 {
        Self::local_Advance_734ab(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::local_Advance_734ab(this);
        }
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        if Self::current(this) == b']' as u32 {
            Self::local_Advance_734ab(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            return ClassSetResult_1::new_Tree_ptr(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_df5bd(
                this,
                ranges,
                Self::local_add_unicode_case_equivalents_const_b9e5b(this),
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kUnterminatedCharacterClass),
                    false,
                );
            }
            Self::local_Advance_734ab(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            ClassSetResult_1::new_Tree_ptr(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
            let mut character: u32 = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__c8564(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::local_Next_84f99(this) == b'-' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::local_ParseClassSubtraction_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_ad10c(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::local_Next_84f99(this) == b'&' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::local_ParseClassIntersection_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_a7e00(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::local_ParseClassUnion_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_79d30(
                this,
                builder,
                is_negated,
                operand,
                operand_type,
                ranges,
                strings,
                character,
            )
        }
    }

    pub unsafe fn local_Parse_CompileData_ptr_88878(this: *mut Self, result: *mut CompileData) -> bool {
        Self::local_ParsePattern_a433c(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        true
    }
}

impl ParserImpl<u16, 0> {
    pub unsafe fn local_ParsePattern_b941f(this: *mut Self) -> *mut Tree {
        let result = Self::local_ParseDisjunction_c7547(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::local_PatchNamedBackReferences_2c9b3(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        // If the result of parsing is a literal string atom, and it has the
        // same length as the input, then the atom is identical to the input.
        if ((**(result as *const *const Tree_vtable)).IsAtom)(result)
            && Atom::length(((**(result as *const *const Tree_vtable)).AsAtom)(result)) == Self::input_length(this)
        {
            (*this).simple_ = true;
        }
        result
    }

    pub unsafe fn local_ParseDisjunction_c7547(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::local!(initial_state, ParserState<0>);
        <ParserState<0>>::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState<0>>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector<u16>>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = <ParserState<0>>::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                kEndMarker => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if <ParserState<0>>::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_0::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !<ParserState<0>>::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::local_Advance_0bedf(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = Builder_0::ToRegExp(builder);
                    let end_capture_index = Self::captures_started(this);
                    let capture_index = <ParserState<0>>::capture_index(state);
                    let group_type = <ParserState<0>>::group_type(state);
                    // Build result of subexpression.
                    if group_type == CAPTURE {
                        if <ParserState<0>>::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex::<Builder_0>(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                        let capture = Self::GetCapture(this, capture_index);
                        Capture::set_body(capture, body);
                        body = capture as *mut Tree;
                    } else if group_type == __GROUPING {
                        body = Zone::internal_New_T_102_41a51::<Group>(Self::zone(this), Group::new(body, Builder_0::flags(builder))) as *mut Tree;
                    } else {
                        let is_positive = group_type == POSITIVE_LOOKAROUND;
                        body = Zone::internal_New_T_102_41a51::<Lookaround>(Self::zone(this), Lookaround::new(body, is_positive, end_capture_index.wrapping_sub(capture_index), capture_index, <ParserState<0>>::lookaround_type(state), (*this).lookaround_count_)) as *mut Tree;
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = <ParserState<0>>::previous_state(state);
                    builder = <ParserState<0>>::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    Builder_0::AddAtom(builder, body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::local_Advance_0bedf(this);
                    <ParserState<0>>::NewAlternative(state, Self::captures_started(this));
                    Builder_0::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::local_Advance_0bedf(this);
                    let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(if Builder_0::multiline(builder) { assertion_type::START_OF_LINE } else { assertion_type::START_OF_INPUT }));
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::local_Advance_0bedf(this);
                    let mut assertion_type: Assertion_Type = if Builder_0::multiline(builder) { assertion_type::END_OF_LINE } else { assertion_type::END_OF_INPUT };
                    let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::local_Advance_0bedf(this);
                    let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                    if Builder_0::dotall(builder) {
                        // Everything.
                        CharacterRange::AddClassEscape(standard_character_set::kEverything, ranges, false, Self::zone(this));
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::AddClassEscape(standard_character_set::kNotLineTerminator, ranges, false, Self::zone(this));
                    }
                    let cc = Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1());
                    Builder_0::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::local_ParseOpenParenthesis_ParserState_0_ptr_84d64(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = <ParserState<0>>::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::local_ParseCharacterClass_Builder_0_ptr_92080(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ((**(cc.tree as *const *const Tree_vtable)).IsClassRanges)(cc.tree) {
                        Builder_0::AddClassRanges(builder, ((**(cc.tree as *const *const Tree_vtable)).AsClassRanges)(cc.tree));
                    } else {
                        Builder_0::AddTerm(builder, cc.tree);
                    }
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::local_Next_6efc3(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = assertion_type::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = assertion_type::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = assertion_type::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = assertion_type::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        // AtomEscape ::
                        //   [+UnicodeMode] DecimalEscape
                        //   [~UnicodeMode] DecimalEscape but only if the CapturingGroupNumber
                        //                  of DecimalEscape is ≤ NcapturingParens
                        //   CharacterEscape (some cases of this mixed in too)
                        //
                        // TODO(jgruber): It may make sense to disentangle all the different
                        // cases and make the structure mirror the spec, e.g. for AtomEscape:
                        //
                        //  if (TryParseDecimalEscape(...)) return;
                        //  if (TryParseCharacterClassEscape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::local_ParseBackReferenceIndex_i32_ptr_0e13b(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if <ParserState<0>>::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_0::AddEmpty(builder);
                                    } else {
                                        let capture = Self::GetCapture(this, index);
                                        let atom = Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new_Capture_ptr(capture, Self::zone(this))) as *mut Tree;
                                        Builder_0::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::local_Next_6efc3(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_0::AddCharacter(builder, first_digit as u16);
                                    Self::local_Advance_i32_43683(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::local_Advance_0bedf(this);
                            if Self::IsUnicodeMode(this) && Self::local_Next_6efc3(this) >= b'0' as u32 && Self::local_Next_6efc3(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::local_ParseOctalLiteral_0f1c3(this);
                            Builder_0::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type::BOUNDARY));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion = Zone::internal_New_T_102_41a51::<Assertion>(Self::zone(this), Assertion::new(assertion_type::NON_BOUNDARY));
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::local_Next_6efc3(this);
                            let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__b6676(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::local_add_unicode_case_equivalents_const_066ef(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc = Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1());
                                Builder_0::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_43683(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::local_Next_6efc3(this);
                            let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)));
                            let mut strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            if Self::unicode_sets(this) {
                                strings = Zone::internal_New_Zone_ptr_102_01757::<base_Vector_d161b<u32>, *mut Tree, CharacterClassStringLess>(Self::zone(this), Self::zone(this));
                            }
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__b6676(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::local_add_unicode_case_equivalents_const_066ef(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = if Self::unicode_sets(this) { Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree } else { Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, <Flags<u32>>::base_new_fa6b1()) as *mut Tree };
                                Builder_0::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_43683(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        // AtomEscape ::
                        //   k GroupName
                        // AtomEscape ::
                        //   CharacterEscape
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::local_HasNamedCaptures_InClassEscapeState_5cf69(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::local_Advance_i32_43683(this, 2);
                                    Self::local_ParseNamedBackReference_Builder_0_ptr_ParserState_0_ptr_c66f3(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::local_ParseCharacterEscape_InClassEscapeState_d3ab9(this, in_class_escape_state::kNotInClass);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            Builder_0::AddUnicodeCharacter(builder, c);
                        }
                    }
                }
                _ => {
                    if on_1 == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_6b227(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed_ {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::ReportError(this, error::kNothingToRepeat);
                        }
                    }
                    if matches!(on_1, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::IsUnicodeMode(this) {
                            return Self::ReportError(this, error::kLoneQuantifierBrackets);
                        }
                    }
                    Builder_0::AddUnicodeCharacter(builder, Self::current(this));
                    Self::local_Advance_0bedf(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::local_Advance_0bedf(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::local_Advance_0bedf(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::local_Advance_0bedf(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_6b227(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::ReportError(this, error::kRangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::IsUnicodeMode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::ReportError(this, error::kIncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::local_Advance_0bedf(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::local_Advance_0bedf(this);
            }
            if !Builder_0::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }

    pub unsafe fn local_ParseOpenParenthesis_ParserState_0_ptr_84d64(
        this: *mut Self,
        state: *mut ParserState<0>,
    ) -> *mut ParserState<0> {
        let mut lookaround_type = <ParserState<0>>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = CAPTURE;
        let mut flags = Builder_0::flags(<ParserState<0>>::builder(state));
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = <Flags<i32>>::base_new_c6769();
        Self::local_Advance_0bedf(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::local_Next_6efc3(this);
                match next {
                    45 /* '-' */ => {
                        Self::local_Advance_0bedf(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::local_Advance_0bedf(this);
                        parsing_modifiers = true;
                        let flag = *__Cr_optional_15d95::<i32>::__Cr_value_35947(&mut TryFlagFromChar(next as i8));
                        if base_op_and_T_T_10d27(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut modifiers, flag);
                        <Flags<i32>>::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::local_Advance_0bedf(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<0>>();
                        }
                        if Self::local_Next_6efc3(this) == b'=' as u32 {
                            Self::local_Advance_i32_43683(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::local_Next_6efc3(this) == b'!' as u32 {
                            Self::local_Advance_i32_43683(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::local_Advance_0bedf(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState<0>>();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_i32() == 0 {
                Self::ReportError(this, error::kInvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<0>>();
            }
        }
        if subexpr_type == CAPTURE {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState<0>>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::local_ParseCaptureGroupName_c7c1b(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState<0>>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_0(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started_,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    pub unsafe fn local_ParseNamedBackReference_Builder_0_ptr_ParserState_0_ptr_c66f3(
        this: *mut Self,
        builder: *mut Builder_0,
        state: *mut ParserState<0>,
    ) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::local_Advance_0bedf(this);
        let name = Self::local_ParseCaptureGroupName_c7c1b(this);
        if name.is_null() {
            return false;
        }
        if <ParserState<0>>::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_0::AddEmpty(builder);
        } else {
            let atom =
                Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new(Self::zone(this)));
            BackReference::set_name(atom, name);
            Builder_0::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::internal_New_T_102_41a51::<ZoneList<*mut BackReference>>(
                    Self::zone(this),
                    ZoneList::<*mut BackReference>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
                );
            }
            ZoneList::<*mut BackReference>::internal_Add_T_Zone_ptr_b3f8d(
                (*this).named_back_references_,
                atom,
                Self::zone(this),
            );
        }
        true
    }

    pub unsafe fn local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_8159b(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_a73a7(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed_ {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::local_Advance_0bedf(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_1),
                            Self::zone(this),
                        );
                    }
                    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                        ranges,
                        &CharacterRange::Singleton(b'-' as u32),
                        Self::zone(this),
                    );
                    break;
                }
                Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_a73a7(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed_ {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::IsUnicodeMode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::ReportError(this, error::kInvalidCharacterClass);
                    }
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_1),
                            Self::zone(this),
                        );
                    }
                    ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                        ranges,
                        &CharacterRange::Singleton(b'-' as u32),
                        Self::zone(this),
                    );
                    if !is_class_2 {
                        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                            ranges,
                            &CharacterRange::Singleton(char_2),
                            Self::zone(this),
                        );
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
                ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                    ranges,
                    &CharacterRange::Range(char_1, char_2),
                    Self::zone(this),
                );
            } else if !is_class_1 {
                ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
                    ranges,
                    &CharacterRange::Singleton(char_1),
                    Self::zone(this),
                );
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_a73a7(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::local_Advance_0bedf(this);
            return;
        }
        let next = Self::local_Next_6efc3(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::local_Advance_i32_43683(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::local_Advance_i32_43683(this, 2);
                    return;
                }
            }
            kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape =
            Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__b6676(
                this,
                next,
                ParserImpl_ParseClassEscape_kInClassEscape,
                ranges,
                std::ptr::null_mut::<CharacterClassStrings>(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if Self::failed(this) {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out =
            Self::local_ParseCharacterEscape_InClassEscapeState_d3ab9(this, ParserImpl_ParseClassEscape_kInClassEscape);
    }

    pub unsafe fn local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__b6676(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_0 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::AddClassEscape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                Self::local_Advance_i32_43683(this, 2);
                ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_0::Failure();
                }
                let negate = next == b'P' as u32;
                Self::local_Advance_i32_43683(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_29c95(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                let result = Self::local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_4b8a9(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                result
            }
            _ => ClassSetResult_0::Failure(),
        }
    }

    pub unsafe fn local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_92740(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_0 {
        Self::local_Advance_i32_43683(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::local_Advance_0bedf(this);
        let mut string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
            Self::zone(this),
            ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
        );
        rt::local!(string_storage, SmallZoneVector<*mut Tree, 8>);
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(string_storage, Self::zone(this));
        rt::local!(string_builder, TextBuilder_0);
        TextBuilder_0::ctor(string_builder, Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_193df(
                    this,
                    string,
                    TextBuilder_0::ToRegExp(string_builder),
                    ranges,
                    strings,
                );
                string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
                    Self::zone(this),
                    ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
                );
                base_SmallVector_cb3a9::<*mut Tree, 8>::clear(
                    string_storage as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                );
                Self::local_Advance_0bedf(this);
            } else {
                let mut c = Self::local_ParseClassSetCharacter_c9acd(this);
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::internal_Add_T_Zone_ptr_b3f8d(string, c, Self::zone(this));
                TextBuilder_0::AddUnicodeCharacter(string_builder, c);
            }
        }
        contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_193df(
            this,
            string,
            TextBuilder_0::ToRegExp(string_builder),
            ranges,
            strings,
        );
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::local_Advance_0bedf(this);
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_b5528(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
        );
        let strings = Zone::internal_New_Zone_ptr_102_01757::<
            base_Vector_d161b<u32>,
            *mut Tree,
            CharacterClassStringLess,
        >(Self::zone(this), Self::zone(this));
        let mut character: u32 = 0;
        let mut operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__4a3ec(
            this,
            builder,
            type_out,
            ranges,
            strings,
            &raw mut character,
        );
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        // ClassSetRange is only used within ClassSetUnion().
        // There are no restrictions for kCharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if *type_out == class_set_operand_type::kClassSetCharacter {
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                    this,
                    ranges,
                    CharacterRange::Singleton(character),
                );
            }
            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
        }
        operand
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__4a3ec(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_0 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_6efc3(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_92740(
                    this, ranges, strings,
                );
            }
            let escape_result =
                Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__b6676(
                    this,
                    next,
                    ParserImpl_ParseClassSetOperand_kInClassEscape,
                    ranges,
                    strings,
                    Self::zone(this),
                    Self::local_add_unicode_case_equivalents_const_066ef(this),
                );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = class_set_operand_type::kCharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = class_set_operand_type::kNestedClass;
            return Self::local_ParseCharacterClass_Builder_0_ptr_92080(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::local_ParseClassSetCharacter_c9acd(this);
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
    }

    pub unsafe fn local_ParseClassUnion_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_5fd37(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
        mut ranges: *mut ZoneList<CharacterRange>,
        mut strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_0 {
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        }
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::local_Next_6efc3(this) == b'-' as u32 {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
                }
                Self::local_Advance_0bedf(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                }
                // If the lhs and rhs around '-' are both ClassSetCharacters, they
                // represent a character range.
                // In case one of them is not a ClassSetCharacter, it is a syntax error,
                // as '-' can not be used unescaped within a class with /v.
                // See
                // https://tc39.es/ecma262/#prod-ClassSetRange
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterClass), false);
                }
                let from = character;
                Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__4a3ec(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterClass), false);
                }
                if from > character {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kOutOfOrderCharacterClass), false);
                }
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                    this,
                    ranges,
                    CharacterRange::Range(from, character),
                );
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                        this,
                        ranges,
                        CharacterRange::Singleton(character),
                    );
                }
                let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__4a3ec(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= MayContainStrings_0(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
                if !operand.tree.is_null() {
                    if !ZoneList::<CharacterRange>::is_empty(ranges)
                        || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
                    {
                        may_contain_strings |=
                            !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
                        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                            operands,
                            Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree,
                            Self::zone(this),
                        );
                        ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
                            Self::zone(this),
                            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
                        );
                        strings = Zone::internal_New_Zone_ptr_102_01757::<
                            base_Vector_d161b<u32>,
                            *mut Tree,
                            CharacterClassStringLess,
                        >(Self::zone(this), Self::zone(this));
                    }
                    ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
                }
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(
                this,
                ranges,
                CharacterRange::Singleton(character),
            );
        }
        // Add the range we started building as operand.
        if !ZoneList::<CharacterRange>::is_empty(ranges)
            || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
        {
            may_contain_strings |= !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(
                operands,
                Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree,
                Self::zone(this),
            );
        }
        Self::local_Advance_0bedf(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let tree: *mut Tree = if ZoneList::<*mut Tree>::is_empty(operands) {
            // Return empty expression if no operands were added (e.g. [\P{Any}]
            // produces an empty range).
            ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree
        } else {
            Zone::New_ClassSetExpression(
                Self::zone(this),
                class_set_expression_operation_type::kUnion,
                is_negated,
                may_contain_strings,
                operands,
            ) as *mut Tree
        };
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassIntersection_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_bf0b0(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::local_Next_6efc3(this) != b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::local_Advance_i32_43683(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_b5528(
                this,
                builder,
                &raw mut operand_type,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_0(operand_type, operand);
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        Self::local_Advance_0bedf(this);
        let tree = Zone::New_ClassSetExpression(
            Self::zone(this),
            class_set_expression_operation_type::kIntersection,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassSubtraction_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_10ee8(
        this: *mut Self,
        builder: *const Builder_0,
        is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let operands = Zone::internal_New_T_102_41a51::<ZoneList<*mut Tree>>(
            Self::zone(this),
            ZoneList::<*mut Tree>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::local_Next_6efc3(this) != b'-' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::local_Advance_i32_43683(this, 2);
            let mut dummy: ClassSetOperandType = 0; // unused
            let operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_b5528(
                this,
                builder,
                &raw mut dummy,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            ZoneList::<*mut Tree>::internal_Add_T_Zone_ptr_b3f8d(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::local_Advance_0bedf(this);
        let tree = Zone::New_ClassSetExpression(
            Self::zone(this),
            class_set_expression_operation_type::kSubtraction,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseCharacterClass_Builder_0_ptr_92080(
        this: *mut Self,
        builder: *const Builder_0,
    ) -> ClassSetResult_0 {
        Self::local_Advance_0bedf(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::local_Advance_0bedf(this);
        }
        let ranges = Zone::internal_New_T_102_41a51::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::internal_new_i32_Zone_ptr_73e29(2, Self::zone(this)),
        );
        if Self::current(this) == b']' as u32 {
            Self::local_Advance_0bedf(this);
            let tree: *mut Tree = if Self::unicode_sets(this) {
                ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree
            } else {
                let mut class_ranges_flags = <Flags<u32>>::base_new_fa6b1();
                if is_negated {
                    class_ranges_flags = <Flags<u32>>::base_new_T_a7beb(ClassRanges::NEGATED);
                }
                Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, class_ranges_flags) as *mut Tree
            };
            return ClassSetResult_0::new(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_8159b(
                this,
                ranges,
                Self::local_add_unicode_case_equivalents_const_066ef(this),
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
            }
            Self::local_Advance_0bedf(this);
            let mut character_class_flags = <Flags<u32>>::base_new_fa6b1();
            if is_negated {
                character_class_flags = <Flags<u32>>::base_new_T_a7beb(ClassRanges::NEGATED);
            }
            if !Self::ignore_case(this) {
                <Flags<u32>>::base_op_or_assign_T_1775b(
                    &raw mut character_class_flags,
                    ClassRanges::NO_CASE_FOLDING_NEEDED,
                );
            }
            if !Self::IsUnicodeMode(this) {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                <Flags<u32>>::base_op_or_assign_T_1775b(
                    &raw mut character_class_flags,
                    ClassRanges::IS_CERTAINLY_ONE_CODE_POINT,
                );
            }
            let tree =
                Zone::New_ClassRanges(Self::zone(this), Self::zone(this), ranges, character_class_flags) as *mut Tree;
            ClassSetResult_0::new(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings = Zone::internal_New_Zone_ptr_102_01757::<
                base_Vector_d161b<u32>,
                *mut Tree,
                CharacterClassStringLess,
            >(Self::zone(this), Self::zone(this));
            let mut character: u32 = 0;
            let mut operand = Self::local_ParseClassSetOperand_Builder_0_ptr_ClassSetOperandType_ptr_ZoneList__4a3ec(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::local_Next_6efc3(this) == b'-' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::local_ParseClassSubtraction_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_10ee8(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::local_Next_6efc3(this) == b'&' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_69729(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::local_ParseClassIntersection_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_bf0b0(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::local_ParseClassUnion_Builder_0_ptr_bool_ClassSetResult_0_ClassSetOpe_5fd37(
                this,
                builder,
                is_negated,
                operand,
                operand_type,
                ranges,
                strings,
                character,
            )
        }
    }

    pub unsafe fn local_Parse_CompileData_ptr_107a7(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::local_ParsePattern_b941f(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        (*result).tree = tree;
        let capture_count = Self::captures_started(this);
        (*result).simple =
            ((**(tree as *const *const Tree_vtable)).IsAtom)(tree) && Self::simple(this) && capture_count == 0;
        (*result).contains_anchor = Self::contains_anchor(this);
        (*result).capture_count = capture_count;
        (*result).named_captures = Self::GetNamedCaptures(this);
        true
    }
}

impl ParserImpl<u16, 1> {
    pub unsafe fn local_ParsePattern_5383d(this: *mut Self) -> *mut Tree {
        let result = Self::local_ParseDisjunction_3f9ed(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::local_PatchNamedBackReferences_f93f1(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        result
    }

    pub unsafe fn local_ParseDisjunction_3f9ed(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::local!(initial_state, ParserState<1, Builder_1>);
        ParserState::<1, Builder_1>::ctor_ParserState_1_ptr(
            initial_state,
            std::ptr::null_mut::<ParserState<1, Builder_1>>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector<u16>>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState::<1, Builder_1>::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                kEndMarker => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState::<1, Builder_1>::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_1::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState::<1, Builder_1>::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::local_Advance_0bedf(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = ParserState::<1, Builder_1>::capture_index(state);
                    let group_type = ParserState::<1, Builder_1>::group_type(state);
                    // Build result of subexpression.
                    if group_type == CAPTURE {
                        if ParserState::<1, Builder_1>::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex::<Builder_1>(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                    } else if group_type != __GROUPING {
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = ParserState::<1, Builder_1>::lookaround_type(state);
                    state = ParserState::<1, Builder_1>::previous_state(state);
                    builder = ParserState::<1, Builder_1>::builder(state);
                    (*this).flags_ = (*builder).flags();
                    // Lookarounds need special treatment in VerifySyntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::kVerifySyntax>::AddQuantifierToAtom.
                    if group_type == POSITIVE_LOOKAROUND || group_type == NEGATIVE_LOOKAROUND {
                        Builder_1::AddLookaround(builder, prev_lookaround_type);
                    } else {
                        Builder_1::AddAtom(builder, std::ptr::null_mut::<Tree>());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::local_Advance_0bedf(this);
                    ParserState::<1, Builder_1>::NewAlternative(state, Self::captures_started(this));
                    Builder_1::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::local_Advance_0bedf(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::local_Advance_0bedf(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::local_Advance_0bedf(this);
                    if (*builder).dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                    Builder_1::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::local_ParseOpenParenthesis_ParserState_1_ptr_e9d2d(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState::<1, Builder_1>::builder(state);
                    (*this).flags_ = (*builder).flags();
                    continue;
                }
                91 /* '[' */ => {
                    Self::local_ParseCharacterClass_Builder_1_ptr_1b941(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    Builder_1::AddClassRanges(builder, std::ptr::null_mut::<ClassRanges>());
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::local_Next_6efc3(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = assertion_type::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = assertion_type::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = assertion_type::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = assertion_type::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        // AtomEscape ::
                        //   [+UnicodeMode] DecimalEscape
                        //   [~UnicodeMode] DecimalEscape but only if the CapturingGroupNumber
                        //                  of DecimalEscape is ≤ NcapturingParens
                        //   CharacterEscape (some cases of this mixed in too)
                        //
                        // TODO(jgruber): It may make sense to disentangle all the different
                        // cases and make the structure mirror the spec, e.g. for AtomEscape:
                        //
                        //  if (TryParseDecimalEscape(...)) return;
                        //  if (TryParseCharacterClassEscape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::local_ParseBackReferenceIndex_i32_ptr_0e13b(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState::<1, Builder_1>::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_1::AddEmpty(builder);
                                    } else {
                                        let atom: *mut Tree = std::ptr::null_mut::<Tree>();
                                        Builder_1::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::local_Next_6efc3(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_1::AddCharacter(builder, first_digit as u16);
                                    Self::local_Advance_i32_43683(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::local_Advance_0bedf(this);
                            if Self::IsUnicodeMode(this) && Self::local_Next_6efc3(this) >= b'0' as u32 && Self::local_Next_6efc3(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::local_ParseOctalLiteral_0f1c3(this);
                            Builder_1::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::local_Advance_i32_43683(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::local_Next_6efc3(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__66dd3(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::local_add_unicode_case_equivalents_const_b9e5b(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                                Builder_1::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_43683(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::local_Next_6efc3(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            let parsed_character_class_escape = Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__66dd3(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::local_add_unicode_case_equivalents_const_b9e5b(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = std::ptr::null_mut::<Tree>();
                                Builder_1::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::local_Advance_i32_43683(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        // AtomEscape ::
                        //   k GroupName
                        // AtomEscape ::
                        //   CharacterEscape
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::local_HasNamedCaptures_InClassEscapeState_5cf69(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::local_Advance_i32_43683(this, 2);
                                    Self::local_ParseNamedBackReference_Builder_1_ptr_ParserState_1_ptr_7a122(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::local_ParseCharacterEscape_InClassEscapeState_d3ab9(this, in_class_escape_state::kNotInClass);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            Builder_1::AddUnicodeCharacter(builder, c);
                        }
                    }
                }
                _ => {
                    if on_1 == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_6b227(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed_ {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::ReportError(this, error::kNothingToRepeat);
                        }
                    }
                    if matches!(on_1, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::IsUnicodeMode(this) {
                            return Self::ReportError(this, error::kLoneQuantifierBrackets);
                        }
                    }
                    Builder_1::AddUnicodeCharacter(builder, Self::current(this));
                    Self::local_Advance_0bedf(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::local_Advance_0bedf(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::local_Advance_0bedf(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::local_Advance_0bedf(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::local_ParseIntervalQuantifier_i32_ptr_i32_ptr_6b227(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::ReportError(this, error::kRangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::IsUnicodeMode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::ReportError(this, error::kIncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::local_Advance_0bedf(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::local_Advance_0bedf(this);
            }
            if !Builder_1::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }

    pub unsafe fn local_ParseOpenParenthesis_ParserState_1_ptr_e9d2d(
        this: *mut Self,
        state: *mut ParserState<1, Builder_1>,
    ) -> *mut ParserState<1, Builder_1> {
        let mut lookaround_type = ParserState::<1, Builder_1>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = CAPTURE;
        let mut flags = (*ParserState::<1, Builder_1>::builder(state)).flags();
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = <Flags<i32>>::base_new_c6769();
        Self::local_Advance_0bedf(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::local_Next_6efc3(this);
                match next {
                    45 /* '-' */ => {
                        Self::local_Advance_0bedf(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::local_Advance_0bedf(this);
                        parsing_modifiers = true;
                        let flag = *__Cr_optional_15d95::<i32>::__Cr_value_35947(&mut TryFlagFromChar(next as i8));
                        if base_op_and_T_T_10d27(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut modifiers, flag);
                        <Flags<i32>>::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::local_Advance_i32_43683(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::local_Advance_0bedf(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                        }
                        if Self::local_Next_6efc3(this) == b'=' as u32 {
                            Self::local_Advance_i32_43683(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::local_Next_6efc3(this) == b'!' as u32 {
                            Self::local_Advance_i32_43683(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::local_Advance_0bedf(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_i32() == 0 {
                Self::ReportError(this, error::kInvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<1, Builder_1>>();
            }
        }
        if subexpr_type == CAPTURE {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState<1, Builder_1>>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::local_ParseCaptureGroupName_c7c1b(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState<1, Builder_1>>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_1(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started_,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    pub unsafe fn local_ParseNamedBackReference_Builder_1_ptr_ParserState_1_ptr_7a122(
        this: *mut Self,
        builder: *mut Builder_1,
        state: *mut ParserState<1, Builder_1>,
    ) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::local_Advance_0bedf(this);
        let name = Self::local_ParseCaptureGroupName_c7c1b(this);
        if name.is_null() {
            return false;
        }
        if ParserState::<1, Builder_1>::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_1::AddEmpty(builder);
        } else {
            let atom =
                Zone::internal_New_T_102_41a51::<BackReference>(Self::zone(this), BackReference::new(Self::zone(this)));
            BackReference::set_name(atom, name);
            Builder_1::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::internal_New_T_102_41a51::<ZoneList<*mut BackReference>>(
                    Self::zone(this),
                    ZoneList::<*mut BackReference>::internal_new_i32_Zone_ptr_73e29(1, Self::zone(this)),
                );
            }
            ZoneList::<*mut BackReference>::internal_Add_T_Zone_ptr_b3f8d(
                (*this).named_back_references_,
                atom,
                Self::zone(this),
            );
        }
        true
    }

    pub unsafe fn local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_7f8c2(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_f3b3e(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed_ {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::local_Advance_0bedf(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    break;
                }
                Self::local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_f3b3e(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed_ {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::IsUnicodeMode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::ReportError(this, error::kInvalidCharacterClass);
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn local_ParseClassEscape_ZoneList_CharacterRange_ptr_Zone_ptr_bool_u32_p_f3b3e(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::local_Advance_0bedf(this);
            return;
        }
        let next = Self::local_Next_6efc3(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::local_Advance_i32_43683(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::local_Advance_i32_43683(this, 2);
                    return;
                }
            }
            kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape =
            Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__66dd3(
                this,
                next,
                ParserImpl_ParseClassEscape_kInClassEscape,
                ranges,
                std::ptr::null_mut::<CharacterClassStrings>(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if Self::failed(this) {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out =
            Self::local_ParseCharacterEscape_InClassEscapeState_d3ab9(this, ParserImpl_ParseClassEscape_kInClassEscape);
    }

    pub unsafe fn local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__66dd3(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_1 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                Self::local_Advance_i32_43683(this, 2);
                ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_1::Failure();
                }
                let negate = next == b'P' as u32;
                Self::local_Advance_i32_43683(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::local_ParsePropertyClassName_ZoneVector_i8_ptr_ZoneVector_i8_ptr_29c95(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                let result = Self::local_AddPropertyClassRange_ZoneList_CharacterRange_ptr_CharacterClassStrin_624b9(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                result
            }
            _ => ClassSetResult_1::Failure(),
        }
    }

    pub unsafe fn local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_883fd(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_1 {
        Self::local_Advance_i32_43683(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::local_Advance_0bedf(this);
        let mut string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
            Self::zone(this),
            ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
        );
        rt::local!(string_storage, SmallZoneVector<*mut Tree, 8>);
        SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(string_storage, Self::zone(this));
        let mut string_builder = TextBuilder_1::new(Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_959f9(
                    this,
                    string,
                    TextBuilder_1::ToRegExp(&raw mut string_builder),
                    ranges,
                    strings,
                );
                string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
                    Self::zone(this),
                    ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(4, Self::zone(this)),
                );
                base_SmallVector_cb3a9::<*mut Tree, 8>::clear(
                    string_storage as *mut base_SmallVector_cb3a9<*mut Tree, 8>,
                );
                Self::local_Advance_0bedf(this);
            } else {
                let mut c = Self::local_ParseClassSetCharacter_c9acd(this);
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::internal_Add_T_Zone_ptr_b3f8d(string, c, Self::zone(this));
            }
        }
        contains_strings |= Self::local_AddClassString_ZoneList_u32_ptr_Tree_ptr_ZoneList_CharacterRan_959f9(
            this,
            string,
            TextBuilder_1::ToRegExp(&raw mut string_builder),
            ranges,
            strings,
        );
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::local_Advance_0bedf(this);
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ba16f(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
        let mut character: u32 = 0;
        let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__b0370(
            this,
            builder,
            type_out,
            ranges,
            strings,
            &raw mut character,
        );
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        operand
    }

    pub unsafe fn local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__b0370(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_1 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::local_Next_6efc3(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::local_ParseClassStringDisjunction_ZoneList_CharacterRange_ptr_CharacterClassStrin_883fd(
                    this, ranges, strings,
                );
            }
            let escape_result =
                Self::local_TryParseCharacterClassEscape_u32_InClassEscapeState_ZoneList_CharacterRange__66dd3(
                    this,
                    next,
                    ParserImpl_ParseClassSetOperand_kInClassEscape,
                    ranges,
                    strings,
                    Self::zone(this),
                    Self::local_add_unicode_case_equivalents_const_b9e5b(this),
                );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = class_set_operand_type::kCharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = class_set_operand_type::kNestedClass;
            return Self::local_ParseCharacterClass_Builder_1_ptr_1b941(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::local_ParseClassSetCharacter_c9acd(this);
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
    }

    pub unsafe fn local_ParseClassUnion_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_505c6(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_1 {
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::local_Next_6efc3(this) == b'-' as u32 {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidClassSetOperation),
                        false,
                    );
                }
                Self::local_Advance_0bedf(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                }
                // If the lhs and rhs around '-' are both ClassSetCharacters, they
                // represent a character range.
                // In case one of them is not a ClassSetCharacter, it is a syntax error,
                // as '-' can not be used unescaped within a class with /v.
                // See
                // https://tc39.es/ecma262/#prod-ClassSetRange
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidCharacterClass),
                        false,
                    );
                }
                let from = character;
                Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__b0370(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if last_type != class_set_operand_type::kClassSetCharacter {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidCharacterClass),
                        false,
                    );
                }
                if from > character {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kOutOfOrderCharacterClass),
                        false,
                    );
                }
                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                    this,
                    ranges,
                    CharacterRange::Range(from, character),
                );
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                        this,
                        ranges,
                        CharacterRange::Singleton(character),
                    );
                }
                let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__b0370(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= MayContainStrings_1(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(
                this,
                ranges,
                CharacterRange::Singleton(character),
            );
        }
        Self::local_Advance_0bedf(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassIntersection_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_4ef62(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::local_Next_6efc3(this) != b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::local_Advance_i32_43683(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ba16f(
                this,
                builder,
                &raw mut operand_type,
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_1(operand_type, operand);
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        Self::local_Advance_0bedf(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseClassSubtraction_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_4a460(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::local_Next_6efc3(this) != b'-' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::local_Advance_i32_43683(this, 2);
            let mut dummy: ClassSetOperandType = 0; // unused
            Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ba16f(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::local_Advance_0bedf(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }

    pub unsafe fn local_ParseCharacterClass_Builder_1_ptr_1b941(
        this: *mut Self,
        builder: *const Builder_1,
    ) -> ClassSetResult_1 {
        Self::local_Advance_0bedf(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::local_Advance_0bedf(this);
        }
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        if Self::current(this) == b']' as u32 {
            Self::local_Advance_0bedf(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            return ClassSetResult_1::new_Tree_ptr(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::local_ParseClassRanges_ZoneList_CharacterRange_ptr_bool_7f8c2(
                this,
                ranges,
                Self::local_add_unicode_case_equivalents_const_b9e5b(this),
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kUnterminatedCharacterClass),
                    false,
                );
            }
            Self::local_Advance_0bedf(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            ClassSetResult_1::new_Tree_ptr(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
            let mut character: u32 = 0;
            let operand = Self::local_ParseClassSetOperand_Builder_1_ptr_ClassSetOperandType_ptr_ZoneList__b0370(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::local_Next_6efc3(this) == b'-' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::local_ParseClassSubtraction_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_4a460(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::local_Next_6efc3(this) == b'&' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::local_AddMaybeSimpleCaseFoldedRange_ZoneList_CharacterRange_ptr_CharacterRange_0f1f5(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::local_ParseClassIntersection_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_4ef62(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::local_ParseClassUnion_Builder_1_ptr_bool_ClassSetResult_1_ClassSetOpe_505c6(
                this,
                builder,
                is_negated,
                operand,
                operand_type,
                ranges,
                strings,
                character,
            )
        }
    }

    pub unsafe fn local_Parse_CompileData_ptr_6aa9e(this: *mut Self, result: *mut CompileData) -> bool {
        Self::local_ParsePattern_5383d(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        true
    }
}

pub unsafe fn push_code_unit(v: *mut ZoneVector<u16>, code_unit: u32) {
    if code_unit <= Utf16::kMaxNonSurrogateCharCode {
        ZoneVector::<u16>::internal_push_back_T_ed28d(v, &mut (code_unit as u16));
    } else {
        ZoneVector::<u16>::internal_push_back_T_ed28d(v, &mut Utf16::LeadSurrogate(code_unit));
        ZoneVector::<u16>::internal_push_back_T_ed28d(v, &mut Utf16::TrailSurrogate(code_unit));
    }
}

/// Capture used to search the named_captures_ by name, index of the
/// capture is never used.
pub const ParserImpl_PatchNamedBackReferences_kInvalidIndex: i32 = 0;

pub unsafe fn IsExactPropertyAlias(property_name: *const i8, property: UProperty) -> bool {
    let short_name = u_getPropertyName_78(property, U_SHORT_PROPERTY_NAME);
    if !short_name.is_null() && strcmp(property_name, short_name) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name = u_getPropertyName_78(property, U_LONG_PROPERTY_NAME.wrapping_add(i as UPropertyNameChoice));
        if long_name.is_null() {
            break;
        }
        if strcmp(property_name, long_name) == 0 {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn IsExactPropertyValueAlias(
    property_value_name: *const i8,
    property: UProperty,
    property_value: i32,
) -> bool {
    let short_name = u_getPropertyValueName_78(property, property_value, U_SHORT_PROPERTY_NAME);
    if !short_name.is_null() && strcmp(property_value_name, short_name) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name = u_getPropertyValueName_78(
            property,
            property_value,
            U_LONG_PROPERTY_NAME.wrapping_add(i as UPropertyNameChoice),
        );
        if long_name.is_null() {
            break;
        }
        if strcmp(property_value_name, long_name) == 0 {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn ExtractStringsFromUnicodeSet(
    set: *const UnicodeSet,
    strings: *mut CharacterClassStrings,
    flags: Flags<i32>,
    zone: *mut Zone,
) {
    rt::local!(string_storage, SmallZoneVector<*mut Tree, 8>);
    SmallZoneVector::<*mut Tree, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(string_storage, zone);
    rt::local!(string_builder, TextBuilder_0);
    TextBuilder_0::ctor(string_builder, zone, string_storage, flags);
    let needs_case_folding = IsIgnoreCase(flags);
    rt::local!(iter, UnicodeSetIterator);
    icu_78_ctor_UnicodeSet_ref_5b1ac(iter, set);
    let _iter = rt::guard(iter);
    UnicodeSetIterator::skipToStrings(iter);
    while next(iter) != 0 {
        let s = getString(iter);
        let p = UnicodeString::getBuffer(s);
        let length = UnicodeString::length(s);
        let string = Zone::internal_New_T_102_41a51::<ZoneList<u32>>(
            zone,
            ZoneList::<u32>::internal_new_i32_Zone_ptr_73e29(length, zone),
        );
        let mut i: i32 = 0;
        while i < length {
            let mut c = *p.offset(i as isize) as i32;
            i = i.wrapping_add(1);
            if (c & -1024) == 0xd800 {
                let mut c2: u16 = 0;
                if i != length
                    && ({
                        c2 = *p.offset(i as isize);
                        c2
                    } as u32
                        & 0xfffffc00)
                        == 0xdc00
                {
                    i = i.wrapping_add(1);
                    c = (c << 10).wrapping_add(c2 as i32).wrapping_sub((0xd800 << 10) + 0xdc00 - 0x10000);
                }
            }
            TextBuilder_0::AddUnicodeCharacter(string_builder, c as u32);
            if needs_case_folding {
                c = u_foldCase_78(c, 0);
            }
            ZoneList::<u32>::internal_Add_T_Zone_ptr_b3f8d(string, c as u32, zone);
        }
        map_Vector_const_u32_40d0::emplace_Vector_u32_ref::<Tree>(
            strings as *mut map_Vector_const_u32_40d0,
            &mut ZoneList::<u32>::ToVector(string),
            &mut TextBuilder_0::ToRegExp(string_builder),
        );
        base_SmallVector_cb3a9::<*mut Tree, 8>::clear(string_storage as *mut base_SmallVector_cb3a9<*mut Tree, 8>);
    }
}

/// Appends the ranges of |set| to |result_ranges|. In /vi mode, the set is
/// closed over simple case folding first; this must precede the complement.
pub unsafe fn AddUnicodeSetRanges(
    set: *mut UnicodeSet,
    negate: bool,
    flags: Flags<i32>,
    result_ranges: *mut ZoneList<CharacterRange>,
    zone: *mut Zone,
) {
    let needs_case_folding = IsUnicodeSets(flags) && IsIgnoreCase(flags);
    if needs_case_folding {
        closeOver(set, USET_SIMPLE_CASE_INSENSITIVE as i32);
    }
    removeAllStrings(set);
    if negate {
        complement(set);
    }
    let mut i: i32 = 0;
    while i < getRangeCount(set) {
        ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(
            result_ranges,
            &CharacterRange::Range(getRangeStart(set, i) as u32, getRangeEnd(set, i) as u32),
            zone,
        );
        i += 1;
    }
}

pub unsafe fn LookupPropertyValueName_0(
    property: UProperty,
    property_value_name: *const i8,
    negate: bool,
    result_ranges: *mut ZoneList<CharacterRange>,
    result_strings: *mut CharacterClassStrings,
    flags: Flags<i32>,
    zone: *mut Zone,
) -> ClassSetResult_0 {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_getPropertyValueEnum_78(property_for_lookup, property_value_name);
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResult_0::Failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !IsExactPropertyValueAlias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResult_0::Failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::local!(set, UnicodeSet);
    icu_78_ctor_cbc22(set);
    let _set = rt::guard(set);
    applyIntPropertyValue(set, property, property_value, &raw mut ec);
    if U_FAILURE(ec) != 0 || isEmpty(set) != 0 {
        return ClassSetResult_0::Failure();
    }
    let contains_strings = hasStrings(set) != 0;
    if contains_strings {
        ExtractStringsFromUnicodeSet(set, result_strings, flags, zone);
    }
    AddUnicodeSetRanges(set, negate, flags, result_ranges, zone);
    ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), contains_strings)
}

pub unsafe fn LookupPropertyValueName_1(
    property: UProperty,
    property_value_name: *const i8,
    negate: bool,
    result_ranges: *mut ZoneList<CharacterRange>,
    result_strings: *mut CharacterClassStrings,
    flags: Flags<i32>,
    zone: *mut Zone,
) -> ClassSetResult_1 {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_getPropertyValueEnum_78(property_for_lookup, property_value_name);
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResult_1::Failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !IsExactPropertyValueAlias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResult_1::Failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::local!(set, UnicodeSet);
    icu_78_ctor_cbc22(set);
    let _set = rt::guard(set);
    applyIntPropertyValue(set, property, property_value, &raw mut ec);
    if U_FAILURE(ec) != 0 || isEmpty(set) != 0 {
        return ClassSetResult_1::Failure();
    }
    let contains_strings = hasStrings(set) != 0;
    ClassSetResult_1::new(contains_strings)
}

#[inline]
pub unsafe fn NameEquals<const N: usize>(name: *const i8, literal: *const [i8; N]) -> bool {
    strncmp(name, literal as *const i8, N + 1) == 0
}

pub unsafe fn LookupSpecialPropertyValueName_0(
    name: *const i8,
    result: *mut ZoneList<CharacterRange>,
    negate: bool,
    flags: Flags<i32>,
    zone: *mut Zone,
) -> bool {
    if NameEquals::<4>(name, rt::literal(b"Any\0")) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        } else {
            ZoneList::<CharacterRange>::internal_Add_T_Zone_ptr_a1ac3(result, &CharacterRange::Everything(), zone);
        }
    } else if NameEquals::<6>(name, rt::literal(b"ASCII\0")) {
        {
            rt::local!(set, UnicodeSet);
            ctor_i32_i32(set, 0, 0x7F);
            let _set = rt::guard(set);
            AddUnicodeSetRanges(set, negate, flags, result, zone);
        }
    } else if NameEquals::<9>(name, rt::literal(b"Assigned\0")) {
        return LookupPropertyValueName_0(
            UCHAR_GENERAL_CATEGORY,
            c"Unassigned".as_ptr(),
            !negate,
            result,
            std::ptr::null_mut::<CharacterClassStrings>(),
            flags,
            zone,
        )
        .success;
    } else {
        return false;
    }
    true
}

pub unsafe fn LookupSpecialPropertyValueName_1(
    name: *const i8,
    result: *mut ZoneList<CharacterRange>,
    negate: bool,
    flags: Flags<i32>,
    zone: *mut Zone,
) -> bool {
    if NameEquals::<4>(name, rt::literal(b"Any\0")) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        }
    } else if !NameEquals::<6>(name, rt::literal(b"ASCII\0")) {
        if NameEquals::<9>(name, rt::literal(b"Assigned\0")) {
            return LookupPropertyValueName_1(
                UCHAR_GENERAL_CATEGORY,
                c"Unassigned".as_ptr(),
                !negate,
                result,
                std::ptr::null_mut::<CharacterClassStrings>(),
                flags,
                zone,
            )
            .success;
        } else {
            return false;
        }
    }
    true
}

/// Explicitly allowlist supported binary properties. The spec forbids supporting
/// properties outside of this set to ensure interoperability.
pub unsafe fn IsSupportedBinaryProperty(property: UProperty, unicode_sets: bool) -> bool {
    match property {
        // 'Any' is not supported by ICU. See LookupSpecialPropertyValueName.
        // 'ASCII' is not supported by ICU. See LookupSpecialPropertyValueName.
        // 'Assigned' is not supported by ICU. See LookupSpecialPropertyValueName.
        UCHAR_ALPHABETIC
        | UCHAR_ASCII_HEX_DIGIT
        | UCHAR_BIDI_CONTROL
        | UCHAR_BIDI_MIRRORED
        | UCHAR_CASE_IGNORABLE
        | UCHAR_CASED
        | UCHAR_CHANGES_WHEN_CASEFOLDED
        | UCHAR_CHANGES_WHEN_CASEMAPPED
        | UCHAR_CHANGES_WHEN_LOWERCASED
        | UCHAR_CHANGES_WHEN_NFKC_CASEFOLDED
        | UCHAR_CHANGES_WHEN_TITLECASED
        | UCHAR_CHANGES_WHEN_UPPERCASED
        | UCHAR_DASH
        | UCHAR_DEFAULT_IGNORABLE_CODE_POINT
        | UCHAR_DEPRECATED
        | UCHAR_DIACRITIC
        | UCHAR_EMOJI
        | UCHAR_EMOJI_COMPONENT
        | UCHAR_EMOJI_MODIFIER_BASE
        | UCHAR_EMOJI_MODIFIER
        | UCHAR_EMOJI_PRESENTATION
        | UCHAR_EXTENDED_PICTOGRAPHIC
        | UCHAR_EXTENDER
        | UCHAR_GRAPHEME_BASE
        | UCHAR_GRAPHEME_EXTEND
        | UCHAR_HEX_DIGIT
        | UCHAR_ID_CONTINUE
        | UCHAR_ID_START
        | UCHAR_IDEOGRAPHIC
        | UCHAR_IDS_BINARY_OPERATOR
        | UCHAR_IDS_TRINARY_OPERATOR
        | UCHAR_JOIN_CONTROL
        | UCHAR_LOGICAL_ORDER_EXCEPTION
        | UCHAR_LOWERCASE
        | UCHAR_MATH
        | UCHAR_NONCHARACTER_CODE_POINT
        | UCHAR_PATTERN_SYNTAX
        | UCHAR_PATTERN_WHITE_SPACE
        | UCHAR_QUOTATION_MARK
        | UCHAR_RADICAL
        | UCHAR_REGIONAL_INDICATOR
        | UCHAR_S_TERM
        | UCHAR_SOFT_DOTTED
        | UCHAR_TERMINAL_PUNCTUATION
        | UCHAR_UNIFIED_IDEOGRAPH
        | UCHAR_UPPERCASE
        | UCHAR_VARIATION_SELECTOR
        | UCHAR_WHITE_SPACE
        | UCHAR_XID_CONTINUE
        | UCHAR_XID_START => return true,
        UCHAR_BASIC_EMOJI
        | UCHAR_EMOJI_KEYCAP_SEQUENCE
        | UCHAR_RGI_EMOJI_MODIFIER_SEQUENCE
        | UCHAR_RGI_EMOJI_FLAG_SEQUENCE
        | UCHAR_RGI_EMOJI_TAG_SEQUENCE
        | UCHAR_RGI_EMOJI_ZWJ_SEQUENCE
        | UCHAR_RGI_EMOJI => return unicode_sets,
        _ => {}
    }
    false
}

pub unsafe fn IsBinaryPropertyOfStrings(property: UProperty) -> bool {
    match property {
        UCHAR_BASIC_EMOJI
        | UCHAR_EMOJI_KEYCAP_SEQUENCE
        | UCHAR_RGI_EMOJI_MODIFIER_SEQUENCE
        | UCHAR_RGI_EMOJI_FLAG_SEQUENCE
        | UCHAR_RGI_EMOJI_TAG_SEQUENCE
        | UCHAR_RGI_EMOJI_ZWJ_SEQUENCE
        | UCHAR_RGI_EMOJI => return true,
        _ => {}
    }
    false
}

pub unsafe fn IsUnicodePropertyValueCharacter(c: i8) -> bool {
    // https://tc39.es/proposal-regexp-unicode-property-escapes/
    //
    // Note that using this to validate each parsed char is quite conservative.
    // A possible alternative solution would be to only ensure the parsed
    // property name/value candidate string does not contain '\0' characters and
    // let ICU lookups trigger the final failure.
    if b'a' as i8 <= c && c <= b'z' as i8 {
        return true;
    }
    if b'A' as i8 <= c && c <= b'Z' as i8 {
        return true;
    }
    if b'0' as i8 <= c && c <= b'9' as i8 {
        return true;
    }
    c as u8 == b'_'
}

pub const ParserImpl_ParseClassEscape_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_ParseClassSetOperand_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_ParseClassSetCharacter_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub unsafe fn MayContainStrings_0(type_: ClassSetOperandType, operand: ClassSetResult_0) -> bool {
    match type_ {
        class_set_operand_type::kClassSetCharacter | class_set_operand_type::kClassSetRange => return false,
        class_set_operand_type::kCharacterClassEscape
        | class_set_operand_type::kClassStringDisjunction
        | class_set_operand_type::kNestedClass => return operand.may_contain_strings,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn MayContainStrings_1(type_: ClassSetOperandType, operand: ClassSetResult_1) -> bool {
    match type_ {
        class_set_operand_type::kClassSetCharacter | class_set_operand_type::kClassSetRange => return false,
        class_set_operand_type::kCharacterClassEscape
        | class_set_operand_type::kClassStringDisjunction
        | class_set_operand_type::kNestedClass => return operand.may_contain_strings,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Parser {
    pub unsafe fn ParseRegExpFromHeapString(
        isolate: *mut Isolate,
        zone: *mut Zone,
        input: DirectHandle<String_>,
        flags: Flags<i32>,
        result: *mut CompileData,
    ) -> bool {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let stack_limit = StackGuard::real_climit(Isolate::stack_guard(isolate));
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut content,
            input.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw const no_gc,
        );
        if String__FlatContent::IsOneByte(&raw const content) {
            let v = String__FlatContent::ToOneByteVector(&raw const content);
            {
                rt::local!(t_1, ParserImpl<u8, 0>);
                ParserImpl::<u8, 0>::ctor(t_1, v.begin(), v.length(), flags, stack_limit, zone, no_gc);
                ParserImpl::<u8, 0>::local_Parse_CompileData_ptr_c293e(t_1, result)
            }
        } else {
            let v = String__FlatContent::ToUC16Vector(&raw const content);
            {
                rt::local!(t_2, ParserImpl<u16, 0>);
                ParserImpl::<u16, 0>::ctor_u16_ptr(t_2, v.begin(), v.length(), flags, stack_limit, zone, no_gc);
                ParserImpl::<u16, 0>::local_Parse_CompileData_ptr_107a7(t_2, result)
            }
        }
    }

    pub unsafe fn VerifyRegExpSyntax_u8(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u8,
        input_length: i32,
        flags: Flags<i32>,
        result: *mut CompileData,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        rt::local!(t_1, ParserImpl<u8, 1>);
        ParserImpl::<u8, 1>::ctor(t_1, input, input_length, flags, stack_limit, zone, *no_gc);
        ParserImpl::<u8, 1>::local_Parse_CompileData_ptr_88878(t_1, result)
    }

    pub unsafe fn VerifyRegExpSyntax_u16(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u16,
        input_length: i32,
        flags: Flags<i32>,
        result: *mut CompileData,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> bool {
        rt::local!(t_1, ParserImpl<u16, 1>);
        ParserImpl::<u16, 1>::ctor_u16_ptr(t_1, input, input_length, flags, stack_limit, zone, *no_gc);
        ParserImpl::<u16, 1>::local_Parse_CompileData_ptr_6aa9e(t_1, result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub _empty: u8,
}

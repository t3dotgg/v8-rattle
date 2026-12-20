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
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_FAILURE, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_Interval_1_bd67, SmallVector_Tree_ptr_8_76db};
use crate::src::base::strings::HexValue;
use crate::src::base::vector::{VectorOf_Tree_ptr, Vector_const_u16};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::base::flags::{Flags, base_Flags_Flag_u32_2f761, op_and};
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_Flag};
use crate::src::copies::lib::map::{
    __map_iterator_f1e4, map_Capture_ptr_2ae9, map_Capture_ptr_3de9, map_Capture_ptr_77e5, map_Capture_ptr_8f80,
    map_Vector_const_u32_40d0, op_eq___map_iterator_f1e4_ref, op_ne___map_iterator_f1e4_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle_String_;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::regexp::regexp::CompileData;
use crate::src::regexp::regexp_ast::{
    Assertion, Assertion_Type, Atom, BackReference, Capture, CharacterRange, ClassRanges, ClassSetExpression, Interval,
    Lookaround, Lookaround_Type, Quantifier, Quantifier_QuantifierType, StandardCharacterSet, Tree, Tree_vtable,
    assertion_type, class_set_expression_operation_type, standard_character_set,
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
    CharacterClassStrings, SmallZoneVector_Interval_1, SmallZoneVector_Tree_ptr_8, ZoneMap_Capture_ptr_3aa5,
    ZoneMap_Capture_ptr_3e9d, ZoneMap_Capture_ptr_4bbf, ZoneMap_Capture_ptr_8bf2, ZoneVector_Capture_ptr,
    ZoneVector_i8, ZoneVector_u16, op_eq_u16, op_lt_u16,
};
use crate::src::zone::zone_list::{
    ZoneList_BackReference_ptr, ZoneList_Capture_ptr, ZoneList_CharacterRange, ZoneList_Tree_ptr, ZoneList_i32,
    ZoneList_u16, ZoneList_u32,
};

// Whether we're currently inside the ClassEscape production
// (tc39.es/ecma262/#prod-annexB-CharacterEscape).
pub type InClassEscapeState = i32;
pub mod in_class_escape_state {
    pub const kInClass: i32 = 0;
    pub const kNotInClass: i32 = 1;
}

// The production used to derive ClassSetOperand.
pub type ClassSetOperandType = i32;
pub mod class_set_operand_type {
    pub const kClassSetCharacter: i32 = 0;
    pub const kClassStringDisjunction: i32 = 1;
    pub const kNestedClass: i32 = 2;
    pub const kCharacterClassEscape: i32 = 3;
    pub const kClassSetRange: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilder_0 {
    pub zone_: *mut Zone,
    pub flags_: Flags,
    pub characters_: *mut ZoneList_u16,
    pub terms_: *mut SmallZoneVector_Tree_ptr_8,
    pub text_: SmallZoneVector_Tree_ptr_8,
}

impl TextBuilder_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, terms_storage: *mut SmallZoneVector_Tree_ptr_8, flags: Flags) {
        (*this).zone_ = zone;
        (*this).flags_ = flags;
        (*this).characters_ = std::ptr::null_mut::<ZoneList_u16>();
        (*this).terms_ = terms_storage;
        SmallZoneVector_Tree_ptr_8::ctor(&raw mut (*this).text_, zone);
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
}

// In Verify Syntax mode, all TextBuilder functions are a no-op.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilder_1 {
    pub _empty: u8,
}

impl TextBuilder_1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, terms_storage: *mut SmallZoneVector_Tree_ptr_8, flags: Flags) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }
}

impl TextBuilder_0 {
    pub unsafe fn FlushCharacters(this: *mut Self) {
        if !(*this).characters_.is_null() {
            let mut atom = Zone::New_Atom_Vector_const_u16(
                Self::zone(this),
                &mut ZoneList_u16::ToConstVector((*this).characters_),
            ) as *mut Tree;
            (*this).characters_ = std::ptr::null_mut::<ZoneList_u16>();
            SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).text_.base, &raw mut atom);
        }
    }

    pub unsafe fn FlushText(this: *mut Self) {
        Self::FlushCharacters(this);
        let num_text = SmallVector_Tree_ptr_8_76db::size(&raw const (*this).text_.base);
        if num_text == 0 {
            return;
        } else if num_text == 1 {
            SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(
                (*this).terms_ as *mut SmallVector_Tree_ptr_8_76db,
                SmallVector_Tree_ptr_8_76db::back(&raw mut (*this).text_.base),
            );
        } else {
            let mut text = Zone::New_Text_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            for i in 0..num_text {
                let this_1 = *SmallVector_Tree_ptr_8_76db::op_index(&raw mut (*this).text_.base, i);
                ((**(this_1 as *const *const Tree_vtable)).AppendToText)(this_1, text, Self::zone(this));
            }
            SmallVector_Tree_ptr_8_76db::emplace_back_Text_ptr_ref(
                (*this).terms_ as *mut SmallVector_Tree_ptr_8_76db,
                &raw mut text,
            );
        }
        SmallVector_Tree_ptr_8_76db::clear(&raw mut (*this).text_.base);
    }

    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        if Self::NeedsDesugaringForIgnoreCase(this, c as u32) {
            Self::AddClassRangesForDesugaring(this, c as u32);
            return;
        }
        if (*this).characters_.is_null() {
            (*this).characters_ = Zone::New_ZoneList_u16_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
        }
        ZoneList_u16::Add((*this).characters_, c, Self::zone(this));
    }

    pub unsafe fn AddUnicodeCharacter(this: *mut Self, c: u32) {
        if c > Utf16::kMaxNonSurrogateCharCode {
            if Self::NeedsDesugaringForIgnoreCase(this, c) {
                Self::AddClassRangesForDesugaring(this, c);
            } else {
                let mut surrogate_pair = ZoneList_u16::new(2, Self::zone(this));
                ZoneList_u16::Add(&raw mut surrogate_pair, Utf16::LeadSurrogate(c), Self::zone(this));
                ZoneList_u16::Add(&raw mut surrogate_pair, Utf16::TrailSurrogate(c), Self::zone(this));
                let atom = Zone::New_Atom_Vector_const_u16(
                    Self::zone(this),
                    &mut ZoneList_u16::ToConstVector(&raw const surrogate_pair),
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
            Zone::New_ClassRanges_3e3d(
                Self::zone(this),
                &mut Self::zone(this),
                &mut CharacterRange::List(Self::zone(this), CharacterRange::Singleton(c)),
            ) as *mut Tree,
        );
    }

    pub unsafe fn AddAtom(this: *mut Self, mut atom: *mut Tree) {
        Self::FlushCharacters(this);
        SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).text_.base, &raw mut atom);
    }

    pub unsafe fn AddTerm(this: *mut Self, mut term: *mut Tree) {
        Self::FlushText(this);
        SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(
            (*this).terms_ as *mut SmallVector_Tree_ptr_8_76db,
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
            let negated_ranges =
                Zone::New_d63c(Self::zone(this), &mut ZoneList_CharacterRange::length(ranges), &mut Self::zone(this));
            CharacterRange::Negate(ranges, negated_ranges, Self::zone(this));
            ranges = negated_ranges;
        }
        let mut i: i32 = ZoneList_CharacterRange::length(ranges).wrapping_sub(1);
        while i >= 0 {
            let from: u32 = (*ZoneList_CharacterRange::at(ranges, i)).from();
            let to: u32 = (*ZoneList_CharacterRange::at(ranges, i)).to();
            // Check for non-BMP characters.
            if to >= kNonBmpStart {
                return true;
            }
            // Check for lone surrogates.
            if from <= kTrailSurrogateEnd && to >= kLeadSurrogateStart {
                return true;
            }
            i = i.wrapping_sub(1);
        }
        false
    }

    // Desugar supplementary characters with case equivalents and BMP characters
    // with supplementary equivalents. Other atoms are folded during code
    // generation.
    pub unsafe fn NeedsDesugaringForIgnoreCase(this: *mut Self, c: u32) -> bool {
        if Self::IsUnicodeMode(this) && Self::ignore_case(this) {
            if c <= Utf16::kMaxNonSurrogateCharCode {
                return CaseFolding::HasSupplementaryEquivalents(c as u16);
            }
            rt::large!(set, UnicodeSet);
            ctor_i32_i32(set, c as i32, c as i32);
            let _set = rt::guard(set);
            CaseFolding::CloseOver(set, case_folding_mode::kUnicode);
            return icu_78_size_const(set) > 1;
        }
        false
    }

    pub unsafe fn PopLastAtom(this: *mut Self) -> *mut Tree {
        let mut atom = std::ptr::null_mut::<Tree>();
        if !(*this).characters_.is_null() {
            let mut char_vector = ZoneList_u16::ToConstVector((*this).characters_);
            let num_chars: i32 = char_vector.length();
            if num_chars > 1 {
                let mut prefix: Vector_const_u16 = char_vector.SubVector(0, num_chars.wrapping_sub(1) as usize);
                SmallVector_Tree_ptr_8_76db::emplace_back_Atom_ptr(
                    &raw mut (*this).text_.base,
                    &mut Zone::New_Atom_Vector_const_u16_ref(Self::zone(this), &raw mut prefix),
                );
                char_vector = char_vector.SubVector(num_chars.wrapping_sub(1) as usize, num_chars as usize);
            }
            (*this).characters_ = std::ptr::null_mut::<ZoneList_u16>();
            atom = Zone::New_Atom_Vector_const_u16_ref(Self::zone(this), &raw mut char_vector) as *mut Tree;
            return atom;
        } else if !SmallVector_Tree_ptr_8_76db::empty(&raw const (*this).text_.base) {
            atom = *SmallVector_Tree_ptr_8_76db::back(&raw mut (*this).text_.base);
            SmallVector_Tree_ptr_8_76db::pop_back(&raw mut (*this).text_.base, 1);
            return atom;
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree {
        Self::FlushText(this);
        let number_of_terms = SmallVector_Tree_ptr_8_76db::size((*this).terms_ as *const SmallVector_Tree_ptr_8_76db);
        if number_of_terms == 0 {
            return Zone::New_Empty(Self::zone(this)) as *mut Tree;
        }
        if number_of_terms == 1 {
            return *SmallVector_Tree_ptr_8_76db::back((*this).terms_ as *mut SmallVector_Tree_ptr_8_76db);
        }
        Zone::New_Alternative_c820(
            Self::zone(this),
            &mut Zone::New_e4a7(
                Self::zone(this),
                &mut VectorOf_Tree_ptr(
                    SmallVector_Tree_ptr_8_76db::begin((*this).terms_ as *mut SmallVector_Tree_ptr_8_76db),
                    SmallVector_Tree_ptr_8_76db::size((*this).terms_ as *const SmallVector_Tree_ptr_8_76db),
                ),
                &mut Self::zone(this),
            ),
        ) as *mut Tree
    }
}

// Result type for character class set operation.
// When mode is kBuildAST, it tracks both the generated AST subtree and whether
// the class operand/expression may contain multi-character strings.
// When mode is kVerifySyntax, AST building is skipped completely (`tree` is a
// `constexpr nullptr`), avoiding allocation of AST nodes while continuing to
// propagate `may_contain_strings` to enforce early syntax errors (such as
// forbidding negated character classes containing strings, e.g.
// `/[^\q{foo}]/v`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetResult_0 {
    pub tree: *mut Tree,
    pub may_contain_strings: bool,
    pub success: bool,
}

impl ClassSetResult_0 {
    // Allow implicit construction to support ReportError, CHECK_FAILED, etc.
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(t: *mut Tree, mcs: bool) -> Self { Self { tree: t, may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn Failure() -> Self { Self::new_bool(std::ptr::null_mut::<Tree>(), false, false) }

    #[inline]
    pub unsafe fn new_bool(t: *mut Tree, mcs: bool, succ: bool) -> Self {
        Self { tree: t, may_contain_strings: mcs, success: succ }
    }
}

// Specialization for mode = kVerifySyntax: avoids AST tree storage entirely.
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

    // Allow implicit construction to support ReportError, CHECK_FAILED, etc.
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_Tree_ptr(t: *mut Tree, mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn Failure() -> Self { Self::new_bool(false, false) }

    #[inline]
    pub unsafe fn new_bool(mcs: bool, succ: bool) -> Self { Self { may_contain_strings: mcs, success: succ } }
}

// Accumulates RegExp atoms and assertions into lists of terms and alternatives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_0 {
    pub zone_: *mut Zone,
    pub pending_empty_: bool,
    pub flags_: Flags,
    pub terms_: SmallZoneVector_Tree_ptr_8,
    pub alternatives_: SmallZoneVector_Tree_ptr_8,
    pub text_builder_: TextBuilder_0,
}

impl Builder_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, flags: Flags) {
        (*this).zone_ = zone;
        (*this).pending_empty_ = false;
        (*this).flags_ = flags;
        SmallZoneVector_Tree_ptr_8::ctor(&raw mut (*this).terms_, zone);
        SmallZoneVector_Tree_ptr_8::ctor(&raw mut (*this).alternatives_, zone);
        TextBuilder_0::ctor(&raw mut (*this).text_builder_, zone, &raw mut (*this).terms_, flags);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags { (*this).flags_ }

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
}

// Zero-storage Builder specialization for syntax verification mode
// (ParseMode::kVerifySyntax). Discards AST node construction while maintaining
// state flags necessary for syntax rules (e.g. tracking quantifiers following
// lookaround assertions).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_1 {
    // State tracking to validate quantifier restrictions on lookaround assertions
    // during syntax verification (ParseMode::kVerifySyntax) when AST terms are
    // not stored.
    pub last_term_is_lookaround_: bool,
    pub last_lookaround_type_: Lookaround_Type,
    pub flags_: Flags,
}

impl Builder_1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, flags: Flags) -> Self {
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

    // Used during syntax verification (ParseMode::kVerifySyntax) to enforce
    // spec-compliant quantifier restrictions on lookaround assertions without AST
    // node allocations. Lookbehinds are never quantifiable, and lookaheads are
    // non-quantifiable in unicode mode (/u or /v).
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
            if (*this).last_lookaround_type_ as i32 == Lookaround::LOOKBEHIND as i32 {
                return false;
            }
        }
        (*this).last_term_is_lookaround_ = false;
        true
    }

    #[inline]
    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }

    #[inline]
    pub unsafe fn flags(self) -> Flags { self.flags_ }

    #[inline]
    pub unsafe fn dotall(self) -> bool { IsDotAll(self.flags_) }

    #[inline]
    pub unsafe fn IsUnicodeMode(self) -> bool { IsUnicode(self.flags_) || IsUnicodeSets(self.flags_) }
}

pub type SubexpressionType = u32;
pub const INITIAL: SubexpressionType = 0;
pub const CAPTURE: SubexpressionType = 1;
pub const POSITIVE_LOOKAROUND: SubexpressionType = 2;
pub const NEGATIVE_LOOKAROUND: SubexpressionType = 3;
pub const __GROUPING: SubexpressionType = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserState_0 {
    // Linked list implementation of stack of states.
    pub previous_state_: *mut ParserState_0,
    // Builder for the stored disjunction.
    pub builder_: Builder_0,
    // Stored disjunction type (capture, look-ahead or grouping), if any.
    pub group_type_: SubexpressionType,
    // Stored read direction.
    pub lookaround_type_: Lookaround_Type,
    // Stored disjunction's capture index (if any).
    pub disjunction_capture_index_: i32,
    // Stored capture name (if any).
    pub capture_name_: *const ZoneVector_u16,
    // List of Intervals of (named) capture indices [from, to] that are not
    // participating in the current state (i.e. they cannot match).
    // Capture indices are not participating if they were created in a different
    // alternative.
    pub non_participating_capture_group_intervals_: SmallZoneVector_Interval_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserState_1 {
    // Linked list implementation of stack of states.
    pub previous_state_: *mut ParserState_1,
    // Builder for the stored disjunction.
    pub builder_: Builder_1,
    // Stored disjunction type (capture, look-ahead or grouping), if any.
    pub group_type_: SubexpressionType,
    // Stored read direction.
    pub lookaround_type_: Lookaround_Type,
    // Stored disjunction's capture index (if any).
    pub disjunction_capture_index_: i32,
    // Stored capture name (if any).
    pub capture_name_: *const ZoneVector_u16,
    // List of Intervals of (named) capture indices [from, to] that are not
    // participating in the current state (i.e. they cannot match).
    // Capture indices are not participating if they were created in a different
    // alternative.
    pub non_participating_capture_group_intervals_: SmallZoneVector_Interval_1,
}

impl ParserState_0 {
    // Push a state on the stack.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector_u16,
        flags: Flags,
        zone: *mut Zone,
    ) {
        (*this).previous_state_ = previous_state;
        Builder_0::ctor(&raw mut (*this).builder_, zone, flags);
        (*this).group_type_ = group_type;
        (*this).lookaround_type_ = lookaround_type;
        (*this).disjunction_capture_index_ = disjunction_capture_index;
        (*this).capture_name_ = capture_name;
        SmallZoneVector_Interval_1::ctor(&raw mut (*this).non_participating_capture_group_intervals_, zone);
        if !previous_state.is_null() {
            SmallVector_Interval_1_bd67::insert_SmallZoneVector_Interval_1(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                SmallVector_Interval_1_bd67::begin(&raw mut (*this).non_participating_capture_group_intervals_.base),
                &raw const (*previous_state).non_participating_capture_group_intervals_,
            );
        }
    }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: Lookaround_Type,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector_u16,
        flags: Flags,
        zone: *mut Zone,
    ) {
        (*this).previous_state_ = previous_state;
        (*this).builder_ = Builder_1::new(zone, flags);
        (*this).group_type_ = group_type;
        (*this).lookaround_type_ = lookaround_type;
        (*this).disjunction_capture_index_ = disjunction_capture_index;
        (*this).capture_name_ = capture_name;
        SmallZoneVector_Interval_1::ctor(&raw mut (*this).non_participating_capture_group_intervals_, zone);
        if !previous_state.is_null() {
            SmallVector_Interval_1_bd67::insert_SmallZoneVector_Interval_1(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                SmallVector_Interval_1_bd67::begin(&raw mut (*this).non_participating_capture_group_intervals_.base),
                &raw const (*previous_state).non_participating_capture_group_intervals_,
            );
        }
    }
}

impl ParserState_0 {
    // Parser state of containing expression, if any.
    #[inline]
    pub unsafe fn previous_state(this: *const Self) -> *mut Self { (*this).previous_state_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn previous_state(this: *const Self) -> *mut Self { (*this).previous_state_ }
}

impl ParserState_0 {
    #[inline]
    pub unsafe fn IsSubexpression(this: *mut Self) -> bool { !(*this).previous_state_.is_null() }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn IsSubexpression(this: *mut Self) -> bool { !(*this).previous_state_.is_null() }
}

impl ParserState_0 {
    // Builder building this regexp's AST.
    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut Builder_0 { &raw mut (*this).builder_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut Builder_1 { &raw mut (*this).builder_ }
}

impl ParserState_0 {
    // Type of regexp being parsed (parenthesized group or entire regexp).
    #[inline]
    pub unsafe fn group_type(this: *const Self) -> SubexpressionType { (*this).group_type_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn group_type(this: *const Self) -> SubexpressionType { (*this).group_type_ }
}

impl ParserState_0 {
    // Lookahead or Lookbehind.
    #[inline]
    pub unsafe fn lookaround_type(this: *const Self) -> Lookaround_Type { (*this).lookaround_type_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn lookaround_type(this: *const Self) -> Lookaround_Type { (*this).lookaround_type_ }
}

impl ParserState_0 {
    // Index in captures array of first capture in this sub-expression, if any.
    // Also the capture index of this sub-expression itself, if group_type
    // is CAPTURE.
    #[inline]
    pub unsafe fn capture_index(this: *const Self) -> i32 { (*this).disjunction_capture_index_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn capture_index(this: *const Self) -> i32 { (*this).disjunction_capture_index_ }
}

impl ParserState_0 {
    // The name of the current sub-expression, if group_type is CAPTURE. Only
    // used for named captures.
    #[inline]
    pub unsafe fn capture_name(this: *const Self) -> *const ZoneVector_u16 { (*this).capture_name_ }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn capture_name(this: *const Self) -> *const ZoneVector_u16 { (*this).capture_name_ }
}

impl ParserState_0 {
    #[inline]
    pub unsafe fn non_participating_capture_group_intervals(this: *const Self) -> *const SmallZoneVector_Interval_1 {
        &raw const (*this).non_participating_capture_group_intervals_
    }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn non_participating_capture_group_intervals(this: *const Self) -> *const SmallZoneVector_Interval_1 {
        &raw const (*this).non_participating_capture_group_intervals_
    }
}

impl ParserState_0 {
    #[inline]
    pub unsafe fn IsNamedCapture(this: *const Self) -> bool { !(*this).capture_name_.is_null() }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn IsNamedCapture(this: *const Self) -> bool { !(*this).capture_name_.is_null() }
}

impl ParserState_0 {
    // Check whether the parser is inside a capture group with the given index.
    #[inline]
    pub unsafe fn IsInsideCaptureGroup(this: *const Self, index: i32) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if Self::group_type(s) as i32 != CAPTURE as i32 {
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
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn IsInsideCaptureGroup(this: *const Self, index: i32) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if Self::group_type(s) as i32 != CAPTURE as i32 {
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
}

impl ParserState_0 {
    // Check whether the parser is inside a capture group with the given name.
    #[inline]
    pub unsafe fn IsInsideCaptureGroup_ZoneVector_u16_ptr(this: *const Self, name: *const ZoneVector_u16) -> bool {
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
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn IsInsideCaptureGroup_ZoneVector_u16_ptr(this: *const Self, name: *const ZoneVector_u16) -> bool {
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
}

impl ParserState_0 {
    #[inline]
    pub unsafe fn NewAlternative(this: *mut Self, captures_started: i32) {
        // Nothing to do if there were no new captures started before the
        // alternative.
        if Self::capture_index(this) == captures_started {
            return;
        }
        // +1 to create a closed interval (capture_index() is exclusive).
        let from: i32 = Self::capture_index(this).wrapping_add(1);
        let to = captures_started;
        // Extend the last interval if we increase its range by exactly 1.
        if !SmallVector_Interval_1_bd67::empty(
            Self::non_participating_capture_group_intervals(this) as *const SmallVector_Interval_1_bd67
        ) && (*SmallVector_Interval_1_bd67::back_const(
            Self::non_participating_capture_group_intervals(this) as *const SmallVector_Interval_1_bd67
        ))
        .to()
        .wrapping_add(1)
            == to
        {
            let interval: *mut Interval =
                SmallVector_Interval_1_bd67::back(&raw mut (*this).non_participating_capture_group_intervals_.base);
            *interval = Interval::Union(interval, Interval::new_i32(from, to));
        } else {
            SmallVector_Interval_1_bd67::push_back(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                Interval::new_i32(from, to),
            );
        }
    }
}

impl ParserState_1 {
    #[inline]
    pub unsafe fn NewAlternative(this: *mut Self, captures_started: i32) {
        // Nothing to do if there were no new captures started before the
        // alternative.
        if Self::capture_index(this) == captures_started {
            return;
        }
        // +1 to create a closed interval (capture_index() is exclusive).
        let from: i32 = Self::capture_index(this).wrapping_add(1);
        let to = captures_started;
        // Extend the last interval if we increase its range by exactly 1.
        if !SmallVector_Interval_1_bd67::empty(
            Self::non_participating_capture_group_intervals(this) as *const SmallVector_Interval_1_bd67
        ) && (*SmallVector_Interval_1_bd67::back_const(
            Self::non_participating_capture_group_intervals(this) as *const SmallVector_Interval_1_bd67
        ))
        .to()
        .wrapping_add(1)
            == to
        {
            let interval: *mut Interval =
                SmallVector_Interval_1_bd67::back(&raw mut (*this).non_participating_capture_group_intervals_.base);
            *interval = Interval::Union(interval, Interval::new_i32(from, to));
        } else {
            SmallVector_Interval_1_bd67::push_back(
                &raw mut (*this).non_participating_capture_group_intervals_.base,
                Interval::new_i32(from, to),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_0 {
    pub no_gc_: DisallowGarbageCollection,
    pub zone_: *mut Zone,
    pub error_: Error,
    pub error_pos_: i32,
    pub captures_: *mut ZoneList_Capture_ptr,
    // Maps capture names to a list of capture indices with this name.
    pub named_captures_: *mut ZoneMap_Capture_ptr_3e9d,
    pub named_back_references_: *mut ZoneList_BackReference_ptr,
    pub input_: *const u8,
    pub input_length_: i32,
    pub current_: u32,
    pub flags_: Flags,
    pub force_unicode_: bool,
    pub next_pos_: i32,
    pub captures_started_: i32,
    pub capture_count_: i32,
    pub quantifier_count_: i32,
    pub lookaround_count_: i32,
    pub has_more_: bool,
    pub simple_: bool,
    pub contains_anchor_: bool,
    pub is_scanned_for_captures_: bool,
    pub has_named_captures_: bool,
    pub failed_: bool,
    pub stack_limit_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_1 {
    pub no_gc_: DisallowGarbageCollection,
    pub zone_: *mut Zone,
    pub error_: Error,
    pub error_pos_: i32,
    pub captures_: *mut ZoneList_Capture_ptr,
    // Maps capture names to a list of capture indices with this name.
    pub named_captures_: *mut ZoneMap_Capture_ptr_3aa5,
    pub named_back_references_: *mut ZoneList_BackReference_ptr,
    pub input_: *const u8,
    pub input_length_: i32,
    pub current_: u32,
    pub flags_: Flags,
    pub force_unicode_: bool,
    pub next_pos_: i32,
    pub captures_started_: i32,
    pub capture_count_: i32,
    pub quantifier_count_: i32,
    pub lookaround_count_: i32,
    pub has_more_: bool,
    pub simple_: bool,
    pub contains_anchor_: bool,
    pub is_scanned_for_captures_: bool,
    pub has_named_captures_: bool,
    pub failed_: bool,
    pub stack_limit_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_0 {
    pub no_gc_: DisallowGarbageCollection,
    pub zone_: *mut Zone,
    pub error_: Error,
    pub error_pos_: i32,
    pub captures_: *mut ZoneList_Capture_ptr,
    // Maps capture names to a list of capture indices with this name.
    pub named_captures_: *mut ZoneMap_Capture_ptr_8bf2,
    pub named_back_references_: *mut ZoneList_BackReference_ptr,
    pub input_: *const u16,
    pub input_length_: i32,
    pub current_: u32,
    pub flags_: Flags,
    pub force_unicode_: bool,
    pub next_pos_: i32,
    pub captures_started_: i32,
    pub capture_count_: i32,
    pub quantifier_count_: i32,
    pub lookaround_count_: i32,
    pub has_more_: bool,
    pub simple_: bool,
    pub contains_anchor_: bool,
    pub is_scanned_for_captures_: bool,
    pub has_named_captures_: bool,
    pub failed_: bool,
    pub stack_limit_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_1 {
    pub no_gc_: DisallowGarbageCollection,
    pub zone_: *mut Zone,
    pub error_: Error,
    pub error_pos_: i32,
    pub captures_: *mut ZoneList_Capture_ptr,
    // Maps capture names to a list of capture indices with this name.
    pub named_captures_: *mut ZoneMap_Capture_ptr_4bbf,
    pub named_back_references_: *mut ZoneList_BackReference_ptr,
    pub input_: *const u16,
    pub input_length_: i32,
    pub current_: u32,
    pub flags_: Flags,
    pub force_unicode_: bool,
    pub next_pos_: i32,
    pub captures_started_: i32,
    pub capture_count_: i32,
    pub quantifier_count_: i32,
    pub lookaround_count_: i32,
    pub has_more_: bool,
    pub simple_: bool,
    pub contains_anchor_: bool,
    pub is_scanned_for_captures_: bool,
    pub has_named_captures_: bool,
    pub failed_: bool,
    pub stack_limit_: usize,
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(this: *const Self) -> bool {
        Self::IsUnicodeMode(this) && Self::ignore_case(this)
    }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(this: *const Self) -> bool { false }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(this: *const Self) -> bool {
        Self::IsUnicodeMode(this) && Self::ignore_case(this)
    }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(this: *const Self) -> bool { false }
}

impl ParserImpl_u8_0 {
    // Reports whether the pattern might be used as a literal search string.
    // Only use if the result of the parse is a single atom node.
    #[inline]
    pub unsafe fn simple(this: *const Self) -> bool { (*this).simple_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn simple(this: *const Self) -> bool { (*this).simple_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn contains_anchor(this: *const Self) -> bool { (*this).contains_anchor_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn contains_anchor(this: *const Self) -> bool { (*this).contains_anchor_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor_ = true; }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor_ = true; }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor_ = true; }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor_ = true; }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate: bool =
            Self::current(this) != Self::kEndMarker && Self::current(this) > Utf16::kMaxNonSurrogateCharCode;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos_.wrapping_sub(rewind_bytes)
    }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate: bool =
            Self::current(this) != Self::kEndMarker && Self::current(this) > Utf16::kMaxNonSurrogateCharCode;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos_.wrapping_sub(rewind_bytes)
    }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate: bool =
            Self::current(this) != Self::kEndMarker && Self::current(this) > Utf16::kMaxNonSurrogateCharCode;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos_.wrapping_sub(rewind_bytes)
    }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate: bool =
            Self::current(this) != Self::kEndMarker && Self::current(this) > Utf16::kMaxNonSurrogateCharCode;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos_.wrapping_sub(rewind_bytes)
    }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags { (*this).flags_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags { (*this).flags_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags { (*this).flags_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags { (*this).flags_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode(Self::flags(this)) || IsUnicodeSets(Self::flags(this)) || (*this).force_unicode_
    }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode(Self::flags(this)) || IsUnicodeSets(Self::flags(this)) || (*this).force_unicode_
    }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode(Self::flags(this)) || IsUnicodeSets(Self::flags(this)) || (*this).force_unicode_
    }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn IsUnicodeMode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        IsUnicode(Self::flags(this)) || IsUnicodeSets(Self::flags(this)) || (*this).force_unicode_
    }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { IsUnicodeSets(Self::flags(this)) }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { IsUnicodeSets(Self::flags(this)) }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { IsUnicodeSets(Self::flags(this)) }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { IsUnicodeSets(Self::flags(this)) }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase(Self::flags(this)) }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase(Self::flags(this)) }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase(Self::flags(this)) }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { IsIgnoreCase(Self::flags(this)) }
}

impl ParserImpl_u8_0 {
    pub const kEndMarker: u32 = 1 << 21;
}

impl ParserImpl_u8_1 {
    pub const kEndMarker: u32 = 1 << 21;
}

impl ParserImpl_u16_0 {
    pub const kEndMarker: u32 = 1 << 21;
}

impl ParserImpl_u16_1 {
    pub const kEndMarker: u32 = 1 << 21;
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more_ }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos_ < Self::input_length(this) }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos_ < Self::input_length(this) }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos_ < Self::input_length(this) }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos_ < Self::input_length(this) }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> u8 { *(*this).input_.offset(index as isize) }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> u8 { *(*this).input_.offset(index as isize) }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> u16 { *(*this).input_.offset(index as isize) }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> u16 { *(*this).input_.offset(index as isize) }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length_ }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length_ }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length_ }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_0_CaptureNameLess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_1_CaptureNameLess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_0_CaptureNameLess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_1_CaptureNameLess {
    pub _empty: u8,
}

impl ParserImpl_u8_0_CaptureNameLess {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        op_lt_u16(Capture::name(lhs), Capture::name(rhs))
    }
}

impl ParserImpl_u8_1_CaptureNameLess {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        op_lt_u16(Capture::name(lhs), Capture::name(rhs))
    }
}

impl ParserImpl_u16_0_CaptureNameLess {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        op_lt_u16(Capture::name(lhs), Capture::name(rhs))
    }
}

impl ParserImpl_u16_1_CaptureNameLess {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        op_lt_u16(Capture::name(lhs), Capture::name(rhs))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_0_ForceUnicodeScope {
    pub parser_: *mut ParserImpl_u8_0,
}

impl rt::Destroy for ParserImpl_u8_0_ForceUnicodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserImpl_u8_0_ForceUnicodeScope) { ParserImpl_u8_0_ForceUnicodeScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u8_1_ForceUnicodeScope {
    pub parser_: *mut ParserImpl_u8_1,
}

impl rt::Destroy for ParserImpl_u8_1_ForceUnicodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserImpl_u8_1_ForceUnicodeScope) { ParserImpl_u8_1_ForceUnicodeScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_0_ForceUnicodeScope {
    pub parser_: *mut ParserImpl_u16_0,
}

impl rt::Destroy for ParserImpl_u16_0_ForceUnicodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserImpl_u16_0_ForceUnicodeScope) { ParserImpl_u16_0_ForceUnicodeScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl_u16_1_ForceUnicodeScope {
    pub parser_: *mut ParserImpl_u16_1,
}

impl rt::Destroy for ParserImpl_u16_1_ForceUnicodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserImpl_u16_1_ForceUnicodeScope) { ParserImpl_u16_1_ForceUnicodeScope::dtor(this) }
}

impl ParserImpl_u8_0_ForceUnicodeScope {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl_u8_0) -> Self {
        let this = Self { parser_: parser };
        (*this.parser_).force_unicode_ = true;
        this
    }
}

impl ParserImpl_u8_1_ForceUnicodeScope {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl_u8_1) -> Self {
        let this = Self { parser_: parser };
        (*this.parser_).force_unicode_ = true;
        this
    }
}

impl ParserImpl_u16_0_ForceUnicodeScope {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl_u16_0) -> Self {
        let this = Self { parser_: parser };
        (*this.parser_).force_unicode_ = true;
        this
    }
}

impl ParserImpl_u16_1_ForceUnicodeScope {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl_u16_1) -> Self {
        let this = Self { parser_: parser };
        (*this.parser_).force_unicode_ = true;
        this
    }
}

impl ParserImpl_u8_0_ForceUnicodeScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).force_unicode_ = false; }
}

impl ParserImpl_u8_1_ForceUnicodeScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).force_unicode_ = false; }
}

impl ParserImpl_u16_0_ForceUnicodeScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).force_unicode_ = false; }
}

impl ParserImpl_u16_1_ForceUnicodeScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).force_unicode_ = false; }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ctor(
        this: *mut Self,
        input: *const u8,
        input_length: i32,
        flags: Flags,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: DisallowGarbageCollection,
    ) {
        _ = DisallowGarbageCollection::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList_Capture_ptr>();
        (*this).named_captures_ = std::ptr::null_mut::<ZoneMap_Capture_ptr_3e9d>();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList_BackReference_ptr>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = Self::kEndMarker;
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
        Self::Advance(this);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ctor(
        this: *mut Self,
        input: *const u8,
        input_length: i32,
        flags: Flags,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: DisallowGarbageCollection,
    ) {
        _ = DisallowGarbageCollection::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList_Capture_ptr>();
        (*this).named_captures_ = std::ptr::null_mut::<ZoneMap_Capture_ptr_3aa5>();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList_BackReference_ptr>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = Self::kEndMarker;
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
        Self::Advance(this);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ctor(
        this: *mut Self,
        input: *const u16,
        input_length: i32,
        flags: Flags,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: DisallowGarbageCollection,
    ) {
        _ = DisallowGarbageCollection::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList_Capture_ptr>();
        (*this).named_captures_ = std::ptr::null_mut::<ZoneMap_Capture_ptr_8bf2>();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList_BackReference_ptr>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = Self::kEndMarker;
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
        Self::Advance(this);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ctor(
        this: *mut Self,
        input: *const u16,
        input_length: i32,
        flags: Flags,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: DisallowGarbageCollection,
    ) {
        _ = DisallowGarbageCollection::new();
        (*this).zone_ = zone;
        (*this).error_ = error::kNone;
        (*this).error_pos_ = 0;
        (*this).captures_ = std::ptr::null_mut::<ZoneList_Capture_ptr>();
        (*this).named_captures_ = std::ptr::null_mut::<ZoneMap_Capture_ptr_4bbf>();
        (*this).named_back_references_ = std::ptr::null_mut::<ZoneList_BackReference_ptr>();
        (*this).input_ = input;
        (*this).input_length_ = input_length;
        (*this).current_ = Self::kEndMarker;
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
        Self::Advance(this);
    }
}

impl ParserImpl_u8_0 {
    #[inline]
    pub unsafe fn ReadNext_0(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        c0 as u32
    }

    #[inline]
    pub unsafe fn ReadNext_1(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        (*this).next_pos_ = position;
        c0 as u32
    }
}

impl ParserImpl_u8_1 {
    #[inline]
    pub unsafe fn ReadNext_0(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        c0 as u32
    }

    #[inline]
    pub unsafe fn ReadNext_1(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position) as u16;
        position = position.wrapping_add(1);
        (*this).next_pos_ = position;
        c0 as u32
    }
}

impl ParserImpl_u16_0 {
    #[inline]
    pub unsafe fn ReadNext_0(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position = position.wrapping_add(1);
            }
        }
        res
    }

    #[inline]
    pub unsafe fn ReadNext_1(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position = position.wrapping_add(1);
            }
        }
        (*this).next_pos_ = position;
        res
    }
}

impl ParserImpl_u16_1 {
    #[inline]
    pub unsafe fn ReadNext_0(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position = position.wrapping_add(1);
            }
        }
        res
    }

    #[inline]
    pub unsafe fn ReadNext_1(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos_;
        let c0 = Self::InputAt(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::IsUnicodeMode(this) && position < Self::input_length(this) && Utf16::IsLeadSurrogate(c0 as i32) {
            let c1 = Self::InputAt(this, position);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                res = Utf16::CombineSurrogatePair(c0 as u32, c1 as u32) as u32;
                position = position.wrapping_add(1);
            }
        }
        (*this).next_pos_ = position;
        res
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn Next(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::ReadNext_0(this) } else { Self::kEndMarker }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn Next(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::ReadNext_0(this) } else { Self::kEndMarker }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn Next(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::ReadNext_0(this) } else { Self::kEndMarker }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn Next(this: *mut Self) -> u32 {
        if Self::has_next(this) { Self::ReadNext_0(this) } else { Self::kEndMarker }
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn Advance(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::ReadNext_1(this);
            }
        } else {
            (*this).current_ = Self::kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn Advance(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::ReadNext_1(this);
            }
        } else {
            (*this).current_ = Self::kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn Advance(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::ReadNext_1(this);
            }
        } else {
            (*this).current_ = Self::kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn Advance(this: *mut Self) {
        if Self::has_next(this) {
            if GetCurrentStackPosition() < (*this).stack_limit_ {
                Self::ReportError(this, error::kStackOverflow);
            } else {
                (*this).current_ = Self::ReadNext_1(this);
            }
        } else {
            (*this).current_ = Self::kEndMarker;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos_ = Self::input_length(this).wrapping_add(1);
            (*this).has_more_ = false;
        }
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn RewindByOneCodepoint(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::Advance_i32(this, rewind_by);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn RewindByOneCodepoint(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::Advance_i32(this, rewind_by);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn RewindByOneCodepoint(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::Advance_i32(this, rewind_by);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn RewindByOneCodepoint(this: *mut Self) {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::kMaxNonSurrogateCharCode { -2 } else { -1 };
        Self::Advance_i32(this, rewind_by);
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn Reset(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::Advance(this);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn Reset(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::Advance(this);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn Reset(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::Advance(this);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn Reset(this: *mut Self, pos: i32) {
        (*this).next_pos_ = pos;
        (*this).has_more_ = pos < Self::input_length(this);
        Self::Advance(this);
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn Advance_i32(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::Advance(this);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn Advance_i32(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::Advance(this);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn Advance_i32(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::Advance(this);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn Advance_i32(this: *mut Self, dist: i32) {
        (*this).next_pos_ = (*this).next_pos_.wrapping_add(dist.wrapping_sub(1));
        Self::Advance(this);
    }
}

impl ParserImpl_u8_0 {
    // static
    pub unsafe fn IsSyntaxCharacterOrSlash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn IsSyntaxCharacterOrSlash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn IsSyntaxCharacterOrSlash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn IsSyntaxCharacterOrSlash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_0 {
    // static
    pub unsafe fn IsClassSetSyntaxCharacter(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn IsClassSetSyntaxCharacter(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn IsClassSetSyntaxCharacter(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn IsClassSetSyntaxCharacter(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_0 {
    // static
    pub unsafe fn IsClassSetReservedPunctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn IsClassSetReservedPunctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn IsClassSetReservedPunctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn IsClassSetReservedPunctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn IsClassSetReservedDoublePunctuator(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::Next(this) == b'&' as u32,
            33 /* '!' */ => return Self::Next(this) == b'!' as u32,
            35 /* '#' */ => return Self::Next(this) == b'#' as u32,
            36 /* '$' */ => return Self::Next(this) == b'$' as u32,
            37 /* '%' */ => return Self::Next(this) == b'%' as u32,
            42 /* '*' */ => return Self::Next(this) == b'*' as u32,
            43 /* '+' */ => return Self::Next(this) == b'+' as u32,
            44 /* ',' */ => return Self::Next(this) == b',' as u32,
            46 /* '.' */ => return Self::Next(this) == b'.' as u32,
            58 /* ':' */ => return Self::Next(this) == b':' as u32,
            59 /* ';' */ => return Self::Next(this) == b';' as u32,
            60 /* '<' */ => return Self::Next(this) == b'<' as u32,
            61 /* '=' */ => return Self::Next(this) == b'=' as u32,
            62 /* '>' */ => return Self::Next(this) == b'>' as u32,
            63 /* '?' */ => return Self::Next(this) == b'?' as u32,
            64 /* '@' */ => return Self::Next(this) == b'@' as u32,
            94 /* '^' */ => return Self::Next(this) == b'^' as u32,
            96 /* '`' */ => return Self::Next(this) == b'`' as u32,
            126 /* '~' */ => return Self::Next(this) == b'~' as u32,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn IsClassSetReservedDoublePunctuator(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::Next(this) == b'&' as u32,
            33 /* '!' */ => return Self::Next(this) == b'!' as u32,
            35 /* '#' */ => return Self::Next(this) == b'#' as u32,
            36 /* '$' */ => return Self::Next(this) == b'$' as u32,
            37 /* '%' */ => return Self::Next(this) == b'%' as u32,
            42 /* '*' */ => return Self::Next(this) == b'*' as u32,
            43 /* '+' */ => return Self::Next(this) == b'+' as u32,
            44 /* ',' */ => return Self::Next(this) == b',' as u32,
            46 /* '.' */ => return Self::Next(this) == b'.' as u32,
            58 /* ':' */ => return Self::Next(this) == b':' as u32,
            59 /* ';' */ => return Self::Next(this) == b';' as u32,
            60 /* '<' */ => return Self::Next(this) == b'<' as u32,
            61 /* '=' */ => return Self::Next(this) == b'=' as u32,
            62 /* '>' */ => return Self::Next(this) == b'>' as u32,
            63 /* '?' */ => return Self::Next(this) == b'?' as u32,
            64 /* '@' */ => return Self::Next(this) == b'@' as u32,
            94 /* '^' */ => return Self::Next(this) == b'^' as u32,
            96 /* '`' */ => return Self::Next(this) == b'`' as u32,
            126 /* '~' */ => return Self::Next(this) == b'~' as u32,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn IsClassSetReservedDoublePunctuator(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::Next(this) == b'&' as u32,
            33 /* '!' */ => return Self::Next(this) == b'!' as u32,
            35 /* '#' */ => return Self::Next(this) == b'#' as u32,
            36 /* '$' */ => return Self::Next(this) == b'$' as u32,
            37 /* '%' */ => return Self::Next(this) == b'%' as u32,
            42 /* '*' */ => return Self::Next(this) == b'*' as u32,
            43 /* '+' */ => return Self::Next(this) == b'+' as u32,
            44 /* ',' */ => return Self::Next(this) == b',' as u32,
            46 /* '.' */ => return Self::Next(this) == b'.' as u32,
            58 /* ':' */ => return Self::Next(this) == b':' as u32,
            59 /* ';' */ => return Self::Next(this) == b';' as u32,
            60 /* '<' */ => return Self::Next(this) == b'<' as u32,
            61 /* '=' */ => return Self::Next(this) == b'=' as u32,
            62 /* '>' */ => return Self::Next(this) == b'>' as u32,
            63 /* '?' */ => return Self::Next(this) == b'?' as u32,
            64 /* '@' */ => return Self::Next(this) == b'@' as u32,
            94 /* '^' */ => return Self::Next(this) == b'^' as u32,
            96 /* '`' */ => return Self::Next(this) == b'`' as u32,
            126 /* '~' */ => return Self::Next(this) == b'~' as u32,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn IsClassSetReservedDoublePunctuator(this: *mut Self, c: u32) -> bool {
        match c {
            38 /* '&' */ => return Self::Next(this) == b'&' as u32,
            33 /* '!' */ => return Self::Next(this) == b'!' as u32,
            35 /* '#' */ => return Self::Next(this) == b'#' as u32,
            36 /* '$' */ => return Self::Next(this) == b'$' as u32,
            37 /* '%' */ => return Self::Next(this) == b'%' as u32,
            42 /* '*' */ => return Self::Next(this) == b'*' as u32,
            43 /* '+' */ => return Self::Next(this) == b'+' as u32,
            44 /* ',' */ => return Self::Next(this) == b',' as u32,
            46 /* '.' */ => return Self::Next(this) == b'.' as u32,
            58 /* ':' */ => return Self::Next(this) == b':' as u32,
            59 /* ';' */ => return Self::Next(this) == b';' as u32,
            60 /* '<' */ => return Self::Next(this) == b'<' as u32,
            61 /* '=' */ => return Self::Next(this) == b'=' as u32,
            62 /* '>' */ => return Self::Next(this) == b'>' as u32,
            63 /* '?' */ => return Self::Next(this) == b'?' as u32,
            64 /* '@' */ => return Self::Next(this) == b'@' as u32,
            94 /* '^' */ => return Self::Next(this) == b'^' as u32,
            96 /* '`' */ => return Self::Next(this) == b'`' as u32,
            126 /* '~' */ => return Self::Next(this) == b'~' as u32,
            _ => {}
        }
        false
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ReportError(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed_ = true;
        (*this).error_ = error;
        (*this).error_pos_ = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current_ = Self::kEndMarker;
        (*this).next_pos_ = Self::input_length(this);
        (*this).has_more_ = false;
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ReportError(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed_ = true;
        (*this).error_ = error;
        (*this).error_pos_ = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current_ = Self::kEndMarker;
        (*this).next_pos_ = Self::input_length(this);
        (*this).has_more_ = false;
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ReportError(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed_ = true;
        (*this).error_ = error;
        (*this).error_pos_ = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current_ = Self::kEndMarker;
        (*this).next_pos_ = Self::input_length(this);
        (*this).has_more_ = false;
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ReportError(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed_ = true;
        (*this).error_ = error;
        (*this).error_pos_ = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current_ = Self::kEndMarker;
        (*this).next_pos_ = Self::input_length(this);
        (*this).has_more_ = false;
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u8_0 {
    // Pattern ::
    //   Disjunction
    pub unsafe fn ParsePattern(this: *mut Self) -> *mut Tree {
        let result = Self::ParseDisjunction(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::PatchNamedBackReferences(this);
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
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParsePattern(this: *mut Self) -> *mut Tree {
        let result = Self::ParseDisjunction(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::PatchNamedBackReferences(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        result
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParsePattern(this: *mut Self) -> *mut Tree {
        let result = Self::ParseDisjunction(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::PatchNamedBackReferences(this);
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
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParsePattern(this: *mut Self) -> *mut Tree {
        let result = Self::ParseDisjunction(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        Self::PatchNamedBackReferences(this);
        if (*this).failed_ {
            return std::ptr::null_mut::<Tree>();
        }
        result
    }
}

impl ParserImpl_u8_0 {
    // Disjunction ::
    //   Alternative
    //   Alternative | Disjunction
    // Alternative ::
    //   [empty]
    //   Term Alternative
    // Term ::
    //   Assertion
    //   Atom
    //   Atom Quantifier
    pub unsafe fn ParseDisjunction(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::large!(initial_state, ParserState_0);
        ParserState_0::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState_0>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector_u16>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState_0::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                Self::kEndMarker => {
                    if Self::failed(this) {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState_0::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_0::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState_0::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::Advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = Builder_0::ToRegExp(builder);
                    let end_capture_index = Self::captures_started(this);
                    let mut capture_index = ParserState_0::capture_index(state);
                    let group_type = ParserState_0::group_type(state);
                    // Build result of subexpression.
                    if group_type as i32 == CAPTURE as i32 {
                        if ParserState_0::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                        let mut capture = Self::GetCapture(this, capture_index);
                        Capture::set_body(capture, body);
                        body = capture as *mut Tree;
                    } else if group_type as i32 == __GROUPING as i32 {
                        body = Zone::New_Group_Tree_ptr_ref_Flags(Self::zone(this), &raw mut body, &mut Builder_0::flags(builder)) as *mut Tree;
                    } else {
                        let mut is_positive: bool = group_type as i32 == POSITIVE_LOOKAROUND as i32;
                        body = Zone::New_Lookaround_2bce(Self::zone(this), &raw mut body, &raw mut is_positive, &mut end_capture_index.wrapping_sub(capture_index), &raw mut capture_index, &mut ParserState_0::lookaround_type(state), &raw mut (*this).lookaround_count_) as *mut Tree;
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = ParserState_0::previous_state(state);
                    builder = ParserState_0::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    Builder_0::AddAtom(builder, body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::Advance(this);
                    ParserState_0::NewAlternative(state, Self::captures_started(this));
                    Builder_0::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut if Builder_0::multiline(builder) { assertion_type::START_OF_LINE } else { assertion_type::START_OF_INPUT });
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::Advance(this);
                    let mut assertion_type: Assertion_Type = if Builder_0::multiline(builder) { assertion_type::END_OF_LINE } else { assertion_type::END_OF_INPUT };
                    let assertion: *mut Assertion = Zone::New_Assertion_Type_ref(Self::zone(this), &raw mut assertion_type);
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::Advance(this);
                    let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                    if Builder_0::dotall(builder) {
                        // Everything.
                        CharacterRange::AddClassEscape(standard_character_set::kEverything, ranges, false, Self::zone(this));
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::AddClassEscape(standard_character_set::kNotLineTerminator, ranges, false, Self::zone(this));
                    }
                    let cc: *mut ClassRanges = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges);
                    Builder_0::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::ParseOpenParenthesis(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState_0::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::ParseCharacterClass(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ((**(cc.tree as *const *const Tree_vtable)).IsClassRanges)(cc.tree) {
                        Builder_0::AddClassRanges(builder, ((**(cc.tree as *const *const Tree_vtable)).AsClassRanges)(cc.tree));
                    } else {
                        Builder_0::AddTerm(builder, cc.tree);
                    }
                }
                92 /* '\\' */ => {
                    let escaped_char = Self::Next(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion: bool = true;
                        let mut assertion_type: Assertion_Type = assertion_type::START_OF_INPUT;
                        match escaped_char {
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
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type_ref(Self::zone(this), &raw mut assertion_type);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        Self::kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::ParseBackReferenceIndex(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState_0::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_0::AddEmpty(builder);
                                    } else {
                                        let mut capture = Self::GetCapture(this, index);
                                        let atom: *mut Tree = Zone::New_BackReference_f699(Self::zone(this), &raw mut capture, &mut Self::zone(this)) as *mut Tree;
                                        Builder_0::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::Next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_0::AddCharacter(builder, first_digit as u16);
                                    Self::Advance_i32(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::Advance(this);
                            if Self::IsUnicodeMode(this) && Self::Next(this) >= b'0' as u32 && Self::Next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::ParseOctalLiteral(this);
                            Builder_0::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut assertion_type::BOUNDARY);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut assertion_type::NON_BOUNDARY);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::Next(this);
                            let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges);
                                Builder_0::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::Next(this);
                            let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                            let mut strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            if Self::unicode_sets(this) {
                                strings = Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
                            }
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let mut term: *mut Tree = std::ptr::null_mut::<Tree>();
                                if Self::unicode_sets(this) {
                                    term = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                                } else {
                                    term = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges) as *mut Tree;
                                }
                                Builder_0::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);
                            }
                        }
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::HasNamedCaptures(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::Advance_i32(this, 2);
                                    Self::ParseNamedBackReference(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::ParseCharacterEscape(this, in_class_escape_state::kNotInClass);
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
                        let parsed = Self::ParseIntervalQuantifier(this, &raw mut dummy, &raw mut dummy);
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
                    Self::Advance(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::Advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::ParseIntervalQuantifier(this, &raw mut min, &raw mut max) {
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
            let mut quantifier_type: Quantifier_QuantifierType = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::Advance(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::Advance(this);
            }
            if !Builder_0::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseDisjunction(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::large!(initial_state, ParserState_1);
        ParserState_1::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState_1>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector_u16>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState_1::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                Self::kEndMarker => {
                    if Self::failed(this) {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState_1::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_1::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState_1::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::Advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = ParserState_1::capture_index(state);
                    let group_type = ParserState_1::group_type(state);
                    // Build result of subexpression.
                    if group_type as i32 == CAPTURE as i32 {
                        if ParserState_1::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                    } else if group_type as i32 != __GROUPING as i32 {
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = ParserState_1::lookaround_type(state);
                    state = ParserState_1::previous_state(state);
                    builder = ParserState_1::builder(state);
                    (*this).flags_ = (*builder).flags();
                    // Lookarounds need special treatment in VerifySyntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::kVerifySyntax>::AddQuantifierToAtom.
                    if group_type as i32 == POSITIVE_LOOKAROUND as i32 || group_type as i32 == NEGATIVE_LOOKAROUND as i32 {
                        Builder_1::AddLookaround(builder, prev_lookaround_type);
                    } else {
                        Builder_1::AddAtom(builder, std::ptr::null_mut::<Tree>());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::Advance(this);
                    ParserState_1::NewAlternative(state, Self::captures_started(this));
                    Builder_1::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::Advance(this);
                    if (*builder).dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                    Builder_1::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::ParseOpenParenthesis(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState_1::builder(state);
                    (*this).flags_ = (*builder).flags();
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::ParseCharacterClass(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    Builder_1::AddClassRanges(builder, std::ptr::null_mut::<ClassRanges>());
                }
                92 /* '\\' */ => {
                    let escaped_char = Self::Next(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion: bool = true;
                        let mut assertion_type: Assertion_Type = assertion_type::START_OF_INPUT;
                        match escaped_char {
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
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        Self::kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::ParseBackReferenceIndex(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState_1::IsInsideCaptureGroup(state, index) {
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
                                let first_digit = Self::Next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_1::AddCharacter(builder, first_digit as u16);
                                    Self::Advance_i32(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::Advance(this);
                            if Self::IsUnicodeMode(this) && Self::Next(this) >= b'0' as u32 && Self::Next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::ParseOctalLiteral(this);
                            Builder_1::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::Next(this);
                            let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                                Builder_1::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::Next(this);
                            let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
                            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = std::ptr::null_mut::<Tree>();
                                Builder_1::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);
                            }
                        }
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::HasNamedCaptures(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::Advance_i32(this, 2);
                                    Self::ParseNamedBackReference(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::ParseCharacterEscape(this, in_class_escape_state::kNotInClass);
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
                        let parsed = Self::ParseIntervalQuantifier(this, &raw mut dummy, &raw mut dummy);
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
                    Self::Advance(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::Advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::ParseIntervalQuantifier(this, &raw mut min, &raw mut max) {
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
            let mut quantifier_type: Quantifier_QuantifierType = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::Advance(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::Advance(this);
            }
            if !Builder_1::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseDisjunction(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::large!(initial_state, ParserState_0);
        ParserState_0::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState_0>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector_u16>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState_0::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                Self::kEndMarker => {
                    if Self::failed(this) {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState_0::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_0::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState_0::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::Advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = Builder_0::ToRegExp(builder);
                    let end_capture_index = Self::captures_started(this);
                    let mut capture_index = ParserState_0::capture_index(state);
                    let group_type = ParserState_0::group_type(state);
                    // Build result of subexpression.
                    if group_type as i32 == CAPTURE as i32 {
                        if ParserState_0::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                        let mut capture = Self::GetCapture(this, capture_index);
                        Capture::set_body(capture, body);
                        body = capture as *mut Tree;
                    } else if group_type as i32 == __GROUPING as i32 {
                        body = Zone::New_Group_Tree_ptr_ref_Flags(Self::zone(this), &raw mut body, &mut Builder_0::flags(builder)) as *mut Tree;
                    } else {
                        let mut is_positive: bool = group_type as i32 == POSITIVE_LOOKAROUND as i32;
                        body = Zone::New_Lookaround_2bce(Self::zone(this), &raw mut body, &raw mut is_positive, &mut end_capture_index.wrapping_sub(capture_index), &raw mut capture_index, &mut ParserState_0::lookaround_type(state), &raw mut (*this).lookaround_count_) as *mut Tree;
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = ParserState_0::previous_state(state);
                    builder = ParserState_0::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    Builder_0::AddAtom(builder, body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::Advance(this);
                    ParserState_0::NewAlternative(state, Self::captures_started(this));
                    Builder_0::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut if Builder_0::multiline(builder) { assertion_type::START_OF_LINE } else { assertion_type::START_OF_INPUT });
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::Advance(this);
                    let mut assertion_type: Assertion_Type = if Builder_0::multiline(builder) { assertion_type::END_OF_LINE } else { assertion_type::END_OF_INPUT };
                    let assertion: *mut Assertion = Zone::New_Assertion_Type_ref(Self::zone(this), &raw mut assertion_type);
                    Builder_0::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::Advance(this);
                    let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                    if Builder_0::dotall(builder) {
                        // Everything.
                        CharacterRange::AddClassEscape(standard_character_set::kEverything, ranges, false, Self::zone(this));
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::AddClassEscape(standard_character_set::kNotLineTerminator, ranges, false, Self::zone(this));
                    }
                    let cc: *mut ClassRanges = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges);
                    Builder_0::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::ParseOpenParenthesis(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState_0::builder(state);
                    (*this).flags_ = Builder_0::flags(builder);
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::ParseCharacterClass(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ((**(cc.tree as *const *const Tree_vtable)).IsClassRanges)(cc.tree) {
                        Builder_0::AddClassRanges(builder, ((**(cc.tree as *const *const Tree_vtable)).AsClassRanges)(cc.tree));
                    } else {
                        Builder_0::AddTerm(builder, cc.tree);
                    }
                }
                92 /* '\\' */ => {
                    let escaped_char = Self::Next(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion: bool = true;
                        let mut assertion_type: Assertion_Type = assertion_type::START_OF_INPUT;
                        match escaped_char {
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
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type_ref(Self::zone(this), &raw mut assertion_type);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        Self::kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::ParseBackReferenceIndex(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState_0::IsInsideCaptureGroup(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        Builder_0::AddEmpty(builder);
                                    } else {
                                        let mut capture = Self::GetCapture(this, index);
                                        let atom: *mut Tree = Zone::New_BackReference_f699(Self::zone(this), &raw mut capture, &mut Self::zone(this)) as *mut Tree;
                                        Builder_0::AddAtom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::IsUnicodeMode(this) {
                                    return Self::ReportError(this, error::kInvalidEscape);
                                }
                                let first_digit = Self::Next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_0::AddCharacter(builder, first_digit as u16);
                                    Self::Advance_i32(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::Advance(this);
                            if Self::IsUnicodeMode(this) && Self::Next(this) >= b'0' as u32 && Self::Next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::ParseOctalLiteral(this);
                            Builder_0::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut assertion_type::BOUNDARY);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = Zone::New_Assertion_Type(Self::zone(this), &mut assertion_type::NON_BOUNDARY);
                            Builder_0::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::Next(this);
                            let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges);
                                Builder_0::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::Next(this);
                            let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                            let mut strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            if Self::unicode_sets(this) {
                                strings = Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
                            }
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let mut term: *mut Tree = std::ptr::null_mut::<Tree>();
                                if Self::unicode_sets(this) {
                                    term = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                                } else {
                                    term = Zone::New_ClassRanges_6ec9(Self::zone(this), &mut Self::zone(this), &raw mut ranges) as *mut Tree;
                                }
                                Builder_0::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_0::AddCharacter(builder, next as u16);
                            }
                        }
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::HasNamedCaptures(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::Advance_i32(this, 2);
                                    Self::ParseNamedBackReference(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::ParseCharacterEscape(this, in_class_escape_state::kNotInClass);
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
                        let parsed = Self::ParseIntervalQuantifier(this, &raw mut dummy, &raw mut dummy);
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
                    Self::Advance(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::Advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::ParseIntervalQuantifier(this, &raw mut min, &raw mut max) {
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
            let mut quantifier_type: Quantifier_QuantifierType = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::Advance(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::Advance(this);
            }
            if !Builder_0::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseDisjunction(this: *mut Self) -> *mut Tree {
        // Used to store current state while parsing subexpressions.
        rt::large!(initial_state, ParserState_1);
        ParserState_1::ctor(
            initial_state,
            std::ptr::null_mut::<ParserState_1>(),
            INITIAL,
            Lookaround::LOOKAHEAD,
            0,
            std::ptr::null::<ZoneVector_u16>(),
            Self::flags(this),
            Self::zone(this),
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = ParserState_1::builder(initial_state);
        'outer: loop {
            let on_1 = Self::current(this);
            match on_1 {
                Self::kEndMarker => {
                    if Self::failed(this) {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState_1::IsSubexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::ReportError(this, error::kUnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return Builder_1::ToRegExp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState_1::IsSubexpression(state) {
                        return Self::ReportError(this, error::kUnmatchedParen);
                    }
                    Self::Advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = ParserState_1::capture_index(state);
                    let group_type = ParserState_1::group_type(state);
                    // Build result of subexpression.
                    if group_type as i32 == CAPTURE as i32 {
                        if ParserState_1::IsNamedCapture(state) {
                            Self::CreateNamedCaptureAtIndex(this, state, capture_index);
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                    } else if group_type as i32 != __GROUPING as i32 {
                        (*this).lookaround_count_ = (*this).lookaround_count_.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = ParserState_1::lookaround_type(state);
                    state = ParserState_1::previous_state(state);
                    builder = ParserState_1::builder(state);
                    (*this).flags_ = (*builder).flags();
                    // Lookarounds need special treatment in VerifySyntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::kVerifySyntax>::AddQuantifierToAtom.
                    if group_type as i32 == POSITIVE_LOOKAROUND as i32 || group_type as i32 == NEGATIVE_LOOKAROUND as i32 {
                        Builder_1::AddLookaround(builder, prev_lookaround_type);
                    } else {
                        Builder_1::AddAtom(builder, std::ptr::null_mut::<Tree>());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::Advance(this);
                    ParserState_1::NewAlternative(state, Self::captures_started(this));
                    Builder_1::NewAlternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::ReportError(this, error::kNothingToRepeat),
                94 /* '^' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::Advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    Builder_1::AddAssertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::Advance(this);
                    if (*builder).dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                    Builder_1::AddClassRanges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::ParseOpenParenthesis(this, state);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState_1::builder(state);
                    (*this).flags_ = (*builder).flags();
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::ParseCharacterClass(this, builder);
                    if (*this).failed_ {
                        return std::ptr::null_mut::<Tree>();
                    }
                    Builder_1::AddClassRanges(builder, std::ptr::null_mut::<ClassRanges>());
                }
                92 /* '\\' */ => {
                    let escaped_char = Self::Next(this);
                    if (*v8_flags.p()).js_regexp_buffer_boundaries.to_bool() && Self::IsUnicodeMode(this) {
                        let mut is_buffer_boundary_assertion: bool = true;
                        let mut assertion_type: Assertion_Type = assertion_type::START_OF_INPUT;
                        match escaped_char {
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
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        Self::kEndMarker => return Self::ReportError(this, error::kEscapeAtEndOfPattern),
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::ParseBackReferenceIndex(this, &raw mut index);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState_1::IsInsideCaptureGroup(state, index) {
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
                                let first_digit = Self::Next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    Builder_1::AddCharacter(builder, first_digit as u16);
                                    Self::Advance_i32(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::Advance(this);
                            if Self::IsUnicodeMode(this) && Self::Next(this) >= b'0' as u32 && Self::Next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::ReportError(this, error::kInvalidDecimalEscape);
                            }
                            let octal = Self::ParseOctalLiteral(this);
                            Builder_1::AddCharacter(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::Advance_i32(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            Builder_1::AddAssertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::Next(this);
                            let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, std::ptr::null_mut::<CharacterClassStrings>(), Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                                Builder_1::AddClassRanges(builder, cc);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::Next(this);
                            let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
                            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
                            let parsed_character_class_escape = Self::TryParseCharacterClassEscape(this, next, in_class_escape_state::kNotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed_ {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = std::ptr::null_mut::<Tree>();
                                Builder_1::AddTerm(builder, term);
                            } else {
                                rt::check!(!Self::IsUnicodeMode(this), V8_Fatal, c"!IsUnicodeMode()");
                                Self::Advance_i32(this, 2);
                                Builder_1::AddCharacter(builder, next as u16);
                            }
                        }
                        _ => 'switch: {
                            if escaped_char == 107 /* 'k' */ {
                                // Either an identity escape or a named back-reference.  The two
                                // interpretations are mutually exclusive: '\k' is interpreted as
                                // an identity escape for non-Unicode patterns without named
                                // capture groups, and as the beginning of a named back-reference
                                // in all other cases.
                                let has_named_captures = Self::HasNamedCaptures(this, in_class_escape_state::kNotInClass);
                                if (*this).failed_ {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::IsUnicodeMode(this) || has_named_captures {
                                    Self::Advance_i32(this, 2);
                                    Self::ParseNamedBackReference(this, builder, state);
                                    if (*this).failed_ {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::ParseCharacterEscape(this, in_class_escape_state::kNotInClass);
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
                        let parsed = Self::ParseIntervalQuantifier(this, &raw mut dummy, &raw mut dummy);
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
                    Self::Advance(this);
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match Self::current(this) {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::kInfinity;
                    Self::Advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::Advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::ParseIntervalQuantifier(this, &raw mut min, &raw mut max) {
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
            let mut quantifier_type: Quantifier_QuantifierType = Quantifier::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = Quantifier::NON_GREEDY;
                Self::Advance(this);
            } else if FlagValues::regexp_possessive_quantifier.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = Quantifier::POSSESSIVE;
                Self::Advance(this);
            }
            if !Builder_1::AddQuantifierToAtom(builder, min, max, (*this).quantifier_count_, quantifier_type) {
                return Self::ReportError(this, error::kInvalidQuantifier);
            }
            (*this).quantifier_count_ = (*this).quantifier_count_.wrapping_add(1);
        }
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseOpenParenthesis(this: *mut Self, mut state: *mut ParserState_0) -> *mut ParserState_0 {
        let mut lookaround_type = ParserState_0::lookaround_type(state);
        let mut is_named_capture: bool = false;
        let mut capture_name: *const ZoneVector_u16 = std::ptr::null::<ZoneVector_u16>();
        let mut subexpr_type: SubexpressionType = CAPTURE;
        let mut flags = Builder_0::flags(ParserState_0::builder(state));
        let mut parsing_modifiers: bool = false;
        let mut modifiers_polarity: bool = true;
        let mut modifiers = Flags::new();
        Self::Advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::Next(this);
                match next {
                    45 /* '-' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        let flag = *optional_Flag::__Cr_value_aa708(&mut TryFlagFromChar(next as i8));
                        if op_and(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        Flags::op_or_assign(&raw mut modifiers, flag);
                        Flags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::Advance_i32(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::Advance(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        if Self::Next(this) == b'=' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::Next(this) == b'!' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::Advance(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState_0>();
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
                return std::ptr::null_mut::<ParserState_0>();
            }
        }
        if subexpr_type as i32 == CAPTURE as i32 {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState_0>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::ParseCaptureGroupName(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState_0>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_0_7655(
            Self::zone(this),
            &raw mut state,
            &raw mut subexpr_type,
            &raw mut lookaround_type,
            &raw mut (*this).captures_started_,
            &raw mut capture_name,
            &raw mut flags,
            &mut Self::zone(this),
        )
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseOpenParenthesis(this: *mut Self, mut state: *mut ParserState_1) -> *mut ParserState_1 {
        let mut lookaround_type = ParserState_1::lookaround_type(state);
        let mut is_named_capture: bool = false;
        let mut capture_name: *const ZoneVector_u16 = std::ptr::null::<ZoneVector_u16>();
        let mut subexpr_type: SubexpressionType = CAPTURE;
        let mut flags: Flags = (*ParserState_1::builder(state)).flags();
        let mut parsing_modifiers: bool = false;
        let mut modifiers_polarity: bool = true;
        let mut modifiers = Flags::new();
        Self::Advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::Next(this);
                match next {
                    45 /* '-' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        let flag = *optional_Flag::__Cr_value_aa708(&mut TryFlagFromChar(next as i8));
                        if op_and(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        Flags::op_or_assign(&raw mut modifiers, flag);
                        Flags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::Advance_i32(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::Advance(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        if Self::Next(this) == b'=' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::Next(this) == b'!' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::Advance(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState_1>();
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
                return std::ptr::null_mut::<ParserState_1>();
            }
        }
        if subexpr_type as i32 == CAPTURE as i32 {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState_1>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::ParseCaptureGroupName(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState_1>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_1_bb90(
            Self::zone(this),
            &raw mut state,
            &raw mut subexpr_type,
            &raw mut lookaround_type,
            &raw mut (*this).captures_started_,
            &raw mut capture_name,
            &raw mut flags,
            &mut Self::zone(this),
        )
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseOpenParenthesis(this: *mut Self, mut state: *mut ParserState_0) -> *mut ParserState_0 {
        let mut lookaround_type = ParserState_0::lookaround_type(state);
        let mut is_named_capture: bool = false;
        let mut capture_name: *const ZoneVector_u16 = std::ptr::null::<ZoneVector_u16>();
        let mut subexpr_type: SubexpressionType = CAPTURE;
        let mut flags = Builder_0::flags(ParserState_0::builder(state));
        let mut parsing_modifiers: bool = false;
        let mut modifiers_polarity: bool = true;
        let mut modifiers = Flags::new();
        Self::Advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::Next(this);
                match next {
                    45 /* '-' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        let flag = *optional_Flag::__Cr_value_aa708(&mut TryFlagFromChar(next as i8));
                        if op_and(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        Flags::op_or_assign(&raw mut modifiers, flag);
                        Flags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::Advance_i32(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::Advance(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_0>();
                        }
                        if Self::Next(this) == b'=' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::Next(this) == b'!' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::Advance(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState_0>();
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
                return std::ptr::null_mut::<ParserState_0>();
            }
        }
        if subexpr_type as i32 == CAPTURE as i32 {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState_0>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::ParseCaptureGroupName(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState_0>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_0_7655(
            Self::zone(this),
            &raw mut state,
            &raw mut subexpr_type,
            &raw mut lookaround_type,
            &raw mut (*this).captures_started_,
            &raw mut capture_name,
            &raw mut flags,
            &mut Self::zone(this),
        )
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseOpenParenthesis(this: *mut Self, mut state: *mut ParserState_1) -> *mut ParserState_1 {
        let mut lookaround_type = ParserState_1::lookaround_type(state);
        let mut is_named_capture: bool = false;
        let mut capture_name: *const ZoneVector_u16 = std::ptr::null::<ZoneVector_u16>();
        let mut subexpr_type: SubexpressionType = CAPTURE;
        let mut flags: Flags = (*ParserState_1::builder(state)).flags();
        let mut parsing_modifiers: bool = false;
        let mut modifiers_polarity: bool = true;
        let mut modifiers = Flags::new();
        Self::Advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::Next(this);
                match next {
                    45 /* '-' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::ReportError(this, error::kMultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::Advance(this);
                        parsing_modifiers = true;
                        let flag = *optional_Flag::__Cr_value_aa708(&mut TryFlagFromChar(next as i8));
                        if op_and(modifiers, flag).to_i32() != 0 {
                            Self::ReportError(this, error::kRepeatedFlag);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        Flags::op_or_assign(&raw mut modifiers, flag);
                        Flags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::Advance_i32(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = __GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::Advance_i32(this, 2);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        lookaround_type = Lookaround::LOOKAHEAD;
                        subexpr_type = NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::Advance(this);
                        if parsing_modifiers {
                            Self::ReportError(this, error::kInvalidGroup);
                            return std::ptr::null_mut::<ParserState_1>();
                        }
                        if Self::Next(this) == b'=' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::Next(this) == b'!' as u32 {
                            Self::Advance_i32(this, 2);
                            lookaround_type = Lookaround::LOOKBEHIND;
                            subexpr_type = NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures_ = true;
                        Self::Advance(this);
                    }
                    _ => {
                        Self::ReportError(this, error::kInvalidGroup);
                        return std::ptr::null_mut::<ParserState_1>();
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
                return std::ptr::null_mut::<ParserState_1>();
            }
        }
        if subexpr_type as i32 == CAPTURE as i32 {
            if (*this).captures_started_ >= RegExpMacroAssembler::kMaxCaptures {
                Self::ReportError(this, error::kTooManyCaptures);
                return std::ptr::null_mut::<ParserState_1>();
            }
            (*this).captures_started_ = (*this).captures_started_.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::ParseCaptureGroupName(this);
                if (*this).failed_ {
                    return std::ptr::null_mut::<ParserState_1>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::New_ParserState_1_bb90(
            Self::zone(this),
            &raw mut state,
            &raw mut subexpr_type,
            &raw mut lookaround_type,
            &raw mut (*this).captures_started_,
            &raw mut capture_name,
            &raw mut flags,
            &mut Self::zone(this),
        )
    }
}

impl ParserImpl_u8_0 {
    // In order to know whether an escape is a backreference or not we have to scan
    // the entire regexp and find the number of capturing parentheses.  However we
    // don't want to scan the regexp twice unless it is necessary.  This mini-parser
    // is called when needed.  It can see the difference between capturing and
    // noncapturing parentheses and can skip character classes and backslash-escaped
    // characters.
    //
    // Important: The scanner has to be in a consistent state when calling
    // ScanForCaptures, e.g. not in the middle of an escape sequence '\[' or while
    // parsing a nested class.
    pub unsafe fn ScanForCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != Self::kEndMarker
            {
                Self::Advance(this);
                if c == 92 {
                    Self::Advance(this);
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
            != Self::kEndMarker
        {
            Self::Advance(this);
            match n {
                92 /* '\\' */ => {
                    Self::Advance(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != Self::kEndMarker {
                        Self::Advance(this);
                        if c == 92 {
                            Self::Advance(this);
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
                        Self::Advance(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::Advance(this);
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
        Self::Reset(this, saved_position);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ScanForCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != Self::kEndMarker
            {
                Self::Advance(this);
                if c == 92 {
                    Self::Advance(this);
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
            != Self::kEndMarker
        {
            Self::Advance(this);
            match n {
                92 /* '\\' */ => {
                    Self::Advance(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != Self::kEndMarker {
                        Self::Advance(this);
                        if c == 92 {
                            Self::Advance(this);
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
                        Self::Advance(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::Advance(this);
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
        Self::Reset(this, saved_position);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ScanForCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != Self::kEndMarker
            {
                Self::Advance(this);
                if c == 92 {
                    Self::Advance(this);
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
            != Self::kEndMarker
        {
            Self::Advance(this);
            match n {
                92 /* '\\' */ => {
                    Self::Advance(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != Self::kEndMarker {
                        Self::Advance(this);
                        if c == 92 {
                            Self::Advance(this);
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
                        Self::Advance(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::Advance(this);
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
        Self::Reset(this, saved_position);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ScanForCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if in_class_escape_state == in_class_escape_state::kInClass {
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != Self::kEndMarker
            {
                Self::Advance(this);
                if c == 92 {
                    Self::Advance(this);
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
            != Self::kEndMarker
        {
            Self::Advance(this);
            match n {
                92 /* '\\' */ => {
                    Self::Advance(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != Self::kEndMarker {
                        Self::Advance(this);
                        if c == 92 {
                            Self::Advance(this);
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
                        Self::Advance(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::Advance(this);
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
        Self::Reset(this, saved_position);
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseBackReferenceIndex(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::Next(this).wrapping_sub(b'0' as u32) as i32;
        Self::Advance_i32(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = (10i32.wrapping_mul(value) as u32).wrapping_add(c.wrapping_sub(b'0' as u32)) as i32;
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::ScanForCaptures(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::Reset(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseBackReferenceIndex(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::Next(this).wrapping_sub(b'0' as u32) as i32;
        Self::Advance_i32(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = (10i32.wrapping_mul(value) as u32).wrapping_add(c.wrapping_sub(b'0' as u32)) as i32;
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::ScanForCaptures(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::Reset(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseBackReferenceIndex(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::Next(this).wrapping_sub(b'0' as u32) as i32;
        Self::Advance_i32(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = (10i32.wrapping_mul(value) as u32).wrapping_add(c.wrapping_sub(b'0' as u32)) as i32;
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::ScanForCaptures(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::Reset(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseBackReferenceIndex(this: *mut Self, index_out: *mut i32) -> bool {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::Next(this).wrapping_sub(b'0' as u32) as i32;
        Self::Advance_i32(this, 2);
        loop {
            let c = Self::current(this);
            if IsDecimalDigit(c) {
                value = (10i32.wrapping_mul(value) as u32).wrapping_add(c.wrapping_sub(b'0' as u32)) as i32;
                if value > RegExpMacroAssembler::kMaxCaptures {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures_ {
                Self::ScanForCaptures(this, in_class_escape_state::kNotInClass);
            }
            if value > (*this).capture_count_ {
                Self::Reset(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }
}

pub unsafe fn push_code_unit(v: *mut ZoneVector_u16, code_unit: u32) {
    if code_unit <= Utf16::kMaxNonSurrogateCharCode {
        ZoneVector_u16::internal_push_back_u16_ref_81d73(v, &mut (code_unit as u16));
    } else {
        ZoneVector_u16::internal_push_back_u16_ref_81d73(v, &mut Utf16::LeadSurrogate(code_unit));
        ZoneVector_u16::internal_push_back_u16_ref_81d73(v, &mut Utf16::TrailSurrogate(code_unit));
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseCaptureGroupName(this: *mut Self) -> *const ZoneVector_u16 {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::RewindByOneCodepoint(this);
        let name = Zone::New_ZoneVector_u16_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_u8_0_ForceUnicodeScope::new(this));
            let mut at_start: bool = true;
            loop {
                Self::Advance(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::Next(this) == b'u' as u32 {
                    Self::Advance_i32(this, 2);
                    if !Self::ParseUnicodeEscape(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    Self::RewindByOneCodepoint(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::Advance(this);
        name
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseCaptureGroupName(this: *mut Self) -> *const ZoneVector_u16 {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::RewindByOneCodepoint(this);
        let name = Zone::New_ZoneVector_u16_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_u8_1_ForceUnicodeScope::new(this));
            let mut at_start: bool = true;
            loop {
                Self::Advance(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::Next(this) == b'u' as u32 {
                    Self::Advance_i32(this, 2);
                    if !Self::ParseUnicodeEscape(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    Self::RewindByOneCodepoint(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::Advance(this);
        name
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseCaptureGroupName(this: *mut Self) -> *const ZoneVector_u16 {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::RewindByOneCodepoint(this);
        let name = Zone::New_ZoneVector_u16_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_u16_0_ForceUnicodeScope::new(this));
            let mut at_start: bool = true;
            loop {
                Self::Advance(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::Next(this) == b'u' as u32 {
                    Self::Advance_i32(this, 2);
                    if !Self::ParseUnicodeEscape(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    Self::RewindByOneCodepoint(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::Advance(this);
        name
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseCaptureGroupName(this: *mut Self) -> *const ZoneVector_u16 {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::RewindByOneCodepoint(this);
        let name = Zone::New_ZoneVector_u16_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ParserImpl_u16_1_ForceUnicodeScope::new(this));
            let mut at_start: bool = true;
            loop {
                Self::Advance(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::Next(this) == b'u' as u32 {
                    Self::Advance_i32(this, 2);
                    if !Self::ParseUnicodeEscape(this, &raw mut c) {
                        Self::ReportError(this, error::kInvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    Self::RewindByOneCodepoint(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
                if at_start {
                    if !IsIdentifierStart(c) {
                        Self::ReportError(this, error::kInvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector_u16>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if IsIdentifierPart(c) {
                    push_code_unit(name, c);
                } else {
                    Self::ReportError(this, error::kInvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector_u16>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::Advance(this);
        name
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn CreateNamedCaptureAtIndex(this: *mut Self, state: *const ParserState_0, index: i32) -> bool {
        let name = ParserState_0::capture_name(state);
        let non_participating_capture_group_intervals: *const SmallZoneVector_Interval_1 =
            ParserState_0::non_participating_capture_group_intervals(state);
        let capture = Self::GetCapture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures_.is_null() {
            (*this).named_captures_ = Zone::New_40c2((*this).zone_, &mut Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it =
                map_Capture_ptr_77e5::find((*this).named_captures_ as *mut map_Capture_ptr_77e5, &raw const capture);
            if op_ne___map_iterator_f1e4_ref(
                named_capture_it,
                map_Capture_ptr_77e5::end((*this).named_captures_ as *mut map_Capture_ptr_77e5),
            ) {
                let named_capture_indices = (*__map_iterator_f1e4::op_arrow(&raw const named_capture_it)).second;
                let range_1: *mut ZoneList_i32 = named_capture_indices;
                for named_index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                    let mut is_duplicate: bool = true;
                    for interval in rt::values(
                        SmallVector_Interval_1_bd67::begin_const(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
                        ),
                        SmallVector_Interval_1_bd67::end(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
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
        let parent_state = ParserState_0::previous_state(state);
        if !parent_state.is_null() && ParserState_0::IsInsideCaptureGroup_ZoneVector_u16_ptr(parent_state, name) {
            Self::ReportError(this, error::kDuplicateCaptureGroupName);
            return false;
        }
        let entry = map_Capture_ptr_77e5::try_emplace_ZoneList_i32_ptr(
            (*this).named_captures_ as *mut map_Capture_ptr_77e5,
            &raw const capture,
            &mut Zone::New_ZoneList_i32_i32_Zone_ptr(Self::zone(this), &mut 1, &mut Self::zone(this)),
        );
        ZoneList_i32::Add((*__map_iterator_f1e4::op_arrow(&raw const entry.first)).second, index, Self::zone(this));
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn CreateNamedCaptureAtIndex(this: *mut Self, state: *const ParserState_1, index: i32) -> bool {
        let name = ParserState_1::capture_name(state);
        let non_participating_capture_group_intervals: *const SmallZoneVector_Interval_1 =
            ParserState_1::non_participating_capture_group_intervals(state);
        let capture = Self::GetCapture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures_.is_null() {
            (*this).named_captures_ = Zone::New_035f((*this).zone_, &mut Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it =
                map_Capture_ptr_3de9::find((*this).named_captures_ as *mut map_Capture_ptr_3de9, &raw const capture);
            if op_ne___map_iterator_f1e4_ref(
                named_capture_it,
                map_Capture_ptr_3de9::end((*this).named_captures_ as *mut map_Capture_ptr_3de9),
            ) {
                let named_capture_indices = (*__map_iterator_f1e4::op_arrow(&raw const named_capture_it)).second;
                let range_1: *mut ZoneList_i32 = named_capture_indices;
                for named_index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                    let mut is_duplicate: bool = true;
                    for interval in rt::values(
                        SmallVector_Interval_1_bd67::begin_const(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
                        ),
                        SmallVector_Interval_1_bd67::end(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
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
        let parent_state = ParserState_1::previous_state(state);
        if !parent_state.is_null() && ParserState_1::IsInsideCaptureGroup_ZoneVector_u16_ptr(parent_state, name) {
            Self::ReportError(this, error::kDuplicateCaptureGroupName);
            return false;
        }
        let entry = map_Capture_ptr_3de9::try_emplace_ZoneList_i32_ptr(
            (*this).named_captures_ as *mut map_Capture_ptr_3de9,
            &raw const capture,
            &mut Zone::New_ZoneList_i32_i32_Zone_ptr(Self::zone(this), &mut 1, &mut Self::zone(this)),
        );
        ZoneList_i32::Add((*__map_iterator_f1e4::op_arrow(&raw const entry.first)).second, index, Self::zone(this));
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn CreateNamedCaptureAtIndex(this: *mut Self, state: *const ParserState_0, index: i32) -> bool {
        let name = ParserState_0::capture_name(state);
        let non_participating_capture_group_intervals: *const SmallZoneVector_Interval_1 =
            ParserState_0::non_participating_capture_group_intervals(state);
        let capture = Self::GetCapture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures_.is_null() {
            (*this).named_captures_ = Zone::New_f29e((*this).zone_, &mut Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it =
                map_Capture_ptr_8f80::find((*this).named_captures_ as *mut map_Capture_ptr_8f80, &raw const capture);
            if op_ne___map_iterator_f1e4_ref(
                named_capture_it,
                map_Capture_ptr_8f80::end((*this).named_captures_ as *mut map_Capture_ptr_8f80),
            ) {
                let named_capture_indices = (*__map_iterator_f1e4::op_arrow(&raw const named_capture_it)).second;
                let range_1: *mut ZoneList_i32 = named_capture_indices;
                for named_index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                    let mut is_duplicate: bool = true;
                    for interval in rt::values(
                        SmallVector_Interval_1_bd67::begin_const(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
                        ),
                        SmallVector_Interval_1_bd67::end(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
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
        let parent_state = ParserState_0::previous_state(state);
        if !parent_state.is_null() && ParserState_0::IsInsideCaptureGroup_ZoneVector_u16_ptr(parent_state, name) {
            Self::ReportError(this, error::kDuplicateCaptureGroupName);
            return false;
        }
        let entry = map_Capture_ptr_8f80::try_emplace_ZoneList_i32_ptr(
            (*this).named_captures_ as *mut map_Capture_ptr_8f80,
            &raw const capture,
            &mut Zone::New_ZoneList_i32_i32_Zone_ptr(Self::zone(this), &mut 1, &mut Self::zone(this)),
        );
        ZoneList_i32::Add((*__map_iterator_f1e4::op_arrow(&raw const entry.first)).second, index, Self::zone(this));
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn CreateNamedCaptureAtIndex(this: *mut Self, state: *const ParserState_1, index: i32) -> bool {
        let name = ParserState_1::capture_name(state);
        let non_participating_capture_group_intervals: *const SmallZoneVector_Interval_1 =
            ParserState_1::non_participating_capture_group_intervals(state);
        let capture = Self::GetCapture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures_.is_null() {
            (*this).named_captures_ = Zone::New_1ede((*this).zone_, &mut Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it =
                map_Capture_ptr_2ae9::find((*this).named_captures_ as *mut map_Capture_ptr_2ae9, &raw const capture);
            if op_ne___map_iterator_f1e4_ref(
                named_capture_it,
                map_Capture_ptr_2ae9::end((*this).named_captures_ as *mut map_Capture_ptr_2ae9),
            ) {
                let named_capture_indices = (*__map_iterator_f1e4::op_arrow(&raw const named_capture_it)).second;
                let range_1: *mut ZoneList_i32 = named_capture_indices;
                for named_index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                    let mut is_duplicate: bool = true;
                    for interval in rt::values(
                        SmallVector_Interval_1_bd67::begin_const(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
                        ),
                        SmallVector_Interval_1_bd67::end(
                            non_participating_capture_group_intervals as *const SmallVector_Interval_1_bd67,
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
        let parent_state = ParserState_1::previous_state(state);
        if !parent_state.is_null() && ParserState_1::IsInsideCaptureGroup_ZoneVector_u16_ptr(parent_state, name) {
            Self::ReportError(this, error::kDuplicateCaptureGroupName);
            return false;
        }
        let entry = map_Capture_ptr_2ae9::try_emplace_ZoneList_i32_ptr(
            (*this).named_captures_ as *mut map_Capture_ptr_2ae9,
            &raw const capture,
            &mut Zone::New_ZoneList_i32_i32_Zone_ptr(Self::zone(this), &mut 1, &mut Self::zone(this)),
        );
        ZoneList_i32::Add((*__map_iterator_f1e4::op_arrow(&raw const entry.first)).second, index, Self::zone(this));
        true
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseNamedBackReference(this: *mut Self, builder: *mut Builder_0, state: *mut ParserState_0) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::Advance(this);
        let name = Self::ParseCaptureGroupName(this);
        if name.is_null() {
            return false;
        }
        if ParserState_0::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_0::AddEmpty(builder);
        } else {
            let atom = Zone::New_BackReference_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            BackReference::set_name(atom, name);
            Builder_0::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::New_772e(Self::zone(this), &mut 1, &mut Self::zone(this));
            }
            ZoneList_BackReference_ptr::Add((*this).named_back_references_, atom, Self::zone(this));
        }
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseNamedBackReference(this: *mut Self, builder: *mut Builder_1, state: *mut ParserState_1) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::Advance(this);
        let name = Self::ParseCaptureGroupName(this);
        if name.is_null() {
            return false;
        }
        if ParserState_1::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_1::AddEmpty(builder);
        } else {
            let atom = Zone::New_BackReference_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            BackReference::set_name(atom, name);
            Builder_1::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::New_772e(Self::zone(this), &mut 1, &mut Self::zone(this));
            }
            ZoneList_BackReference_ptr::Add((*this).named_back_references_, atom, Self::zone(this));
        }
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseNamedBackReference(this: *mut Self, builder: *mut Builder_0, state: *mut ParserState_0) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::Advance(this);
        let name = Self::ParseCaptureGroupName(this);
        if name.is_null() {
            return false;
        }
        if ParserState_0::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_0::AddEmpty(builder);
        } else {
            let atom = Zone::New_BackReference_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            BackReference::set_name(atom, name);
            Builder_0::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::New_772e(Self::zone(this), &mut 1, &mut Self::zone(this));
            }
            ZoneList_BackReference_ptr::Add((*this).named_back_references_, atom, Self::zone(this));
        }
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseNamedBackReference(this: *mut Self, builder: *mut Builder_1, state: *mut ParserState_1) -> bool {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::ReportError(this, error::kInvalidNamedReference);
            return false;
        }
        Self::Advance(this);
        let name = Self::ParseCaptureGroupName(this);
        if name.is_null() {
            return false;
        }
        if ParserState_1::IsInsideCaptureGroup_ZoneVector_u16_ptr(state, name) {
            Builder_1::AddEmpty(builder);
        } else {
            let atom = Zone::New_BackReference_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            BackReference::set_name(atom, name);
            Builder_1::AddAtom(builder, atom as *mut Tree);
            if (*this).named_back_references_.is_null() {
                (*this).named_back_references_ = Zone::New_772e(Self::zone(this), &mut 1, &mut Self::zone(this));
            }
            ZoneList_BackReference_ptr::Add((*this).named_back_references_, atom, Self::zone(this));
        }
        true
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn PatchNamedBackReferences(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_BackReference_ptr::length((*this).named_back_references_) {
            let ref_ = *ZoneList_BackReference_ptr::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::New_Capture_i32_ref(
                Self::zone(this),
                ParserImpl_u8_0_PatchNamedBackReferences_kInvalidIndex_.p(),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = map_Capture_ptr_77e5::find(
                (*this).named_captures_ as *mut map_Capture_ptr_77e5,
                &raw const search_capture,
            );
            if op_eq___map_iterator_f1e4_ref(
                capture_it,
                map_Capture_ptr_77e5::end((*this).named_captures_ as *mut map_Capture_ptr_77e5),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            let range_1: *mut ZoneList_i32 = (*__map_iterator_f1e4::op_arrow(&raw const capture_it)).second;
            for index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                BackReference::add_capture(ref_, Self::GetCapture(this, index), Self::zone(this));
            }
            i = i.wrapping_add(1);
        }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn PatchNamedBackReferences(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_BackReference_ptr::length((*this).named_back_references_) {
            let ref_ = *ZoneList_BackReference_ptr::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::New_Capture_i32_ref(
                Self::zone(this),
                ParserImpl_u8_1_PatchNamedBackReferences_kInvalidIndex_.p(),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = map_Capture_ptr_3de9::find(
                (*this).named_captures_ as *mut map_Capture_ptr_3de9,
                &raw const search_capture,
            );
            if op_eq___map_iterator_f1e4_ref(
                capture_it,
                map_Capture_ptr_3de9::end((*this).named_captures_ as *mut map_Capture_ptr_3de9),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn PatchNamedBackReferences(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_BackReference_ptr::length((*this).named_back_references_) {
            let ref_ = *ZoneList_BackReference_ptr::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::New_Capture_i32_ref(
                Self::zone(this),
                ParserImpl_u16_0_PatchNamedBackReferences_kInvalidIndex_.p(),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = map_Capture_ptr_8f80::find(
                (*this).named_captures_ as *mut map_Capture_ptr_8f80,
                &raw const search_capture,
            );
            if op_eq___map_iterator_f1e4_ref(
                capture_it,
                map_Capture_ptr_8f80::end((*this).named_captures_ as *mut map_Capture_ptr_8f80),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            let range_1: *mut ZoneList_i32 = (*__map_iterator_f1e4::op_arrow(&raw const capture_it)).second;
            for index in rt::values(ZoneList_i32::begin(range_1), ZoneList_i32::end(range_1)) {
                BackReference::add_capture(ref_, Self::GetCapture(this, index), Self::zone(this));
            }
            i = i.wrapping_add(1);
        }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn PatchNamedBackReferences(this: *mut Self) {
        if (*this).named_back_references_.is_null() {
            return;
        }
        if (*this).named_captures_.is_null() {
            Self::ReportError(this, error::kInvalidNamedCaptureReference);
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_BackReference_ptr::length((*this).named_back_references_) {
            let ref_ = *ZoneList_BackReference_ptr::at((*this).named_back_references_, i);
            // Capture used to search the named_captures_ by name, index of the
            // capture is never used.
            let search_capture = Zone::New_Capture_i32_ref(
                Self::zone(this),
                ParserImpl_u16_1_PatchNamedBackReferences_kInvalidIndex_.p(),
            );
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = map_Capture_ptr_2ae9::find(
                (*this).named_captures_ as *mut map_Capture_ptr_2ae9,
                &raw const search_capture,
            );
            if op_eq___map_iterator_f1e4_ref(
                capture_it,
                map_Capture_ptr_2ae9::end((*this).named_captures_ as *mut map_Capture_ptr_2ae9),
            ) {
                Self::ReportError(this, error::kInvalidNamedCaptureReference);
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

// Capture used to search the named_captures_ by name, index of the
// capture is never used.
pub const ParserImpl_u8_1_PatchNamedBackReferences_kInvalidIndex: i32 = 0;

pub const ParserImpl_u16_0_PatchNamedBackReferences_kInvalidIndex: i32 = 0;

pub const ParserImpl_u8_0_PatchNamedBackReferences_kInvalidIndex: i32 = 0;

pub const ParserImpl_u16_1_PatchNamedBackReferences_kInvalidIndex: i32 = 0;

pub static ParserImpl_u8_1_PatchNamedBackReferences_kInvalidIndex_: rt::Const<i32> =
    rt::Const::new(ParserImpl_u8_1_PatchNamedBackReferences_kInvalidIndex);

pub static ParserImpl_u16_0_PatchNamedBackReferences_kInvalidIndex_: rt::Const<i32> =
    rt::Const::new(ParserImpl_u16_0_PatchNamedBackReferences_kInvalidIndex);

pub static ParserImpl_u8_0_PatchNamedBackReferences_kInvalidIndex_: rt::Const<i32> =
    rt::Const::new(ParserImpl_u8_0_PatchNamedBackReferences_kInvalidIndex);

pub static ParserImpl_u16_1_PatchNamedBackReferences_kInvalidIndex_: rt::Const<i32> =
    rt::Const::new(ParserImpl_u16_1_PatchNamedBackReferences_kInvalidIndex);

impl ParserImpl_u8_0 {
    pub unsafe fn GetCapture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures_ { (*this).capture_count_ } else { (*this).captures_started_ };
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(index >= 1 && index <= known_captures, V8_Fatal, c"index >= 1 && index <= known_captures");
        if (*this).captures_.is_null() {
            (*this).captures_ = Zone::New_1267(Self::zone(this), &raw const known_captures, &mut Self::zone(this));
        }
        while ZoneList_Capture_ptr::length((*this).captures_) < known_captures {
            ZoneList_Capture_ptr::Add(
                (*this).captures_,
                Zone::New_Capture_i32(
                    Self::zone(this),
                    &mut ZoneList_Capture_ptr::length((*this).captures_).wrapping_add(1),
                ),
                Self::zone(this),
            );
        }
        *ZoneList_Capture_ptr::at((*this).captures_, index.wrapping_sub(1))
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn GetCapture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures_ { (*this).capture_count_ } else { (*this).captures_started_ };
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(index >= 1 && index <= known_captures, V8_Fatal, c"index >= 1 && index <= known_captures");
        if (*this).captures_.is_null() {
            (*this).captures_ = Zone::New_1267(Self::zone(this), &raw const known_captures, &mut Self::zone(this));
        }
        while ZoneList_Capture_ptr::length((*this).captures_) < known_captures {
            ZoneList_Capture_ptr::Add(
                (*this).captures_,
                Zone::New_Capture_i32(
                    Self::zone(this),
                    &mut ZoneList_Capture_ptr::length((*this).captures_).wrapping_add(1),
                ),
                Self::zone(this),
            );
        }
        *ZoneList_Capture_ptr::at((*this).captures_, index.wrapping_sub(1))
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn GetCapture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures_ { (*this).capture_count_ } else { (*this).captures_started_ };
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(index >= 1 && index <= known_captures, V8_Fatal, c"index >= 1 && index <= known_captures");
        if (*this).captures_.is_null() {
            (*this).captures_ = Zone::New_1267(Self::zone(this), &raw const known_captures, &mut Self::zone(this));
        }
        while ZoneList_Capture_ptr::length((*this).captures_) < known_captures {
            ZoneList_Capture_ptr::Add(
                (*this).captures_,
                Zone::New_Capture_i32(
                    Self::zone(this),
                    &mut ZoneList_Capture_ptr::length((*this).captures_).wrapping_add(1),
                ),
                Self::zone(this),
            );
        }
        *ZoneList_Capture_ptr::at((*this).captures_, index.wrapping_sub(1))
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn GetCapture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures_ { (*this).capture_count_ } else { (*this).captures_started_ };
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(index >= 1 && index <= known_captures, V8_Fatal, c"index >= 1 && index <= known_captures");
        if (*this).captures_.is_null() {
            (*this).captures_ = Zone::New_1267(Self::zone(this), &raw const known_captures, &mut Self::zone(this));
        }
        while ZoneList_Capture_ptr::length((*this).captures_) < known_captures {
            ZoneList_Capture_ptr::Add(
                (*this).captures_,
                Zone::New_Capture_i32(
                    Self::zone(this),
                    &mut ZoneList_Capture_ptr::length((*this).captures_).wrapping_add(1),
                ),
                Self::zone(this),
            );
        }
        *ZoneList_Capture_ptr::at((*this).captures_, index.wrapping_sub(1))
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn GetNamedCaptures(this: *mut Self) -> *mut ZoneVector_Capture_ptr {
        if (*this).named_captures_.is_null() {
            return std::ptr::null_mut::<ZoneVector_Capture_ptr>();
        }
        let flattened_named_captures =
            Zone::New_ZoneVector_Capture_ptr_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        let range_1: *mut ZoneMap_Capture_ptr_3e9d = (*this).named_captures_;
        let mut begin_1 = map_Capture_ptr_77e5::begin(range_1 as *mut map_Capture_ptr_77e5);
        let end_1 = map_Capture_ptr_77e5::end(range_1 as *mut map_Capture_ptr_77e5);
        while op_ne___map_iterator_f1e4_ref(begin_1, end_1) {
            let capture = *__map_iterator_f1e4::op_deref(&raw const begin_1);
            let range_2: *mut ZoneList_i32 = capture.second;
            for index in rt::values(ZoneList_i32::begin(range_2), ZoneList_i32::end(range_2)) {
                ZoneVector_Capture_ptr::push_back(flattened_named_captures, &mut Self::GetCapture(this, index));
            }
            __map_iterator_f1e4::op_inc(&raw mut begin_1);
        }
        flattened_named_captures
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn GetNamedCaptures(this: *mut Self) -> *mut ZoneVector_Capture_ptr {
        if (*this).named_captures_.is_null() {
            return std::ptr::null_mut::<ZoneVector_Capture_ptr>();
        }
        let flattened_named_captures =
            Zone::New_ZoneVector_Capture_ptr_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        let range_1: *mut ZoneMap_Capture_ptr_8bf2 = (*this).named_captures_;
        let mut begin_1 = map_Capture_ptr_8f80::begin(range_1 as *mut map_Capture_ptr_8f80);
        let end_1 = map_Capture_ptr_8f80::end(range_1 as *mut map_Capture_ptr_8f80);
        while op_ne___map_iterator_f1e4_ref(begin_1, end_1) {
            let capture = *__map_iterator_f1e4::op_deref(&raw const begin_1);
            let range_2: *mut ZoneList_i32 = capture.second;
            for index in rt::values(ZoneList_i32::begin(range_2), ZoneList_i32::end(range_2)) {
                ZoneVector_Capture_ptr::push_back(flattened_named_captures, &mut Self::GetCapture(this, index));
            }
            __map_iterator_f1e4::op_inc(&raw mut begin_1);
        }
        flattened_named_captures
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn HasNamedCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::ScanForCaptures(this, in_class_escape_state);
        (*this).has_named_captures_
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn HasNamedCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::ScanForCaptures(this, in_class_escape_state);
        (*this).has_named_captures_
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn HasNamedCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::ScanForCaptures(this, in_class_escape_state);
        (*this).has_named_captures_
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn HasNamedCaptures(this: *mut Self, in_class_escape_state: InClassEscapeState) -> bool {
        if (*this).has_named_captures_ || (*this).is_scanned_for_captures_ {
            return (*this).has_named_captures_;
        }
        Self::ScanForCaptures(this, in_class_escape_state);
        (*this).has_named_captures_
    }
}

impl ParserImpl_u8_0 {
    // QuantifierPrefix ::
    //   { DecimalDigits }
    //   { DecimalDigits , }
    //   { DecimalDigits , DecimalDigits }
    //
    // Returns true if parsing succeeds, and set the min_out and max_out
    // values. Values are truncated to Tree::kInfinity if they overflow.
    pub unsafe fn ParseIntervalQuantifier(this: *mut Self, min_out: *mut i32, max_out: *mut i32) -> bool {
        let start = Self::position(this);
        Self::Advance(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::Reset(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::Advance(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::Advance(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::Advance(this);
        } else if Self::current(this) == b',' as u32 {
            Self::Advance(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::Advance(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::Advance(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::Advance(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            }
        } else {
            Self::Reset(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseIntervalQuantifier(this: *mut Self, min_out: *mut i32, max_out: *mut i32) -> bool {
        let start = Self::position(this);
        Self::Advance(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::Reset(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::Advance(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::Advance(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::Advance(this);
        } else if Self::current(this) == b',' as u32 {
            Self::Advance(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::Advance(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::Advance(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::Advance(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            }
        } else {
            Self::Reset(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseIntervalQuantifier(this: *mut Self, min_out: *mut i32, max_out: *mut i32) -> bool {
        let start = Self::position(this);
        Self::Advance(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::Reset(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::Advance(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::Advance(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::Advance(this);
        } else if Self::current(this) == b',' as u32 {
            Self::Advance(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::Advance(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::Advance(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::Advance(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            }
        } else {
            Self::Reset(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseIntervalQuantifier(this: *mut Self, min_out: *mut i32, max_out: *mut i32) -> bool {
        let start = Self::position(this);
        Self::Advance(this);
        let mut min: i32 = 0;
        if !IsDecimalDigit(Self::current(this)) {
            Self::Reset(this, start);
            return false;
        }
        while IsDecimalDigit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::kInfinity.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::Advance(this);
                    if !IsDecimalDigit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::kInfinity;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::Advance(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::Advance(this);
        } else if Self::current(this) == b',' as u32 {
            Self::Advance(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::kInfinity;
                Self::Advance(this);
            } else {
                while IsDecimalDigit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::kInfinity.wrapping_sub(next) / 10 {
                        loop {
                            Self::Advance(this);
                            if !IsDecimalDigit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::kInfinity;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::Advance(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::Reset(this, start);
                    return false;
                }
                Self::Advance(this);
            }
        } else {
            Self::Reset(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseOctalLiteral(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value: u32 = Self::current(this).wrapping_sub(b'0' as u32);
        Self::Advance(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::Advance(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::Advance(this);
            }
        }
        value
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseOctalLiteral(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value: u32 = Self::current(this).wrapping_sub(b'0' as u32);
        Self::Advance(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::Advance(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::Advance(this);
            }
        }
        value
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseOctalLiteral(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value: u32 = Self::current(this).wrapping_sub(b'0' as u32);
        Self::Advance(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::Advance(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::Advance(this);
            }
        }
        value
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseOctalLiteral(this: *mut Self) -> u32 {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value: u32 = Self::current(this).wrapping_sub(b'0' as u32);
        Self::Advance(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::Advance(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::Advance(this);
            }
        }
        value
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseHexEscape(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::Reset(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance(this);
        }
        *value = val;
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseHexEscape(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::Reset(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance(this);
        }
        *value = val;
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseHexEscape(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::Reset(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance(this);
        }
        *value = val;
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseHexEscape(this: *mut Self, length: i32, value: *mut u32) -> bool {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = HexValue(c);
            if d < 0 {
                Self::Reset(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance(this);
        }
        *value = val;
        true
    }
}

impl ParserImpl_u8_0 {
    // This parses RegExpUnicodeEscapeSequence as described in ECMA262.
    pub unsafe fn ParseUnicodeEscape(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::Advance(this);
            if Self::ParseUnlimitedLengthHexNumber(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::Advance(this);
                    return true;
                }
            }
            Self::Reset(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::ParseHexEscape(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::Next(this) == b'u' as u32 {
                Self::Advance_i32(this, 2);
                let mut trail: u32 = 0;
                if Self::ParseHexEscape(this, 4, &raw mut trail) && Utf16::IsTrailSurrogate(trail as i32) {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::Reset(this, start);
        }
        result
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseUnicodeEscape(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::Advance(this);
            if Self::ParseUnlimitedLengthHexNumber(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::Advance(this);
                    return true;
                }
            }
            Self::Reset(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::ParseHexEscape(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::Next(this) == b'u' as u32 {
                Self::Advance_i32(this, 2);
                let mut trail: u32 = 0;
                if Self::ParseHexEscape(this, 4, &raw mut trail) && Utf16::IsTrailSurrogate(trail as i32) {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::Reset(this, start);
        }
        result
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseUnicodeEscape(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::Advance(this);
            if Self::ParseUnlimitedLengthHexNumber(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::Advance(this);
                    return true;
                }
            }
            Self::Reset(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::ParseHexEscape(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::Next(this) == b'u' as u32 {
                Self::Advance_i32(this, 2);
                let mut trail: u32 = 0;
                if Self::ParseHexEscape(this, 4, &raw mut trail) && Utf16::IsTrailSurrogate(trail as i32) {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::Reset(this, start);
        }
        result
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseUnicodeEscape(this: *mut Self, value: *mut u32) -> bool {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::IsUnicodeMode(this) {
            let start = Self::position(this);
            Self::Advance(this);
            if Self::ParseUnlimitedLengthHexNumber(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::Advance(this);
                    return true;
                }
            }
            Self::Reset(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::ParseHexEscape(this, 4, value);
        if result && Self::IsUnicodeMode(this) && Utf16::IsLeadSurrogate(*value as i32) && Self::current(this) == 92 {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::Next(this) == b'u' as u32 {
                Self::Advance_i32(this, 2);
                let mut trail: u32 = 0;
                if Self::ParseHexEscape(this, 4, &raw mut trail) && Utf16::IsTrailSurrogate(trail as i32) {
                    *value = Utf16::CombineSurrogatePair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::Reset(this, start);
        }
        result
    }
}

pub unsafe fn IsExactPropertyAlias(property_name: *const i8, property: UProperty) -> bool {
    let short_name = u_getPropertyName_78(property, U_SHORT_PROPERTY_NAME);
    if !short_name.is_null() && strcmp(property_name, short_name) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name =
            u_getPropertyName_78(property, (U_LONG_PROPERTY_NAME as i32).wrapping_add(i) as UPropertyNameChoice);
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
            (U_LONG_PROPERTY_NAME as i32).wrapping_add(i) as UPropertyNameChoice,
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
    flags: Flags,
    mut zone: *mut Zone,
) {
    rt::large!(string_storage, SmallZoneVector_Tree_ptr_8);
    SmallZoneVector_Tree_ptr_8::ctor(string_storage, zone);
    rt::large!(string_builder, TextBuilder_0);
    TextBuilder_0::ctor(string_builder, zone, string_storage, flags);
    let needs_case_folding = IsIgnoreCase(flags);
    let mut iter = rt::room!(UnicodeSetIterator);
    icu_78_ctor_UnicodeSet_ref_5b1ac(&raw mut iter, set);
    let _iter = rt::guard(&raw mut iter);
    UnicodeSetIterator::skipToStrings(&raw mut iter);
    while next(&raw mut iter) != 0 {
        let s: *const UnicodeString = getString(&raw mut iter);
        let p = UnicodeString::getBuffer(s);
        let mut length = UnicodeString::length(s);
        let string = Zone::New_ZoneList_u32_961a(zone, &raw mut length, &raw mut zone);
        let mut i: i32 = 0;
        while i < length {
            let mut c: i32 = *p.offset(i as isize) as i32;
            i = i.wrapping_add(1);
            if (c as u32 & 0xfffffc00) == 0xd800 {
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
            ZoneList_u32::Add(string, c as u32, zone);
        }
        map_Vector_const_u32_40d0::emplace_Vector_u32_Tree_ptr(
            strings as *mut map_Vector_const_u32_40d0,
            &mut ZoneList_u32::ToVector(string),
            &mut TextBuilder_0::ToRegExp(string_builder),
        );
        SmallVector_Tree_ptr_8_76db::clear(string_storage as *mut SmallVector_Tree_ptr_8_76db);
    }
}

// Appends the ranges of |set| to |result_ranges|. In /vi mode, the set is
// closed over simple case folding first; this must precede the complement.
pub unsafe fn AddUnicodeSetRanges(
    set: *mut UnicodeSet,
    negate: bool,
    flags: Flags,
    result_ranges: *mut ZoneList_CharacterRange,
    zone: *mut Zone,
) {
    let needs_case_folding: bool = IsUnicodeSets(flags) && IsIgnoreCase(flags);
    if needs_case_folding {
        closeOver(set, USET_SIMPLE_CASE_INSENSITIVE as i32);
    }
    removeAllStrings(set);
    if negate {
        complement(set);
    }
    let mut i: i32 = 0;
    while i < getRangeCount(set) {
        ZoneList_CharacterRange::Add(
            result_ranges,
            &CharacterRange::Range(getRangeStart(set, i) as u32, getRangeEnd(set, i) as u32),
            zone,
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn LookupPropertyValueName_0(
    property: UProperty,
    property_value_name: *const i8,
    negate: bool,
    result_ranges: *mut ZoneList_CharacterRange,
    result_strings: *mut CharacterClassStrings,
    flags: Flags,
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
    let mut ec: UErrorCode = U_ZERO_ERROR;
    rt::large!(set, UnicodeSet);
    icu_78_ctor_cbc22(set);
    let _set = rt::guard(set);
    applyIntPropertyValue(set, property, property_value, &raw mut ec);
    if U_FAILURE(ec) != 0 || isEmpty(set) != 0 {
        return ClassSetResult_0::Failure();
    }
    let contains_strings: bool = hasStrings(set) != 0;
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
    result_ranges: *mut ZoneList_CharacterRange,
    result_strings: *mut CharacterClassStrings,
    flags: Flags,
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
    let mut ec: UErrorCode = U_ZERO_ERROR;
    rt::large!(set, UnicodeSet);
    icu_78_ctor_cbc22(set);
    let _set = rt::guard(set);
    applyIntPropertyValue(set, property, property_value, &raw mut ec);
    if U_FAILURE(ec) != 0 || isEmpty(set) != 0 {
        return ClassSetResult_1::Failure();
    }
    let contains_strings: bool = hasStrings(set) != 0;
    ClassSetResult_1::new(contains_strings)
}

#[inline]
pub unsafe fn NameEquals_4(name: *const i8, literal: *const [i8; 4]) -> bool {
    strncmp(name, literal as *const i8, 4 + 1) == 0
}

#[inline]
pub unsafe fn NameEquals_6(name: *const i8, literal: *const [i8; 6]) -> bool {
    strncmp(name, literal as *const i8, 6 + 1) == 0
}

#[inline]
pub unsafe fn NameEquals_9(name: *const i8, literal: *const [i8; 9]) -> bool {
    strncmp(name, literal as *const i8, 9 + 1) == 0
}

pub unsafe fn LookupSpecialPropertyValueName_0(
    name: *const i8,
    result: *mut ZoneList_CharacterRange,
    negate: bool,
    flags: Flags,
    zone: *mut Zone,
) -> bool {
    if NameEquals_4(name, c"Any".as_ptr() as *const [i8; 4]) {
        if !negate {
            ZoneList_CharacterRange::Add(result, &CharacterRange::Everything(), zone);
        }
    } else if NameEquals_6(name, c"ASCII".as_ptr() as *const [i8; 6]) {
        {
            rt::large!(set, UnicodeSet);
            ctor_i32_i32(set, 0, 0x7F);
            let _set = rt::guard(set);
            AddUnicodeSetRanges(set, negate, flags, result, zone);
        }
    } else if NameEquals_9(name, c"Assigned".as_ptr() as *const [i8; 9]) {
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
    result: *mut ZoneList_CharacterRange,
    negate: bool,
    flags: Flags,
    zone: *mut Zone,
) -> bool {
    if NameEquals_4(name, c"Any".as_ptr() as *const [i8; 4]) {
        if negate {}
    } else if !NameEquals_6(name, c"ASCII".as_ptr() as *const [i8; 6]) {
        if NameEquals_9(name, c"Assigned".as_ptr() as *const [i8; 9]) {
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

// Explicitly allowlist supported binary properties. The spec forbids supporting
// properties outside of this set to ensure interoperability.
pub unsafe fn IsSupportedBinaryProperty(property: UProperty, unicode_sets: bool) -> bool {
    match property {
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

impl ParserImpl_u8_0 {
    pub unsafe fn ParsePropertyClassName(
        this: *mut Self,
        name_1: *mut ZoneVector_i8,
        name_2: *mut ZoneVector_i8,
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
            Self::Advance(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector_i8::push_back(name_1, &mut (Self::current(this) as i8));
                Self::Advance(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::Advance(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector_i8::push_back(name_2, &mut (Self::current(this) as i8));
                    Self::Advance(this);
                }
                ZoneVector_i8::push_back(name_2, &mut 0);
            }
        } else {
            return false;
        }
        Self::Advance(this);
        ZoneVector_i8::push_back(name_1, &mut 0);
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParsePropertyClassName(
        this: *mut Self,
        name_1: *mut ZoneVector_i8,
        name_2: *mut ZoneVector_i8,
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
            Self::Advance(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector_i8::push_back(name_1, &mut (Self::current(this) as i8));
                Self::Advance(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::Advance(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector_i8::push_back(name_2, &mut (Self::current(this) as i8));
                    Self::Advance(this);
                }
                ZoneVector_i8::push_back(name_2, &mut 0);
            }
        } else {
            return false;
        }
        Self::Advance(this);
        ZoneVector_i8::push_back(name_1, &mut 0);
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParsePropertyClassName(
        this: *mut Self,
        name_1: *mut ZoneVector_i8,
        name_2: *mut ZoneVector_i8,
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
            Self::Advance(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector_i8::push_back(name_1, &mut (Self::current(this) as i8));
                Self::Advance(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::Advance(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector_i8::push_back(name_2, &mut (Self::current(this) as i8));
                    Self::Advance(this);
                }
                ZoneVector_i8::push_back(name_2, &mut 0);
            }
        } else {
            return false;
        }
        Self::Advance(this);
        ZoneVector_i8::push_back(name_1, &mut 0);
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParsePropertyClassName(
        this: *mut Self,
        name_1: *mut ZoneVector_i8,
        name_2: *mut ZoneVector_i8,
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
            Self::Advance(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector_i8::push_back(name_1, &mut (Self::current(this) as i8));
                Self::Advance(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::Advance(this);
                while Self::current(this) != b'}' as u32 {
                    if !IsUnicodePropertyValueCharacter(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector_i8::push_back(name_2, &mut (Self::current(this) as i8));
                    Self::Advance(this);
                }
                ZoneVector_i8::push_back(name_2, &mut 0);
            }
        } else {
            return false;
        }
        Self::Advance(this);
        ZoneVector_i8::push_back(name_1, &mut 0);
        true
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn AddPropertyClassRange(
        this: *mut Self,
        add_to_ranges: *mut ZoneList_CharacterRange,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector_i8,
        name_2: *const ZoneVector_i8,
    ) -> ClassSetResult_0 {
        if ZoneVector_i8::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector_i8::data(name_1);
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
                    if negate { c"N".as_ptr() as *const [i8; 2] } else { c"Y".as_ptr() as *const [i8; 2] } as *const i8,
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
            let property_name = ZoneVector_i8::data(name_1);
            let value_name = ZoneVector_i8::data(name_2);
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
}

impl ParserImpl_u8_1 {
    pub unsafe fn AddPropertyClassRange(
        this: *mut Self,
        add_to_ranges: *mut ZoneList_CharacterRange,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector_i8,
        name_2: *const ZoneVector_i8,
    ) -> ClassSetResult_1 {
        if ZoneVector_i8::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector_i8::data(name_1);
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
                    if negate { c"N".as_ptr() as *const [i8; 2] } else { c"Y".as_ptr() as *const [i8; 2] } as *const i8,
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
            let property_name = ZoneVector_i8::data(name_1);
            let value_name = ZoneVector_i8::data(name_2);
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
}

impl ParserImpl_u16_0 {
    pub unsafe fn AddPropertyClassRange(
        this: *mut Self,
        add_to_ranges: *mut ZoneList_CharacterRange,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector_i8,
        name_2: *const ZoneVector_i8,
    ) -> ClassSetResult_0 {
        if ZoneVector_i8::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector_i8::data(name_1);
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
                    if negate { c"N".as_ptr() as *const [i8; 2] } else { c"Y".as_ptr() as *const [i8; 2] } as *const i8,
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
            let property_name = ZoneVector_i8::data(name_1);
            let value_name = ZoneVector_i8::data(name_2);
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
}

impl ParserImpl_u16_1 {
    pub unsafe fn AddPropertyClassRange(
        this: *mut Self,
        add_to_ranges: *mut ZoneList_CharacterRange,
        add_to_strings: *mut CharacterClassStrings,
        negate: bool,
        name_1: *const ZoneVector_i8,
        name_2: *const ZoneVector_i8,
    ) -> ClassSetResult_1 {
        if ZoneVector_i8::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector_i8::data(name_1);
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
                    if negate { c"N".as_ptr() as *const [i8; 2] } else { c"Y".as_ptr() as *const [i8; 2] } as *const i8,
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
            let property_name = ZoneVector_i8::data(name_1);
            let value_name = ZoneVector_i8::data(name_2);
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
}

impl ParserImpl_u8_0 {
    pub unsafe fn ParseUnlimitedLengthHexNumber(this: *mut Self, max_value: i32, value: *mut u32) -> bool {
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
            Self::Advance(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseUnlimitedLengthHexNumber(this: *mut Self, max_value: i32, value: *mut u32) -> bool {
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
            Self::Advance(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseUnlimitedLengthHexNumber(this: *mut Self, max_value: i32, value: *mut u32) -> bool {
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
            Self::Advance(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseUnlimitedLengthHexNumber(this: *mut Self, max_value: i32, value: *mut u32) -> bool {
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
            Self::Advance(this);
            d = HexValue(Self::current(this));
        }
        *value = x;
        true
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-CharacterEscape
    pub unsafe fn ParseCharacterEscape(this: *mut Self, in_class_escape_state: InClassEscapeState) -> u32 {
        Self::Advance(this);
        let c = Self::current(this);
        match c {
            102 /* 'f' */ => {
                Self::Advance(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::Advance(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::Advance(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::Advance(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::Advance(this);
                return 11;
            }
            99 /* 'c' */ => {
                let controlLetter = Self::Next(this);
                let letter: u32 = controlLetter & !(b'A' as i32 ^ b'a' as i32) as u32;
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::Advance_i32(this, 2);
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
                        Self::Advance_i32(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::Next(this) < b'0' as u32 || Self::Next(this) > b'9' as u32 {
                        Self::Advance(this);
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
                return Self::ParseOctalLiteral(this);
            }
            120 /* 'x' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseHexEscape(this, 2, &raw mut value) {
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
            117 /* 'u' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseUnicodeEscape(this, &raw mut value) {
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
                Self::Advance(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::Advance(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::Advance(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::HasNamedCaptures(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseCharacterEscape(this: *mut Self, in_class_escape_state: InClassEscapeState) -> u32 {
        Self::Advance(this);
        let c = Self::current(this);
        match c {
            102 /* 'f' */ => {
                Self::Advance(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::Advance(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::Advance(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::Advance(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::Advance(this);
                return 11;
            }
            99 /* 'c' */ => {
                let controlLetter = Self::Next(this);
                let letter: u32 = controlLetter & !(b'A' as i32 ^ b'a' as i32) as u32;
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::Advance_i32(this, 2);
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
                        Self::Advance_i32(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::Next(this) < b'0' as u32 || Self::Next(this) > b'9' as u32 {
                        Self::Advance(this);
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
                return Self::ParseOctalLiteral(this);
            }
            120 /* 'x' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseHexEscape(this, 2, &raw mut value) {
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
            117 /* 'u' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseUnicodeEscape(this, &raw mut value) {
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
                Self::Advance(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::Advance(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::Advance(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::HasNamedCaptures(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseCharacterEscape(this: *mut Self, in_class_escape_state: InClassEscapeState) -> u32 {
        Self::Advance(this);
        let c = Self::current(this);
        match c {
            102 /* 'f' */ => {
                Self::Advance(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::Advance(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::Advance(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::Advance(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::Advance(this);
                return 11;
            }
            99 /* 'c' */ => {
                let controlLetter = Self::Next(this);
                let letter: u32 = controlLetter & !(b'A' as i32 ^ b'a' as i32) as u32;
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::Advance_i32(this, 2);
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
                        Self::Advance_i32(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::Next(this) < b'0' as u32 || Self::Next(this) > b'9' as u32 {
                        Self::Advance(this);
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
                return Self::ParseOctalLiteral(this);
            }
            120 /* 'x' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseHexEscape(this, 2, &raw mut value) {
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
            117 /* 'u' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseUnicodeEscape(this, &raw mut value) {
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
                Self::Advance(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::Advance(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::Advance(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::HasNamedCaptures(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseCharacterEscape(this: *mut Self, in_class_escape_state: InClassEscapeState) -> u32 {
        Self::Advance(this);
        let c = Self::current(this);
        match c {
            102 /* 'f' */ => {
                Self::Advance(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::Advance(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::Advance(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::Advance(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::Advance(this);
                return 11;
            }
            99 /* 'c' */ => {
                let controlLetter = Self::Next(this);
                let letter: u32 = controlLetter & !(b'A' as i32 ^ b'a' as i32) as u32;
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::Advance_i32(this, 2);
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
                        Self::Advance_i32(this, 2);
                        return controlLetter & 0x1F;
                    }
                }
                // We match JSC in reading the backslash as a literal
                // character instead of as starting an escape.
                return 92;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                if c == 48 /* '0' */ {
                    // \0 is interpreted as NUL if not followed by another digit.
                    if Self::Next(this) < b'0' as u32 || Self::Next(this) > b'9' as u32 {
                        Self::Advance(this);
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
                return Self::ParseOctalLiteral(this);
            }
            120 /* 'x' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseHexEscape(this, 2, &raw mut value) {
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
            117 /* 'u' */ => {
                Self::Advance(this);
                let mut value: u32 = 0;
                if Self::ParseUnicodeEscape(this, &raw mut value) {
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
                Self::Advance(this);
                return c;
            }
        }
        if Self::IsUnicodeMode(this) {
            if !Self::IsSyntaxCharacterOrSlash(c) {
                Self::ReportError(this, error::kInvalidEscape);
                return 0;
            }
            Self::Advance(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        Self::Advance(this);
        // Note: It's important to Advance before the HasNamedCaptures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::HasNamedCaptures(this, in_class_escape_state) {
            Self::ReportError(this, error::kInvalidEscape);
            return 0;
        }
        c
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassRanges
    pub unsafe fn ParseClassRanges(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::ParseClassEscape(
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
                Self::Advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    if !is_class_1 {
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
                    }
                    ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'-' as u32), Self::zone(this));
                    break;
                }
                Self::ParseClassEscape(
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
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
                    }
                    ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'-' as u32), Self::zone(this));
                    if !is_class_2 {
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_2), Self::zone(this));
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
                ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(char_1, char_2), Self::zone(this));
            } else if !is_class_1 {
                ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
            }
        }
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassRanges(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::ParseClassEscape(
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
                Self::Advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    break;
                }
                Self::ParseClassEscape(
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
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassRanges(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::ParseClassEscape(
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
                Self::Advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    if !is_class_1 {
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
                    }
                    ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'-' as u32), Self::zone(this));
                    break;
                }
                Self::ParseClassEscape(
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
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
                    }
                    ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(b'-' as u32), Self::zone(this));
                    if !is_class_2 {
                        ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_2), Self::zone(this));
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::ReportError(this, error::kOutOfOrderCharacterClass);
                }
                ZoneList_CharacterRange::Add(ranges, &CharacterRange::Range(char_1, char_2), Self::zone(this));
            } else if !is_class_1 {
                ZoneList_CharacterRange::Add(ranges, &CharacterRange::Singleton(char_1), Self::zone(this));
            }
        }
        std::ptr::null_mut::<Tree>()
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassRanges(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::ParseClassEscape(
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
                Self::Advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    break;
                }
                Self::ParseClassEscape(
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
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassEscape
    pub unsafe fn ParseClassEscape(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::Advance(this);
            return;
        }
        let next = Self::Next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::Advance_i32(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::Advance_i32(this, 2);
                    return;
                }
            }
            Self::kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::TryParseCharacterClassEscape(
            this,
            next,
            ParserImpl_u8_0_ParseClassEscape_kInClassEscape,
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
        *char_out = Self::ParseCharacterEscape(this, ParserImpl_u8_0_ParseClassEscape_kInClassEscape);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassEscape(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::Advance(this);
            return;
        }
        let next = Self::Next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::Advance_i32(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::Advance_i32(this, 2);
                    return;
                }
            }
            Self::kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::TryParseCharacterClassEscape(
            this,
            next,
            ParserImpl_u8_1_ParseClassEscape_kInClassEscape,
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
        *char_out = Self::ParseCharacterEscape(this, ParserImpl_u8_1_ParseClassEscape_kInClassEscape);
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassEscape(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::Advance(this);
            return;
        }
        let next = Self::Next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::Advance_i32(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::Advance_i32(this, 2);
                    return;
                }
            }
            Self::kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::TryParseCharacterClassEscape(
            this,
            next,
            ParserImpl_u16_0_ParseClassEscape_kInClassEscape,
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
        *char_out = Self::ParseCharacterEscape(this, ParserImpl_u16_0_ParseClassEscape_kInClassEscape);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassEscape(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::Advance(this);
            return;
        }
        let next = Self::Next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::Advance_i32(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::IsUnicodeMode(this) {
                    *char_out = next;
                    Self::Advance_i32(this, 2);
                    return;
                }
            }
            Self::kEndMarker => {
                Self::ReportError(this, error::kEscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::TryParseCharacterClassEscape(
            this,
            next,
            ParserImpl_u16_1_ParseClassEscape_kInClassEscape,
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
        *char_out = Self::ParseCharacterEscape(this, ParserImpl_u16_1_ParseClassEscape_kInClassEscape);
    }
}

pub const ParserImpl_u8_1_ParseClassEscape_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u8_0_ParseClassEscape_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u16_0_ParseClassEscape_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u16_1_ParseClassEscape_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-CharacterClassEscape
    pub unsafe fn TryParseCharacterClassEscape(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_0 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::AddClassEscape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                Self::Advance_i32(this, 2);
                ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_0::Failure();
                }
                let negate: bool = next == b'P' as u32;
                Self::Advance_i32(this, 2);
                let mut name_1 = ZoneVector_i8::new(zone);
                let mut name_2 = ZoneVector_i8::new(zone);
                if !Self::ParsePropertyClassName(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                let result = Self::AddPropertyClassRange(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                result
            }
            _ => ClassSetResult_0::Failure(),
        }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn TryParseCharacterClassEscape(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_1 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                Self::Advance_i32(this, 2);
                ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_1::Failure();
                }
                let negate: bool = next == b'P' as u32;
                Self::Advance_i32(this, 2);
                let mut name_1 = ZoneVector_i8::new(zone);
                let mut name_2 = ZoneVector_i8::new(zone);
                if !Self::ParsePropertyClassName(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                let result = Self::AddPropertyClassRange(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                result
            }
            _ => ClassSetResult_1::Failure(),
        }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn TryParseCharacterClassEscape(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_0 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::AddClassEscape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                Self::Advance_i32(this, 2);
                ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_0::Failure();
                }
                let negate: bool = next == b'P' as u32;
                Self::Advance_i32(this, 2);
                let mut name_1 = ZoneVector_i8::new(zone);
                let mut name_2 = ZoneVector_i8::new(zone);
                if !Self::ParsePropertyClassName(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                let result = Self::AddPropertyClassRange(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_0::Failure();
                }
                result
            }
            _ => ClassSetResult_0::Failure(),
        }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn TryParseCharacterClassEscape(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResult_1 {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                Self::Advance_i32(this, 2);
                ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::IsUnicodeMode(this) {
                    return ClassSetResult_1::Failure();
                }
                let negate: bool = next == b'P' as u32;
                Self::Advance_i32(this, 2);
                let mut name_1 = ZoneVector_i8::new(zone);
                let mut name_2 = ZoneVector_i8::new(zone);
                if !Self::ParsePropertyClassName(this, &raw mut name_1, &raw mut name_2) {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                let result = Self::AddPropertyClassRange(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::ReportError(this, if in_class_escape_state == in_class_escape_state::kInClass { error::kInvalidClassPropertyName } else { error::kInvalidPropertyName });
                    return ClassSetResult_1::Failure();
                }
                result
            }
            _ => ClassSetResult_1::Failure(),
        }
    }
}

impl ParserImpl_u8_0 {
    // Add |string| to |ranges| if length of |string| == 1, otherwise add |string|
    // to |strings|. Returns true if a string (length != 1) was added.
    pub unsafe fn AddClassString(
        this: *mut Self,
        normalized_string: *mut ZoneList_u32,
        mut regexp_string: *mut Tree,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string: bool = ZoneList_u32::length(normalized_string) != 1;
        if !is_string {
            Self::AddMaybeSimpleCaseFoldedRange(
                this,
                ranges,
                CharacterRange::Singleton(*ZoneList_u32::at(normalized_string, 0)),
            );
        } else {
            map_Vector_const_u32_40d0::emplace_Vector_u32_Tree_ptr_ref(
                strings as *mut map_Vector_const_u32_40d0,
                &mut ZoneList_u32::ToVector(normalized_string),
                &raw mut regexp_string,
            );
        }
        is_string
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn AddClassString(
        this: *mut Self,
        normalized_string: *mut ZoneList_u32,
        regexp_string: *mut Tree,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string: bool = ZoneList_u32::length(normalized_string) != 1;
        is_string
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn AddClassString(
        this: *mut Self,
        normalized_string: *mut ZoneList_u32,
        mut regexp_string: *mut Tree,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string: bool = ZoneList_u32::length(normalized_string) != 1;
        if !is_string {
            Self::AddMaybeSimpleCaseFoldedRange(
                this,
                ranges,
                CharacterRange::Singleton(*ZoneList_u32::at(normalized_string, 0)),
            );
        } else {
            map_Vector_const_u32_40d0::emplace_Vector_u32_Tree_ptr_ref(
                strings as *mut map_Vector_const_u32_40d0,
                &mut ZoneList_u32::ToVector(normalized_string),
                &raw mut regexp_string,
            );
        }
        is_string
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn AddClassString(
        this: *mut Self,
        normalized_string: *mut ZoneList_u32,
        regexp_string: *mut Tree,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> bool {
        let is_string: bool = ZoneList_u32::length(normalized_string) != 1;
        is_string
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassStringDisjunction
    pub unsafe fn ParseClassStringDisjunction(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_0 {
        Self::Advance_i32(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::Advance(this);
        let mut string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
        rt::large!(string_storage, SmallZoneVector_Tree_ptr_8);
        SmallZoneVector_Tree_ptr_8::ctor(string_storage, Self::zone(this));
        rt::large!(string_builder, TextBuilder_0);
        TextBuilder_0::ctor(string_builder, Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings: bool = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |=
                    Self::AddClassString(this, string, TextBuilder_0::ToRegExp(string_builder), ranges, strings);
                string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
                SmallVector_Tree_ptr_8_76db::clear(string_storage as *mut SmallVector_Tree_ptr_8_76db);
                Self::Advance(this);
            } else {
                let mut c = Self::ParseClassSetCharacter(this);
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList_u32::Add(string, c, Self::zone(this));
                TextBuilder_0::AddUnicodeCharacter(string_builder, c);
            }
        }
        contains_strings |=
            Self::AddClassString(this, string, TextBuilder_0::ToRegExp(string_builder), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::Advance(this);
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), contains_strings)
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassStringDisjunction(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_1 {
        Self::Advance_i32(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::Advance(this);
        let mut string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
        rt::large!(string_storage, SmallZoneVector_Tree_ptr_8);
        SmallZoneVector_Tree_ptr_8::ctor(string_storage, Self::zone(this));
        let mut string_builder = TextBuilder_1::new(Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings: bool = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::AddClassString(
                    this,
                    string,
                    TextBuilder_1::ToRegExp(&raw mut string_builder),
                    ranges,
                    strings,
                );
                string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
                SmallVector_Tree_ptr_8_76db::clear(string_storage as *mut SmallVector_Tree_ptr_8_76db);
                Self::Advance(this);
            } else {
                let mut c = Self::ParseClassSetCharacter(this);
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList_u32::Add(string, c, Self::zone(this));
            }
        }
        contains_strings |=
            Self::AddClassString(this, string, TextBuilder_1::ToRegExp(&raw mut string_builder), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::Advance(this);
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), contains_strings)
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassStringDisjunction(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_0 {
        Self::Advance_i32(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::Advance(this);
        let mut string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
        rt::large!(string_storage, SmallZoneVector_Tree_ptr_8);
        SmallZoneVector_Tree_ptr_8::ctor(string_storage, Self::zone(this));
        rt::large!(string_builder, TextBuilder_0);
        TextBuilder_0::ctor(string_builder, Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings: bool = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |=
                    Self::AddClassString(this, string, TextBuilder_0::ToRegExp(string_builder), ranges, strings);
                string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
                SmallVector_Tree_ptr_8_76db::clear(string_storage as *mut SmallVector_Tree_ptr_8_76db);
                Self::Advance(this);
            } else {
                let mut c = Self::ParseClassSetCharacter(this);
                if (*this).failed_ {
                    return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList_u32::Add(string, c, Self::zone(this));
                TextBuilder_0::AddUnicodeCharacter(string_builder, c);
            }
        }
        contains_strings |=
            Self::AddClassString(this, string, TextBuilder_0::ToRegExp(string_builder), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::Advance(this);
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), contains_strings)
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassStringDisjunction(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
    ) -> ClassSetResult_1 {
        Self::Advance_i32(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidEscape), false);
        }
        Self::Advance(this);
        let mut string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
        rt::large!(string_storage, SmallZoneVector_Tree_ptr_8);
        SmallZoneVector_Tree_ptr_8::ctor(string_storage, Self::zone(this));
        let mut string_builder = TextBuilder_1::new(Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings: bool = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::AddClassString(
                    this,
                    string,
                    TextBuilder_1::ToRegExp(&raw mut string_builder),
                    ranges,
                    strings,
                );
                string = Zone::New_ZoneList_u32_i32_Zone_ptr(Self::zone(this), &mut 4, &mut Self::zone(this));
                SmallVector_Tree_ptr_8_76db::clear(string_storage as *mut SmallVector_Tree_ptr_8_76db);
                Self::Advance(this);
            } else {
                let mut c = Self::ParseClassSetCharacter(this);
                if (*this).failed_ {
                    return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_foldCase_78(c as i32, 0) as u32;
                }
                ZoneList_u32::Add(string, c, Self::zone(this));
            }
        }
        contains_strings |=
            Self::AddClassString(this, string, TextBuilder_1::ToRegExp(&raw mut string_builder), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, ParseClassSetCharacter will
        // report an error.
        Self::Advance(this);
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), contains_strings)
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassSetOperand
    // Tree returned based on type_out:
    //  * kNestedClass: ClassSetExpression
    //  * For all other types: ClassSetOperand
    pub unsafe fn ParseClassSetOperand(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 1, &mut Self::zone(this));
        let mut strings: *mut CharacterClassStrings =
            Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        let mut character: u32 = 0;
        let mut operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
        // There are no restrictions for kCharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if *type_out == class_set_operand_type::kClassSetCharacter {
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
            }
            operand.tree =
                Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
        }
        operand
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassSetOperand(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
        let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
        let mut character: u32 = 0;
        let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassSetOperand(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 1, &mut Self::zone(this));
        let mut strings: *mut CharacterClassStrings =
            Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
        let mut character: u32 = 0;
        let mut operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
        // There are no restrictions for kCharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if *type_out == class_set_operand_type::kClassSetCharacter {
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
            }
            operand.tree =
                Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
        }
        operand
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassSetOperand(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
        let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
        let mut character: u32 = 0;
        let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassSetOperand
    // Based on |type_out| either a tree is returned or
    // |ranges|/|strings|/|character| modified. If a tree is returned,
    // ranges/strings are not modified. If |type_out| is kNestedClass, a tree of
    // type ClassSetExpression is returned. If | type_out| is
    // kClassSetCharacter, |character| is set and nullptr returned. For all other
    // types, |ranges|/|strings|/|character| is modified and nullptr is returned.
    pub unsafe fn ParseClassSetOperand_ZoneList_CharacterRange_ptr(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_0 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::ParseClassStringDisjunction(this, ranges, strings);
            }
            let escape_result = Self::TryParseCharacterClassEscape(
                this,
                next,
                ParserImpl_u8_0_ParseClassSetOperand_kInClassEscape,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents(this),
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
            return Self::ParseCharacterClass(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::ParseClassSetCharacter(this);
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassSetOperand_ZoneList_CharacterRange_ptr(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_1 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::ParseClassStringDisjunction(this, ranges, strings);
            }
            let escape_result = Self::TryParseCharacterClassEscape(
                this,
                next,
                ParserImpl_u8_1_ParseClassSetOperand_kInClassEscape,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents(this),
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
            return Self::ParseCharacterClass(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::ParseClassSetCharacter(this);
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassSetOperand_ZoneList_CharacterRange_ptr(
        this: *mut Self,
        builder: *const Builder_0,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_0 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::ParseClassStringDisjunction(this, ranges, strings);
            }
            let escape_result = Self::TryParseCharacterClassEscape(
                this,
                next,
                ParserImpl_u16_0_ParseClassSetOperand_kInClassEscape,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents(this),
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
            return Self::ParseCharacterClass(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::ParseClassSetCharacter(this);
        if (*this).failed_ {
            return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false)
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassSetOperand_ZoneList_CharacterRange_ptr(
        this: *mut Self,
        builder: *const Builder_1,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
        strings: *mut CharacterClassStrings,
        character: *mut u32,
    ) -> ClassSetResult_1 {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            if next == b'q' as u32 {
                *type_out = class_set_operand_type::kClassStringDisjunction;
                return Self::ParseClassStringDisjunction(this, ranges, strings);
            }
            let escape_result = Self::TryParseCharacterClassEscape(
                this,
                next,
                ParserImpl_u16_1_ParseClassSetOperand_kInClassEscape,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents(this),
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
            return Self::ParseCharacterClass(this, builder);
        }
        *type_out = class_set_operand_type::kClassSetCharacter;
        c = Self::ParseClassSetCharacter(this);
        if (*this).failed_ {
            return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false)
    }
}

pub const ParserImpl_u16_1_ParseClassSetOperand_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u16_0_ParseClassSetOperand_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u8_0_ParseClassSetOperand_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u8_1_ParseClassSetOperand_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

impl ParserImpl_u8_0 {
    pub unsafe fn ParseClassSetCharacter(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            match next {
                98 /* 'b' */ => {
                    Self::Advance_i32(this, 2);
                    return 8;
                }
                Self::kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::ParseCharacterEscape(this, ParserImpl_u8_0_ParseClassSetCharacter_kInClassEscape);
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::IsClassSetReservedDoublePunctuator(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::Advance(this);
        c
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassSetCharacter(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            match next {
                98 /* 'b' */ => {
                    Self::Advance_i32(this, 2);
                    return 8;
                }
                Self::kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::ParseCharacterEscape(this, ParserImpl_u8_1_ParseClassSetCharacter_kInClassEscape);
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::IsClassSetReservedDoublePunctuator(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::Advance(this);
        c
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassSetCharacter(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            match next {
                98 /* 'b' */ => {
                    Self::Advance_i32(this, 2);
                    return 8;
                }
                Self::kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::ParseCharacterEscape(this, ParserImpl_u16_0_ParseClassSetCharacter_kInClassEscape);
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::IsClassSetReservedDoublePunctuator(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::Advance(this);
        c
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassSetCharacter(this: *mut Self) -> u32 {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::Next(this);
            match next {
                98 /* 'b' */ => {
                    Self::Advance_i32(this, 2);
                    return 8;
                }
                Self::kEndMarker => {
                    Self::ReportError(this, error::kEscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::ParseCharacterEscape(this, ParserImpl_u16_1_ParseClassSetCharacter_kInClassEscape);
        }
        if Self::IsClassSetSyntaxCharacter(c) {
            Self::ReportError(this, error::kInvalidCharacterInClass);
            return 0;
        }
        if Self::IsClassSetReservedDoublePunctuator(this, c) {
            Self::ReportError(this, error::kInvalidClassSetOperation);
            return 0;
        }
        Self::Advance(this);
        c
    }
}

pub const ParserImpl_u16_1_ParseClassSetCharacter_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u8_0_ParseClassSetCharacter_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u16_0_ParseClassSetCharacter_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

pub const ParserImpl_u8_1_ParseClassSetCharacter_kInClassEscape: InClassEscapeState = in_class_escape_state::kInClass;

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

impl ParserImpl_u8_0 {
    pub unsafe fn AddMaybeSimpleCaseFoldedRange(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        new_range: CharacterRange,
    ) {
        if Self::ignore_case(this) {
            let new_ranges = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
            ZoneList_CharacterRange::Add(new_ranges, &raw const new_range, Self::zone(this));
            CharacterRange::AddUnicodeCaseEquivalents(new_ranges, Self::zone(this));
            ZoneList_CharacterRange::AddAll_ZoneList_CharacterRange_ref(ranges, new_ranges, Self::zone(this));
        } else {
            ZoneList_CharacterRange::Add(ranges, &raw const new_range, Self::zone(this));
        }
        CharacterRange::Canonicalize(ranges);
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn AddMaybeSimpleCaseFoldedRange(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        new_range: CharacterRange,
    ) {
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn AddMaybeSimpleCaseFoldedRange(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        new_range: CharacterRange,
    ) {
        if Self::ignore_case(this) {
            let new_ranges = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
            ZoneList_CharacterRange::Add(new_ranges, &raw const new_range, Self::zone(this));
            CharacterRange::AddUnicodeCaseEquivalents(new_ranges, Self::zone(this));
            ZoneList_CharacterRange::AddAll_ZoneList_CharacterRange_ref(ranges, new_ranges, Self::zone(this));
        } else {
            ZoneList_CharacterRange::Add(ranges, &raw const new_range, Self::zone(this));
        }
        CharacterRange::Canonicalize(ranges);
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn AddMaybeSimpleCaseFoldedRange(
        this: *mut Self,
        ranges: *mut ZoneList_CharacterRange,
        new_range: CharacterRange,
    ) {
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassUnion
    pub unsafe fn ParseClassUnion(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
        mut ranges: *mut ZoneList_CharacterRange,
        mut strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_0 {
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        }
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::Next(this) == b'-' as u32 {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
                }
                Self::Advance(this);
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
                Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Range(from, character));
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                }
                let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if !ZoneList_CharacterRange::is_empty(ranges)
                        || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
                    {
                        may_contain_strings |=
                            !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
                        ZoneList_Tree_ptr::Add(
                            operands,
                            Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings)
                                as *mut Tree,
                            Self::zone(this),
                        );
                        ranges = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                        strings = Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
                    }
                    ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
                }
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
        }
        // Add the range we started building as operand.
        if !ZoneList_CharacterRange::is_empty(ranges)
            || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
        {
            may_contain_strings |= !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
            ZoneList_Tree_ptr::Add(
                operands,
                Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree,
                Self::zone(this),
            );
        }
        Self::Advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let mut tree: *mut Tree = std::ptr::null_mut::<Tree>();
        if ZoneList_Tree_ptr::is_empty(operands) {
            tree = ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree;
        } else {
            tree = Zone::New_8db4(
                Self::zone(this),
                &mut class_set_expression_operation_type::kUnion,
                &raw mut is_negated,
                &raw mut may_contain_strings,
                &raw mut operands,
            ) as *mut Tree;
        }
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassUnion(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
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
                if Self::Next(this) == b'-' as u32 {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidClassSetOperation),
                        false,
                    );
                }
                Self::Advance(this);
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
                Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Range(from, character));
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                }
                let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
            Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
        }
        Self::Advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassUnion(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
        mut ranges: *mut ZoneList_CharacterRange,
        mut strings: *mut CharacterClassStrings,
        mut character: u32,
    ) -> ClassSetResult_0 {
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        }
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::Next(this) == b'-' as u32 {
                    return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
                }
                Self::Advance(this);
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
                Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Range(from, character));
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                }
                let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if !ZoneList_CharacterRange::is_empty(ranges)
                        || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
                    {
                        may_contain_strings |=
                            !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
                        ZoneList_Tree_ptr::Add(
                            operands,
                            Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings)
                                as *mut Tree,
                            Self::zone(this),
                        );
                        ranges = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
                        strings = Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
                    }
                    ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
                }
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if last_type == class_set_operand_type::kClassSetCharacter {
            Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
        }
        // Add the range we started building as operand.
        if !ZoneList_CharacterRange::is_empty(ranges)
            || !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0)
        {
            may_contain_strings |= !map_Vector_const_u32_40d0::empty(strings as *const map_Vector_const_u32_40d0);
            ZoneList_Tree_ptr::Add(
                operands,
                Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree,
                Self::zone(this),
            );
        }
        Self::Advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let mut tree: *mut Tree = std::ptr::null_mut::<Tree>();
        if ZoneList_Tree_ptr::is_empty(operands) {
            tree = ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree;
        } else {
            tree = Zone::New_8db4(
                Self::zone(this),
                &mut class_set_expression_operation_type::kUnion,
                &raw mut is_negated,
                &raw mut may_contain_strings,
                &raw mut operands,
            ) as *mut Tree;
        }
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassUnion(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
        ranges: *mut ZoneList_CharacterRange,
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
                if Self::Next(this) == b'-' as u32 {
                    return ClassSetResult_1::new_Tree_ptr(
                        Self::ReportError(this, error::kInvalidClassSetOperation),
                        false,
                    );
                }
                Self::Advance(this);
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
                Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Range(from, character));
                last_type = class_set_operand_type::kClassSetRange;
            } else {
                if last_type == class_set_operand_type::kClassSetCharacter {
                    Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                }
                let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
            Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
        }
        Self::Advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResult_1::new_Tree_ptr(
                Self::ReportError(this, error::kNegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassIntersection
    pub unsafe fn ParseClassIntersection(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::Next(this) != b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::Advance_i32(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut operand_type);
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_0(operand_type, operand);
            ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = Zone::New_8db4(
            Self::zone(this),
            &mut class_set_expression_operation_type::kIntersection,
            &raw mut is_negated,
            &raw mut may_contain_strings,
            &raw mut operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassIntersection(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::Next(this) != b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::Advance_i32(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut operand_type);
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
        Self::Advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassIntersection(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let mut may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::Next(this) != b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::Advance_i32(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut operand_type);
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= MayContainStrings_0(operand_type, operand);
            ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = Zone::New_8db4(
            Self::zone(this),
            &mut class_set_expression_operation_type::kIntersection,
            &raw mut is_negated,
            &raw mut may_contain_strings,
            &raw mut operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassIntersection(
        this: *mut Self,
        builder: *const Builder_1,
        is_negated: bool,
        first_operand: ClassSetResult_1,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_1 {
        let mut may_contain_strings = MayContainStrings_1(first_operand_type, first_operand);
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::Next(this) != b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::Advance_i32(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kInvalidCharacterInClass), false);
            }
            let mut operand_type: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut operand_type);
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
        Self::Advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-ClassSubtraction
    pub unsafe fn ParseClassSubtraction(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::Next(this) != b'-' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::Advance_i32(this, 2);
            let mut dummy: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = Zone::New_0222(
            Self::zone(this),
            &mut class_set_expression_operation_type::kSubtraction,
            &raw mut is_negated,
            &raw const may_contain_strings,
            &raw mut operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseClassSubtraction(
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
            if Self::current(this) != b'-' as u32 || Self::Next(this) != b'-' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::Advance_i32(this, 2);
            let mut dummy: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseClassSubtraction(
        this: *mut Self,
        builder: *const Builder_0,
        mut is_negated: bool,
        first_operand: ClassSetResult_0,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResult_0 {
        let may_contain_strings = MayContainStrings_0(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResult_0::new(Self::ReportError(this, error::kNegatedCharacterClassWithStrings), false);
        }
        let mut operands: *mut ZoneList_Tree_ptr =
            Zone::New_ZoneList_Tree_ptr_i32_Zone_ptr(Self::zone(this), &mut 2, &mut Self::zone(this));
        ZoneList_Tree_ptr::Add(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::Next(this) != b'-' as u32 {
                return ClassSetResult_0::new(Self::ReportError(this, error::kInvalidClassSetOperation), false);
            }
            Self::Advance_i32(this, 2);
            let mut dummy: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            ZoneList_Tree_ptr::Add(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = Zone::New_0222(
            Self::zone(this),
            &mut class_set_expression_operation_type::kSubtraction,
            &raw mut is_negated,
            &raw const may_contain_strings,
            &raw mut operands,
        ) as *mut Tree;
        ClassSetResult_0::new(tree, may_contain_strings)
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseClassSubtraction(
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
            if Self::current(this) != b'-' as u32 || Self::Next(this) != b'-' as u32 {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kInvalidClassSetOperation),
                    false,
                );
            }
            Self::Advance_i32(this, 2);
            let mut dummy: ClassSetOperandType = 0;
            let operand = Self::ParseClassSetOperand(this, builder, &raw mut dummy);
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
        }
        if !Self::has_more(this) {
            return ClassSetResult_1::new_Tree_ptr(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
        }
        Self::Advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResult_1::new_Tree_ptr(tree, may_contain_strings)
    }
}

impl ParserImpl_u8_0 {
    // https://tc39.es/ecma262/#prod-CharacterClass
    pub unsafe fn ParseCharacterClass(this: *mut Self, builder: *const Builder_0) -> ClassSetResult_0 {
        Self::Advance(this);
        let mut is_negated: bool = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::Advance(this);
        }
        let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
        if Self::current(this) == b']' as u32 {
            Self::Advance(this);
            let mut tree: *mut Tree = std::ptr::null_mut::<Tree>();
            if Self::unicode_sets(this) {
                tree = ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree;
            } else {
                let mut class_ranges_flags = base_Flags_Flag_u32_2f761::new();
                if is_negated {
                    class_ranges_flags = base_Flags_Flag_u32_2f761::new_Flag(ClassRanges::NEGATED);
                }
                tree = Zone::New_ClassRanges_bab1(
                    Self::zone(this),
                    &mut Self::zone(this),
                    &raw mut ranges,
                    &raw mut class_ranges_flags,
                ) as *mut Tree;
            }
            return ClassSetResult_0::new(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::ParseClassRanges(this, ranges, Self::add_unicode_case_equivalents(this));
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
            }
            Self::Advance(this);
            let mut character_class_flags = base_Flags_Flag_u32_2f761::new();
            if is_negated {
                character_class_flags = base_Flags_Flag_u32_2f761::new_Flag(ClassRanges::NEGATED);
            }
            if !Self::ignore_case(this) {
                base_Flags_Flag_u32_2f761::op_or_assign(
                    &raw mut character_class_flags,
                    ClassRanges::NO_CASE_FOLDING_NEEDED,
                );
            }
            if !Self::IsUnicodeMode(this) {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                base_Flags_Flag_u32_2f761::op_or_assign(
                    &raw mut character_class_flags,
                    ClassRanges::IS_CERTAINLY_ONE_CODE_POINT,
                );
            }
            let mut tree: *mut Tree = Zone::New_ClassRanges_bab1(
                Self::zone(this),
                &mut Self::zone(this),
                &raw mut ranges,
                &raw mut character_class_flags,
            ) as *mut Tree;
            ClassSetResult_0::new(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let mut strings: *mut CharacterClassStrings =
                Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            let mut character: u32 = 0;
            let mut operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if Self::Next(this) == b'-' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                        }
                        return Self::ParseClassSubtraction(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::Next(this) == b'&' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                        }
                        return Self::ParseClassIntersection(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::ParseClassUnion(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }
}

impl ParserImpl_u8_1 {
    pub unsafe fn ParseCharacterClass(this: *mut Self, builder: *const Builder_1) -> ClassSetResult_1 {
        Self::Advance(this);
        let mut is_negated: bool = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::Advance(this);
        }
        let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
        if Self::current(this) == b']' as u32 {
            Self::Advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            return ClassSetResult_1::new_Tree_ptr(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::ParseClassRanges(this, ranges, Self::add_unicode_case_equivalents(this));
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kUnterminatedCharacterClass),
                    false,
                );
            }
            Self::Advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            ClassSetResult_1::new_Tree_ptr(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
            let mut character: u32 = 0;
            let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if Self::Next(this) == b'-' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::ParseClassSubtraction(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::Next(this) == b'&' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::ParseClassIntersection(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::ParseClassUnion(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn ParseCharacterClass(this: *mut Self, builder: *const Builder_0) -> ClassSetResult_0 {
        Self::Advance(this);
        let mut is_negated: bool = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::Advance(this);
        }
        let mut ranges: *mut ZoneList_CharacterRange = Zone::New_d63c(Self::zone(this), &mut 2, &mut Self::zone(this));
        if Self::current(this) == b']' as u32 {
            Self::Advance(this);
            let mut tree: *mut Tree = std::ptr::null_mut::<Tree>();
            if Self::unicode_sets(this) {
                tree = ClassSetExpression::Empty(Self::zone(this), is_negated) as *mut Tree;
            } else {
                let mut class_ranges_flags = base_Flags_Flag_u32_2f761::new();
                if is_negated {
                    class_ranges_flags = base_Flags_Flag_u32_2f761::new_Flag(ClassRanges::NEGATED);
                }
                tree = Zone::New_ClassRanges_bab1(
                    Self::zone(this),
                    &mut Self::zone(this),
                    &raw mut ranges,
                    &raw mut class_ranges_flags,
                ) as *mut Tree;
            }
            return ClassSetResult_0::new(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::ParseClassRanges(this, ranges, Self::add_unicode_case_equivalents(this));
            if (*this).failed_ {
                return ClassSetResult_0::new(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_0::new(Self::ReportError(this, error::kUnterminatedCharacterClass), false);
            }
            Self::Advance(this);
            let mut character_class_flags = base_Flags_Flag_u32_2f761::new();
            if is_negated {
                character_class_flags = base_Flags_Flag_u32_2f761::new_Flag(ClassRanges::NEGATED);
            }
            if !Self::ignore_case(this) {
                base_Flags_Flag_u32_2f761::op_or_assign(
                    &raw mut character_class_flags,
                    ClassRanges::NO_CASE_FOLDING_NEEDED,
                );
            }
            if !Self::IsUnicodeMode(this) {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                base_Flags_Flag_u32_2f761::op_or_assign(
                    &raw mut character_class_flags,
                    ClassRanges::IS_CERTAINLY_ONE_CODE_POINT,
                );
            }
            let mut tree: *mut Tree = Zone::New_ClassRanges_bab1(
                Self::zone(this),
                &mut Self::zone(this),
                &raw mut ranges,
                &raw mut character_class_flags,
            ) as *mut Tree;
            ClassSetResult_0::new(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let mut strings: *mut CharacterClassStrings =
                Zone::New_CharacterClassStrings_Zone_ptr(Self::zone(this), &mut Self::zone(this));
            let mut character: u32 = 0;
            let mut operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if Self::Next(this) == b'-' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                        }
                        return Self::ParseClassSubtraction(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::Next(this) == b'&' as u32 {
                        if operand.tree.is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                            operand.tree = Zone::New_ClassSetOperand_24ae(Self::zone(this), &raw mut ranges, &raw mut strings) as *mut Tree;
                        }
                        return Self::ParseClassIntersection(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::ParseClassUnion(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }
}

impl ParserImpl_u16_1 {
    pub unsafe fn ParseCharacterClass(this: *mut Self, builder: *const Builder_1) -> ClassSetResult_1 {
        Self::Advance(this);
        let mut is_negated: bool = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::Advance(this);
        }
        let ranges: *mut ZoneList_CharacterRange = std::ptr::null_mut::<ZoneList_CharacterRange>();
        if Self::current(this) == b']' as u32 {
            Self::Advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            return ClassSetResult_1::new_Tree_ptr(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::ParseClassRanges(this, ranges, Self::add_unicode_case_equivalents(this));
            if (*this).failed_ {
                return ClassSetResult_1::new_Tree_ptr(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResult_1::new_Tree_ptr(
                    Self::ReportError(this, error::kUnterminatedCharacterClass),
                    false,
                );
            }
            Self::Advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            ClassSetResult_1::new_Tree_ptr(tree, false)
        } else {
            let mut operand_type: ClassSetOperandType = 0;
            let strings: *mut CharacterClassStrings = std::ptr::null_mut::<CharacterClassStrings>();
            let mut character: u32 = 0;
            let operand = Self::ParseClassSetOperand_ZoneList_CharacterRange_ptr(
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
                    if Self::Next(this) == b'-' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::ParseClassSubtraction(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::Next(this) == b'&' as u32 {
                        if (*ClassSetResult_1_tree.p()).is_null() {
                            if operand_type == class_set_operand_type::kClassSetCharacter {
                                Self::AddMaybeSimpleCaseFoldedRange(this, ranges, CharacterRange::Singleton(character));
                            }
                        }
                        return Self::ParseClassIntersection(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::ParseClassUnion(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }
}

impl ParserImpl_u8_0 {
    pub unsafe fn Parse(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::ParsePattern(this);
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

impl ParserImpl_u8_1 {
    pub unsafe fn Parse(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::ParsePattern(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        true
    }
}

impl ParserImpl_u16_0 {
    pub unsafe fn Parse(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::ParsePattern(this);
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

impl ParserImpl_u16_1 {
    pub unsafe fn Parse(this: *mut Self, result: *mut CompileData) -> bool {
        let tree = Self::ParsePattern(this);
        if Self::failed(this) {
            (*result).error = (*this).error_;
            (*result).error_pos = (*this).error_pos_;
            return false;
        }
        true
    }
}

impl Builder_0 {
    pub unsafe fn FlushText(this: *mut Self) { TextBuilder_0::FlushText(Self::text_builder(this)); }

    pub unsafe fn AddCharacter(this: *mut Self, c: u16) {
        (*this).pending_empty_ = false;
        TextBuilder_0::AddCharacter(Self::text_builder(this), c);
    }

    pub unsafe fn AddUnicodeCharacter(this: *mut Self, c: u32) {
        (*this).pending_empty_ = false;
        TextBuilder_0::AddUnicodeCharacter(Self::text_builder(this), c);
    }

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
            SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).terms_.base, &raw mut term);
        }
    }

    pub unsafe fn AddTerm(this: *mut Self, mut term: *mut Tree) {
        (*this).pending_empty_ = false;
        if ((**(term as *const *const Tree_vtable)).IsTextElement)(term) {
            TextBuilder_0::AddTerm(Self::text_builder(this), term);
        } else {
            Self::FlushText(this);
            SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).terms_.base, &raw mut term);
        }
    }

    pub unsafe fn AddAssertion(this: *mut Self, mut assert_: *mut Tree) {
        (*this).pending_empty_ = false;
        Self::FlushText(this);
        SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).terms_.base, &raw mut assert_);
    }

    pub unsafe fn NewAlternative(this: *mut Self) { Self::FlushTerms(this); }

    pub unsafe fn FlushTerms(this: *mut Self) {
        Self::FlushText(this);
        let num_terms = SmallVector_Tree_ptr_8_76db::size(&raw const (*this).terms_.base);
        let mut alternative = std::ptr::null_mut::<Tree>();
        if num_terms == 0 {
            alternative = Zone::New_Empty(Self::zone(this)) as *mut Tree;
        } else if num_terms == 1 {
            alternative = *SmallVector_Tree_ptr_8_76db::back(&raw mut (*this).terms_.base);
        } else {
            alternative = Zone::New_Alternative_c820(
                Self::zone(this),
                &mut Zone::New_e4a7(
                    Self::zone(this),
                    &mut VectorOf_Tree_ptr(
                        SmallVector_Tree_ptr_8_76db::begin(&raw mut (*this).terms_.base),
                        SmallVector_Tree_ptr_8_76db::size(&raw const (*this).terms_.base),
                    ),
                    &mut Self::zone(this),
                ),
            ) as *mut Tree;
        }
        SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(
            &raw mut (*this).alternatives_.base,
            &raw mut alternative,
        );
        SmallVector_Tree_ptr_8_76db::clear(&raw mut (*this).terms_.base);
    }

    pub unsafe fn ToRegExp(this: *mut Self) -> *mut Tree {
        Self::FlushTerms(this);
        let num_alternatives = SmallVector_Tree_ptr_8_76db::size(&raw const (*this).alternatives_.base);
        if num_alternatives == 0 {
            return Zone::New_Empty(Self::zone(this)) as *mut Tree;
        }
        if num_alternatives == 1 {
            return *SmallVector_Tree_ptr_8_76db::back(&raw mut (*this).alternatives_.base);
        }
        Zone::New_Disjunction_5248(
            Self::zone(this),
            &mut Zone::New_e4a7(
                Self::zone(this),
                &mut VectorOf_Tree_ptr(
                    SmallVector_Tree_ptr_8_76db::begin(&raw mut (*this).alternatives_.base),
                    SmallVector_Tree_ptr_8_76db::size(&raw const (*this).alternatives_.base),
                ),
                &mut Self::zone(this),
            ),
        ) as *mut Tree
    }

    pub unsafe fn AddQuantifierToAtom(
        this: *mut Self,
        mut min: i32,
        mut max: i32,
        mut index: i32,
        mut quantifier_type: Quantifier_QuantifierType,
    ) -> bool {
        if (*this).pending_empty_ {
            (*this).pending_empty_ = false;
            return true;
        }
        let mut atom = TextBuilder_0::PopLastAtom(Self::text_builder(this));
        if !atom.is_null() {
            Self::FlushText(this);
        } else if !SmallVector_Tree_ptr_8_76db::empty(&raw const (*this).terms_.base) {
            atom = *SmallVector_Tree_ptr_8_76db::back(&raw mut (*this).terms_.base);
            SmallVector_Tree_ptr_8_76db::pop_back(&raw mut (*this).terms_.base, 1);
            if ((**(atom as *const *const Tree_vtable)).IsLookaround)(atom) {
                // With /u or /v, lookarounds are not quantifiable.
                if Self::IsUnicodeMode(this) {
                    return false;
                }
                // Lookbehinds are not quantifiable.
                if Lookaround::type_(((**(atom as *const *const Tree_vtable)).AsLookaround)(atom)) as i32
                    == Lookaround::LOOKBEHIND as i32
                {
                    return false;
                }
            }
            if ((**(atom as *const *const Tree_vtable)).max_match)(atom) == 0 {
                // Guaranteed to only match an empty string.
                if min == 0 {
                    return true;
                }
                SmallVector_Tree_ptr_8_76db::emplace_back_Tree_ptr_ref(&raw mut (*this).terms_.base, &raw mut atom);
                return true;
            }
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        SmallVector_Tree_ptr_8_76db::emplace_back_Quantifier_ptr(
            &raw mut (*this).terms_.base,
            &mut Zone::New_Quantifier_f5f1(
                Self::zone(this),
                &raw mut min,
                &raw mut max,
                &raw mut quantifier_type,
                &raw mut index,
                &raw mut atom,
            ),
        );
        true
    }
}

impl Parser {
    // static
    pub unsafe fn ParseRegExpFromHeapString(
        isolate: *mut Isolate,
        zone: *mut Zone,
        input: DirectHandle_String_,
        flags: Flags,
        result: *mut CompileData,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        let stack_limit = StackGuard::real_climit(Isolate::stack_guard(isolate));
        let mut content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut content, input.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        if String__FlatContent::IsOneByte(&raw const content) {
            let v = String__FlatContent::ToOneByteVector(&raw const content);
            {
                let mut t_1 = rt::room!(ParserImpl_u8_0);
                ParserImpl_u8_0::ctor(&raw mut t_1, v.begin(), v.length(), flags, stack_limit, zone, no_gc);
                ParserImpl_u8_0::Parse(&raw mut t_1, result)
            }
        } else {
            let v = String__FlatContent::ToUC16Vector(&raw const content);
            {
                let mut t_2 = rt::room!(ParserImpl_u16_0);
                ParserImpl_u16_0::ctor(&raw mut t_2, v.begin(), v.length(), flags, stack_limit, zone, no_gc);
                ParserImpl_u16_0::Parse(&raw mut t_2, result)
            }
        }
    }

    // static
    pub unsafe fn VerifyRegExpSyntax_u8(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u8,
        input_length: i32,
        flags: Flags,
        result: *mut CompileData,
        no_gc: *const DisallowGarbageCollection,
    ) -> bool {
        let mut t_1 = rt::room!(ParserImpl_u8_1);
        ParserImpl_u8_1::ctor(&raw mut t_1, input, input_length, flags, stack_limit, zone, *no_gc);
        ParserImpl_u8_1::Parse(&raw mut t_1, result)
    }

    pub unsafe fn VerifyRegExpSyntax_u16(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const u16,
        input_length: i32,
        flags: Flags,
        result: *mut CompileData,
        no_gc: *const DisallowGarbageCollection,
    ) -> bool {
        let mut t_1 = rt::room!(ParserImpl_u16_1);
        ParserImpl_u16_1::ctor(&raw mut t_1, input, input_length, flags, stack_limit, zone, *no_gc);
        ParserImpl_u16_1::Parse(&raw mut t_1, result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub _empty: u8,
}

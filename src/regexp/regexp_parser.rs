// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-parser.cc, src/regexp/regexp-parser.h

use crate::imports::{
    apply_int_property_value, close_over, complement, construct_4, construct_from_unicode_set, construct_with_start,
    get_range_count, get_range_end, get_range_start, get_string, has_strings, is_empty, next, remove_all_strings, size,
    strcmp, strncmp, u_fold_case_78, u_get_property_enum_78, u_get_property_name_78, u_get_property_value_enum_78,
    u_get_property_value_name_78,
};
use crate::lib::map;
use crate::lib::map::{MapPairZoneAllocator, MapTree, __map_iterator, ne};
use crate::lib::optional::optional;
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
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure};
use crate::lib::tree::{TreeIteratorI32ZoneListPtr, __tree_node};
use crate::lib::utility::PairCapturePtrConst;
use crate::opaque::ValueTypeI32ZoneListPtr;
use crate::src::base::flags::{FlagsFooEnum, FlagsPropertyHandlerFlags, bitand_4};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::base::strings::hex_value;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_8};
use crate::src::copies::zone::zone_containers::{eq, lt};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::string::{FlatContent, String};
use crate::src::regexp::regexp::CompileData;
use crate::src::regexp::regexp_ast::{
    Assertion, AssertionType, Atom, BackReference, Capture, CharacterRange, ClassRanges, ClassSetExpression, Empty,
    Group, Interval, Lookaround, LookaroundType, OperationType, Quantifier, QuantifierType, StandardCharacterSet, Text,
    Tree, TreeVtable, standard_character_set,
};
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_flags::{
    Flag, is_dot_all, is_ignore_case, is_multiline, is_unicode, is_unicode_sets, try_flag_from_char,
};
use crate::src::regexp::regexp_macro_assembler::{
    LEAD_SURROGATE_START, NON_BMP_START, RegExpMacroAssembler, TRAIL_SURROGATE_END,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::sandbox::check::sbxcheck;
use crate::src::strings::char_predicates::{is_decimal_digit, is_identifier_part, is_identifier_start};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap, ZoneMapTree, ZoneVector};
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseMode {
    /// Full parsing including AST Building.
    BuildAST,
    /// Verify Syntax only. No AST is created.
    VerifySyntax,
}

/// Whether we're currently inside the ClassEscape production
/// (tc39.es/ecma262/#prod-annexB-CharacterEscape).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InClassEscapeState {
    InClass,
    NotInClass,
}

/// The production used to derive ClassSetOperand.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassSetOperandType {
    ClassSetCharacter,
    ClassStringDisjunction,
    NestedClass,
    /// \ CharacterClassEscape is a special nested class,
    /// as we can fold it directly into another range.
    CharacterClassEscape,
    ClassSetRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilderBuildAST {
    pub zone: *mut Zone,
    pub flags: FlagsPropertyHandlerFlags,
    pub characters: *mut ZoneList<u16>,
    pub terms: *mut SmallZoneVector<*mut Tree, 8>,
    pub text: SmallZoneVector<*mut Tree, 8>,
}

impl TextBuilderBuildAST {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        terms_storage: *mut SmallZoneVector<*mut Tree, 8>,
        flags: FlagsPropertyHandlerFlags,
    ) {
        (*this).zone = zone;
        (*this).flags = flags;
        (*this).characters = std::ptr::null_mut::<ZoneList<u16>>();
        (*this).terms = terms_storage;
        SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).text, zone);
    }

    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { is_ignore_case((*this).flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode((*this).flags) || is_unicode_sets((*this).flags)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    pub unsafe fn flush_characters(this: *mut Self) {
        if !(*this).characters.is_null() {
            let mut atom =
                Zone::make::<Atom>(Self::zone(this), Atom::new(ZoneList::<u16>::to_const_vector((*this).characters)))
                    as *mut Tree;
            (*this).characters = std::ptr::null_mut::<ZoneList<u16>>();
            SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).text.base, &raw mut atom);
        }
    }

    pub unsafe fn flush_text(this: *mut Self) {
        Self::flush_characters(this);
        let num_text = SmallVectorZoneAllocator::<*mut Tree, 8>::size(&raw const (*this).text.base);
        if num_text == 0 {
            return;
        } else if num_text == 1 {
            SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(
                (*this).terms as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
                SmallVectorZoneAllocator::<*mut Tree, 8>::back(&raw mut (*this).text.base),
            );
        } else {
            let mut text = Zone::make::<Text>(Self::zone(this), Text::new(Self::zone(this)));
            for i in 0..num_text {
                let object = *SmallVectorZoneAllocator::<*mut Tree, 8>::index(&raw mut (*this).text.base, i);
                ((**(object as *const *const TreeVtable)).append_to_text)(object, text, Self::zone(this));
            }
            SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back_2::<Text>(
                (*this).terms as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
                &raw mut text,
            );
        }
        SmallVectorZoneAllocator::<*mut Tree, 8>::clear(&raw mut (*this).text.base);
    }

    pub unsafe fn add_character(this: *mut Self, c: u16) {
        if Self::needs_desugaring_for_ignore_case(this, c as u32) {
            Self::add_class_ranges_for_desugaring(this, c as u32);
            return;
        }
        if (*this).characters.is_null() {
            (*this).characters =
                Zone::make::<ZoneList<u16>>(Self::zone(this), ZoneList::<u16>::new(4, Self::zone(this)));
        }
        ZoneList::<u16>::add_2((*this).characters, c, Self::zone(this));
    }

    pub unsafe fn add_unicode_character(this: *mut Self, c: u32) {
        if c > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            if Self::needs_desugaring_for_ignore_case(this, c) {
                Self::add_class_ranges_for_desugaring(this, c);
            } else {
                let mut surrogate_pair = ZoneList::<u16>::new(2, Self::zone(this));
                ZoneList::<u16>::add_2(&raw mut surrogate_pair, Utf16::lead_surrogate(c), Self::zone(this));
                ZoneList::<u16>::add_2(&raw mut surrogate_pair, Utf16::trail_surrogate(c), Self::zone(this));
                let atom = Zone::make::<Atom>(
                    Self::zone(this),
                    Atom::new(ZoneList::<u16>::to_const_vector(&raw const surrogate_pair)),
                );
                Self::add_atom(this, atom as *mut Tree);
            }
        } else if Self::is_unicode_mode(this)
            && (Utf16::is_lead_surrogate(c as i32) || Utf16::is_trail_surrogate(c as i32))
        {
            Self::add_class_ranges_for_desugaring(this, c);
        } else {
            Self::add_character(this, c as u16);
        }
    }

    pub unsafe fn add_class_ranges(this: *mut Self, cr: *mut ClassRanges) {
        if Self::needs_desugaring_for_unicode(this, cr) {
            // With /u or /v, character class needs to be desugared, so it
            // must be a standalone term instead of being part of a Text.
            Self::add_term(this, cr as *mut Tree);
        } else {
            Self::add_atom(this, cr as *mut Tree);
        }
    }

    pub unsafe fn add_class_ranges_for_desugaring(this: *mut Self, c: u32) {
        Self::add_term(
            this,
            Zone::make_class_ranges(
                Self::zone(this),
                Self::zone(this),
                CharacterRange::list(Self::zone(this), CharacterRange::singleton(c)),
                FlagsFooEnum::new(),
            ) as *mut Tree,
        );
    }

    pub unsafe fn add_atom(this: *mut Self, mut atom: *mut Tree) {
        Self::flush_characters(this);
        SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).text.base, &raw mut atom);
    }

    pub unsafe fn add_term(this: *mut Self, mut term: *mut Tree) {
        Self::flush_text(this);
        SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(
            (*this).terms as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
            &raw mut term,
        );
    }

    pub unsafe fn needs_desugaring_for_unicode(this: *mut Self, cc: *mut ClassRanges) -> bool {
        if !Self::is_unicode_mode(this) {
            return false;
        }
        // TODO(yangguo): we could be smarter than this. Case-insensitivity does not
        // necessarily mean that we need to desugar. It's probably nicer to have a
        // separate pass to figure out unicode desugarings.
        if Self::ignore_case(this) {
            return true;
        }
        let mut ranges = ClassRanges::ranges(cc, Self::zone(this));
        CharacterRange::canonicalize(ranges);
        if ClassRanges::is_negated(cc) {
            let negated_ranges = Zone::make::<ZoneList<CharacterRange>>(
                Self::zone(this),
                ZoneList::<CharacterRange>::new(ZoneList::<CharacterRange>::length(ranges), Self::zone(this)),
            );
            CharacterRange::negate(ranges, negated_ranges, Self::zone(this));
            ranges = negated_ranges;
        }
        let mut i = ZoneList::<CharacterRange>::length(ranges).wrapping_sub(1);
        while i >= 0 {
            let from = (*ZoneList::<CharacterRange>::at(ranges, i)).from();
            let to = (*ZoneList::<CharacterRange>::at(ranges, i)).to();
            // Check for non-BMP characters.
            if to >= NON_BMP_START {
                return true;
            }
            // Check for lone surrogates.
            if from <= TRAIL_SURROGATE_END && to >= LEAD_SURROGATE_START {
                return true;
            }
            i -= 1;
        }
        false
    }

    /// Desugar supplementary characters with case equivalents and BMP characters
    /// with supplementary equivalents. Other atoms are folded during code
    /// generation.
    pub unsafe fn needs_desugaring_for_ignore_case(this: *mut Self, c: u32) -> bool {
        if Self::is_unicode_mode(this) && Self::ignore_case(this) {
            if c <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                return CaseFolding::has_supplementary_equivalents(c as u16);
            }
            rt::object!(UnicodeSet, set = construct_with_start(c as i32, c as i32));
            CaseFolding::close_over(set, CaseFoldingMode::Unicode);
            return size(set) > 1;
        }
        // In the case where ICU is not included, we act as if the unicode flag is
        // not set, and do not desugar.
        false
    }

    pub unsafe fn pop_last_atom(this: *mut Self) -> *mut Tree {
        let mut atom = std::ptr::null_mut::<Tree>();
        if !(*this).characters.is_null() {
            let mut char_vector = ZoneList::<u16>::to_const_vector((*this).characters);
            let num_chars = char_vector.length();
            if num_chars > 1 {
                let prefix = char_vector.sub_vector(0, (num_chars - 1) as usize);
                SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back_2::<Atom>(
                    &raw mut (*this).text.base,
                    &mut Zone::make::<Atom>(Self::zone(this), Atom::new(prefix)),
                );
                char_vector = char_vector.sub_vector((num_chars - 1) as usize, num_chars as usize);
            }
            (*this).characters = std::ptr::null_mut::<ZoneList<u16>>();
            atom = Zone::make::<Atom>(Self::zone(this), Atom::new(char_vector)) as *mut Tree;
            return atom;
        } else if !SmallVectorZoneAllocator::<*mut Tree, 8>::empty(&raw const (*this).text.base) {
            atom = *SmallVectorZoneAllocator::<*mut Tree, 8>::back(&raw mut (*this).text.base);
            SmallVectorZoneAllocator::<*mut Tree, 8>::pop_back(&raw mut (*this).text.base, 1);
            return atom;
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn to_regexp(this: *mut Self) -> *mut Tree {
        Self::flush_text(this);
        let number_of_terms = SmallVectorZoneAllocator::<*mut Tree, 8>::size(
            (*this).terms as *const SmallVectorZoneAllocator<*mut Tree, 8>,
        );
        if number_of_terms == 0 {
            return Zone::make::<Empty>(Self::zone(this), Empty::new()) as *mut Tree;
        }
        if number_of_terms == 1 {
            return *SmallVectorZoneAllocator::<*mut Tree, 8>::back(
                (*this).terms as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
            );
        }
        Zone::make_alternative(
            Self::zone(this),
            Zone::make::<ZoneList<*mut Tree>>(
                Self::zone(this),
                ZoneList::<*mut Tree>::with_other_vector(
                    vector_of_with_size::<*mut *mut Tree, Vector<*mut Tree>>(
                        SmallVectorZoneAllocator::<*mut Tree, 8>::begin(
                            (*this).terms as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
                        ),
                        SmallVectorZoneAllocator::<*mut Tree, 8>::size(
                            (*this).terms as *const SmallVectorZoneAllocator<*mut Tree, 8>,
                        ),
                    )
                    .to_tree_ptr_vector(),
                    Self::zone(this),
                ),
            ),
        ) as *mut Tree
    }
}

/// In Verify Syntax mode, all TextBuilder functions are a no-op.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextBuilderVerifySyntax {
    pub _empty: u8,
}

impl TextBuilderVerifySyntax {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        terms_storage: *mut SmallZoneVector<*mut Tree, 8>,
        flags: FlagsPropertyHandlerFlags,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn to_regexp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }
}

/// Result type for character class set operation.
/// When mode is BuildAST, it tracks both the generated AST subtree and whether
/// the class operand/expression may contain multi-character strings.
/// When mode is VerifySyntax, AST building is skipped completely (`tree` is a
/// `constexpr nullptr`), avoiding allocation of AST nodes while continuing to
/// propagate `may_contain_strings` to enforce early syntax errors (such as
/// forbidding negated character classes containing strings, e.g.
/// `/[^\q{foo}]/v`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetResultBuildAST {
    pub tree: *mut Tree,
    pub may_contain_strings: bool,
    pub success: bool,
}

impl ClassSetResultBuildAST {
    /// Allow implicit construction to support report_error, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(t: *mut Tree, mcs: bool) -> Self { Self { tree: t, may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn failure() -> Self { Self::with_succ(std::ptr::null_mut::<Tree>(), false, false) }

    #[inline]
    pub unsafe fn with_succ(t: *mut Tree, mcs: bool, succ: bool) -> Self {
        Self { tree: t, may_contain_strings: mcs, success: succ }
    }
}

/// Specialization for mode = VerifySyntax: avoids AST tree storage entirely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassSetResultVerifySyntax {
    pub may_contain_strings: bool,
    pub success: bool,
}

pub static CLASS_SET_RESULT_TREE: rt::Const<*mut Tree> = rt::Const::new(std::ptr::null_mut::<Tree>());

impl ClassSetResultVerifySyntax {
    #[inline]
    pub unsafe fn new(mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    /// Allow implicit construction to support report_error, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn with_t(t: *mut Tree, mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn failure() -> Self { Self::with_succ(false, false) }

    #[inline]
    pub unsafe fn with_succ(mcs: bool, succ: bool) -> Self { Self { may_contain_strings: mcs, success: succ } }
}

/// Accumulates RegExp atoms and assertions into lists of terms and alternatives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderBuildAST {
    pub zone: *mut Zone,
    pub pending_empty: bool,
    pub flags: FlagsPropertyHandlerFlags,
    pub terms: SmallZoneVector<*mut Tree, 8>,
    pub alternatives: SmallZoneVector<*mut Tree, 8>,
    pub text_builder: TextBuilderBuildAST,
}

impl BuilderBuildAST {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, flags: FlagsPropertyHandlerFlags) {
        (*this).zone = zone;
        (*this).pending_empty = false;
        (*this).flags = flags;
        SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).terms, zone);
        SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).alternatives, zone);
        TextBuilderBuildAST::construct(&raw mut (*this).text_builder, zone, &raw mut (*this).terms, flags);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FlagsPropertyHandlerFlags { (*this).flags }

    #[inline]
    pub unsafe fn multiline(this: *const Self) -> bool { is_multiline((*this).flags) }

    #[inline]
    pub unsafe fn dotall(this: *const Self) -> bool { is_dot_all((*this).flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode((*this).flags) || is_unicode_sets((*this).flags)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn text_builder(this: *mut Self) -> *mut TextBuilderBuildAST { &raw mut (*this).text_builder }

    pub unsafe fn flush_text(this: *mut Self) { TextBuilderBuildAST::flush_text(Self::text_builder(this)); }

    pub unsafe fn add_character(this: *mut Self, c: u16) {
        (*this).pending_empty = false;
        TextBuilderBuildAST::add_character(Self::text_builder(this), c);
    }

    pub unsafe fn add_unicode_character(this: *mut Self, c: u32) {
        (*this).pending_empty = false;
        TextBuilderBuildAST::add_unicode_character(Self::text_builder(this), c);
    }

    /// "Adds" an empty expression. Does nothing except consume a
    /// following quantifier
    pub unsafe fn add_empty(this: *mut Self) { (*this).pending_empty = true; }

    pub unsafe fn add_class_ranges(this: *mut Self, cc: *mut ClassRanges) {
        (*this).pending_empty = false;
        TextBuilderBuildAST::add_class_ranges(Self::text_builder(this), cc);
    }

    pub unsafe fn add_atom(this: *mut Self, mut term: *mut Tree) {
        if !term.is_null() && ((**(term as *const *const TreeVtable)).is_empty)(term) {
            Self::add_empty(this);
            return;
        }
        (*this).pending_empty = false;
        if ((**(term as *const *const TreeVtable)).is_text_element)(term) {
            TextBuilderBuildAST::add_atom(Self::text_builder(this), term);
        } else {
            Self::flush_text(this);
            SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).terms.base, &raw mut term);
        }
    }

    pub unsafe fn add_term(this: *mut Self, mut term: *mut Tree) {
        (*this).pending_empty = false;
        if ((**(term as *const *const TreeVtable)).is_text_element)(term) {
            TextBuilderBuildAST::add_term(Self::text_builder(this), term);
        } else {
            Self::flush_text(this);
            SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).terms.base, &raw mut term);
        }
    }

    pub unsafe fn add_assertion(this: *mut Self, mut assert_: *mut Tree) {
        (*this).pending_empty = false;
        Self::flush_text(this);
        SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).terms.base, &raw mut assert_);
    }

    /// '|'
    pub unsafe fn new_alternative(this: *mut Self) { Self::flush_terms(this); }

    pub unsafe fn flush_terms(this: *mut Self) {
        Self::flush_text(this);
        let num_terms = SmallVectorZoneAllocator::<*mut Tree, 8>::size(&raw const (*this).terms.base);
        let mut alternative: *mut Tree = if num_terms == 0 {
            Zone::make::<Empty>(Self::zone(this), Empty::new()) as *mut Tree
        } else if num_terms == 1 {
            *SmallVectorZoneAllocator::<*mut Tree, 8>::back(&raw mut (*this).terms.base)
        } else {
            Zone::make_alternative(
                Self::zone(this),
                Zone::make::<ZoneList<*mut Tree>>(
                    Self::zone(this),
                    ZoneList::<*mut Tree>::with_other_vector(
                        vector_of_with_size::<*mut *mut Tree, Vector<*mut Tree>>(
                            SmallVectorZoneAllocator::<*mut Tree, 8>::begin(&raw mut (*this).terms.base),
                            SmallVectorZoneAllocator::<*mut Tree, 8>::size(&raw const (*this).terms.base),
                        )
                        .to_tree_ptr_vector(),
                        Self::zone(this),
                    ),
                ),
            ) as *mut Tree
        };
        SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(
            &raw mut (*this).alternatives.base,
            &raw mut alternative,
        );
        SmallVectorZoneAllocator::<*mut Tree, 8>::clear(&raw mut (*this).terms.base);
    }

    pub unsafe fn to_regexp(this: *mut Self) -> *mut Tree {
        Self::flush_terms(this);
        let num_alternatives = SmallVectorZoneAllocator::<*mut Tree, 8>::size(&raw const (*this).alternatives.base);
        if num_alternatives == 0 {
            return Zone::make::<Empty>(Self::zone(this), Empty::new()) as *mut Tree;
        }
        if num_alternatives == 1 {
            return *SmallVectorZoneAllocator::<*mut Tree, 8>::back(&raw mut (*this).alternatives.base);
        }
        Zone::make_disjunction(
            Self::zone(this),
            Zone::make::<ZoneList<*mut Tree>>(
                Self::zone(this),
                ZoneList::<*mut Tree>::with_other_vector(
                    vector_of_with_size::<*mut *mut Tree, Vector<*mut Tree>>(
                        SmallVectorZoneAllocator::<*mut Tree, 8>::begin(&raw mut (*this).alternatives.base),
                        SmallVectorZoneAllocator::<*mut Tree, 8>::size(&raw const (*this).alternatives.base),
                    )
                    .to_tree_ptr_vector(),
                    Self::zone(this),
                ),
            ),
        ) as *mut Tree
    }

    pub unsafe fn add_quantifier_to_atom(
        this: *mut Self,
        min: i32,
        max: i32,
        index: i32,
        quantifier_type: QuantifierType,
    ) -> bool {
        if (*this).pending_empty {
            (*this).pending_empty = false;
            return true;
        }
        let mut atom = TextBuilderBuildAST::pop_last_atom(Self::text_builder(this));
        if !atom.is_null() {
            Self::flush_text(this);
        } else if !SmallVectorZoneAllocator::<*mut Tree, 8>::empty(&raw const (*this).terms.base) {
            atom = *SmallVectorZoneAllocator::<*mut Tree, 8>::back(&raw mut (*this).terms.base);
            SmallVectorZoneAllocator::<*mut Tree, 8>::pop_back(&raw mut (*this).terms.base, 1);
            if ((**(atom as *const *const TreeVtable)).is_lookaround)(atom) {
                // With /u or /v, lookarounds are not quantifiable.
                if Self::is_unicode_mode(this) {
                    return false;
                }
                // Lookbehinds are not quantifiable.
                if matches!(
                    Lookaround::type_(((**(atom as *const *const TreeVtable)).as_lookaround)(atom)),
                    LookaroundType::LOOKBEHIND
                ) {
                    return false;
                }
            }
            if ((**(atom as *const *const TreeVtable)).max_match)(atom) == 0 {
                // Guaranteed to only match an empty string.
                if min == 0 {
                    return true;
                }
                SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back(&raw mut (*this).terms.base, &raw mut atom);
                return true;
            }
        } else {
            // Only call immediately after adding an atom or character!
            unreachable!();
        }
        SmallVectorZoneAllocator::<*mut Tree, 8>::emplace_back_2::<Quantifier>(
            &raw mut (*this).terms.base,
            &mut Zone::make::<Quantifier>(Self::zone(this), Quantifier::new(min, max, quantifier_type, index, atom)),
        );
        true
    }
}

/// Zero-storage Builder specialization for syntax verification mode
/// (ParseMode::VerifySyntax). Discards AST node construction while maintaining
/// state flags necessary for syntax rules (e.g. tracking quantifiers following
/// lookaround assertions).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderVerifySyntax {
    /// State tracking to validate quantifier restrictions on lookaround assertions
    /// during syntax verification (ParseMode::VerifySyntax) when AST terms are
    /// not stored.
    pub last_term_is_lookaround: bool,
    pub last_lookaround_type: LookaroundType,
    pub flags: FlagsPropertyHandlerFlags,
}

impl BuilderVerifySyntax {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, flags: FlagsPropertyHandlerFlags) -> Self {
        Self { last_term_is_lookaround: false, last_lookaround_type: LookaroundType::LOOKAHEAD, flags }
    }

    #[inline]
    pub unsafe fn add_character(this: *mut Self, character: u16) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_unicode_character(this: *mut Self, character: u32) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_empty(this: *mut Self) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_class_ranges(this: *mut Self, cc: *mut ClassRanges) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_atom(this: *mut Self, term: *mut Tree) {
        if !term.is_null() && ((**(term as *const *const TreeVtable)).is_empty)(term) {
            Self::add_empty(this);
            return;
        }
        // Use add_lookaround in verify_syntax mode instead of AddAtom for
        // lookarounds.
        (*this).last_term_is_lookaround = false;
    }

    #[inline]
    pub unsafe fn add_lookaround(this: *mut Self, type_: LookaroundType) {
        (*this).last_term_is_lookaround = true;
        (*this).last_lookaround_type = type_;
    }

    #[inline]
    pub unsafe fn add_term(this: *mut Self, term: *mut Tree) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_assertion(this: *mut Self, assert_: *mut Tree) { (*this).last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn new_alternative(this: *mut Self) { (*this).last_term_is_lookaround = false; }

    /// Used during syntax verification (ParseMode::VerifySyntax) to enforce
    /// spec-compliant quantifier restrictions on lookaround assertions without AST
    /// node allocations. Lookbehinds are never quantifiable, and lookaheads are
    /// non-quantifiable in unicode mode (/u or /v).
    #[inline]
    pub unsafe fn add_quantifier_to_atom(
        this: *mut Self,
        min: i32,
        max: i32,
        index: i32,
        type_: QuantifierType,
    ) -> bool {
        if (*this).last_term_is_lookaround {
            if (*this).is_unicode_mode() {
                return false;
            }
            if matches!((*this).last_lookaround_type, LookaroundType::LOOKBEHIND) {
                return false;
            }
        }
        (*this).last_term_is_lookaround = false;
        true
    }

    #[inline]
    pub unsafe fn to_regexp(this: *mut Self) -> *mut Tree { std::ptr::null_mut::<Tree>() }

    #[inline]
    pub unsafe fn flags(self) -> FlagsPropertyHandlerFlags { self.flags }

    #[inline]
    pub unsafe fn dotall(self) -> bool { is_dot_all(self.flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(self) -> bool { is_unicode(self.flags) || is_unicode_sets(self.flags) }
}

pub trait AddEmpty: Sized {
    unsafe fn add_empty(this: *mut Self);
}

impl AddEmpty for BuilderVerifySyntax {
    #[inline(always)]
    unsafe fn add_empty(this: *mut Self) { BuilderVerifySyntax::add_empty(this) }
}

pub trait AddAtom: Sized {
    unsafe fn add_atom(this: *mut Self, term: *mut Tree);
}

impl AddAtom for BuilderVerifySyntax {
    #[inline(always)]
    unsafe fn add_atom(this: *mut Self, term: *mut Tree) { BuilderVerifySyntax::add_atom(this, term) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubexpressionType {
    INITIAL,
    /// All positive values represent captures.
    CAPTURE,
    POSITIVE_LOOKAROUND,
    NEGATIVE_LOOKAROUND,
    __GROUPING,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserState<const MODE: i32, T = BuilderBuildAST> {
    /// Linked list implementation of stack of states.
    pub previous_state: *mut ParserState<MODE, T>,
    /// Builder for the stored disjunction.
    pub builder: T,
    /// Stored disjunction type (capture, look-ahead or grouping), if any.
    pub group_type: SubexpressionType,
    /// Stored read direction.
    pub lookaround_type: LookaroundType,
    /// Stored disjunction's capture index (if any).
    pub disjunction_capture_index: i32,
    /// Stored capture name (if any).
    pub capture_name: *const ZoneVector<u16>,
    /// List of Intervals of (named) capture indices [from, to] that are not
    /// participating in the current state (i.e. they cannot match).
    /// Capture indices are not participating if they were created in a different
    /// alternative.
    pub non_participating_capture_group_intervals: SmallZoneVector<Interval, 1>,
}

impl ParserState<{ ParseMode::BuildAST as i32 }> {
    /// Push a state on the stack.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        (*this).previous_state = previous_state;
        BuilderBuildAST::construct(&raw mut (*this).builder, zone, flags);
        (*this).group_type = group_type;
        (*this).lookaround_type = lookaround_type;
        (*this).disjunction_capture_index = disjunction_capture_index;
        (*this).capture_name = capture_name;
        SmallZoneVector::<Interval, 1>::construct::<{ INLINE_SIZE_1 }>(
            &raw mut (*this).non_participating_capture_group_intervals,
            zone,
        );
        if !previous_state.is_null() {
            SmallVectorZoneAllocator::<Interval, 1>::insert(
                &raw mut (*this).non_participating_capture_group_intervals.base,
                SmallVectorZoneAllocator::<Interval, 1>::begin(
                    &raw mut (*this).non_participating_capture_group_intervals.base,
                ),
                &raw const (*previous_state).non_participating_capture_group_intervals,
            );
        }
    }
}

impl ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        (*this).previous_state = previous_state;
        (*this).builder = BuilderVerifySyntax::new(zone, flags);
        (*this).group_type = group_type;
        (*this).lookaround_type = lookaround_type;
        (*this).disjunction_capture_index = disjunction_capture_index;
        (*this).capture_name = capture_name;
        SmallZoneVector::<Interval, 1>::construct::<{ INLINE_SIZE_1 }>(
            &raw mut (*this).non_participating_capture_group_intervals,
            zone,
        );
        if !previous_state.is_null() {
            SmallVectorZoneAllocator::<Interval, 1>::insert(
                &raw mut (*this).non_participating_capture_group_intervals.base,
                SmallVectorZoneAllocator::<Interval, 1>::begin(
                    &raw mut (*this).non_participating_capture_group_intervals.base,
                ),
                &raw const (*previous_state).non_participating_capture_group_intervals,
            );
        }
    }
}

impl<const MODE: i32, T: Copy> ParserState<MODE, T> {
    /// Parser state of containing expression, if any.
    #[inline]
    pub unsafe fn previous_state(this: *const Self) -> *mut Self { (*this).previous_state }

    #[inline]
    pub unsafe fn is_subexpression(this: *mut Self) -> bool { !(*this).previous_state.is_null() }

    /// Builder building this regexp's AST.
    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut T { &raw mut (*this).builder }

    /// Type of regexp being parsed (parenthesized group or entire regexp).
    #[inline]
    pub unsafe fn group_type(this: *const Self) -> SubexpressionType { (*this).group_type }

    /// Lookahead or Lookbehind.
    #[inline]
    pub unsafe fn lookaround_type(this: *const Self) -> LookaroundType { (*this).lookaround_type }

    /// Index in captures array of first capture in this sub-expression, if any.
    /// Also the capture index of this sub-expression itself, if group_type
    /// is CAPTURE.
    #[inline]
    pub unsafe fn capture_index(this: *const Self) -> i32 { (*this).disjunction_capture_index }

    /// The name of the current sub-expression, if group_type is CAPTURE. Only
    /// used for named captures.
    #[inline]
    pub unsafe fn capture_name(this: *const Self) -> *const ZoneVector<u16> { (*this).capture_name }

    #[inline]
    pub unsafe fn non_participating_capture_group_intervals(this: *const Self) -> *const SmallZoneVector<Interval, 1> {
        &raw const (*this).non_participating_capture_group_intervals
    }

    #[inline]
    pub unsafe fn is_named_capture(this: *const Self) -> bool { !(*this).capture_name.is_null() }

    /// Check whether the parser is inside a capture group with the given index.
    #[inline]
    pub unsafe fn is_inside_capture_group(this: *const Self, index: i32) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if !matches!(Self::group_type(s), SubexpressionType::CAPTURE) {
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
    pub unsafe fn is_inside_capture_group_u16(this: *const Self, name: *const ZoneVector<u16>) -> bool {
        let mut s = this;
        while !s.is_null() {
            'next: {
                if Self::capture_name(s).is_null() {
                    break 'next;
                }
                if eq(Self::capture_name(s), name) {
                    return true;
                }
            }
            s = Self::previous_state(s);
        }
        false
    }

    #[inline]
    pub unsafe fn new_alternative(this: *mut Self, captures_started: i32) {
        // Nothing to do if there were no new captures started before the
        // alternative.
        if Self::capture_index(this) == captures_started {
            return;
        }
        // +1 to create a closed interval (capture_index() is exclusive).
        let from = Self::capture_index(this).wrapping_add(1);
        let to = captures_started;
        // Extend the last interval if we increase its range by exactly 1.
        if !SmallVectorZoneAllocator::<Interval, 1>::empty(
            Self::non_participating_capture_group_intervals(this) as *const SmallVectorZoneAllocator<Interval, 1>
        ) && (*SmallVectorZoneAllocator::<Interval, 1>::back_const(Self::non_participating_capture_group_intervals(
            this,
        )
            as *const SmallVectorZoneAllocator<Interval, 1>))
        .to()
        .wrapping_add(1)
            == to
        {
            let interval = SmallVectorZoneAllocator::<Interval, 1>::back(
                &raw mut (*this).non_participating_capture_group_intervals.base,
            );
            *interval = Interval::union_(interval, Interval::with_from(from, to));
        } else {
            SmallVectorZoneAllocator::<Interval, 1>::push_back(
                &raw mut (*this).non_participating_capture_group_intervals.base,
                Interval::with_from(from, to),
            );
        }
    }
}

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    );
}

impl Construct for ParserState<{ ParseMode::BuildAST as i32 }> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        <ParserState<{ ParseMode::BuildAST as i32 }>>::construct(
            this,
            previous_state,
            group_type,
            lookaround_type,
            disjunction_capture_index,
            capture_name,
            flags,
            zone,
        )
    }
}

impl Construct for ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        previous_state: *mut Self,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: *const ZoneVector<u16>,
        flags: FlagsPropertyHandlerFlags,
        zone: *mut Zone,
    ) {
        ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::construct(
            this,
            previous_state,
            group_type,
            lookaround_type,
            disjunction_capture_index,
            capture_name,
            flags,
            zone,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl<CharT, const MODE: i32> {
    pub no_gc: PerThreadAssertScopeEmpty<false>,
    pub zone: *mut Zone,
    pub error: Error,
    pub error_pos: i32,
    pub captures: *mut ZoneList<*mut Capture>,
    /// Maps capture names to a list of capture indices with this name.
    pub named_captures: *mut ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<CharT, MODE>>,
    pub named_back_references: *mut ZoneList<*mut BackReference>,
    pub input: *const CharT,
    pub input_length: i32,
    pub current: u32,
    pub flags: FlagsPropertyHandlerFlags,
    /// Force parser to act as if unicode were set.
    pub force_unicode: bool,
    pub next_pos: i32,
    pub captures_started: i32,
    /// Only valid after we have scanned for captures.
    pub capture_count: i32,
    pub quantifier_count: i32,
    /// Only valid after we have scanned for lookbehinds.
    pub lookaround_count: i32,
    pub has_more: bool,
    pub simple: bool,
    pub contains_anchor: bool,
    pub is_scanned_for_captures: bool,
    /// Only valid after we have scanned for captures.
    pub has_named_captures: bool,
    pub failed: bool,
    pub stack_limit: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaptureNameLess<CharT, const MODE: i32> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CharT>,
}

impl<CharT: Copy, const MODE: i32> CaptureNameLess<CharT, MODE> {
    #[inline]
    pub unsafe fn call(self, lhs: *const Capture, rhs: *const Capture) -> bool {
        lt(Capture::name(lhs), Capture::name(rhs))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForceUnicodeScope<CharT, const MODE: i32> {
    pub parser: *mut ParserImpl<CharT, MODE>,
}

impl<CharT: Copy, const MODE: i32> ForceUnicodeScope<CharT, MODE> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserImpl<CharT, MODE>) -> Self {
        let this = Self { parser };
        (*this.parser).force_unicode = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).parser).force_unicode = false; }
}

impl<CharT: Copy, const MODE: i32> rt::Destroy for ForceUnicodeScope<CharT, MODE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForceUnicodeScope<CharT, MODE>) { ForceUnicodeScope::<CharT, MODE>::destroy(this) }
}

impl<CharT: Copy> ParserImpl<CharT, { ParseMode::BuildAST as i32 }> {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(this: *const Self) -> bool {
        Self::is_unicode_mode(this) && Self::ignore_case(this)
    }

    /// Reports whether the pattern might be used as a literal search string.
    /// Only use if the result of the parse is a single atom node.
    #[inline]
    pub unsafe fn simple(this: *const Self) -> bool { (*this).simple }

    #[inline]
    pub unsafe fn contains_anchor(this: *const Self) -> bool { (*this).contains_anchor }

    /// Pattern ::
    ///   Disjunction
    pub unsafe fn parse_pattern(this: *mut Self) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        let result = Self::parse_disjunction(this);
        if (*this).failed {
            return std::ptr::null_mut::<Tree>();
        }
        Self::patch_named_back_references(this);
        if (*this).failed {
            return std::ptr::null_mut::<Tree>();
        }
        // If the result of parsing is a literal string atom, and it has the
        // same length as the input, then the atom is identical to the input.
        if ((**(result as *const *const TreeVtable)).is_atom)(result)
            && Atom::length(((**(result as *const *const TreeVtable)).as_atom)(result)) == Self::input_length(this)
        {
            (*this).simple = true;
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
    pub unsafe fn parse_disjunction(this: *mut Self) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        // Used to store current state while parsing subexpressions.
        rt::local!(
            ParserState<{ ParseMode::BuildAST as i32 }>,
            initial_state = <ParserState<{ ParseMode::BuildAST as i32 }>>::construct(
                std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>(),
                SubexpressionType::INITIAL,
                LookaroundType::LOOKAHEAD,
                0,
                std::ptr::null::<ZoneVector<u16>>(),
                Self::flags(this),
                Self::zone(this)
            )
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = <ParserState<{ ParseMode::BuildAST as i32 }>>::builder(initial_state);
        'outer: loop {
            let on = Self::current(this);
            match on {
                END_MARKER => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if <ParserState<{ ParseMode::BuildAST as i32 }>>::is_subexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::report_error(this, Error::UnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return BuilderBuildAST::to_regexp(builder);
                }
                41 /* ')' */ => {
                    if !<ParserState<{ ParseMode::BuildAST as i32 }>>::is_subexpression(state) {
                        return Self::report_error(this, Error::UnmatchedParen);
                    }
                    Self::advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = BuilderBuildAST::to_regexp(builder);
                    let end_capture_index = Self::captures_started(this);
                    let capture_index = <ParserState<{ ParseMode::BuildAST as i32 }>>::capture_index(state);
                    let group_type = <ParserState<{ ParseMode::BuildAST as i32 }>>::group_type(state);
                    // Build result of subexpression.
                    if matches!(group_type, SubexpressionType::CAPTURE) {
                        if <ParserState<{ ParseMode::BuildAST as i32 }>>::is_named_capture(state) {
                            Self::create_named_capture_at_index::<BuilderBuildAST>(this, state, capture_index);
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                        let capture = Self::get_capture(this, capture_index);
                        Capture::set_body(capture, body);
                        body = capture as *mut Tree;
                    } else if matches!(group_type, SubexpressionType::__GROUPING) {
                        body = Zone::make::<Group>(Self::zone(this), Group::new(body, BuilderBuildAST::flags(builder))) as *mut Tree;
                    } else {
                        let is_positive = matches!(group_type, SubexpressionType::POSITIVE_LOOKAROUND);
                        body = Zone::make::<Lookaround>(Self::zone(this), Lookaround::new(body, is_positive, end_capture_index.wrapping_sub(capture_index), capture_index, <ParserState<{ ParseMode::BuildAST as i32 }>>::lookaround_type(state), (*this).lookaround_count)) as *mut Tree;
                        (*this).lookaround_count = (*this).lookaround_count.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = <ParserState<{ ParseMode::BuildAST as i32 }>>::previous_state(state);
                    builder = <ParserState<{ ParseMode::BuildAST as i32 }>>::builder(state);
                    (*this).flags = BuilderBuildAST::flags(builder);
                    BuilderBuildAST::add_atom(builder, body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::advance(this);
                    <ParserState<{ ParseMode::BuildAST as i32 }>>::new_alternative(state, Self::captures_started(this));
                    BuilderBuildAST::new_alternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::report_error(this, Error::NothingToRepeat),
                94 /* '^' */ => {
                    Self::advance(this);
                    let assertion = Zone::make::<Assertion>(Self::zone(this), Assertion::new(if BuilderBuildAST::multiline(builder) { AssertionType::START_OF_LINE } else { AssertionType::START_OF_INPUT }));
                    BuilderBuildAST::add_assertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::advance(this);
                    let mut assertion_type: AssertionType = if BuilderBuildAST::multiline(builder) { AssertionType::END_OF_LINE } else { AssertionType::END_OF_INPUT };
                    let assertion = Zone::make::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                    BuilderBuildAST::add_assertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::advance(this);
                    let ranges = Zone::make::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::new(2, Self::zone(this)));
                    if BuilderBuildAST::dotall(builder) {
                        // Everything.
                        CharacterRange::add_class_escape(standard_character_set::EVERYTHING, ranges, false, Self::zone(this));
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::add_class_escape(standard_character_set::NOT_LINE_TERMINATOR, ranges, false, Self::zone(this));
                    }
                    let cc = Zone::make_class_ranges(Self::zone(this), Self::zone(this), ranges, FlagsFooEnum::new());
                    BuilderBuildAST::add_class_ranges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::parse_open_parenthesis(this, state);
                    if (*this).failed {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = <ParserState<{ ParseMode::BuildAST as i32 }>>::builder(state);
                    (*this).flags = BuilderBuildAST::flags(builder);
                    continue;
                }
                91 /* '[' */ => {
                    let cc = Self::parse_character_class(this, builder);
                    if (*this).failed {
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ((**(cc.tree as *const *const TreeVtable)).is_class_ranges)(cc.tree) {
                        BuilderBuildAST::add_class_ranges(builder, ((**(cc.tree as *const *const TreeVtable)).as_class_ranges)(cc.tree));
                    } else {
                        BuilderBuildAST::add_term(builder, cc.tree);
                    }
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::next(this);
                    if (*V8_FLAGS.p()).js_regexp_buffer_boundaries.to_bool() && Self::is_unicode_mode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = AssertionType::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = AssertionType::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = AssertionType::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = AssertionType::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::advance_with_dist(this, 2);
                            let assertion = Zone::make::<Assertion>(Self::zone(this), Assertion::new(assertion_type));
                            BuilderBuildAST::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        END_MARKER => return Self::report_error(this, Error::EscapeAtEndOfPattern),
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
                        //  if (try_parse_character_class_escape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::parse_back_reference_index(this, &raw mut index);
                                if (*this).failed {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if <ParserState<{ ParseMode::BuildAST as i32 }>>::is_inside_capture_group(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        BuilderBuildAST::add_empty(builder);
                                    } else {
                                        let capture = Self::get_capture(this, index);
                                        let atom = Zone::make::<BackReference>(Self::zone(this), BackReference::with_capture(capture, Self::zone(this))) as *mut Tree;
                                        BuilderBuildAST::add_atom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::is_unicode_mode(this) {
                                    return Self::report_error(this, Error::InvalidEscape);
                                }
                                let first_digit = Self::next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    BuilderBuildAST::add_character(builder, first_digit as u16);
                                    Self::advance_with_dist(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::advance(this);
                            if Self::is_unicode_mode(this) && Self::next(this) >= b'0' as u32 && Self::next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::report_error(this, Error::InvalidDecimalEscape);
                            }
                            let octal = Self::parse_octal_literal(this);
                            BuilderBuildAST::add_character(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::advance_with_dist(this, 2);
                            let assertion = Zone::make::<Assertion>(Self::zone(this), Assertion::new(AssertionType::BOUNDARY));
                            BuilderBuildAST::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::advance_with_dist(this, 2);
                            let assertion = Zone::make::<Assertion>(Self::zone(this), Assertion::new(AssertionType::NON_BOUNDARY));
                            BuilderBuildAST::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::next(this);
                            let ranges = Zone::make::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::new(2, Self::zone(this)));
                            let parsed_character_class_escape = Self::try_parse_character_class_escape(this, next, InClassEscapeState::NotInClass, ranges, std::ptr::null_mut::<ZoneMapTree>(), Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc = Zone::make_class_ranges(Self::zone(this), Self::zone(this), ranges, FlagsFooEnum::new());
                                BuilderBuildAST::add_class_ranges(builder, cc);
                            } else {
                                check!(!Self::is_unicode_mode(this), c"!IsUnicodeMode()");
                                Self::advance_with_dist(this, 2);
                                BuilderBuildAST::add_character(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::next(this);
                            let ranges = Zone::make::<ZoneList<CharacterRange>>(Self::zone(this), ZoneList::<CharacterRange>::new(2, Self::zone(this)));
                            let mut strings: *mut ZoneMapTree = std::ptr::null_mut::<ZoneMapTree>();
                            if Self::unicode_sets(this) {
                                strings = Zone::make_zone::<ZoneMapTree>(Self::zone(this), Self::zone(this));
                            }
                            let parsed_character_class_escape = Self::try_parse_character_class_escape(this, next, InClassEscapeState::NotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents(this));
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = if Self::unicode_sets(this) { Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree } else { Zone::make_class_ranges(Self::zone(this), Self::zone(this), ranges, FlagsFooEnum::new()) as *mut Tree };
                                BuilderBuildAST::add_term(builder, term);
                            } else {
                                check!(!Self::is_unicode_mode(this), c"!IsUnicodeMode()");
                                Self::advance_with_dist(this, 2);
                                BuilderBuildAST::add_character(builder, next as u16);  // IdentityEscape.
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
                                let has_named_captures = Self::has_named_captures(this, InClassEscapeState::NotInClass);
                                if (*this).failed {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::is_unicode_mode(this) || has_named_captures {
                                    Self::advance_with_dist(this, 2);
                                    Self::parse_named_back_reference::<BuilderBuildAST>(this, builder, state);
                                    if (*this).failed {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::parse_character_escape(this, InClassEscapeState::NotInClass);
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            BuilderBuildAST::add_unicode_character(builder, c);
                        }
                    }
                }
                _ => {
                    if on == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::parse_interval_quantifier(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::report_error(this, Error::NothingToRepeat);
                        }
                    }
                    if matches!(on, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::is_unicode_mode(this) {
                            return Self::report_error(this, Error::LoneQuantifierBrackets);
                        }
                    }
                    BuilderBuildAST::add_unicode_character(builder, Self::current(this));
                    Self::advance(this);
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
                    max = Tree::INFINITY;
                    Self::advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::INFINITY;
                    Self::advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::parse_interval_quantifier(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::report_error(this, Error::RangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::is_unicode_mode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::report_error(this, Error::IncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = QuantifierType::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = QuantifierType::NON_GREEDY;
                Self::advance(this);
            } else if FlagValues::REGEXP_POSSESSIVE_QUANTIFIER.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = QuantifierType::POSSESSIVE;
                Self::advance(this);
            }
            if !BuilderBuildAST::add_quantifier_to_atom(builder, min, max, (*this).quantifier_count, quantifier_type) {
                return Self::report_error(this, Error::InvalidQuantifier);
            }
            (*this).quantifier_count = (*this).quantifier_count.wrapping_add(1);
        }
    }

    pub unsafe fn parse_open_parenthesis(
        this: *mut Self,
        state: *mut ParserState<{ ParseMode::BuildAST as i32 }>,
    ) -> *mut ParserState<{ ParseMode::BuildAST as i32 }>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut lookaround_type = <ParserState<{ ParseMode::BuildAST as i32 }>>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = SubexpressionType::CAPTURE;
        let mut flags = BuilderBuildAST::flags(<ParserState<{ ParseMode::BuildAST as i32 }>>::builder(state));
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = FlagsPropertyHandlerFlags::new_2();
        Self::advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::next(this);
                match next {
                    45 /* '-' */ => {
                        Self::advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::report_error(this, Error::MultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::advance(this);
                        parsing_modifiers = true;
                        let flag = *optional::<i32>::value_mut_3(&mut try_flag_from_char(next as i8));
                        if bitand_4::<Flag, i32>(modifiers, flag).to_i32() != 0 {
                            Self::report_error(this, Error::RepeatedFlag);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                        }
                        FlagsPropertyHandlerFlags::bitor_assign(&raw mut modifiers, flag);
                        FlagsPropertyHandlerFlags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::advance_with_dist(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = SubexpressionType::__GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::advance_with_dist(this, 2);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::advance_with_dist(this, 2);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::advance(this);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                        }
                        if Self::next(this) == b'=' as u32 {
                            Self::advance_with_dist(this, 2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::next(this) == b'!' as u32 {
                            Self::advance_with_dist(this, 2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures = true;
                        Self::advance(this);
                    }
                    _ => {
                        Self::report_error(this, Error::InvalidGroup);
                        return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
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
                Self::report_error(this, Error::InvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
            }
        }
        if matches!(subexpr_type, SubexpressionType::CAPTURE) {
            if (*this).captures_started >= RegExpMacroAssembler::MAX_CAPTURES {
                Self::report_error(this, Error::TooManyCaptures);
                return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
            }
            (*this).captures_started = (*this).captures_started.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::parse_capture_group_name(this);
                if (*this).failed {
                    return std::ptr::null_mut::<ParserState<{ ParseMode::BuildAST as i32 }>>();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::make_parser_state::<{ ParseMode::BuildAST as i32 }, BuilderBuildAST>(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    /// After the initial parsing pass, patch corresponding Capture objects
    /// into all RegExpBackReferences. This is done after initial parsing in order
    /// to avoid complicating cases in which references comes before the capture.
    pub unsafe fn patch_named_back_references(this: *mut Self) {
        if (*this).named_back_references.is_null() {
            return;
        }
        if (*this).named_captures.is_null() {
            Self::report_error(this, Error::InvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < ZoneList::<*mut BackReference>::length((*this).named_back_references) {
            let ref_ = *ZoneList::<*mut BackReference>::at((*this).named_back_references, i);
            // Capture used to search the named_captures by name, index of the
            // capture is never used.
            let search_capture = Zone::make::<Capture>(Self::zone(this), Capture::new(INVALID_INDEX));
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = MapPairZoneAllocator::<
                *mut Capture,
                *mut ZoneList<i32>,
                CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
            >::find(
                (*this).named_captures
                    as *mut MapPairZoneAllocator<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                        __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                    >,
                &raw const search_capture,
            );
            if map::eq::<*mut Capture, *mut ZoneList<i32>, __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>>(
                capture_it,
                MapPairZoneAllocator::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >::end(
                    (*this).named_captures
                        as *mut MapPairZoneAllocator<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                        >,
                ),
            ) {
                Self::report_error(this, Error::InvalidNamedCaptureReference);
                return;
            }
            let range = (*__map_iterator::<TreeIteratorI32ZoneListPtr>::arrow(&raw const capture_it)).second;
            for index in rt::values(ZoneList::<i32>::begin(range), ZoneList::<i32>::end(range)) {
                BackReference::add_capture(ref_, Self::get_capture(this, index), Self::zone(this));
            }
            i += 1;
        }
    }

    pub unsafe fn get_named_captures(this: *mut Self) -> *mut ZoneVector<*mut Capture> {
        if (*this).named_captures.is_null() {
            return std::ptr::null_mut::<ZoneVector<*mut Capture>>();
        }
        let flattened_named_captures =
            Zone::make::<ZoneVector<*mut Capture>>(Self::zone(this), ZoneVector::<*mut Capture>::new(Self::zone(this)));
        let mut begin = MapPairZoneAllocator::<
            *mut Capture,
            *mut ZoneList<i32>,
            CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
        >::begin(
            (*this).named_captures
                as *mut MapPairZoneAllocator<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >,
        );
        let end = MapPairZoneAllocator::<
            *mut Capture,
            *mut ZoneList<i32>,
            CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
        >::end(
            (*this).named_captures
                as *mut MapPairZoneAllocator<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, { ParseMode::BuildAST as i32 }>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >,
        );
        while ne::<*mut Capture, *mut ZoneList<i32>, __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>>(
            begin, end,
        ) {
            let capture = *__map_iterator::<TreeIteratorI32ZoneListPtr>::deref(&raw const begin);
            for index in rt::values(ZoneList::<i32>::begin(capture.second), ZoneList::<i32>::end(capture.second)) {
                ZoneVector::<*mut Capture>::push_back_move(
                    flattened_named_captures,
                    &mut Self::get_capture(this, index),
                );
            }
            __map_iterator::<TreeIteratorI32ZoneListPtr>::inc(&raw mut begin);
        }
        flattened_named_captures
    }

    pub unsafe fn add_property_class_range(
        this: *mut Self,
        add_to_ranges: *mut ZoneList<CharacterRange>,
        add_to_strings: *mut ZoneMapTree,
        negate: bool,
        name_1: *const ZoneVector<i8>,
        name_2: *const ZoneVector<i8>,
    ) -> ClassSetResultBuildAST {
        if ZoneVector::<i8>::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector::<i8>::data_const(name_1);
            let result = lookup_property_value_name_build_ast(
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
            if lookup_special_property_value_name_build_ast(
                name,
                add_to_ranges,
                negate,
                Self::flags(this),
                Self::zone(this),
            ) {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_get_property_enum_78(name);
            if !is_supported_binary_property(property, Self::unicode_sets(this)) {
                return ClassSetResultBuildAST::failure();
            }
            if !is_exact_property_alias(name, property) {
                return ClassSetResultBuildAST::failure();
            }
            // Negation of properties with strings is not allowed.
            // See
            // https://tc39.es/ecma262/#sec-static-semantics-maycontainstrings
            if negate && is_binary_property_of_strings(property) {
                return ClassSetResultBuildAST::failure();
            }
            if Self::unicode_sets(this) {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                lookup_property_value_name_build_ast(
                    property,
                    c"Y".as_ptr(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            } else {
                lookup_property_value_name_build_ast(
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
            let mut property = u_get_property_enum_78(property_name);
            if !is_exact_property_alias(property_name, property) {
                return ClassSetResultBuildAST::failure();
            }
            if property == UCHAR_GENERAL_CATEGORY {
                // We want to allow aggregate value names such as "Letter".
                property = UCHAR_GENERAL_CATEGORY_MASK;
            } else if property != UCHAR_SCRIPT && property != UCHAR_SCRIPT_EXTENSIONS {
                return ClassSetResultBuildAST::failure();
            }
            lookup_property_value_name_build_ast(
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

    /// https://tc39.es/ecma262/#prod-ClassRanges
    pub unsafe fn parse_class_ranges(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::parse_class_escape(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(char_1), Self::zone(this));
                    }
                    ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'-' as u32), Self::zone(this));
                    break;
                }
                Self::parse_class_escape(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::is_unicode_mode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::report_error(this, Error::InvalidCharacterClass);
                    }
                    if !is_class_1 {
                        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(char_1), Self::zone(this));
                    }
                    ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(b'-' as u32), Self::zone(this));
                    if !is_class_2 {
                        ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(char_2), Self::zone(this));
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::report_error(this, Error::OutOfOrderCharacterClass);
                }
                ZoneList::<CharacterRange>::add(ranges, &CharacterRange::range(char_1, char_2), Self::zone(this));
            } else if !is_class_1 {
                ZoneList::<CharacterRange>::add(ranges, &CharacterRange::singleton(char_1), Self::zone(this));
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    /// Parse inside a class. Either add escaped class to the range, or return
    /// false and pass parsed single character through |char_out|.
    /// https://tc39.es/ecma262/#prod-ClassEscape
    pub unsafe fn parse_class_escape(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) where
        Self: ReadNext + ReadNext_2,
    {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::advance(this);
            return;
        }
        let next = Self::next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::advance_with_dist(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::is_unicode_mode(this) {
                    *char_out = next;
                    Self::advance_with_dist(this, 2);
                    return;
                }
            }
            END_MARKER => {
                Self::report_error(this, Error::EscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::try_parse_character_class_escape(
            this,
            next,
            IN_CLASS_ESCAPE,
            ranges,
            std::ptr::null_mut::<ZoneMapTree>(),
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
        *char_out = Self::parse_character_escape(this, IN_CLASS_ESCAPE);
    }

    /// Returns ClassSetResult containing validity and string presence.
    /// https://tc39.es/ecma262/#prod-CharacterClassEscape
    pub unsafe fn try_parse_character_class_escape(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext,
    {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::add_class_escape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                Self::advance_with_dist(this, 2);
                ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::is_unicode_mode(this) {
                    return ClassSetResultBuildAST::failure();
                }
                let negate = next == b'P' as u32;
                Self::advance_with_dist(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::parse_property_class_name(this, &raw mut name_1, &raw mut name_2) {
                    Self::report_error(this, if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultBuildAST::failure();
                }
                let result = Self::add_property_class_range(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::report_error(this, if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultBuildAST::failure();
                }
                result
            }
            _ => ClassSetResultBuildAST::failure(),
        }
    }

    /// Add |string| to |ranges| if length of |string| == 1, otherwise add |string|
    /// to |strings|. Returns true if a string (length != 1) was added.
    pub unsafe fn add_class_string(
        this: *mut Self,
        normalized_string: *mut ZoneList<u32>,
        mut regexp_string: *mut Tree,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
    ) -> bool {
        let is_string = ZoneList::<u32>::length(normalized_string) != 1;
        if !is_string {
            Self::add_maybe_simple_case_folded_range(
                this,
                ranges,
                CharacterRange::singleton(*ZoneList::<u32>::at(normalized_string, 0)),
            );
        } else {
            MapTree::emplace_2::<Vector<u32>, *mut Tree, Vector<u32>, *mut *mut Tree>(
                strings as *mut MapTree,
                &mut ZoneList::<u32>::to_vector(normalized_string),
                &raw mut regexp_string,
            );
        }
        is_string
    }

    /// https://tc39.es/ecma262/#prod-ClassStringDisjunction
    pub unsafe fn parse_class_string_disjunction(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::advance_with_dist(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidEscape), false);
        }
        Self::advance(this);
        let mut string = Zone::make::<ZoneList<u32>>(Self::zone(this), ZoneList::<u32>::new(4, Self::zone(this)));
        rt::local!(
            SmallZoneVector<*mut Tree, 8>,
            string_storage = SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(Self::zone(this))
        );
        rt::local!(
            string_builder = TextBuilderBuildAST::construct(Self::zone(this), string_storage, Self::flags(this))
        );
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::add_class_string(
                    this,
                    string,
                    TextBuilderBuildAST::to_regexp(string_builder),
                    ranges,
                    strings,
                );
                string = Zone::make::<ZoneList<u32>>(Self::zone(this), ZoneList::<u32>::new(4, Self::zone(this)));
                SmallVectorZoneAllocator::<*mut Tree, 8>::clear(
                    string_storage as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
                );
                Self::advance(this);
            } else {
                let mut c = Self::parse_class_set_character(this);
                if (*this).failed {
                    return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_fold_case_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::add_2(string, c, Self::zone(this));
                TextBuilderBuildAST::add_unicode_character(string_builder, c);
            }
        }
        contains_strings |=
            Self::add_class_string(this, string, TextBuilderBuildAST::to_regexp(string_builder), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, parse_class_set_character will
        // report an error.
        Self::advance(this);
        ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSetOperand
    /// Tree returned based on type_out:
    ///  * NestedClass: ClassSetExpression
    ///  * For all other types: ClassSetOperand
    pub unsafe fn parse_class_set_operand(
        this: *mut Self,
        builder: *const BuilderBuildAST,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let ranges = Zone::make::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::new(1, Self::zone(this)),
        );
        let strings = Zone::make_zone::<ZoneMapTree>(Self::zone(this), Self::zone(this));
        let mut character: u32 = 0;
        let mut operand =
            Self::parse_class_set_operand_with_ranges(this, builder, type_out, ranges, strings, &raw mut character);
        if (*this).failed {
            return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
        }
        // ClassSetRange is only used within ClassSetUnion().
        // There are no restrictions for CharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if matches!(*type_out, ClassSetOperandType::ClassSetCharacter) {
                Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::singleton(character));
            }
            operand.tree = Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree;
        }
        operand
    }

    /// https://tc39.es/ecma262/#prod-ClassSetOperand
    /// Based on |type_out| either a tree is returned or
    /// |ranges|/|strings|/|character| modified. If a tree is returned,
    /// ranges/strings are not modified. If |type_out| is NestedClass, a tree of
    /// type ClassSetExpression is returned. If | type_out| is
    /// ClassSetCharacter, |character| is set and nullptr returned. For all other
    /// types, |ranges|/|strings|/|character| is modified and nullptr is returned.
    pub unsafe fn parse_class_set_operand_with_ranges(
        this: *mut Self,
        builder: *const BuilderBuildAST,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
        character: *mut u32,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::next(this);
            if next == b'q' as u32 {
                *type_out = ClassSetOperandType::ClassStringDisjunction;
                return Self::parse_class_string_disjunction(this, ranges, strings);
            }
            let escape_result = Self::try_parse_character_class_escape(
                this,
                next,
                PARSE_CLASS_SET_OPERAND_IN_CLASS_ESCAPE,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents(this),
            );
            if (*this).failed {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = ClassSetOperandType::CharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = ClassSetOperandType::NestedClass;
            return Self::parse_character_class(this, builder);
        }
        *type_out = ClassSetOperandType::ClassSetCharacter;
        c = Self::parse_class_set_character(this);
        if (*this).failed {
            return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false)
    }

    pub unsafe fn add_maybe_simple_case_folded_range(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        new_range: CharacterRange,
    ) {
        if Self::ignore_case(this) {
            let new_ranges = Zone::make::<ZoneList<CharacterRange>>(
                Self::zone(this),
                ZoneList::<CharacterRange>::new(2, Self::zone(this)),
            );
            ZoneList::<CharacterRange>::add(new_ranges, &raw const new_range, Self::zone(this));
            CharacterRange::add_unicode_case_equivalents(new_ranges, Self::zone(this));
            ZoneList::<CharacterRange>::add_all(ranges, new_ranges, Self::zone(this));
        } else {
            ZoneList::<CharacterRange>::add(ranges, &raw const new_range, Self::zone(this));
        }
        CharacterRange::canonicalize(ranges);
    }

    /// https://tc39.es/ecma262/#prod-ClassUnion
    pub unsafe fn parse_class_union(
        this: *mut Self,
        builder: *const BuilderBuildAST,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
        mut ranges: *mut ZoneList<CharacterRange>,
        mut strings: *mut ZoneMapTree,
        mut character: u32,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let operands =
            Zone::make::<ZoneList<*mut Tree>>(Self::zone(this), ZoneList::<*mut Tree>::new(2, Self::zone(this)));
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            ZoneList::<*mut Tree>::add_2(operands, first_operand.tree, Self::zone(this));
        }
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::next(this) == b'-' as u32 {
                    return ClassSetResultBuildAST::new(
                        Self::report_error(this, Error::InvalidClassSetOperation),
                        false,
                    );
                }
                Self::advance(this);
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
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidCharacterClass), false);
                }
                let from = character;
                Self::parse_class_set_operand_with_ranges(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed {
                    return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
                }
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidCharacterClass), false);
                }
                if from > character {
                    return ClassSetResultBuildAST::new(
                        Self::report_error(this, Error::OutOfOrderCharacterClass),
                        false,
                    );
                }
                Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::range(from, character));
                last_type = ClassSetOperandType::ClassSetRange;
            } else {
                if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::singleton(character));
                }
                let operand = Self::parse_class_set_operand_with_ranges(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed {
                    return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= may_contain_strings_build_ast(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
                if !operand.tree.is_null() {
                    if !ZoneList::<CharacterRange>::is_empty(ranges) || !MapTree::empty(strings as *const MapTree) {
                        may_contain_strings |= !MapTree::empty(strings as *const MapTree);
                        ZoneList::<*mut Tree>::add_2(
                            operands,
                            Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree,
                            Self::zone(this),
                        );
                        ranges = Zone::make::<ZoneList<CharacterRange>>(
                            Self::zone(this),
                            ZoneList::<CharacterRange>::new(2, Self::zone(this)),
                        );
                        strings = Zone::make_zone::<ZoneMapTree>(Self::zone(this), Self::zone(this));
                    }
                    ZoneList::<*mut Tree>::add_2(operands, operand.tree, Self::zone(this));
                }
            }
        }
        if !Self::has_more(this) {
            return ClassSetResultBuildAST::new(Self::report_error(this, Error::UnterminatedCharacterClass), false);
        }
        if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
            Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::singleton(character));
        }
        // Add the range we started building as operand.
        if !ZoneList::<CharacterRange>::is_empty(ranges) || !MapTree::empty(strings as *const MapTree) {
            may_contain_strings |= !MapTree::empty(strings as *const MapTree);
            ZoneList::<*mut Tree>::add_2(
                operands,
                Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree,
                Self::zone(this),
            );
        }
        Self::advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = if ZoneList::<*mut Tree>::is_empty(operands) {
            // Return empty expression if no operands were added (e.g. [\P{Any}]
            // produces an empty range).
            ClassSetExpression::empty(Self::zone(this), is_negated) as *mut Tree
        } else {
            Zone::make_class_set_expression(
                Self::zone(this),
                OperationType::Union,
                is_negated,
                may_contain_strings,
                operands,
            ) as *mut Tree
        };
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassIntersection
    pub unsafe fn parse_class_intersection(
        this: *mut Self,
        builder: *const BuilderBuildAST,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let mut may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        let operands =
            Zone::make::<ZoneList<*mut Tree>>(Self::zone(this), ZoneList::<*mut Tree>::new(2, Self::zone(this)));
        ZoneList::<*mut Tree>::add_2(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::next(this) != b'&' as u32 {
                return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidClassSetOperation), false);
            }
            Self::advance_with_dist(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidCharacterInClass), false);
            }
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let operand = Self::parse_class_set_operand(this, builder, &raw mut operand_type);
            if (*this).failed {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= may_contain_strings_build_ast(operand_type, operand);
            ZoneList::<*mut Tree>::add_2(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResultBuildAST::new(Self::report_error(this, Error::UnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        Self::advance(this);
        let tree = Zone::make_class_set_expression(
            Self::zone(this),
            OperationType::Intersection,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSubtraction
    pub unsafe fn parse_class_subtraction(
        this: *mut Self,
        builder: *const BuilderBuildAST,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        let operands =
            Zone::make::<ZoneList<*mut Tree>>(Self::zone(this), ZoneList::<*mut Tree>::new(2, Self::zone(this)));
        ZoneList::<*mut Tree>::add_2(operands, first_operand.tree, Self::zone(this));
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::next(this) != b'-' as u32 {
                return ClassSetResultBuildAST::new(Self::report_error(this, Error::InvalidClassSetOperation), false);
            }
            Self::advance_with_dist(this, 2);
            let mut dummy = ClassSetOperandType::ClassSetCharacter; // unused
            let operand = Self::parse_class_set_operand(this, builder, &raw mut dummy);
            if (*this).failed {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            ZoneList::<*mut Tree>::add_2(operands, operand.tree, Self::zone(this));
        }
        if !Self::has_more(this) {
            return ClassSetResultBuildAST::new(Self::report_error(this, Error::UnterminatedCharacterClass), false);
        }
        Self::advance(this);
        let tree = Zone::make_class_set_expression(
            Self::zone(this),
            OperationType::Subtraction,
            is_negated,
            may_contain_strings,
            operands,
        ) as *mut Tree;
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-CharacterClass
    pub unsafe fn parse_character_class(this: *mut Self, builder: *const BuilderBuildAST) -> ClassSetResultBuildAST
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::advance(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::advance(this);
        }
        let ranges = Zone::make::<ZoneList<CharacterRange>>(
            Self::zone(this),
            ZoneList::<CharacterRange>::new(2, Self::zone(this)),
        );
        if Self::current(this) == b']' as u32 {
            Self::advance(this);
            let tree: *mut Tree = if Self::unicode_sets(this) {
                ClassSetExpression::empty(Self::zone(this), is_negated) as *mut Tree
            } else {
                let mut class_ranges_flags = FlagsFooEnum::new();
                if is_negated {
                    class_ranges_flags = FlagsFooEnum::from_flag(ClassRanges::NEGATED);
                }
                Zone::make_class_ranges(Self::zone(this), Self::zone(this), ranges, class_ranges_flags) as *mut Tree
            };
            return ClassSetResultBuildAST::new(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::parse_class_ranges(this, ranges, Self::add_unicode_case_equivalents(this));
            if (*this).failed {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResultBuildAST::new(Self::report_error(this, Error::UnterminatedCharacterClass), false);
            }
            Self::advance(this);
            let mut character_class_flags = FlagsFooEnum::new();
            if is_negated {
                character_class_flags = FlagsFooEnum::from_flag(ClassRanges::NEGATED);
            }
            if !Self::ignore_case(this) {
                FlagsFooEnum::bitor_assign(&raw mut character_class_flags, ClassRanges::NO_CASE_FOLDING_NEEDED);
            }
            if !Self::is_unicode_mode(this) {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                FlagsFooEnum::bitor_assign(&raw mut character_class_flags, ClassRanges::IS_CERTAINLY_ONE_CODE_POINT);
            }
            let tree =
                Zone::make_class_ranges(Self::zone(this), Self::zone(this), ranges, character_class_flags) as *mut Tree;
            ClassSetResultBuildAST::new(tree, false)
        } else {
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let strings = Zone::make_zone::<ZoneMapTree>(Self::zone(this), Self::zone(this));
            let mut character: u32 = 0;
            let mut operand = Self::parse_class_set_operand_with_ranges(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed {
                return ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::next(this) == b'-' as u32 {
                        if operand.tree.is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::singleton(character));
                            }
                            operand.tree = Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::parse_class_subtraction(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::next(this) == b'&' as u32 {
                        if operand.tree.is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                Self::add_maybe_simple_case_folded_range(this, ranges, CharacterRange::singleton(character));
                            }
                            operand.tree = Zone::make_class_set_operand(Self::zone(this), ranges, strings) as *mut Tree;
                        }
                        return Self::parse_class_intersection(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::parse_class_union(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }

    pub unsafe fn parse(this: *mut Self, result: *mut CompileData) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        let tree = Self::parse_pattern(this);
        if Self::failed(this) {
            (*result).error = (*this).error;
            (*result).error_pos = (*this).error_pos;
            return false;
        }
        (*result).tree = tree;
        let capture_count = Self::captures_started(this);
        (*result).simple =
            ((**(tree as *const *const TreeVtable)).is_atom)(tree) && Self::simple(this) && capture_count == 0;
        (*result).contains_anchor = Self::contains_anchor(this);
        (*result).capture_count = capture_count;
        (*result).named_captures = Self::get_named_captures(this);
        true
    }
}

impl<CharT: Copy> ParserImpl<CharT, { ParseMode::VerifySyntax as i32 }> {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents_2(this: *const Self) -> bool { false }

    pub unsafe fn parse_pattern_2(this: *mut Self) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        let result = Self::parse_disjunction_2(this);
        if (*this).failed {
            return std::ptr::null_mut::<Tree>();
        }
        Self::patch_named_back_references_2(this);
        if (*this).failed {
            return std::ptr::null_mut::<Tree>();
        }
        result
    }

    pub unsafe fn parse_disjunction_2(this: *mut Self) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        // Used to store current state while parsing subexpressions.
        rt::local!(
            initial_state = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::construct(
                std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>(),
                SubexpressionType::INITIAL,
                LookaroundType::LOOKAHEAD,
                0,
                std::ptr::null::<ZoneVector<u16>>(),
                Self::flags(this),
                Self::zone(this)
            )
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder =
            ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::builder(initial_state);
        'outer: loop {
            let on = Self::current(this);
            match on {
                END_MARKER => {
                    if Self::failed(this) {
                        // E.g. the initial Advance failed.
                        return std::ptr::null_mut::<Tree>();
                    }
                    if ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::is_subexpression(state) {
                        // Inside a parenthesized group when hitting end of input.
                        return Self::report_error(this, Error::UnterminatedGroup);
                    }
                    // Parsing completed successfully.
                    return BuilderVerifySyntax::to_regexp(builder);
                }
                41 /* ')' */ => {
                    if !ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::is_subexpression(state) {
                        return Self::report_error(this, Error::UnmatchedParen);
                    }
                    Self::advance(this);
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::capture_index(state);
                    let group_type = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::group_type(state);
                    // Build result of subexpression.
                    if matches!(group_type, SubexpressionType::CAPTURE) {
                        if ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::is_named_capture(state) {
                            Self::create_named_capture_at_index::<BuilderVerifySyntax>(this, state, capture_index);
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                        }
                    } else if !matches!(group_type, SubexpressionType::__GROUPING) {
                        (*this).lookaround_count = (*this).lookaround_count.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::lookaround_type(state);
                    state = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::previous_state(state);
                    builder = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::builder(state);
                    (*this).flags = (*builder).flags();
                    // Lookarounds need special treatment in verify_syntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::VerifySyntax>::add_quantifier_to_atom.
                    if matches!(group_type, SubexpressionType::POSITIVE_LOOKAROUND | SubexpressionType::NEGATIVE_LOOKAROUND) {
                        BuilderVerifySyntax::add_lookaround(builder, prev_lookaround_type);
                    } else {
                        BuilderVerifySyntax::add_atom(builder, std::ptr::null_mut::<Tree>());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    Self::advance(this);
                    ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::new_alternative(state, Self::captures_started(this));
                    BuilderVerifySyntax::new_alternative(builder);
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return Self::report_error(this, Error::NothingToRepeat),
                94 /* '^' */ => {
                    Self::advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    BuilderVerifySyntax::add_assertion(builder, assertion as *mut Tree);
                    Self::set_contains_anchor(this);
                    continue;
                }
                36 /* '$' */ => {
                    Self::advance(this);
                    let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                    BuilderVerifySyntax::add_assertion(builder, assertion as *mut Tree);
                    continue;
                }
                46 /* '.' */ => {
                    Self::advance(this);
                    if (*builder).dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                    BuilderVerifySyntax::add_class_ranges(builder, cc);
                }
                40 /* '(' */ => {
                    state = Self::parse_open_parenthesis_2(this, state);
                    if (*this).failed {
                        return std::ptr::null_mut::<Tree>();
                    }
                    builder = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::builder(state);
                    (*this).flags = (*builder).flags();
                    continue;
                }
                91 /* '[' */ => {
                    Self::parse_character_class_2(this, builder);
                    if (*this).failed {
                        return std::ptr::null_mut::<Tree>();
                    }
                    BuilderVerifySyntax::add_class_ranges(builder, std::ptr::null_mut::<ClassRanges>());
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = Self::next(this);
                    if (*V8_FLAGS.p()).js_regexp_buffer_boundaries.to_bool() && Self::is_unicode_mode(this) {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = AssertionType::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = AssertionType::START_OF_INPUT;
                                Self::set_contains_anchor(this);
                            }
                            122 /* 'z' */ => {
                                assertion_type = AssertionType::END_OF_INPUT;
                            }
                            90 /* 'Z' */ => {
                                assertion_type = AssertionType::END_OF_BUFFER;
                            }
                            _ => {
                                is_buffer_boundary_assertion = false;
                            }
                        }
                        if is_buffer_boundary_assertion {
                            Self::advance_with_dist(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            BuilderVerifySyntax::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                    }
                    match escaped_char {
                        END_MARKER => return Self::report_error(this, Error::EscapeAtEndOfPattern),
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
                        //  if (try_parse_character_class_escape(...)) return;
                        //  if (TryParseCharacterEscape(...)) return;
                        //  if (TryParseGroupName(...)) return;
                        49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 48 /* '0' */ => 'switch: {
                            if matches!(escaped_char, 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */) {
                                let mut index: i32 = 0;
                                let is_backref = Self::parse_back_reference_index(this, &raw mut index);
                                if (*this).failed {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if is_backref {
                                    if ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::is_inside_capture_group(state, index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        BuilderVerifySyntax::add_empty(builder);
                                    } else {
                                        let atom: *mut Tree = std::ptr::null_mut::<Tree>();
                                        BuilderVerifySyntax::add_atom(builder, atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if Self::is_unicode_mode(this) {
                                    return Self::report_error(this, Error::InvalidEscape);
                                }
                                let first_digit = Self::next(this);
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    BuilderVerifySyntax::add_character(builder, first_digit as u16);
                                    Self::advance_with_dist(this, 2);
                                    break 'switch;
                                }
                            }
                            Self::advance(this);
                            if Self::is_unicode_mode(this) && Self::next(this) >= b'0' as u32 && Self::next(this) <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return Self::report_error(this, Error::InvalidDecimalEscape);
                            }
                            let octal = Self::parse_octal_literal(this);
                            BuilderVerifySyntax::add_character(builder, octal as u16);
                        }
                        98 /* 'b' */ => {
                            Self::advance_with_dist(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            BuilderVerifySyntax::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        66 /* 'B' */ => {
                            Self::advance_with_dist(this, 2);
                            let assertion: *mut Assertion = std::ptr::null_mut::<Assertion>();
                            BuilderVerifySyntax::add_assertion(builder, assertion as *mut Tree);
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = Self::next(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let parsed_character_class_escape = Self::try_parse_character_class_escape_2(this, next, InClassEscapeState::NotInClass, ranges, std::ptr::null_mut::<ZoneMapTree>(), Self::zone(this), Self::add_unicode_case_equivalents_2(this));
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let cc: *mut ClassRanges = std::ptr::null_mut::<ClassRanges>();
                                BuilderVerifySyntax::add_class_ranges(builder, cc);
                            } else {
                                check!(!Self::is_unicode_mode(this), c"!IsUnicodeMode()");
                                Self::advance_with_dist(this, 2);
                                BuilderVerifySyntax::add_character(builder, next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = Self::next(this);
                            let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
                            let strings: *mut ZoneMapTree = std::ptr::null_mut::<ZoneMapTree>();
                            let parsed_character_class_escape = Self::try_parse_character_class_escape_2(this, next, InClassEscapeState::NotInClass, ranges, strings, Self::zone(this), Self::add_unicode_case_equivalents_2(this));
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            if parsed_character_class_escape.success {
                                let term: *mut Tree = std::ptr::null_mut::<Tree>();
                                BuilderVerifySyntax::add_term(builder, term);
                            } else {
                                check!(!Self::is_unicode_mode(this), c"!IsUnicodeMode()");
                                Self::advance_with_dist(this, 2);
                                BuilderVerifySyntax::add_character(builder, next as u16);  // IdentityEscape.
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
                                let has_named_captures = Self::has_named_captures(this, InClassEscapeState::NotInClass);
                                if (*this).failed {
                                    return std::ptr::null_mut::<Tree>();
                                }
                                if Self::is_unicode_mode(this) || has_named_captures {
                                    Self::advance_with_dist(this, 2);
                                    Self::parse_named_back_reference::<BuilderVerifySyntax>(this, builder, state);
                                    if (*this).failed {
                                        return std::ptr::null_mut::<Tree>();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = Self::parse_character_escape(this, InClassEscapeState::NotInClass);
                            if (*this).failed {
                                return std::ptr::null_mut::<Tree>();
                            }
                            BuilderVerifySyntax::add_unicode_character(builder, c);
                        }
                    }
                }
                _ => {
                    if on == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = Self::parse_interval_quantifier(this, &raw mut dummy, &raw mut dummy);
                        if (*this).failed {
                            return std::ptr::null_mut::<Tree>();
                        }
                        if parsed {
                            return Self::report_error(this, Error::NothingToRepeat);
                        }
                    }
                    if matches!(on, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if Self::is_unicode_mode(this) {
                            return Self::report_error(this, Error::LoneQuantifierBrackets);
                        }
                    }
                    BuilderVerifySyntax::add_unicode_character(builder, Self::current(this));
                    Self::advance(this);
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
                    max = Tree::INFINITY;
                    Self::advance(this);
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::INFINITY;
                    Self::advance(this);
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    Self::advance(this);
                }
                123 /* '{' */ => 'switch: {
                    if Self::parse_interval_quantifier(this, &raw mut min, &raw mut max) {
                        if max < min {
                            return Self::report_error(this, Error::RangeOutOfOrder);
                        }
                        break 'switch;
                    } else if Self::is_unicode_mode(this) {
                        // Incomplete quantifiers are not allowed.
                        return Self::report_error(this, Error::IncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = QuantifierType::GREEDY;
            if Self::current(this) == b'?' as u32 {
                quantifier_type = QuantifierType::NON_GREEDY;
                Self::advance(this);
            } else if FlagValues::REGEXP_POSSESSIVE_QUANTIFIER.to_bool() && Self::current(this) == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = QuantifierType::POSSESSIVE;
                Self::advance(this);
            }
            if !BuilderVerifySyntax::add_quantifier_to_atom(
                builder,
                min,
                max,
                (*this).quantifier_count,
                quantifier_type,
            ) {
                return Self::report_error(this, Error::InvalidQuantifier);
            }
            (*this).quantifier_count = (*this).quantifier_count.wrapping_add(1);
        }
    }

    pub unsafe fn parse_open_parenthesis_2(
        this: *mut Self,
        state: *mut ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>,
    ) -> *mut ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut lookaround_type =
            ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::lookaround_type(state);
        let mut is_named_capture = false;
        let mut capture_name: *const ZoneVector<u16> = std::ptr::null::<ZoneVector<u16>>();
        let mut subexpr_type = SubexpressionType::CAPTURE;
        let mut flags =
            (*ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::builder(state)).flags();
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let mut modifiers = FlagsPropertyHandlerFlags::new_2();
        Self::advance(this);
        if Self::current(this) == b'?' as u32 {
            loop {
                let next = Self::next(this);
                match next {
                    45 /* '-' */ => {
                        Self::advance(this);
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            Self::report_error(this, Error::MultipleFlagDashes);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        Self::advance(this);
                        parsing_modifiers = true;
                        let flag = *optional::<i32>::value_mut_3(&mut try_flag_from_char(next as i8));
                        if bitand_4::<Flag, i32>(modifiers, flag).to_i32() != 0 {
                            Self::report_error(this, Error::RepeatedFlag);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
                        }
                        FlagsPropertyHandlerFlags::bitor_assign(&raw mut modifiers, flag);
                        FlagsPropertyHandlerFlags::set(&raw mut flags, flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        Self::advance_with_dist(this, 2);
                        parsing_modifiers = false;
                        subexpr_type = SubexpressionType::__GROUPING;
                    }
                    61 /* '=' */ => {
                        Self::advance_with_dist(this, 2);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        Self::advance_with_dist(this, 2);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        Self::advance(this);
                        if parsing_modifiers {
                            Self::report_error(this, Error::InvalidGroup);
                            return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
                        }
                        if Self::next(this) == b'=' as u32 {
                            Self::advance_with_dist(this, 2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if Self::next(this) == b'!' as u32 {
                            Self::advance_with_dist(this, 2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        (*this).has_named_captures = true;
                        Self::advance(this);
                    }
                    _ => {
                        Self::report_error(this, Error::InvalidGroup);
                        return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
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
                Self::report_error(this, Error::InvalidFlagGroup);
                return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
            }
        }
        if matches!(subexpr_type, SubexpressionType::CAPTURE) {
            if (*this).captures_started >= RegExpMacroAssembler::MAX_CAPTURES {
                Self::report_error(this, Error::TooManyCaptures);
                return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>();
            }
            (*this).captures_started = (*this).captures_started.wrapping_add(1);
            if is_named_capture {
                capture_name = Self::parse_capture_group_name(this);
                if (*this).failed {
                    return std::ptr::null_mut::<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>(
                    );
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        Zone::make_parser_state::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>(
            Self::zone(this),
            state,
            subexpr_type,
            lookaround_type,
            (*this).captures_started,
            capture_name,
            flags,
            Self::zone(this),
        )
    }

    pub unsafe fn patch_named_back_references_2(this: *mut Self) {
        if (*this).named_back_references.is_null() {
            return;
        }
        if (*this).named_captures.is_null() {
            Self::report_error(this, Error::InvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < ZoneList::<*mut BackReference>::length((*this).named_back_references) {
            let ref_ = *ZoneList::<*mut BackReference>::at((*this).named_back_references, i);
            // Capture used to search the named_captures by name, index of the
            // capture is never used.
            let search_capture = Zone::make::<Capture>(Self::zone(this), Capture::new(INVALID_INDEX));
            Capture::set_name(search_capture, BackReference::name(ref_));
            let capture_it = MapPairZoneAllocator::<
                *mut Capture,
                *mut ZoneList<i32>,
                CaptureNameLess<CharT, { ParseMode::VerifySyntax as i32 }>,
                __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
            >::find(
                (*this).named_captures
                    as *mut MapPairZoneAllocator<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        CaptureNameLess<CharT, { ParseMode::VerifySyntax as i32 }>,
                        __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                    >,
                &raw const search_capture,
            );
            if map::eq::<*mut Capture, *mut ZoneList<i32>, __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>>(
                capture_it,
                MapPairZoneAllocator::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, { ParseMode::VerifySyntax as i32 }>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >::end(
                    (*this).named_captures
                        as *mut MapPairZoneAllocator<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            CaptureNameLess<CharT, { ParseMode::VerifySyntax as i32 }>,
                            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                        >,
                ),
            ) {
                Self::report_error(this, Error::InvalidNamedCaptureReference);
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn add_property_class_range_2(
        this: *mut Self,
        add_to_ranges: *mut ZoneList<CharacterRange>,
        add_to_strings: *mut ZoneMapTree,
        negate: bool,
        name_1: *const ZoneVector<i8>,
        name_2: *const ZoneVector<i8>,
    ) -> ClassSetResultVerifySyntax {
        if ZoneVector::<i8>::empty(name_2) {
            // First attempt to interpret as general category property value name.
            let name = ZoneVector::<i8>::data_const(name_1);
            let result = lookup_property_value_name_verify_syntax(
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
            if lookup_special_property_value_name_verify_syntax(
                name,
                add_to_ranges,
                negate,
                Self::flags(this),
                Self::zone(this),
            ) {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_get_property_enum_78(name);
            if !is_supported_binary_property(property, Self::unicode_sets(this)) {
                return ClassSetResultVerifySyntax::failure();
            }
            if !is_exact_property_alias(name, property) {
                return ClassSetResultVerifySyntax::failure();
            }
            // Negation of properties with strings is not allowed.
            // See
            // https://tc39.es/ecma262/#sec-static-semantics-maycontainstrings
            if negate && is_binary_property_of_strings(property) {
                return ClassSetResultVerifySyntax::failure();
            }
            if Self::unicode_sets(this) {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                lookup_property_value_name_verify_syntax(
                    property,
                    c"Y".as_ptr(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    Self::flags(this),
                    Self::zone(this),
                )
            } else {
                lookup_property_value_name_verify_syntax(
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
            let mut property = u_get_property_enum_78(property_name);
            if !is_exact_property_alias(property_name, property) {
                return ClassSetResultVerifySyntax::failure();
            }
            if property == UCHAR_GENERAL_CATEGORY {
                // We want to allow aggregate value names such as "Letter".
                property = UCHAR_GENERAL_CATEGORY_MASK;
            } else if property != UCHAR_SCRIPT && property != UCHAR_SCRIPT_EXTENSIONS {
                return ClassSetResultVerifySyntax::failure();
            }
            lookup_property_value_name_verify_syntax(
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

    pub unsafe fn parse_class_ranges_2(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        add_unicode_case_equivalents: bool,
    ) -> *mut Tree
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            Self::parse_class_escape_2(
                this,
                ranges,
                Self::zone(this),
                add_unicode_case_equivalents,
                &raw mut char_1,
                &raw mut is_class_1,
            );
            if (*this).failed {
                return std::ptr::null_mut::<Tree>();
            }
            // ClassAtom
            if Self::current(this) == b'-' as u32 {
                Self::advance(this);
                if !Self::has_more(this) {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if Self::current(this) == b']' as u32 {
                    break;
                }
                Self::parse_class_escape_2(
                    this,
                    ranges,
                    Self::zone(this),
                    add_unicode_case_equivalents,
                    &raw mut char_2,
                    &raw mut is_class_2,
                );
                if (*this).failed {
                    return std::ptr::null_mut::<Tree>();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if Self::is_unicode_mode(this) {
                        // ES2015 21.2.2.15.1 step 1.
                        return Self::report_error(this, Error::InvalidCharacterClass);
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return Self::report_error(this, Error::OutOfOrderCharacterClass);
                }
            }
        }
        std::ptr::null_mut::<Tree>()
    }

    pub unsafe fn parse_class_escape_2(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
        char_out: *mut u32,
        is_class_escape: *mut bool,
    ) where
        Self: ReadNext + ReadNext_2,
    {
        *is_class_escape = false;
        if Self::current(this) != 92 {
            // Not a ClassEscape.
            *char_out = Self::current(this);
            Self::advance(this);
            return;
        }
        let next = Self::next(this);
        match next {
            98 /* 'b' */ => {
                *char_out = 8;
                Self::advance_with_dist(this, 2);
                return;
            }
            45 /* '-' */ => {
                if Self::is_unicode_mode(this) {
                    *char_out = next;
                    Self::advance_with_dist(this, 2);
                    return;
                }
            }
            END_MARKER => {
                Self::report_error(this, Error::EscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape = Self::try_parse_character_class_escape_2(
            this,
            next,
            IN_CLASS_ESCAPE,
            ranges,
            std::ptr::null_mut::<ZoneMapTree>(),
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
        *char_out = Self::parse_character_escape(this, IN_CLASS_ESCAPE);
    }

    pub unsafe fn try_parse_character_class_escape_2(
        this: *mut Self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
        zone: *mut Zone,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext,
    {
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                Self::advance_with_dist(this, 2);
                ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !Self::is_unicode_mode(this) {
                    return ClassSetResultVerifySyntax::failure();
                }
                let negate = next == b'P' as u32;
                Self::advance_with_dist(this, 2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !Self::parse_property_class_name(this, &raw mut name_1, &raw mut name_2) {
                    Self::report_error(this, if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultVerifySyntax::failure();
                }
                let result = Self::add_property_class_range_2(this, ranges, strings, negate, &raw const name_1, &raw const name_2);
                if !result.success {
                    Self::report_error(this, if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultVerifySyntax::failure();
                }
                result
            }
            _ => ClassSetResultVerifySyntax::failure(),
        }
    }

    pub unsafe fn add_class_string_2(
        this: *mut Self,
        normalized_string: *mut ZoneList<u32>,
        regexp_string: *mut Tree,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
    ) -> bool {
        let is_string = ZoneList::<u32>::length(normalized_string) != 1;
        is_string
    }

    pub unsafe fn parse_class_string_disjunction_2(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::advance_with_dist(this, 2);
        if Self::current(this) != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResultVerifySyntax::with_t(Self::report_error(this, Error::InvalidEscape), false);
        }
        Self::advance(this);
        let mut string = Zone::make::<ZoneList<u32>>(Self::zone(this), ZoneList::<u32>::new(4, Self::zone(this)));
        rt::local!(
            SmallZoneVector<*mut Tree, 8>,
            string_storage = SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(Self::zone(this))
        );
        let mut string_builder = TextBuilderVerifySyntax::new(Self::zone(this), string_storage, Self::flags(this));
        let mut contains_strings = false;
        while Self::has_more(this) && Self::current(this) != b'}' as u32 {
            if Self::current(this) == b'|' as u32 {
                contains_strings |= Self::add_class_string_2(
                    this,
                    string,
                    TextBuilderVerifySyntax::to_regexp(&raw mut string_builder),
                    ranges,
                    strings,
                );
                string = Zone::make::<ZoneList<u32>>(Self::zone(this), ZoneList::<u32>::new(4, Self::zone(this)));
                SmallVectorZoneAllocator::<*mut Tree, 8>::clear(
                    string_storage as *mut SmallVectorZoneAllocator<*mut Tree, 8>,
                );
                Self::advance(this);
            } else {
                let mut c = Self::parse_class_set_character(this);
                if (*this).failed {
                    return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
                }
                if Self::ignore_case(this) {
                    c = u_fold_case_78(c as i32, 0) as u32;
                }
                ZoneList::<u32>::add_2(string, c, Self::zone(this));
            }
        }
        contains_strings |= Self::add_class_string_2(
            this,
            string,
            TextBuilderVerifySyntax::to_regexp(&raw mut string_builder),
            ranges,
            strings,
        );
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, parse_class_set_character will
        // report an error.
        Self::advance(this);
        ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), contains_strings)
    }

    pub unsafe fn parse_class_set_operand_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
        type_out: *mut ClassSetOperandType,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        let strings: *mut ZoneMapTree = std::ptr::null_mut::<ZoneMapTree>();
        let mut character: u32 = 0;
        let operand =
            Self::parse_class_set_operand_with_ranges_2(this, builder, type_out, ranges, strings, &raw mut character);
        if (*this).failed {
            return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
        }
        operand
    }

    pub unsafe fn parse_class_set_operand_with_ranges_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
        type_out: *mut ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
        character: *mut u32,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        let mut c = Self::current(this);
        if c == 92 {
            let next = Self::next(this);
            if next == b'q' as u32 {
                *type_out = ClassSetOperandType::ClassStringDisjunction;
                return Self::parse_class_string_disjunction_2(this, ranges, strings);
            }
            let escape_result = Self::try_parse_character_class_escape_2(
                this,
                next,
                PARSE_CLASS_SET_OPERAND_IN_CLASS_ESCAPE,
                ranges,
                strings,
                Self::zone(this),
                Self::add_unicode_case_equivalents_2(this),
            );
            if (*this).failed {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
            if escape_result.success {
                *type_out = ClassSetOperandType::CharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out = ClassSetOperandType::NestedClass;
            return Self::parse_character_class_2(this, builder);
        }
        *type_out = ClassSetOperandType::ClassSetCharacter;
        c = Self::parse_class_set_character(this);
        if (*this).failed {
            return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
        }
        *character = c;
        ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false)
    }

    pub unsafe fn add_maybe_simple_case_folded_range_2(
        this: *mut Self,
        ranges: *mut ZoneList<CharacterRange>,
        new_range: CharacterRange,
    ) {
    }

    pub unsafe fn parse_class_union_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
        ranges: *mut ZoneList<CharacterRange>,
        strings: *mut ZoneMapTree,
        mut character: u32,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        let mut last_type = first_operand_type;
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if Self::next(this) == b'-' as u32 {
                    return ClassSetResultVerifySyntax::with_t(
                        Self::report_error(this, Error::InvalidClassSetOperation),
                        false,
                    );
                }
                Self::advance(this);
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
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultVerifySyntax::with_t(
                        Self::report_error(this, Error::InvalidCharacterClass),
                        false,
                    );
                }
                let from = character;
                Self::parse_class_set_operand_with_ranges_2(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed {
                    return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
                }
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultVerifySyntax::with_t(
                        Self::report_error(this, Error::InvalidCharacterClass),
                        false,
                    );
                }
                if from > character {
                    return ClassSetResultVerifySyntax::with_t(
                        Self::report_error(this, Error::OutOfOrderCharacterClass),
                        false,
                    );
                }
                Self::add_maybe_simple_case_folded_range_2(this, ranges, CharacterRange::range(from, character));
                last_type = ClassSetOperandType::ClassSetRange;
            } else {
                if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    Self::add_maybe_simple_case_folded_range_2(this, ranges, CharacterRange::singleton(character));
                }
                let operand = Self::parse_class_set_operand_with_ranges_2(
                    this,
                    builder,
                    &raw mut last_type,
                    ranges,
                    strings,
                    &raw mut character,
                );
                if (*this).failed {
                    return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
                }
                may_contain_strings |= may_contain_strings_verify_syntax(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
            }
        }
        if !Self::has_more(this) {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::UnterminatedCharacterClass),
                false,
            );
        }
        if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
            Self::add_maybe_simple_case_folded_range_2(this, ranges, CharacterRange::singleton(character));
        }
        Self::advance(this);
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResultVerifySyntax::with_t(tree, may_contain_strings)
    }

    pub unsafe fn parse_class_intersection_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        let mut may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'&' as u32 || Self::next(this) != b'&' as u32 {
                return ClassSetResultVerifySyntax::with_t(
                    Self::report_error(this, Error::InvalidClassSetOperation),
                    false,
                );
            }
            Self::advance_with_dist(this, 2);
            // [lookahead ≠ &]
            if Self::current(this) == b'&' as u32 {
                return ClassSetResultVerifySyntax::with_t(
                    Self::report_error(this, Error::InvalidCharacterInClass),
                    false,
                );
            }
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let operand = Self::parse_class_set_operand_2(this, builder, &raw mut operand_type);
            if (*this).failed {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
            may_contain_strings &= may_contain_strings_verify_syntax(operand_type, operand);
        }
        if !Self::has_more(this) {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::UnterminatedCharacterClass),
                false,
            );
        }
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        Self::advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResultVerifySyntax::with_t(tree, may_contain_strings)
    }

    pub unsafe fn parse_class_subtraction_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        let may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        while Self::has_more(this) && Self::current(this) != b']' as u32 {
            if Self::current(this) != b'-' as u32 || Self::next(this) != b'-' as u32 {
                return ClassSetResultVerifySyntax::with_t(
                    Self::report_error(this, Error::InvalidClassSetOperation),
                    false,
                );
            }
            Self::advance_with_dist(this, 2);
            let mut dummy = ClassSetOperandType::ClassSetCharacter; // unused
            Self::parse_class_set_operand_2(this, builder, &raw mut dummy);
            if (*this).failed {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
        }
        if !Self::has_more(this) {
            return ClassSetResultVerifySyntax::with_t(
                Self::report_error(this, Error::UnterminatedCharacterClass),
                false,
            );
        }
        Self::advance(this);
        let tree: *mut Tree = std::ptr::null_mut::<Tree>();
        ClassSetResultVerifySyntax::with_t(tree, may_contain_strings)
    }

    pub unsafe fn parse_character_class_2(
        this: *mut Self,
        builder: *const BuilderVerifySyntax,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::advance(this);
        let mut is_negated = false;
        if Self::current(this) == b'^' as u32 {
            is_negated = true;
            Self::advance(this);
        }
        let ranges: *mut ZoneList<CharacterRange> = std::ptr::null_mut::<ZoneList<CharacterRange>>();
        if Self::current(this) == b']' as u32 {
            Self::advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            return ClassSetResultVerifySyntax::with_t(tree, false);
        }
        if !Self::unicode_sets(this) {
            Self::parse_class_ranges_2(this, ranges, Self::add_unicode_case_equivalents_2(this));
            if (*this).failed {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
            if !Self::has_more(this) {
                return ClassSetResultVerifySyntax::with_t(
                    Self::report_error(this, Error::UnterminatedCharacterClass),
                    false,
                );
            }
            Self::advance(this);
            let tree: *mut Tree = std::ptr::null_mut::<Tree>();
            ClassSetResultVerifySyntax::with_t(tree, false)
        } else {
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let strings: *mut ZoneMapTree = std::ptr::null_mut::<ZoneMapTree>();
            let mut character: u32 = 0;
            let operand = Self::parse_class_set_operand_with_ranges_2(
                this,
                builder,
                &raw mut operand_type,
                ranges,
                strings,
                &raw mut character,
            );
            if (*this).failed {
                return ClassSetResultVerifySyntax::with_t(std::ptr::null_mut::<Tree>(), false);
            }
            match Self::current(this) {
                45 /* '-' */ => {
                    if Self::next(this) == b'-' as u32 {
                        if (*CLASS_SET_RESULT_TREE.p()).is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                Self::add_maybe_simple_case_folded_range_2(this, ranges, CharacterRange::singleton(character));
                            }
                        }
                        return Self::parse_class_subtraction_2(this, builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if Self::next(this) == b'&' as u32 {
                        if (*CLASS_SET_RESULT_TREE.p()).is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                Self::add_maybe_simple_case_folded_range_2(this, ranges, CharacterRange::singleton(character));
                            }
                        }
                        return Self::parse_class_intersection_2(this, builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            Self::parse_class_union_2(this, builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }

    pub unsafe fn parse_2(this: *mut Self, result: *mut CompileData) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::parse_pattern_2(this);
        if Self::failed(this) {
            (*result).error = (*this).error;
            (*result).error_pos = (*this).error_pos;
            return false;
        }
        true
    }
}

impl<CharT: Copy, const MODE: i32> ParserImpl<CharT, MODE> {
    #[inline]
    pub unsafe fn set_contains_anchor(this: *mut Self) { (*this).contains_anchor = true; }

    #[inline]
    pub unsafe fn captures_started(this: *const Self) -> i32 { (*this).captures_started }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 {
        let current_is_surrogate =
            Self::current(this) != END_MARKER && Self::current(this) > Utf16::MAX_NON_SURROGATE_CHAR_CODE;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        (*this).next_pos.wrapping_sub(rewind_bytes)
    }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { (*this).failed }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> FlagsPropertyHandlerFlags { (*this).flags }

    #[inline]
    pub unsafe fn is_unicode_mode(this: *const Self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode(Self::flags(this)) || is_unicode_sets(Self::flags(this)) || (*this).force_unicode
    }

    #[inline]
    pub unsafe fn unicode_sets(this: *const Self) -> bool { is_unicode_sets(Self::flags(this)) }

    #[inline]
    pub unsafe fn ignore_case(this: *const Self) -> bool { is_ignore_case(Self::flags(this)) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn current(this: *const Self) -> u32 { (*this).current }

    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { (*this).has_more }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).next_pos < Self::input_length(this) }

    #[inline]
    pub unsafe fn input_at(this: *const Self, index: i32) -> CharT { *(*this).input.offset(index as isize) }

    #[inline]
    pub unsafe fn input_length(this: *const Self) -> i32 { (*this).input_length }

    pub unsafe fn construct(
        this: *mut Self,
        input: *const CharT,
        input_length: i32,
        flags: FlagsPropertyHandlerFlags,
        stack_limit: usize,
        zone: *mut Zone,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) where
        Self: ReadNext,
    {
        _ = PerThreadAssertScopeEmpty::<false>::new();
        (*this).zone = zone;
        (*this).error = Error::None;
        (*this).error_pos = 0;
        (*this).captures = std::ptr::null_mut::<ZoneList<*mut Capture>>();
        (*this).named_captures =
            std::ptr::null_mut::<ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<CharT, MODE>>>();
        (*this).named_back_references = std::ptr::null_mut::<ZoneList<*mut BackReference>>();
        (*this).input = input;
        (*this).input_length = input_length;
        (*this).current = END_MARKER;
        (*this).flags = flags;
        (*this).force_unicode = false;
        (*this).next_pos = 0;
        (*this).captures_started = 0;
        (*this).capture_count = 0;
        (*this).quantifier_count = 0;
        (*this).lookaround_count = 0;
        (*this).has_more = true;
        (*this).simple = false;
        (*this).contains_anchor = false;
        (*this).is_scanned_for_captures = false;
        (*this).has_named_captures = false;
        (*this).failed = false;
        (*this).stack_limit = stack_limit;
        Self::advance(this);
    }

    pub unsafe fn next(this: *mut Self) -> u32
    where
        Self: ReadNext_2,
    {
        if Self::has_next(this) { <Self as ReadNext_2>::read_next(this) } else { END_MARKER }
    }

    pub unsafe fn advance(this: *mut Self)
    where
        Self: ReadNext,
    {
        if Self::has_next(this) {
            if get_current_stack_position() < (*this).stack_limit {
                Self::report_error(this, Error::StackOverflow);
            } else {
                (*this).current = <Self as ReadNext>::read_next(this);
            }
        } else {
            (*this).current = END_MARKER;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            (*this).next_pos = Self::input_length(this).wrapping_add(1);
            (*this).has_more = false;
        }
    }

    /// Rewinds to before the previous Advance().
    pub unsafe fn rewind_by_one_codepoint(this: *mut Self)
    where
        Self: ReadNext,
    {
        if !Self::has_more(this) {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if Self::current(this) > Utf16::MAX_NON_SURROGATE_CHAR_CODE { -2 } else { -1 };
        Self::advance_with_dist(this, rewind_by); // Undo the last Advance.
    }

    pub unsafe fn reset(this: *mut Self, pos: i32)
    where
        Self: ReadNext,
    {
        (*this).next_pos = pos;
        (*this).has_more = pos < Self::input_length(this);
        Self::advance(this);
    }

    pub unsafe fn advance_with_dist(this: *mut Self, dist: i32)
    where
        Self: ReadNext,
    {
        (*this).next_pos = (*this).next_pos.wrapping_add(dist.wrapping_sub(1));
        Self::advance(this);
    }

    pub unsafe fn is_syntax_character_or_slash(c: u32) -> bool {
        match c {
            94 /* '^' */ | 36 /* '$' */ | 92 /* '\\' */ | 46 /* '.' */ | 42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ | 40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 124 /* '|' */ | 47 /* '/' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn is_class_set_syntax_character(c: u32) -> bool {
        match c {
            40 /* '(' */ | 41 /* ')' */ | 91 /* '[' */ | 93 /* ']' */ | 123 /* '{' */ | 125 /* '}' */ | 47 /* '/' */ | 45 /* '-' */ | 92 /* '\\' */ | 124 /* '|' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn is_class_set_reserved_punctuator(c: u32) -> bool {
        match c {
            38 /* '&' */ | 45 /* '-' */ | 33 /* '!' */ | 35 /* '#' */ | 37 /* '%' */ | 44 /* ',' */ | 58 /* ':' */ | 59 /* ';' */ | 60 /* '<' */ | 61 /* '=' */ | 62 /* '>' */ | 64 /* '@' */ | 96 /* '`' */ | 126 /* '~' */ => return true,
            _ => {}
        }
        false
    }

    pub unsafe fn is_class_set_reserved_double_punctuator(this: *mut Self, c: u32) -> bool
    where
        Self: ReadNext_2,
    {
        match c {
            38 /* '&' */ => return Self::next(this) == b'&' as u32,
            33 /* '!' */ => return Self::next(this) == b'!' as u32,
            35 /* '#' */ => return Self::next(this) == b'#' as u32,
            36 /* '$' */ => return Self::next(this) == b'$' as u32,
            37 /* '%' */ => return Self::next(this) == b'%' as u32,
            42 /* '*' */ => return Self::next(this) == b'*' as u32,
            43 /* '+' */ => return Self::next(this) == b'+' as u32,
            44 /* ',' */ => return Self::next(this) == b',' as u32,
            46 /* '.' */ => return Self::next(this) == b'.' as u32,
            58 /* ':' */ => return Self::next(this) == b':' as u32,
            59 /* ';' */ => return Self::next(this) == b';' as u32,
            60 /* '<' */ => return Self::next(this) == b'<' as u32,
            61 /* '=' */ => return Self::next(this) == b'=' as u32,
            62 /* '>' */ => return Self::next(this) == b'>' as u32,
            63 /* '?' */ => return Self::next(this) == b'?' as u32,
            64 /* '@' */ => return Self::next(this) == b'@' as u32,
            94 /* '^' */ => return Self::next(this) == b'^' as u32,
            96 /* '`' */ => return Self::next(this) == b'`' as u32,
            126 /* '~' */ => return Self::next(this) == b'~' as u32,
            _ => {}
        }
        false
    }

    pub unsafe fn report_error(this: *mut Self, error: Error) -> *mut Tree {
        if (*this).failed {
            // Do not overwrite any existing error.
            return std::ptr::null_mut::<Tree>();
        }
        (*this).failed = true;
        (*this).error = error;
        (*this).error_pos = Self::position(this);
        // Zip to the end to make sure no more input is read.
        (*this).current = END_MARKER;
        (*this).next_pos = Self::input_length(this);
        (*this).has_more = false;
        std::ptr::null_mut::<Tree>()
    }

    /// In order to know whether an escape is a backreference or not we have to scan
    /// the entire regexp and find the number of capturing parentheses.  However we
    /// don't want to scan the regexp twice unless it is necessary.  This mini-parser
    /// is called when needed.  It can see the difference between capturing and
    /// noncapturing parentheses and can skip character classes and backslash-escaped
    /// characters.
    ///
    /// Important: The scanner has to be in a consistent state when calling
    /// scan_for_captures, e.g. not in the middle of an escape sequence '\[' or while
    /// parsing a nested class.
    pub unsafe fn scan_for_captures(this: *mut Self, in_class_escape_state: InClassEscapeState)
    where
        Self: ReadNext,
    {
        let saved_position = Self::position(this);
        // Start with captures started previous to current position
        let mut capture_count = Self::captures_started(this);
        // When we start inside a character class, skip everything inside the class.
        if matches!(in_class_escape_state, InClassEscapeState::InClass) {
            // \k is always invalid within a class in unicode mode, thus we should never
            // call scan_for_captures within a class.
            let mut c: i32 = 0;
            while {
                c = Self::current(this) as i32;
                c
            } as u32
                != END_MARKER
            {
                Self::advance(this);
                if c == 92 {
                    Self::advance(this);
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
            != END_MARKER
        {
            Self::advance(this);
            match n {
                92 /* '\\' */ => {
                    Self::advance(this);
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = Self::current(this) as i32;
                        c
                    } as u32 != END_MARKER {
                        Self::advance(this);
                        if c == 92 {
                            Self::advance(this);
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

                        Self::advance(this);
                        if Self::current(this) != b'<' as u32 {
                            break 'switch;
                        }
                        Self::advance(this);
                        if Self::current(this) == b'=' as u32 || Self::current(this) == b'!' as u32 {
                            break 'switch;
                        }
                        // Found a possible named capture. It could turn out to be a syntax
                        // error (e.g. an unterminated or invalid name), but that distinction
                        // does not matter for our purposes.
                        (*this).has_named_captures = true;
                    }
                    capture_count = capture_count.wrapping_add(1);
                }
                _ => {}
            }
        }
        (*this).capture_count = capture_count;
        (*this).is_scanned_for_captures = true;
        Self::reset(this, saved_position);
    }

    /// Tries to parse the input as a back reference.  If successful it
    /// stores the result in the output parameter and returns true.  If
    /// it fails it will push back the characters read so the same characters
    /// can be reparsed.
    pub unsafe fn parse_back_reference_index(this: *mut Self, index_out: *mut i32) -> bool
    where
        Self: ReadNext_2 + ReadNext,
    {
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = Self::position(this);
        let mut value = Self::next(this).wrapping_sub(b'0' as u32) as i32;
        Self::advance_with_dist(this, 2);
        loop {
            let c = Self::current(this);
            if is_decimal_digit(c) {
                value = 10i32.wrapping_mul(value).wrapping_add((c as i32).wrapping_sub(b'0' as i32));
                if value > RegExpMacroAssembler::MAX_CAPTURES {
                    Self::reset(this, start);
                    return false;
                }
                Self::advance(this);
            } else {
                break;
            }
        }
        if value > Self::captures_started(this) {
            if !(*this).is_scanned_for_captures {
                Self::scan_for_captures(this, InClassEscapeState::NotInClass);
            }
            if value > (*this).capture_count {
                Self::reset(this, start);
                return false;
            }
        }
        *index_out = value;
        true
    }

    /// Parses the name of a capture group (?<name>pattern). The name must adhere
    /// to IdentifierName in the ECMA_SCRIPT standard.
    pub unsafe fn parse_capture_group_name(this: *mut Self) -> *const ZoneVector<u16>
    where
        Self: ReadNext + ReadNext_2,
    {
        // Due to special Advance requirements (see the next comment), rewind by one
        // such that names starting with a surrogate pair are parsed correctly for
        // patterns where the unicode flag is unset.
        //
        // Note that we use this odd pattern of rewinding the last advance in order
        // to adhere to the common parser behavior of expecting `current` to point at
        // the first candidate character for a function (e.g. when entering ParseFoo,
        // `current` should point at the first character of Foo).
        Self::rewind_by_one_codepoint(this);
        let name = Zone::make::<ZoneVector<u16>>(Self::zone(this), ZoneVector::<u16>::new(Self::zone(this)));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ForceUnicodeScope::<CharT, MODE>::new(this));
            let mut at_start = true;
            loop {
                Self::advance(this);
                let mut c = Self::current(this);
                // Convert unicode escapes.
                if c == 92 && Self::next(this) == b'u' as u32 {
                    Self::advance_with_dist(this, 2);
                    if !Self::parse_unicode_escape(this, &raw mut c) {
                        Self::report_error(this, Error::InvalidUnicodeEscape);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    Self::rewind_by_one_codepoint(this);
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    Self::report_error(this, Error::InvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
                if at_start {
                    if !is_identifier_start(c) {
                        Self::report_error(this, Error::InvalidCaptureGroupName);
                        return std::ptr::null::<ZoneVector<u16>>();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if is_identifier_part(c) {
                    push_code_unit(name, c);
                } else {
                    Self::report_error(this, Error::InvalidCaptureGroupName);
                    return std::ptr::null::<ZoneVector<u16>>();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        Self::advance(this);
        name
    }

    /// Creates a new named capture at the specified index. Must be called exactly
    /// once for each named capture. Fails if a capture with the same name is
    /// encountered.
    pub unsafe fn create_named_capture_at_index<T: Copy>(
        this: *mut Self,
        state: *const ParserState<MODE, T>,
        index: i32,
    ) -> bool {
        let name = ParserState::<MODE, T>::capture_name(state);
        let non_participating_capture_group_intervals =
            ParserState::<MODE, T>::non_participating_capture_group_intervals(state);
        let capture = Self::get_capture(this, index);
        Capture::set_name(capture, name);
        if (*this).named_captures.is_null() {
            (*this).named_captures = Zone::make_zone::<
                ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<CharT, MODE>>,
            >((*this).zone, Self::zone(this));
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it = MapPairZoneAllocator::<
                *mut Capture,
                *mut ZoneList<i32>,
                CaptureNameLess<CharT, MODE>,
                __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
            >::find(
                (*this).named_captures
                    as *mut MapPairZoneAllocator<
                        *mut Capture,
                        *mut ZoneList<i32>,
                        CaptureNameLess<CharT, MODE>,
                        __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                    >,
                &raw const capture,
            );
            if ne::<*mut Capture, *mut ZoneList<i32>, __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>>(
                named_capture_it,
                MapPairZoneAllocator::<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, MODE>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >::end(
                    (*this).named_captures
                        as *mut MapPairZoneAllocator<
                            *mut Capture,
                            *mut ZoneList<i32>,
                            CaptureNameLess<CharT, MODE>,
                            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                        >,
                ),
            ) {
                let named_capture_indices =
                    (*__map_iterator::<TreeIteratorI32ZoneListPtr>::arrow(&raw const named_capture_it)).second;
                for named_index in rt::values(
                    ZoneList::<i32>::begin(named_capture_indices),
                    ZoneList::<i32>::end(named_capture_indices),
                ) {
                    let mut is_duplicate = true;
                    for interval in rt::values(
                        SmallVectorZoneAllocator::<Interval, 1>::begin_const(
                            non_participating_capture_group_intervals as *const SmallVectorZoneAllocator<Interval, 1>,
                        ),
                        SmallVectorZoneAllocator::<Interval, 1>::end_const(
                            non_participating_capture_group_intervals as *const SmallVectorZoneAllocator<Interval, 1>,
                        ),
                    ) {
                        // We can stop as soon as we are inside one non-participating
                        // interval. There can't be a non-participating and participating
                        // interval, as intervals are never decreasing.
                        if interval.contains(named_index) {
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
                        Self::report_error(this, Error::DuplicateCaptureGroupName);
                        return false;
                    }
                }
            }
        }
        // Check for nested named captures. This is necessary to find duplicate
        // named captures within the same disjunct.
        let parent_state = ParserState::<MODE, T>::previous_state(state);
        if !parent_state.is_null() && ParserState::<MODE, T>::is_inside_capture_group_u16(parent_state, name) {
            Self::report_error(this, Error::DuplicateCaptureGroupName);
            return false;
        }
        let entry = MapPairZoneAllocator::<
            *mut Capture,
            *mut ZoneList<i32>,
            CaptureNameLess<CharT, MODE>,
            __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
        >::try_emplace::<*mut ZoneList<i32>, (), ()>(
            (*this).named_captures
                as *mut MapPairZoneAllocator<
                    *mut Capture,
                    *mut ZoneList<i32>,
                    CaptureNameLess<CharT, MODE>,
                    __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
                >,
            &raw const capture,
            &mut Zone::make::<ZoneList<i32>>(Self::zone(this), ZoneList::<i32>::new(1, Self::zone(this))),
        );
        ZoneList::<i32>::add_2(
            (*__map_iterator::<TreeIteratorI32ZoneListPtr>::arrow(&raw const entry.first)).second,
            index,
            Self::zone(this),
        );
        true
    }

    pub unsafe fn parse_named_back_reference<T: Copy>(
        this: *mut Self,
        builder: *mut T,
        state: *mut ParserState<MODE, T>,
    ) -> bool
    where
        Self: ReadNext + ReadNext_2,
        T: AddEmpty + AddAtom,
    {
        // The parser is assumed to be on the '<' in \k<name>.
        if Self::current(this) != b'<' as u32 {
            Self::report_error(this, Error::InvalidNamedReference);
            return false;
        }
        Self::advance(this);
        let name = Self::parse_capture_group_name(this);
        if name.is_null() {
            return false;
        }
        if ParserState::<MODE, T>::is_inside_capture_group_u16(state, name) {
            <T as AddEmpty>::add_empty(builder);
        } else {
            let atom = Zone::make::<BackReference>(Self::zone(this), BackReference::new(Self::zone(this)));
            BackReference::set_name(atom, name);
            <T as AddAtom>::add_atom(builder, atom as *mut Tree);
            if (*this).named_back_references.is_null() {
                (*this).named_back_references = Zone::make::<ZoneList<*mut BackReference>>(
                    Self::zone(this),
                    ZoneList::<*mut BackReference>::new(1, Self::zone(this)),
                );
            }
            ZoneList::<*mut BackReference>::add_2((*this).named_back_references, atom, Self::zone(this));
        }
        true
    }

    /// Return the 1-indexed Capture object, allocate if necessary.
    pub unsafe fn get_capture(this: *mut Self, index: i32) -> *mut Capture {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 =
            if (*this).is_scanned_for_captures { (*this).capture_count } else { (*this).captures_started };
        sbxcheck!(index >= 1 && index <= known_captures, c"index >= 1 && index <= known_captures");
        if (*this).captures.is_null() {
            (*this).captures = Zone::make::<ZoneList<*mut Capture>>(
                Self::zone(this),
                ZoneList::<*mut Capture>::new(known_captures, Self::zone(this)),
            );
        }
        while ZoneList::<*mut Capture>::length((*this).captures) < known_captures {
            ZoneList::<*mut Capture>::add_2(
                (*this).captures,
                Zone::make::<Capture>(
                    Self::zone(this),
                    Capture::new(ZoneList::<*mut Capture>::length((*this).captures).wrapping_add(1)),
                ),
                Self::zone(this),
            );
        }
        *ZoneList::<*mut Capture>::at((*this).captures, index - 1)
    }

    /// Returns true iff the pattern contains named captures. May call
    /// scan_for_captures to look ahead at the remaining pattern.
    pub unsafe fn has_named_captures(this: *mut Self, in_class_escape_state: InClassEscapeState) -> bool
    where
        Self: ReadNext,
    {
        if (*this).has_named_captures || (*this).is_scanned_for_captures {
            return (*this).has_named_captures;
        }
        Self::scan_for_captures(this, in_class_escape_state);
        (*this).has_named_captures
    }

    /// Parses a {...,...} quantifier and stores the range in the given
    /// out parameters.
    /// QuantifierPrefix ::
    ///   { DecimalDigits }
    ///   { DecimalDigits , }
    ///   { DecimalDigits , DecimalDigits }
    ///
    /// Returns true if parsing succeeds, and set the min_out and max_out
    /// values. Values are truncated to Tree::INFINITY if they overflow.
    pub unsafe fn parse_interval_quantifier(this: *mut Self, min_out: *mut i32, max_out: *mut i32) -> bool
    where
        Self: ReadNext,
    {
        let start = Self::position(this);
        Self::advance(this);
        let mut min: i32 = 0;
        if !is_decimal_digit(Self::current(this)) {
            Self::reset(this, start);
            return false;
        }
        while is_decimal_digit(Self::current(this)) {
            let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
            if min > Tree::INFINITY.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    Self::advance(this);
                    if !is_decimal_digit(Self::current(this)) {
                        break;
                    }
                }
                min = Tree::INFINITY;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            Self::advance(this);
        }
        let mut max: i32 = 0;
        if Self::current(this) == b'}' as u32 {
            max = min;
            Self::advance(this);
        } else if Self::current(this) == b',' as u32 {
            Self::advance(this);
            if Self::current(this) == b'}' as u32 {
                max = Tree::INFINITY;
                Self::advance(this);
            } else {
                while is_decimal_digit(Self::current(this)) {
                    let next = Self::current(this).wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::INFINITY.wrapping_sub(next) / 10 {
                        loop {
                            Self::advance(this);
                            if !is_decimal_digit(Self::current(this)) {
                                break;
                            }
                        }
                        max = Tree::INFINITY;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    Self::advance(this);
                }
                if Self::current(this) != b'}' as u32 {
                    Self::reset(this, start);
                    return false;
                }
                Self::advance(this);
            }
        } else {
            Self::reset(this, start);
            return false;
        }
        *min_out = min;
        *max_out = max;
        true
    }

    pub unsafe fn parse_octal_literal(this: *mut Self) -> u32
    where
        Self: ReadNext,
    {
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value = Self::current(this).wrapping_sub(b'0' as u32);
        Self::advance(this);
        if b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
            Self::advance(this);
            if value < 32 && b'0' as u32 <= Self::current(this) && Self::current(this) <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(Self::current(this)).wrapping_sub(b'0' as u32);
                Self::advance(this);
            }
        }
        value
    }

    /// Checks whether the following is a length-digit hexadecimal number,
    /// and sets the value if it is.
    pub unsafe fn parse_hex_escape(this: *mut Self, length: i32, value: *mut u32) -> bool
    where
        Self: ReadNext,
    {
        let start = Self::position(this);
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = Self::current(this);
            let d = hex_value(c);
            if d < 0 {
                Self::reset(this, start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            Self::advance(this);
        }
        *value = val;
        true
    }

    /// This parses RegExpUnicodeEscapeSequence as described in ECMA262.
    pub unsafe fn parse_unicode_escape(this: *mut Self, value: *mut u32) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if Self::current(this) == b'{' as u32 && Self::is_unicode_mode(this) {
            let start = Self::position(this);
            Self::advance(this);
            if Self::parse_unlimited_length_hex_number(this, 0x10FFFF, value) {
                if Self::current(this) == b'}' as u32 {
                    Self::advance(this);
                    return true;
                }
            }
            Self::reset(this, start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = Self::parse_hex_escape(this, 4, value);
        if result && Self::is_unicode_mode(this) && Utf16::is_lead_surrogate(*value as i32) && Self::current(this) == 92
        {
            // Attempt to read trail surrogate.
            let start = Self::position(this);
            if Self::next(this) == b'u' as u32 {
                Self::advance_with_dist(this, 2);
                let mut trail: u32 = 0;
                if Self::parse_hex_escape(this, 4, &raw mut trail) && Utf16::is_trail_surrogate(trail as i32) {
                    *value = Utf16::combine_surrogate_pair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            Self::reset(this, start);
        }
        result
    }

    pub unsafe fn parse_property_class_name(
        this: *mut Self,
        name_1: *mut ZoneVector<i8>,
        name_2: *mut ZoneVector<i8>,
    ) -> bool
    where
        Self: ReadNext,
    {
        // Parse the property class as follows:
        // - In \p{name}, 'name' is interpreted
        //   - either as a general category property value name.
        //   - or as a binary property name.
        // - In \p{name=value}, 'name' is interpreted as an enumerated property name,
        //   and 'value' is interpreted as one of the available property value names.
        // - Aliases in PropertyAlias.txt and PropertyValueAlias.txt can be used.
        // - Loose matching is not applied.
        if Self::current(this) == b'{' as u32 {
            // Parse \p{[property_name=]PropertyNameValue}
            Self::advance(this);
            while Self::current(this) != b'}' as u32 && Self::current(this) != b'=' as u32 {
                if !is_unicode_property_value_character(Self::current(this) as i8) {
                    return false;
                }
                if !Self::has_next(this) {
                    return false;
                }
                ZoneVector::<i8>::push_back_move_2(name_1, &mut (Self::current(this) as i8));
                Self::advance(this);
            }
            if Self::current(this) == b'=' as u32 {
                Self::advance(this);
                while Self::current(this) != b'}' as u32 {
                    if !is_unicode_property_value_character(Self::current(this) as i8) {
                        return false;
                    }
                    if !Self::has_next(this) {
                        return false;
                    }
                    ZoneVector::<i8>::push_back_move_2(name_2, &mut (Self::current(this) as i8));
                    Self::advance(this);
                }
                ZoneVector::<i8>::push_back_move_2(name_2, &mut 0); // null-terminate string.
            }
        } else {
            return false;
        }
        Self::advance(this);
        ZoneVector::<i8>::push_back_move_2(name_1, &mut 0); // null-terminate string.
        true
    }

    pub unsafe fn parse_unlimited_length_hex_number(this: *mut Self, max_value: i32, value: *mut u32) -> bool
    where
        Self: ReadNext,
    {
        let mut x: u32 = 0;
        let mut d = hex_value(Self::current(this));
        if d < 0 {
            return false;
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value as u32 {
                return false;
            }
            Self::advance(this);
            d = hex_value(Self::current(this));
        }
        *value = x;
        true
    }

    /// Parses and returns a single escaped character.
    /// https://tc39.es/ecma262/#prod-CharacterEscape
    pub unsafe fn parse_character_escape(this: *mut Self, in_class_escape_state: InClassEscapeState) -> u32
    where
        Self: ReadNext + ReadNext_2,
    {
        Self::advance(this);
        let c = Self::current(this);
        match c {
            // CharacterEscape ::
            //   ControlEscape :: one of
            //     f n r t v
            102 /* 'f' */ => {
                Self::advance(this);
                return 12;
            }
            110 /* 'n' */ => {
                Self::advance(this);
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                Self::advance(this);
                return 13;
            }
            116 /* 't' */ => {
                Self::advance(this);
                return 9;
            }
            118 /* 'v' */ => {
                Self::advance(this);
                return 11;
            }
            // CharacterEscape ::
            //   c ControlLetter
            99 /* 'c' */ => {
                let control_letter = Self::next(this);
                let letter = control_letter & !(b'A' as u32 ^ b'a' as u32);
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    Self::advance_with_dist(this, 2);
                    // Control letters mapped to ASCII control characters in the range
                    // 0x00-0x1F.
                    return control_letter & 0x1F;
                }
                if Self::is_unicode_mode(this) {
                    // With /u and /v, invalid escapes are not treated as identity escapes.
                    Self::report_error(this, Error::InvalidUnicodeEscape);
                    return 0;
                }
                if matches!(in_class_escape_state, InClassEscapeState::InClass) {
                    // Inside a character class, we also accept digits and underscore as
                    // control characters, unless with /u or /v. See Annex B:
                    // ES#prod-annexB-ClassControlLetter
                    if (control_letter >= b'0' as u32 && control_letter <= b'9' as u32) || control_letter == b'_' as u32 {
                        Self::advance_with_dist(this, 2);
                        return control_letter & 0x1F;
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
                    if Self::next(this) < b'0' as u32 || Self::next(this) > b'9' as u32 {
                        Self::advance(this);
                        return 0;
                    }
                }
                // For compatibility, we interpret a decimal escape that isn't
                // a back reference (and therefore either \0 or not valid according
                // to the specification) as a 1..3 digit octal character code.
                // ES#prod-annexB-LegacyOctalEscapeSequence
                if Self::is_unicode_mode(this) {
                    // With /u or /v, decimal escape is not interpreted as octal character
                    // code.
                    Self::report_error(this, Error::InvalidDecimalEscape);
                    return 0;
                }
                return Self::parse_octal_literal(this);
            }
            // CharacterEscape ::
            //   HexEscapeSequence
            120 /* 'x' */ => {
                Self::advance(this);
                let mut value: u32 = 0;
                if Self::parse_hex_escape(this, 2, &raw mut value) {
                    return value;
                }
                if Self::is_unicode_mode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::report_error(this, Error::InvalidEscape);
                    return 0;
                }
                // If \x is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'x' as u32;
            }
            // CharacterEscape ::
            //   RegExpUnicodeEscapeSequence [?UnicodeMode]
            117 /* 'u' */ => {
                Self::advance(this);
                let mut value: u32 = 0;
                if Self::parse_unicode_escape(this, &raw mut value) {
                    return value;
                }
                if Self::is_unicode_mode(this) {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    Self::report_error(this, Error::InvalidUnicodeEscape);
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
        if Self::unicode_sets(this) && matches!(in_class_escape_state, InClassEscapeState::InClass) {
            if Self::is_class_set_reserved_punctuator(c) {
                Self::advance(this);
                return c;
            }
        }
        if Self::is_unicode_mode(this) {
            if !Self::is_syntax_character_or_slash(c) {
                Self::report_error(this, Error::InvalidEscape);
                return 0;
            }
            Self::advance(this);
            return c;
        }
        if c == b'c' as u32 {
            Self::report_error(this, Error::InvalidEscape);
            return 0;
        }
        Self::advance(this);
        // Note: It's important to Advance before the has_named_captures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && Self::has_named_captures(this, in_class_escape_state) {
            Self::report_error(this, Error::InvalidEscape);
            return 0;
        }
        c
    }

    pub unsafe fn parse_class_set_character(this: *mut Self) -> u32
    where
        Self: ReadNext_2 + ReadNext,
    {
        let c = Self::current(this);
        if c == 92 {
            let next = Self::next(this);
            match next {
                98 /* 'b' */ => {
                    Self::advance_with_dist(this, 2);
                    return 8;
                }
                END_MARKER => {
                    Self::report_error(this, Error::EscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return Self::parse_character_escape(this, PARSE_CLASS_SET_CHARACTER_IN_CLASS_ESCAPE);
        }
        if Self::is_class_set_syntax_character(c) {
            Self::report_error(this, Error::InvalidCharacterInClass);
            return 0;
        }
        if Self::is_class_set_reserved_double_punctuator(this, c) {
            Self::report_error(this, Error::InvalidClassSetOperation);
            return 0;
        }
        Self::advance(this);
        c
    }
}

pub const END_MARKER: u32 = 1 << 21;

/// Capture used to search the named_captures by name, index of the
/// capture is never used.
pub const INVALID_INDEX: i32 = 0;

pub const IN_CLASS_ESCAPE: InClassEscapeState = InClassEscapeState::InClass;

pub const PARSE_CLASS_SET_OPERAND_IN_CLASS_ESCAPE: InClassEscapeState = InClassEscapeState::InClass;

pub const PARSE_CLASS_SET_CHARACTER_IN_CLASS_ESCAPE: InClassEscapeState = InClassEscapeState::InClass;

impl<const MODE: i32> ParserImpl<u8, MODE> {
    #[inline]
    pub unsafe fn read_next(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos;
        let c0 = Self::input_at(this, position) as u16;
        position = position.wrapping_add(1);
        c0 as u32
    }

    #[inline]
    pub unsafe fn read_next_update_position(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos;
        let c0 = Self::input_at(this, position) as u16;
        position = position.wrapping_add(1);
        (*this).next_pos = position;
        c0 as u32
    }
}

pub trait ReadNext_2: Sized {
    unsafe fn read_next(this: *mut Self) -> u32;
}

pub trait ReadNext: Sized {
    unsafe fn read_next(this: *mut Self) -> u32;
}

impl<const MODE: i32> ParserImpl<u16, MODE> {
    #[inline]
    pub unsafe fn read_next_no_update_position(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos;
        let c0 = Self::input_at(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::is_unicode_mode(this) && position < Self::input_length(this) && Utf16::is_lead_surrogate(c0 as i32) {
            let c1 = Self::input_at(this, position);
            if Utf16::is_trail_surrogate(c1 as i32) {
                res = Utf16::combine_surrogate_pair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        res
    }

    #[inline]
    pub unsafe fn read_next_update_position_2(this: *mut Self) -> u32 {
        let mut position = (*this).next_pos;
        let c0 = Self::input_at(this, position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if Self::is_unicode_mode(this) && position < Self::input_length(this) && Utf16::is_lead_surrogate(c0 as i32) {
            let c1 = Self::input_at(this, position);
            if Utf16::is_trail_surrogate(c1 as i32) {
                res = Utf16::combine_surrogate_pair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        (*this).next_pos = position;
        res
    }
}

impl<const MODE: i32> ReadNext_2 for ParserImpl<u8, MODE> {
    #[inline(always)]
    unsafe fn read_next(this: *mut Self) -> u32 { ParserImpl::<u8, MODE>::read_next(this) }
}

impl<const MODE: i32> ReadNext for ParserImpl<u8, MODE> {
    #[inline(always)]
    unsafe fn read_next(this: *mut Self) -> u32 { ParserImpl::<u8, MODE>::read_next_update_position(this) }
}

impl<const MODE: i32> ReadNext_2 for ParserImpl<u16, MODE> {
    #[inline(always)]
    unsafe fn read_next(this: *mut Self) -> u32 { ParserImpl::<u16, MODE>::read_next_no_update_position(this) }
}

impl<const MODE: i32> ReadNext for ParserImpl<u16, MODE> {
    #[inline(always)]
    unsafe fn read_next(this: *mut Self) -> u32 { ParserImpl::<u16, MODE>::read_next_update_position_2(this) }
}

pub unsafe fn push_code_unit(v: *mut ZoneVector<u16>, code_unit: u32) {
    if code_unit <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        ZoneVector::<u16>::push_back_move(v, &mut (code_unit as u16));
    } else {
        ZoneVector::<u16>::push_back_move(v, &mut Utf16::lead_surrogate(code_unit));
        ZoneVector::<u16>::push_back_move(v, &mut Utf16::trail_surrogate(code_unit));
    }
}

pub unsafe fn is_exact_property_alias(property_name: *const i8, property: UProperty) -> bool {
    let short_name = u_get_property_name_78(property, U_SHORT_PROPERTY_NAME);
    if !short_name.is_null() && strcmp(property_name, short_name) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name = u_get_property_name_78(property, U_LONG_PROPERTY_NAME.wrapping_add(i as UPropertyNameChoice));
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

pub unsafe fn is_exact_property_value_alias(
    property_value_name: *const i8,
    property: UProperty,
    property_value: i32,
) -> bool {
    let short_name = u_get_property_value_name_78(property, property_value, U_SHORT_PROPERTY_NAME);
    if !short_name.is_null() && strcmp(property_value_name, short_name) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name = u_get_property_value_name_78(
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

pub unsafe fn extract_strings_from_unicode_set(
    set: *const UnicodeSet,
    strings: *mut ZoneMapTree,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
) {
    rt::local!(
        SmallZoneVector<*mut Tree, 8>,
        string_storage = SmallZoneVector::<*mut Tree, 8>::construct::<{ INLINE_SIZE_8 }>(zone)
    );
    rt::local!(string_builder = TextBuilderBuildAST::construct(zone, string_storage, flags));
    let needs_case_folding = is_ignore_case(flags);
    rt::object!(UnicodeSetIterator, iter = construct_from_unicode_set(set));
    UnicodeSetIterator::skip_to_strings(iter);
    while next(iter) != 0 {
        let s = get_string(iter);
        let p = UnicodeString::get_buffer(s);
        let length = UnicodeString::length(s);
        let string = Zone::make::<ZoneList<u32>>(zone, ZoneList::<u32>::new(length, zone));
        let mut i: i32 = 0;
        while i < length {
            let mut c: i32 = 0;
            c = *p.offset(i as isize) as i32;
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
            TextBuilderBuildAST::add_unicode_character(string_builder, c as u32);
            if needs_case_folding {
                c = u_fold_case_78(c, 0);
            }
            ZoneList::<u32>::add_2(string, c as u32, zone);
        }
        MapTree::emplace_2::<Vector<u32>, *mut Tree, Vector<u32>, *mut Tree>(
            strings as *mut MapTree,
            &mut ZoneList::<u32>::to_vector(string),
            &mut TextBuilderBuildAST::to_regexp(string_builder),
        );
        SmallVectorZoneAllocator::<*mut Tree, 8>::clear(string_storage as *mut SmallVectorZoneAllocator<*mut Tree, 8>);
    }
}

/// Appends the ranges of |set| to |result_ranges|. In /vi mode, the set is
/// closed over simple case folding first; this must precede the complement.
pub unsafe fn add_unicode_set_ranges(
    set: *mut UnicodeSet,
    negate: bool,
    flags: FlagsPropertyHandlerFlags,
    result_ranges: *mut ZoneList<CharacterRange>,
    zone: *mut Zone,
) {
    let needs_case_folding = is_unicode_sets(flags) && is_ignore_case(flags);
    if needs_case_folding {
        close_over(set, USET_SIMPLE_CASE_INSENSITIVE as i32);
    }
    remove_all_strings(set);
    if negate {
        complement(set);
    }
    let mut i: i32 = 0;
    while i < get_range_count(set) {
        ZoneList::<CharacterRange>::add(
            result_ranges,
            &CharacterRange::range(get_range_start(set, i) as u32, get_range_end(set, i) as u32),
            zone,
        );
        i += 1;
    }
}

pub unsafe fn lookup_property_value_name_build_ast(
    property: UProperty,
    property_value_name: *const i8,
    negate: bool,
    result_ranges: *mut ZoneList<CharacterRange>,
    result_strings: *mut ZoneMapTree,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
) -> ClassSetResultBuildAST {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_get_property_value_enum_78(property_for_lookup, property_value_name);
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResultBuildAST::failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !is_exact_property_value_alias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResultBuildAST::failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::object!(UnicodeSet, set = construct_4());
    apply_int_property_value(set, property, property_value, &raw mut ec);
    if u_failure(ec) != 0 || is_empty(set) != 0 {
        return ClassSetResultBuildAST::failure();
    }
    let contains_strings = has_strings(set) != 0;
    if contains_strings {
        extract_strings_from_unicode_set(set, result_strings, flags, zone);
    }
    add_unicode_set_ranges(set, negate, flags, result_ranges, zone);
    ClassSetResultBuildAST::new(std::ptr::null_mut::<Tree>(), contains_strings)
}

pub unsafe fn lookup_property_value_name_verify_syntax(
    property: UProperty,
    property_value_name: *const i8,
    negate: bool,
    result_ranges: *mut ZoneList<CharacterRange>,
    result_strings: *mut ZoneMapTree,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
) -> ClassSetResultVerifySyntax {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_get_property_value_enum_78(property_for_lookup, property_value_name);
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResultVerifySyntax::failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !is_exact_property_value_alias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResultVerifySyntax::failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::object!(UnicodeSet, set = construct_4());
    apply_int_property_value(set, property, property_value, &raw mut ec);
    if u_failure(ec) != 0 || is_empty(set) != 0 {
        return ClassSetResultVerifySyntax::failure();
    }
    let contains_strings = has_strings(set) != 0;
    ClassSetResultVerifySyntax::new(contains_strings)
}

#[inline]
pub unsafe fn name_equals<const N: usize>(name: *const i8, literal: *const [i8; N]) -> bool {
    strncmp(name, literal as *const i8, N + 1) == 0
}

pub unsafe fn lookup_special_property_value_name_build_ast(
    name: *const i8,
    result: *mut ZoneList<CharacterRange>,
    negate: bool,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
) -> bool {
    if name_equals::<4>(name, rt::literal(b"Any\0")) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        } else {
            ZoneList::<CharacterRange>::add(result, &CharacterRange::everything(), zone);
        }
    } else if name_equals::<6>(name, rt::literal(b"ASCII\0")) {
        {
            rt::object!(UnicodeSet, set = construct_with_start(0, 0x7F));
            add_unicode_set_ranges(set, negate, flags, result, zone);
        }
    } else if name_equals::<9>(name, rt::literal(b"Assigned\0")) {
        return lookup_property_value_name_build_ast(
            UCHAR_GENERAL_CATEGORY,
            c"Unassigned".as_ptr(),
            !negate,
            result,
            std::ptr::null_mut::<ZoneMapTree>(),
            flags,
            zone,
        )
        .success;
    } else {
        return false;
    }
    true
}

pub unsafe fn lookup_special_property_value_name_verify_syntax(
    name: *const i8,
    result: *mut ZoneList<CharacterRange>,
    negate: bool,
    flags: FlagsPropertyHandlerFlags,
    zone: *mut Zone,
) -> bool {
    if name_equals::<4>(name, rt::literal(b"Any\0")) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        }
    } else if !name_equals::<6>(name, rt::literal(b"ASCII\0")) {
        if name_equals::<9>(name, rt::literal(b"Assigned\0")) {
            return lookup_property_value_name_verify_syntax(
                UCHAR_GENERAL_CATEGORY,
                c"Unassigned".as_ptr(),
                !negate,
                result,
                std::ptr::null_mut::<ZoneMapTree>(),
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
pub unsafe fn is_supported_binary_property(property: UProperty, unicode_sets: bool) -> bool {
    match property {
        // 'Any' is not supported by ICU. See lookup_special_property_value_name.
        // 'ASCII' is not supported by ICU. See lookup_special_property_value_name.
        // 'Assigned' is not supported by ICU. See lookup_special_property_value_name.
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

pub unsafe fn is_binary_property_of_strings(property: UProperty) -> bool {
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

pub unsafe fn is_unicode_property_value_character(c: i8) -> bool {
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

pub unsafe fn may_contain_strings_build_ast(type_: ClassSetOperandType, operand: ClassSetResultBuildAST) -> bool {
    match type_ {
        ClassSetOperandType::ClassSetCharacter | ClassSetOperandType::ClassSetRange => false,
        ClassSetOperandType::CharacterClassEscape
        | ClassSetOperandType::ClassStringDisjunction
        | ClassSetOperandType::NestedClass => operand.may_contain_strings,
    }
}

pub unsafe fn may_contain_strings_verify_syntax(
    type_: ClassSetOperandType,
    operand: ClassSetResultVerifySyntax,
) -> bool {
    match type_ {
        ClassSetOperandType::ClassSetCharacter | ClassSetOperandType::ClassSetRange => false,
        ClassSetOperandType::CharacterClassEscape
        | ClassSetOperandType::ClassStringDisjunction
        | ClassSetOperandType::NestedClass => operand.may_contain_strings,
    }
}

impl AddEmpty for BuilderBuildAST {
    #[inline(always)]
    unsafe fn add_empty(this: *mut Self) { BuilderBuildAST::add_empty(this) }
}

impl AddAtom for BuilderBuildAST {
    #[inline(always)]
    unsafe fn add_atom(this: *mut Self, term: *mut Tree) { BuilderBuildAST::add_atom(this, term) }
}

impl Parser {
    pub unsafe fn parse_regexp_from_heap_string(
        isolate: *mut Isolate,
        zone: *mut Zone,
        input: DirectHandle<String>,
        flags: FlagsPropertyHandlerFlags,
        result: *mut CompileData,
    ) -> bool {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let stack_limit = StackGuard::real_climit(Isolate::stack_guard(isolate));
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, input.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const content) {
            let v = FlatContent::to_one_byte_vector(&raw const content);
            {
                rt::local!(
                    t = ParserImpl::<u8, { ParseMode::BuildAST as i32 }>::construct(
                        v.begin(),
                        v.length(),
                        flags,
                        stack_limit,
                        zone,
                        no_gc
                    )
                );
                ParserImpl::<u8, { ParseMode::BuildAST as i32 }>::parse(t, result)
            }
        } else {
            let v = FlatContent::to_uc16_vector(&raw const content);
            {
                rt::local!(
                    t = ParserImpl::<u16, { ParseMode::BuildAST as i32 }>::construct(
                        v.begin(),
                        v.length(),
                        flags,
                        stack_limit,
                        zone,
                        no_gc
                    )
                );
                ParserImpl::<u16, { ParseMode::BuildAST as i32 }>::parse(t, result)
            }
        }
    }

    pub unsafe fn verify_regexp_syntax<CharT: Copy>(
        zone: *mut Zone,
        stack_limit: usize,
        input: *const CharT,
        input_length: i32,
        flags: FlagsPropertyHandlerFlags,
        result: *mut CompileData,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        ParserImpl<CharT, { ParseMode::VerifySyntax as i32 }>: ReadNext + ReadNext_2,
    {
        rt::local!(
            t = ParserImpl::<CharT, { ParseMode::VerifySyntax as i32 }>::construct(
                input,
                input_length,
                flags,
                stack_limit,
                zone,
                *no_gc
            )
        );
        ParserImpl::<CharT, { ParseMode::VerifySyntax as i32 }>::parse_2(t, result)
    }
}

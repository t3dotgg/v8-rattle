// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-parser.cc, src/regexp/regexp-parser.h

use std::marker::PhantomData;
use crate::imports::{
    apply_int_property_value, close_over, complement, construct_4, construct_from_unicode_set, construct_with_start,
    get_range_count, get_range_end, get_range_start, get_string, has_strings, is_empty, next, remove_all_strings, size,
    strcmp, strncmp, u_fold_case_78, u_get_property_enum_78, u_get_property_name_78, u_get_property_value_enum_78,
    u_get_property_value_name_78,
};
use crate::lib::map;
use crate::lib::map::{MapTree, ne};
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
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use crate::lib::third_party::icu::source::common::unicode::usetiter::UnicodeSetIterator;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strings::hex_value;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_8};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::string::{FlatContent, String};
use crate::src::regexp::regexp::CompileData;
use crate::src::regexp::regexp_ast::{
    Assertion, AssertionType, Atom, BackReference, Capture, CharacterClassStringLess, CharacterRange, ClassRanges,
    ClassSetExpression, Empty, Group, Interval, Lookaround, LookaroundType, OperationType, Quantifier, QuantifierType,
    StandardCharacterSet, Text, Tree, standard_character_set,
};
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_flags::{
    is_dot_all, is_ignore_case, is_multiline, is_unicode, is_unicode_sets, try_flag_from_char,
};
use crate::src::regexp::regexp_macro_assembler::{
    LEAD_SURROGATE_START, NON_BMP_START, RegExpMacroAssembler, TRAIL_SURROGATE_END,
};
use crate::src::regexp::special_case::{CaseFolding, CaseFoldingMode};
use crate::src::sandbox::check::sbxcheck;
use crate::src::strings::char_predicates::{is_decimal_digit, is_identifier_part, is_identifier_start};
use crate::src::strings::unicode::Utf16;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone::{ConstructWithPreviousState, Zone};
use crate::src::zone::zone_containers::{CharacterClassStrings, SmallZoneVector, ZoneMap, ZoneVector, eq, lt};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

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
    pub zone: Ptr<Zone>,
    pub flags: Flags<i32, i32, i32>,
    pub characters: Ptr<ZoneList<u16>>,
    pub terms: Ptr<SmallZoneVector<Ptr<Tree>, 8>>,
    pub text: SmallZoneVector<Ptr<Tree>, 8>,
}

impl TextBuilderBuildAST {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        terms_storage: Ptr<SmallZoneVector<Ptr<Tree>, 8>>,
        flags: Flags<i32, i32, i32>,
    ) {
        self.m().zone = zone;
        self.m().flags = flags;
        self.m().characters = Ptr::null();
        self.m().terms = terms_storage;
        self.text.construct::<{ INLINE_SIZE_8 }>(zone);
    }

    #[inline]
    pub unsafe fn ignore_case(&self) -> bool { is_ignore_case(self.flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(&self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode(self.flags) || is_unicode_sets(self.flags)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    pub unsafe fn flush_characters(&self) {
        if !self.characters.is_null() {
            let mut atom = self.zone().make(Atom::new(self.characters.to_const_vector())).cast::<Tree>();
            self.m().characters = Ptr::null();
            self.text.emplace_back(atom.p());
        }
    }

    pub unsafe fn flush_text(&self) {
        self.flush_characters();
        let num_text = self.text.size();
        if num_text == 0 {
            return;
        } else if num_text == 1 {
            self.terms.emplace_back(self.text.back_mut());
        } else {
            let mut text = self.zone().make(Text::new(self.zone()));
            for i in 0..num_text {
                (*self.text.index_mut(i)).dyn_append_to_text(text, self.zone());
            }
            self.terms.emplace_back_2::<Text>(text.p());
        }
        self.text.clear();
    }

    pub unsafe fn add_character(&self, c: u16) {
        if self.needs_desugaring_for_ignore_case(c as u32) {
            self.add_class_ranges_for_desugaring(c as u32);
            return;
        }
        if self.characters.is_null() {
            self.m().characters = self.zone().make(ZoneList::<u16>::new(4, self.zone()));
        }
        (*self.characters).add_2(c, self.zone());
    }

    pub unsafe fn add_unicode_character(&self, c: u32) {
        if c > Utf16::MAX_NON_SURROGATE_CHAR_CODE {
            // DCHECK(is_unicode_mode());
            if self.needs_desugaring_for_ignore_case(c) {
                self.add_class_ranges_for_desugaring(c);
            } else {
                let surrogate_pair = ZoneList::<u16>::new(2, self.zone());
                surrogate_pair.add_2(Utf16::lead_surrogate(c), self.zone());
                surrogate_pair.add_2(Utf16::trail_surrogate(c), self.zone());
                let atom = self.zone().make(Atom::new(surrogate_pair.to_const_vector()));
                self.add_atom(atom.cast());
            }
        } else if self.is_unicode_mode() && (Utf16::is_lead_surrogate(c as i32) || Utf16::is_trail_surrogate(c as i32))
        {
            self.add_class_ranges_for_desugaring(c);
        } else {
            self.add_character(c as u16);
        }
    }

    pub unsafe fn add_class_ranges(&self, cr: Ptr<ClassRanges>) {
        if self.needs_desugaring_for_unicode(cr) {
            // With /u or /v, character class needs to be desugared, so it
            // must be a standalone term instead of being part of a Text.
            self.add_term(cr.cast());
        } else {
            self.add_atom(cr.cast());
        }
    }

    pub unsafe fn add_class_ranges_for_desugaring(&self, c: u32) {
        self.add_term(
            self.zone()
                .make_class_ranges(
                    self.zone(),
                    CharacterRange::list(self.zone(), CharacterRange::singleton(c)),
                    Flags::<u32, u32, u32>::new(),
                )
                .cast(),
        );
    }

    pub unsafe fn add_atom(&self, mut atom: Ptr<Tree>) {
        // DCHECK(atom->is_text_element());
        self.flush_characters();
        self.text.emplace_back(atom.p());
    }

    pub unsafe fn add_term(&self, mut term: Ptr<Tree>) {
        // DCHECK(term->is_text_element());
        self.flush_text();
        self.terms.emplace_back(term.p());
    }

    pub unsafe fn needs_desugaring_for_unicode(&self, cc: Ptr<ClassRanges>) -> bool {
        if !self.is_unicode_mode() {
            return false;
        }
        // TODO(yangguo): we could be smarter than this. Case-insensitivity does not
        // necessarily mean that we need to desugar. It's probably nicer to have a
        // separate pass to figure out unicode desugarings.
        if self.ignore_case() {
            return true;
        }
        let mut ranges = cc.ranges(self.zone());
        CharacterRange::canonicalize(ranges);
        if cc.is_negated() {
            let negated_ranges = self.zone().make(ZoneList::<CharacterRange>::new(ranges.length(), self.zone()));
            CharacterRange::negate(ranges, negated_ranges, self.zone());
            ranges = negated_ranges;
        }
        let mut i = ranges.length().wrapping_sub(1);
        while i >= 0 {
            let from = ranges.at(i).from();
            let to = ranges.at(i).to();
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
    pub unsafe fn needs_desugaring_for_ignore_case(&self, c: u32) -> bool {
        if self.is_unicode_mode() && self.ignore_case() {
            if c <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                return CaseFolding::has_supplementary_equivalents(c as u16);
            }
            rt::local!(set, UnicodeSet);
            construct_with_start(set.raw(), c as i32, c as i32);
            let _set = rt::guard(set);
            CaseFolding::close_over(set, CaseFoldingMode::Unicode);
            return size(set.raw()) > 1;
        }
        // In the case where ICU is not included, we act as if the unicode flag is
        // not set, and do not desugar.
        false
    }

    pub unsafe fn pop_last_atom(&self) -> Ptr<Tree> {
        let mut atom = Ptr::<Tree>::null();
        if !self.characters.is_null() {
            let mut char_vector = self.characters.to_const_vector();
            let num_chars = char_vector.length();
            if num_chars > 1 {
                let prefix = char_vector.sub_vector(0, (num_chars - 1) as usize);
                self.text.emplace_back_2::<Atom>(Ptr::to(&mut self.zone().make(Atom::new(prefix))));
                char_vector = char_vector.sub_vector((num_chars - 1) as usize, num_chars as usize);
            }
            self.m().characters = Ptr::null();
            atom = self.zone().make(Atom::new(char_vector)).cast();
            return atom;
        } else if !self.text.empty() {
            atom = *self.text.back_mut();
            self.text.pop_back(1);
            return atom;
        }
        Ptr::null()
    }

    pub unsafe fn to_regexp(&self) -> Ptr<Tree> {
        self.flush_text();
        let number_of_terms = self.terms.size();
        if number_of_terms == 0 {
            return self.zone().make(Empty::new()).cast();
        }
        if number_of_terms == 1 {
            return *self.terms.back_mut();
        }
        self.zone()
            .make_alternative(self.zone().make(ZoneList::with_other_vector(
                vector_of_with_size(self.terms.begin_mut(), self.terms.size()).to_vector(),
                self.zone(),
            )))
            .cast()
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
        zone: Ptr<Zone>,
        terms_storage: Ptr<SmallZoneVector<Ptr<Tree>, 8>>,
        flags: Flags<i32, i32, i32>,
    ) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn to_regexp(&self) -> Ptr<Tree> { Ptr::null() }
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
    pub tree: Ptr<Tree>,
    pub may_contain_strings: bool,
    pub success: bool,
}

impl ClassSetResultBuildAST {
    /// Allow implicit construction to support report_error, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(t: Ptr<Tree>, mcs: bool) -> Self { Self { tree: t, may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn failure() -> Self { Self::with_succ(Ptr::null(), false, false) }

    #[inline]
    pub unsafe fn with_succ(t: Ptr<Tree>, mcs: bool, succ: bool) -> Self {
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

pub static CLASS_SET_RESULT_TREE: rt::Const<Ptr<Tree>> = rt::Const::new(Ptr::null());

impl ClassSetResultVerifySyntax {
    #[inline]
    pub unsafe fn new(mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    /// Allow implicit construction to support report_error, CHECK_FAILED, etc.
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn with_value(t: Ptr<Tree>, mcs: bool) -> Self { Self { may_contain_strings: mcs, success: true } }

    #[inline]
    pub unsafe fn failure() -> Self { Self::with_succ(false, false) }

    #[inline]
    pub unsafe fn with_succ(mcs: bool, succ: bool) -> Self { Self { may_contain_strings: mcs, success: succ } }
}

/// Accumulates RegExp atoms and assertions into lists of terms and alternatives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderBuildAST {
    pub zone: Ptr<Zone>,
    pub pending_empty: bool,
    pub flags: Flags<i32, i32, i32>,
    pub terms: SmallZoneVector<Ptr<Tree>, 8>,
    pub alternatives: SmallZoneVector<Ptr<Tree>, 8>,
    pub text_builder: TextBuilderBuildAST,
}

impl BuilderBuildAST {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, flags: Flags<i32, i32, i32>) {
        self.m().zone = zone;
        self.m().pending_empty = false;
        self.m().flags = flags;
        self.terms.construct::<{ INLINE_SIZE_8 }>(zone);
        self.alternatives.construct::<{ INLINE_SIZE_8 }>(zone);
        self.text_builder.construct(zone, self.terms.p(), flags);
    }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<i32, i32, i32> { self.flags }

    #[inline]
    pub unsafe fn multiline(&self) -> bool { is_multiline(self.flags) }

    #[inline]
    pub unsafe fn dotall(&self) -> bool { is_dot_all(self.flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(&self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode(self.flags) || is_unicode_sets(self.flags)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn text_builder(&self) -> Ptr<TextBuilderBuildAST> { self.text_builder.p() }

    pub unsafe fn flush_text(&self) { self.text_builder().flush_text(); }

    pub unsafe fn add_character(&self, c: u16) {
        self.m().pending_empty = false;
        self.text_builder().add_character(c);
    }

    pub unsafe fn add_unicode_character(&self, c: u32) {
        self.m().pending_empty = false;
        self.text_builder().add_unicode_character(c);
    }

    /// "Adds" an empty expression. Does nothing except consume a
    /// following quantifier
    pub unsafe fn add_empty(&self) { self.m().pending_empty = true; }

    pub unsafe fn add_class_ranges(&self, cc: Ptr<ClassRanges>) {
        self.m().pending_empty = false;
        self.text_builder().add_class_ranges(cc);
    }

    pub unsafe fn add_atom(&self, mut term: Ptr<Tree>) {
        if !term.is_null() && term.dyn_is_empty() {
            self.add_empty();
            return;
        }
        self.m().pending_empty = false;
        if term.dyn_is_text_element() {
            self.text_builder().add_atom(term);
        } else {
            self.flush_text();
            self.terms.emplace_back(term.p());
        }
    }

    pub unsafe fn add_term(&self, mut term: Ptr<Tree>) {
        self.m().pending_empty = false;
        // DCHECK(!term->is_empty());
        if term.dyn_is_text_element() {
            self.text_builder().add_term(term);
        } else {
            self.flush_text();
            self.terms.emplace_back(term.p());
        }
    }

    pub unsafe fn add_assertion(&self, mut assert_: Ptr<Tree>) {
        self.m().pending_empty = false;
        self.flush_text();
        self.terms.emplace_back(assert_.p());
    }

    /// '|'
    pub unsafe fn new_alternative(&self) { self.flush_terms(); }

    pub unsafe fn flush_terms(&self) {
        self.flush_text();
        let num_terms = self.terms.size();
        let mut alternative: Ptr<Tree> = if num_terms == 0 {
            self.zone().make(Empty::new()).cast()
        } else if num_terms == 1 {
            *self.terms.back_mut()
        } else {
            self.zone()
                .make_alternative(self.zone().make(ZoneList::with_other_vector(
                    vector_of_with_size(self.terms.begin_mut(), self.terms.size()).to_vector(),
                    self.zone(),
                )))
                .cast()
        };
        self.alternatives.emplace_back(alternative.p());
        self.terms.clear();
    }

    pub unsafe fn to_regexp(&self) -> Ptr<Tree> {
        self.flush_terms();
        let num_alternatives = self.alternatives.size();
        if num_alternatives == 0 {
            return self.zone().make(Empty::new()).cast();
        }
        if num_alternatives == 1 {
            return *self.alternatives.back_mut();
        }
        self.zone()
            .make_disjunction(self.zone().make(ZoneList::with_other_vector(
                vector_of_with_size(self.alternatives.begin_mut(), self.alternatives.size()).to_vector(),
                self.zone(),
            )))
            .cast()
    }

    pub unsafe fn add_quantifier_to_atom(
        &self,
        min: i32,
        max: i32,
        index: i32,
        quantifier_type: QuantifierType,
    ) -> bool {
        if self.pending_empty {
            self.m().pending_empty = false;
            return true;
        }
        let mut atom = self.text_builder().pop_last_atom();
        if !atom.is_null() {
            self.flush_text();
        } else if !self.terms.empty() {
            atom = *self.terms.back_mut();
            self.terms.pop_back(1);
            if atom.dyn_is_lookaround() {
                // With /u or /v, lookarounds are not quantifiable.
                if self.is_unicode_mode() {
                    return false;
                }
                // Lookbehinds are not quantifiable.
                if matches!(atom.dyn_as_lookaround().type_(), LookaroundType::LOOKBEHIND) {
                    return false;
                }
            }
            if atom.max_match() == 0 {
                // Guaranteed to only match an empty string.
                if min == 0 {
                    return true;
                }
                self.terms.emplace_back(atom.p());
                return true;
            }
        } else {
            // Only call immediately after adding an atom or character!
            unreachable!();
        }
        self.terms.emplace_back_2::<Quantifier>(Ptr::to(&mut self.zone().make(Quantifier::new(
            min,
            max,
            quantifier_type,
            index,
            atom,
        ))));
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
    pub flags: Flags<i32, i32, i32>,
}

impl BuilderVerifySyntax {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, flags: Flags<i32, i32, i32>) -> Self {
        Self { last_term_is_lookaround: false, last_lookaround_type: LookaroundType::LOOKAHEAD, flags }
    }

    #[inline]
    pub unsafe fn add_character(&self, character: u16) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_unicode_character(&self, character: u32) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_empty(&self) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_class_ranges(&self, cc: Ptr<ClassRanges>) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_atom(&self, term: Ptr<Tree>) {
        if !term.is_null() && term.dyn_is_empty() {
            self.add_empty();
            return;
        }
        // Use add_lookaround in verify_syntax mode instead of add_atom for
        // lookarounds.
        rt::dcheck!(!!term.is_null() || !term.dyn_is_lookaround());
        self.m().last_term_is_lookaround = false;
    }

    #[inline]
    pub unsafe fn add_lookaround(&self, type_: LookaroundType) {
        self.m().last_term_is_lookaround = true;
        self.m().last_lookaround_type = type_;
    }

    #[inline]
    pub unsafe fn add_term(&self, term: Ptr<Tree>) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn add_assertion(&self, assert_: Ptr<Tree>) { self.m().last_term_is_lookaround = false; }

    #[inline]
    pub unsafe fn new_alternative(&self) { self.m().last_term_is_lookaround = false; }

    /// Used during syntax verification (ParseMode::VerifySyntax) to enforce
    /// spec-compliant quantifier restrictions on lookaround assertions without AST
    /// node allocations. Lookbehinds are never quantifiable, and lookaheads are
    /// non-quantifiable in unicode mode (/u or /v).
    #[inline]
    pub unsafe fn add_quantifier_to_atom(&self, min: i32, max: i32, index: i32, type_: QuantifierType) -> bool {
        if self.last_term_is_lookaround {
            if self.is_unicode_mode() {
                return false;
            }
            if matches!(self.last_lookaround_type, LookaroundType::LOOKBEHIND) {
                return false;
            }
        }
        self.m().last_term_is_lookaround = false;
        true
    }

    #[inline]
    pub unsafe fn to_regexp(&self) -> Ptr<Tree> { Ptr::null() }

    #[inline]
    pub unsafe fn flags(self) -> Flags<i32, i32, i32> { self.flags }

    #[inline]
    pub unsafe fn dotall(self) -> bool { is_dot_all(self.flags) }

    #[inline]
    pub unsafe fn is_unicode_mode(self) -> bool { is_unicode(self.flags) || is_unicode_sets(self.flags) }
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
    pub previous_state: Ptr<ParserState<MODE, T>>,
    /// Builder for the stored disjunction.
    pub builder: T,
    /// Stored disjunction type (capture, look-ahead or grouping), if any.
    pub group_type: SubexpressionType,
    /// Stored read direction.
    pub lookaround_type: LookaroundType,
    /// Stored disjunction's capture index (if any).
    pub disjunction_capture_index: i32,
    /// Stored capture name (if any).
    pub capture_name: Ptr<ZoneVector<u16>>,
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
        &self,
        previous_state: Ptr<Self>,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: Ptr<ZoneVector<u16>>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) {
        self.m().previous_state = previous_state;
        self.builder.construct(zone, flags);
        self.m().group_type = group_type;
        self.m().lookaround_type = lookaround_type;
        self.m().disjunction_capture_index = disjunction_capture_index;
        self.m().capture_name = capture_name;
        self.non_participating_capture_group_intervals.construct::<{ INLINE_SIZE_1 }>(zone);
        if !previous_state.is_null() {
            self.non_participating_capture_group_intervals.insert(
                self.non_participating_capture_group_intervals.begin_mut(),
                previous_state.non_participating_capture_group_intervals.p(),
            );
        }
    }
}

impl ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax> {
    #[inline]
    pub unsafe fn construct(
        &self,
        previous_state: Ptr<Self>,
        group_type: SubexpressionType,
        lookaround_type: LookaroundType,
        disjunction_capture_index: i32,
        capture_name: Ptr<ZoneVector<u16>>,
        flags: Flags<i32, i32, i32>,
        zone: Ptr<Zone>,
    ) {
        self.m().previous_state = previous_state;
        self.m().builder = BuilderVerifySyntax::new(zone, flags);
        self.m().group_type = group_type;
        self.m().lookaround_type = lookaround_type;
        self.m().disjunction_capture_index = disjunction_capture_index;
        self.m().capture_name = capture_name;
        self.non_participating_capture_group_intervals.construct::<{ INLINE_SIZE_1 }>(zone);
        if !previous_state.is_null() {
            self.non_participating_capture_group_intervals.insert(
                self.non_participating_capture_group_intervals.begin_mut(),
                previous_state.non_participating_capture_group_intervals.p(),
            );
        }
    }
}

impl<const MODE: i32, T: Copy> ParserState<MODE, T> {
    /// Parser state of containing expression, if any.
    #[inline]
    pub unsafe fn previous_state(&self) -> Ptr<Self> { self.previous_state }

    #[inline]
    pub unsafe fn is_subexpression(&self) -> bool { !self.previous_state.is_null() }

    /// Builder building this regexp's AST.
    #[inline]
    pub unsafe fn builder(&self) -> Ptr<T> { self.builder.p() }

    /// Type of regexp being parsed (parenthesized group or entire regexp).
    #[inline]
    pub unsafe fn group_type(&self) -> SubexpressionType { self.group_type }

    /// Lookahead or Lookbehind.
    #[inline]
    pub unsafe fn lookaround_type(&self) -> LookaroundType { self.lookaround_type }

    /// Index in captures array of first capture in this sub-expression, if any.
    /// Also the capture index of this sub-expression itself, if group_type
    /// is CAPTURE.
    #[inline]
    pub unsafe fn capture_index(&self) -> i32 { self.disjunction_capture_index }

    /// The name of the current sub-expression, if group_type is CAPTURE. Only
    /// used for named captures.
    #[inline]
    pub unsafe fn capture_name(&self) -> Ptr<ZoneVector<u16>> { self.capture_name }

    #[inline]
    pub unsafe fn non_participating_capture_group_intervals(&self) -> Ptr<SmallZoneVector<Interval, 1>> {
        self.non_participating_capture_group_intervals.p()
    }

    #[inline]
    pub unsafe fn is_named_capture(&self) -> bool { !self.capture_name.is_null() }

    /// Check whether the parser is inside a capture group with the given index.
    #[inline]
    pub unsafe fn is_inside_capture_group(&self, index: i32) -> bool {
        let mut s = self.p();
        while !s.is_null() {
            'next: {
                if !matches!(s.group_type(), SubexpressionType::CAPTURE) {
                    break 'next;
                }
                // Return true if we found the matching capture index.
                if index == s.capture_index() {
                    return true;
                }
                // Abort if index is larger than what has been parsed up till this state.
                if index > s.capture_index() {
                    return false;
                }
            }
            s = s.previous_state();
        }
        false
    }

    /// Check whether the parser is inside a capture group with the given name.
    #[inline]
    pub unsafe fn is_inside_capture_group_u16(&self, name: Ptr<ZoneVector<u16>>) -> bool {
        // DCHECK_NOT_NULL(name);
        let mut s = self.p();
        while !s.is_null() {
            'next: {
                if s.capture_name().is_null() {
                    break 'next;
                }
                if eq(s.capture_name(), name) {
                    return true;
                }
            }
            s = s.previous_state();
        }
        false
    }

    #[inline]
    pub unsafe fn new_alternative(&self, captures_started: i32) {
        // Nothing to do if there were no new captures started before the
        // alternative.
        if self.capture_index() == captures_started {
            return;
        }
        // +1 to create a closed interval (capture_index() is exclusive).
        let from = self.capture_index().wrapping_add(1);
        let to = captures_started;
        // DCHECK_LE(from, to);
        // Extend the last interval if we increase its range by exactly 1.
        if !self.non_participating_capture_group_intervals().empty()
            && self.non_participating_capture_group_intervals().back().to().wrapping_add(1) == to
        {
            let interval = self.non_participating_capture_group_intervals.back_mut();
            // DCHECK(!interval.is_empty());
            // DCHECK_GE(from, interval.from());
            *interval.m() = interval.union_(Interval::with_from(from, to));
        } else {
            self.non_participating_capture_group_intervals.push_back(Interval::with_from(from, to));
        }
    }
}

rt::forward!(ParserState<{ ParseMode::BuildAST as i32 }> as ConstructWithPreviousState: construct(&self, previous_state: Ptr<ParserState<{ ParseMode::BuildAST as i32 }>>, group_type: SubexpressionType, lookaround_type: LookaroundType, disjunction_capture_index: i32, capture_name: Ptr<ZoneVector<u16>>, flags: Flags<i32, i32, i32>, zone: Ptr<Zone>) = Self::construct);
rt::forward!(ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax> as ConstructWithPreviousState: construct(&self, previous_state: Ptr<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>, group_type: SubexpressionType, lookaround_type: LookaroundType, disjunction_capture_index: i32, capture_name: Ptr<ZoneVector<u16>>, flags: Flags<i32, i32, i32>, zone: Ptr<Zone>) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserImpl<CharT, const MODE: i32> {
    pub no_gc: DisallowGarbageCollection,
    pub zone: Ptr<Zone>,
    pub error: Error,
    pub error_pos: i32,
    pub captures: Ptr<ZoneList<Ptr<Capture>>>,
    /// Maps capture names to a list of capture indices with this name.
    pub named_captures: Ptr<ZoneMap<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<CharT, MODE>>>,
    pub named_back_references: Ptr<ZoneList<Ptr<BackReference>>>,
    pub input: Ptr<CharT>,
    pub input_length: i32,
    pub current: u32,
    pub flags: Flags<i32, i32, i32>,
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
    pub _of: PhantomData<CharT>,
}

impl<CharT: Copy, const MODE: i32> CaptureNameLess<CharT, MODE> {
    #[inline]
    // DCHECK_NOT_NULL(lhs);
    // DCHECK_NOT_NULL(rhs);
    pub unsafe fn call(self, lhs: Ptr<Capture>, rhs: Ptr<Capture>) -> bool { lt(lhs.name(), rhs.name()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForceUnicodeScope<CharT, const MODE: i32> {
    pub parser: Ptr<ParserImpl<CharT, MODE>>,
}

impl<CharT: Copy, const MODE: i32> ForceUnicodeScope<CharT, MODE> {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserImpl<CharT, MODE>>) -> Self {
        let this = Self { parser };
        // DCHECK(!parser->force_unicode);
        this.parser.m().force_unicode = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(parser->force_unicode);
        self.parser.m().force_unicode = false;
    }
}

impl<CharT: Copy, const MODE: i32> rt::Destroy for ForceUnicodeScope<CharT, MODE> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForceUnicodeScope<CharT, MODE>) { ForceUnicodeScope::<CharT, MODE>::destroy(&*this) }
}

impl<CharT: Copy> ParserImpl<CharT, { ParseMode::BuildAST as i32 }> {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents(&self) -> bool { self.is_unicode_mode() && self.ignore_case() }

    /// Reports whether the pattern might be used as a literal search string.
    /// Only use if the result of the parse is a single atom node.
    #[inline]
    pub unsafe fn simple(&self) -> bool { self.simple }

    #[inline]
    pub unsafe fn contains_anchor(&self) -> bool { self.contains_anchor }

    /// Pattern ::
    ///   Disjunction
    pub unsafe fn parse_pattern(&self) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        let result = self.parse_disjunction();
        if self.failed {
            return Ptr::null();
        }
        self.patch_named_back_references();
        if self.failed {
            return Ptr::null();
        }
        // DCHECK(!has_more());
        // If the result of parsing is a literal string atom, and it has the
        // same length as the input, then the atom is identical to the input.
        if result.dyn_is_atom() && result.dyn_as_atom().length() == self.input_length() {
            self.m().simple = true;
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
    pub unsafe fn parse_disjunction(&self) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        // Used to store current state while parsing subexpressions.
        rt::local!(
            ParserState<{ ParseMode::BuildAST as i32 }>,
            initial_state = <ParserState<{ ParseMode::BuildAST as i32 }>>::construct(
                Ptr::null(),
                SubexpressionType::INITIAL,
                LookaroundType::LOOKAHEAD,
                0,
                Ptr::null(),
                self.flags(),
                self.zone()
            )
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = initial_state.builder();
        'outer: loop {
            let on = self.current();
            match on {
                END_MARKER => {
                    if self.failed() {
                        // E.g. the initial Advance failed.
                        return Ptr::null();
                    }
                    if state.is_subexpression() {
                        // Inside a parenthesized group when hitting end of input.
                        return self.report_error(Error::UnterminatedGroup);
                    }
    // DCHECK_EQ(INITIAL, state->group_type());
                    // Parsing completed successfully.
                    return builder.to_regexp();
                }
                41 /* ')' */ => {
                    if !state.is_subexpression() {
                        return self.report_error(Error::UnmatchedParen);
                    }
    // DCHECK_NE(INITIAL, state->group_type());
                    self.advance();
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let mut body = builder.to_regexp();
                    let end_capture_index = self.captures_started();
                    let capture_index = state.capture_index();
                    let group_type = state.group_type();
                    // Build result of subexpression.
                    if matches!(group_type, SubexpressionType::CAPTURE) {
                        if state.is_named_capture() {
                            self.create_named_capture_at_index(state, capture_index);
                            if self.failed {
                                return Ptr::null();
                            }
                        }
                        let capture = self.get_capture(capture_index);
                        capture.set_body(body);
                        body = capture.cast();
                    } else if matches!(group_type, SubexpressionType::__GROUPING) {
                        body = self.zone().make(Group::new(body, builder.flags())).cast();
                    } else {
    // DCHECK(group_type == POSITIVE_LOOKAROUND || group_type == NEGATIVE_LOOKAROUND);
                        let is_positive = matches!(group_type, SubexpressionType::POSITIVE_LOOKAROUND);
                        body = self.zone().make(Lookaround::new(body, is_positive, end_capture_index.wrapping_sub(capture_index), capture_index, state.lookaround_type(), self.lookaround_count)).cast();
                        self.m().lookaround_count = self.lookaround_count.wrapping_add(1);
                    }
                    // Restore previous state.
                    state = state.previous_state();
                    builder = state.builder();
                    self.m().flags = builder.flags();
                    builder.add_atom(body);
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    self.advance();
                    state.new_alternative(self.captures_started());
                    builder.new_alternative();
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return self.report_error(Error::NothingToRepeat),
                94 /* '^' */ => {
                    self.advance();
                    let assertion = self.zone().make(Assertion::new(if builder.multiline() { AssertionType::START_OF_LINE } else { AssertionType::START_OF_INPUT }));
                    builder.add_assertion(assertion.cast());
                    self.set_contains_anchor();
                    continue;
                }
                36 /* '$' */ => {
                    self.advance();
                    let mut assertion_type: AssertionType = if builder.multiline() { AssertionType::END_OF_LINE } else { AssertionType::END_OF_INPUT };
                    let assertion = self.zone().make(Assertion::new(assertion_type));
                    builder.add_assertion(assertion.cast());
                    continue;
                }
                46 /* '.' */ => {
                    self.advance();
                    let ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
                    if builder.dotall() {
                        // Everything.
                        CharacterRange::add_class_escape(standard_character_set::EVERYTHING, ranges, false, self.zone());
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                        CharacterRange::add_class_escape(standard_character_set::NOT_LINE_TERMINATOR, ranges, false, self.zone());
                    }
                    let cc = self.zone().make_class_ranges(self.zone(), ranges, Flags::<u32, u32, u32>::new());
                    builder.add_class_ranges(cc);
                }
                40 /* '(' */ => {
                    state = self.parse_open_parenthesis(state);
                    if self.failed {
                        return Ptr::null();
                    }
                    builder = state.builder();
                    self.m().flags = builder.flags();
                    continue;
                }
                91 /* '[' */ => {
                    let cc = self.parse_character_class(builder);
                    if self.failed {
                        return Ptr::null();
                    }
                    if cc.tree.dyn_is_class_ranges() {
                        builder.add_class_ranges(cc.tree.dyn_as_class_ranges());
                    } else {
    // DCHECK(cc.tree->is_class_set_expression());
                        builder.add_term(cc.tree);
                    }
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = self.next();
                    if V8_FLAGS.js_regexp_buffer_boundaries.to_value() && self.is_unicode_mode() {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = AssertionType::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = AssertionType::START_OF_INPUT;
                                self.set_contains_anchor();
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
                            self.advance_with_dist(2);
                            let assertion = self.zone().make(Assertion::new(assertion_type));
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                    }
                    match escaped_char {
                        END_MARKER => return self.report_error(Error::EscapeAtEndOfPattern),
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
                                let is_backref = self.parse_back_reference_index(index.p());
                                if self.failed {
                                    return Ptr::null();
                                }
                                if is_backref {
                                    if state.is_inside_capture_group(index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        builder.add_empty();
                                    } else {
                                        let capture = self.get_capture(index);
                                        let atom = self.zone().make(BackReference::with_capture(capture, self.zone())).cast::<Tree>();
                                        builder.add_atom(atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if self.is_unicode_mode() {
                                    return self.report_error(Error::InvalidEscape);
                                }
                                let first_digit = self.next();
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    builder.add_character(first_digit as u16);
                                    self.advance_with_dist(2);
                                    break 'switch;
                                }
                            }
                            self.advance();
                            if self.is_unicode_mode() && self.next() >= b'0' as u32 && self.next() <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return self.report_error(Error::InvalidDecimalEscape);
                            }
                            let octal = self.parse_octal_literal();
                            builder.add_character(octal as u16);
                        }
                        98 /* 'b' */ => {
                            self.advance_with_dist(2);
                            let assertion = self.zone().make(Assertion::new(AssertionType::BOUNDARY));
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                        66 /* 'B' */ => {
                            self.advance_with_dist(2);
                            let assertion = self.zone().make(Assertion::new(AssertionType::NON_BOUNDARY));
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = self.next();
                            let ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
                            let parsed_character_class_escape = self.try_parse_character_class_escape(next, InClassEscapeState::NotInClass, ranges, Ptr::null(), self.zone(), self.add_unicode_case_equivalents());
                            if self.failed {
                                return Ptr::null();
                            }
                            if parsed_character_class_escape.success {
                                let cc = self.zone().make_class_ranges(self.zone(), ranges, Flags::<u32, u32, u32>::new());
                                builder.add_class_ranges(cc);
                            } else {
                                check!(!self.is_unicode_mode(), c"!IsUnicodeMode()");
                                self.advance_with_dist(2);
                                builder.add_character(next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = self.next();
                            let ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
                            let mut strings: Ptr<CharacterClassStrings> = Ptr::null();
                            if self.unicode_sets() {
                                strings = self.zone().make_zone_map::<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>(self.zone());
                            }
                            let parsed_character_class_escape = self.try_parse_character_class_escape(next, InClassEscapeState::NotInClass, ranges, strings, self.zone(), self.add_unicode_case_equivalents());
                            if self.failed {
                                return Ptr::null();
                            }
                            if parsed_character_class_escape.success {
                                let term: Ptr<Tree> = if self.unicode_sets() { self.zone().make_class_set_operand(ranges, strings).cast() } else { self.zone().make_class_ranges(self.zone(), ranges, Flags::<u32, u32, u32>::new()).cast() };
                                builder.add_term(term);
                            } else {
                                check!(!self.is_unicode_mode(), c"!IsUnicodeMode()");
                                self.advance_with_dist(2);
                                builder.add_character(next as u16);  // IdentityEscape.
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
                                let has_named_captures = self.has_named_captures(InClassEscapeState::NotInClass);
                                if self.failed {
                                    return Ptr::null();
                                }
                                if self.is_unicode_mode() || has_named_captures {
                                    self.advance_with_dist(2);
                                    self.parse_named_back_reference(builder, state);
                                    if self.failed {
                                        return Ptr::null();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = self.parse_character_escape(InClassEscapeState::NotInClass);
                            if self.failed {
                                return Ptr::null();
                            }
                            builder.add_unicode_character(c);
                        }
                    }
                }
                _ => {
                    if on == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = self.parse_interval_quantifier(dummy.p(), dummy.p());
                        if self.failed {
                            return Ptr::null();
                        }
                        if parsed {
                            return self.report_error(Error::NothingToRepeat);
                        }
                    }
                    if matches!(on, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if self.is_unicode_mode() {
                            return self.report_error(Error::LoneQuantifierBrackets);
                        }
                    }
                    builder.add_unicode_character(self.current());
                    self.advance();
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match self.current() {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::INFINITY;
                    self.advance();
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::INFINITY;
                    self.advance();
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    self.advance();
                }
                123 /* '{' */ => 'switch: {
                    if self.parse_interval_quantifier(min.p(), max.p()) {
                        if max < min {
                            return self.report_error(Error::RangeOutOfOrder);
                        }
                        break 'switch;
                    } else if self.is_unicode_mode() {
                        // Incomplete quantifiers are not allowed.
                        return self.report_error(Error::IncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = QuantifierType::GREEDY;
            if self.current() == b'?' as u32 {
                quantifier_type = QuantifierType::NON_GREEDY;
                self.advance();
            } else if FlagValues::REGEXP_POSSESSIVE_QUANTIFIER.to_value() && self.current() == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = QuantifierType::POSSESSIVE;
                self.advance();
            }
            if !builder.add_quantifier_to_atom(min, max, self.quantifier_count, quantifier_type) {
                return self.report_error(Error::InvalidQuantifier);
            }
            self.m().quantifier_count = self.quantifier_count.wrapping_add(1);
        }
    }

    pub unsafe fn parse_open_parenthesis(
        &self,
        state: Ptr<ParserState<{ ParseMode::BuildAST as i32 }>>,
    ) -> Ptr<ParserState<{ ParseMode::BuildAST as i32 }>>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut lookaround_type = state.lookaround_type();
        let mut is_named_capture = false;
        let mut capture_name: Ptr<ZoneVector<u16>> = Ptr::null();
        let mut subexpr_type = SubexpressionType::CAPTURE;
        let flags = state.builder().flags();
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let modifiers = Flags::<i32, i32, i32>::new();
        self.advance();
        if self.current() == b'?' as u32 {
            loop {
                let next = self.next();
                match next {
                    45 /* '-' */ => {
                        self.advance();
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            self.report_error(Error::MultipleFlagDashes);
                            return Ptr::null();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        self.advance();
                        parsing_modifiers = true;
                        let flag = *Ptr::to(&mut try_flag_from_char(next as i8)).value_move();
                        if bitand_4(modifiers, flag).to_mask_type() != 0 {
                            self.report_error(Error::RepeatedFlag);
                            return Ptr::null();
                        }
                        modifiers.bitor_assign(flag);
                        flags.set(flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        self.advance_with_dist(2);
                        parsing_modifiers = false;
                        subexpr_type = SubexpressionType::__GROUPING;
                    }
                    61 /* '=' */ => {
                        self.advance_with_dist(2);
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        self.advance_with_dist(2);
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        self.advance();
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        if self.next() == b'=' as u32 {
                            self.advance_with_dist(2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if self.next() == b'!' as u32 {
                            self.advance_with_dist(2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        self.m().has_named_captures = true;
                        self.advance();
                    }
                    _ => {
                        self.report_error(Error::InvalidGroup);
                        return Ptr::null();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_mask_type() == 0 {
                self.report_error(Error::InvalidFlagGroup);
                return Ptr::null();
            }
        }
        if matches!(subexpr_type, SubexpressionType::CAPTURE) {
            if self.captures_started >= RegExpMacroAssembler::MAX_CAPTURES {
                self.report_error(Error::TooManyCaptures);
                return Ptr::null();
            }
            self.m().captures_started = self.captures_started.wrapping_add(1);
            if is_named_capture {
                capture_name = self.parse_capture_group_name();
                if self.failed {
                    return Ptr::null();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        self.zone().make_parser_state(
            state,
            subexpr_type,
            lookaround_type,
            self.captures_started,
            capture_name,
            flags,
            self.zone(),
        )
    }

    pub unsafe fn parse_named_back_reference(
        &self,
        builder: Ptr<BuilderBuildAST>,
        state: Ptr<ParserState<{ ParseMode::BuildAST as i32 }>>,
    ) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // The parser is assumed to be on the '<' in \k<name>.
        if self.current() != b'<' as u32 {
            self.report_error(Error::InvalidNamedReference);
            return false;
        }
        self.advance();
        let name = self.parse_capture_group_name();
        if name.is_null() {
            return false;
        }
        if state.is_inside_capture_group_u16(name) {
            builder.add_empty();
        } else {
            let atom = self.zone().make(BackReference::new(self.zone()));
            atom.set_name(name);
            builder.add_atom(atom.cast());
            if self.named_back_references.is_null() {
                self.m().named_back_references = self.zone().make(ZoneList::<Ptr<BackReference>>::new(1, self.zone()));
            }
            (*self.named_back_references).add_2(atom, self.zone());
        }
        true
    }

    /// After the initial parsing pass, patch corresponding Capture objects
    /// into all RegExpBackReferences. This is done after initial parsing in order
    /// to avoid complicating cases in which references comes before the capture.
    pub unsafe fn patch_named_back_references(&self) {
        if self.named_back_references.is_null() {
            return;
        }
        if self.named_captures.is_null() {
            self.report_error(Error::InvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < self.named_back_references.length() {
            let ref_ = *self.named_back_references.at(i);
            // Capture used to search the named_captures by name, index of the
            // capture is never used.
            let search_capture = self.zone().make(Capture::new(INVALID_INDEX));
            // DCHECK_NULL(search_capture->name());
            search_capture.set_name(ref_.name());
            let capture_it = self.named_captures.find_mut(search_capture.p());
            if map::eq(capture_it, self.named_captures.end_mut()) {
                self.report_error(Error::InvalidNamedCaptureReference);
                return;
            }
            let range = capture_it.second;
            for index in rt::values(range.begin_mut(), range.end_mut()) {
                ref_.add_capture(self.get_capture(index), self.zone());
            }
            i += 1;
        }
    }

    pub unsafe fn get_named_captures(&self) -> Ptr<ZoneVector<Ptr<Capture>>> {
        if self.named_captures.is_null() {
            return Ptr::null();
        }
        // DCHECK(!named_captures->empty());
        let flattened_named_captures = self.zone().make(ZoneVector::<Ptr<Capture>>::new(self.zone()));
        let begin = self.named_captures.begin_mut();
        let end = self.named_captures.end_mut();
        while ne(begin, end) {
            let capture = *begin.deref();
            for index in rt::values(capture.second.begin_mut(), capture.second.end_mut()) {
                flattened_named_captures.push_back(Ptr::to(&mut self.get_capture(index)));
            }
            begin.inc();
        }
        flattened_named_captures
    }

    pub unsafe fn add_property_class_range(
        &self,
        add_to_ranges: Ptr<ZoneList<CharacterRange>>,
        add_to_strings: Ptr<CharacterClassStrings>,
        negate: bool,
        name_1: Ptr<ZoneVector<i8>>,
        name_2: Ptr<ZoneVector<i8>>,
    ) -> ClassSetResultBuildAST {
        if name_2.empty() {
            // First attempt to interpret as general category property value name.
            let name = name_1.data();
            let result = lookup_property_value_name_build_ast(
                UCHAR_GENERAL_CATEGORY_MASK,
                name,
                negate,
                add_to_ranges,
                add_to_strings,
                self.flags(),
                self.zone(),
            );
            if result.success {
                return result;
            }
            // Interpret "Any", "ASCII", and "Assigned".
            if lookup_special_property_value_name_build_ast(name, add_to_ranges, negate, self.flags(), self.zone()) {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_get_property_enum_78(name.raw());
            if !is_supported_binary_property(property, self.unicode_sets()) {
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
            if self.unicode_sets() {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                lookup_property_value_name_build_ast(
                    property,
                    c"Y".p(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    self.flags(),
                    self.zone(),
                )
            } else {
                lookup_property_value_name_build_ast(
                    property,
                    (if negate { Ptr::new(rt::literal(b"N\0")) } else { Ptr::new(rt::literal(b"Y\0")) }).cast(),
                    false,
                    add_to_ranges,
                    add_to_strings,
                    self.flags(),
                    self.zone(),
                )
            }
        } else {
            // Both property name and value name are specified. Attempt to interpret
            // the property name as enumerated property.
            let property_name = name_1.data();
            let value_name = name_2.data();
            let mut property = u_get_property_enum_78(property_name.raw());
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
                self.flags(),
                self.zone(),
            )
        }
    }

    /// https://tc39.es/ecma262/#prod-ClassRanges
    pub unsafe fn parse_class_ranges(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        add_unicode_case_equivalents: bool,
    ) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while self.has_more() && self.current() != b']' as u32 {
            self.parse_class_escape(ranges, self.zone(), add_unicode_case_equivalents, char_1.p(), is_class_1.p());
            if self.failed {
                return Ptr::null();
            }
            // ClassAtom
            if self.current() == b'-' as u32 {
                self.advance();
                if !self.has_more() {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if self.current() == b']' as u32 {
                    if !is_class_1 {
                        (*ranges).add(Ptr::to(&mut CharacterRange::singleton(char_1)), self.zone());
                    }
                    (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'-' as u32)), self.zone());
                    break;
                }
                self.parse_class_escape(ranges, self.zone(), add_unicode_case_equivalents, char_2.p(), is_class_2.p());
                if self.failed {
                    return Ptr::null();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if self.is_unicode_mode() {
                        // ES2015 21.2.2.15.1 step 1.
                        return self.report_error(Error::InvalidCharacterClass);
                    }
                    if !is_class_1 {
                        (*ranges).add(Ptr::to(&mut CharacterRange::singleton(char_1)), self.zone());
                    }
                    (*ranges).add(Ptr::to(&mut CharacterRange::singleton(b'-' as u32)), self.zone());
                    if !is_class_2 {
                        (*ranges).add(Ptr::to(&mut CharacterRange::singleton(char_2)), self.zone());
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return self.report_error(Error::OutOfOrderCharacterClass);
                }
                (*ranges).add(Ptr::to(&mut CharacterRange::range(char_1, char_2)), self.zone());
            } else if !is_class_1 {
                (*ranges).add(Ptr::to(&mut CharacterRange::singleton(char_1)), self.zone());
            }
        }
        Ptr::null()
    }

    /// Parse inside a class. Either add escaped class to the range, or return
    /// false and pass parsed single character through |char_out|.
    /// https://tc39.es/ecma262/#prod-ClassEscape
    pub unsafe fn parse_class_escape(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        zone: Ptr<Zone>,
        add_unicode_case_equivalents: bool,
        char_out: Ptr<u32>,
        is_class_escape: Ptr<bool>,
    ) where
        Self: ReadNext + ReadNext_2,
    {
        *is_class_escape.m() = false;
        if self.current() != 92 {
            // Not a ClassEscape.
            *char_out.m() = self.current();
            self.advance();
            return;
        }
        let next = self.next();
        match next {
            98 /* 'b' */ => {
                *char_out.m() = 8;
                self.advance_with_dist(2);
                return;
            }
            45 /* '-' */ => {
                if self.is_unicode_mode() {
                    *char_out.m() = next;
                    self.advance_with_dist(2);
                    return;
                }
            }
            END_MARKER => {
                self.report_error(Error::EscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape.m() = self
            .try_parse_character_class_escape(
                next,
                IN_CLASS_ESCAPE,
                ranges,
                Ptr::null(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if self.failed() {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out.m() = self.parse_character_escape(IN_CLASS_ESCAPE);
    }

    /// Returns ClassSetResult containing validity and string presence.
    /// https://tc39.es/ecma262/#prod-CharacterClassEscape
    pub unsafe fn try_parse_character_class_escape(
        &self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
        zone: Ptr<Zone>,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext,
    {
        // DCHECK_EQ(current(), '\\');
        // DCHECK_EQ(Next(), next);
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                CharacterRange::add_class_escape(next as StandardCharacterSet, ranges, add_unicode_case_equivalents, zone);
                self.advance_with_dist(2);
                ClassSetResultBuildAST::new(Ptr::null(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !self.is_unicode_mode() {
                    return ClassSetResultBuildAST::failure();
                }
                let negate = next == b'P' as u32;
                self.advance_with_dist(2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !self.parse_property_class_name(name_1.p(), name_2.p()) {
                    self.report_error(if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultBuildAST::failure();
                }
                let result = self.add_property_class_range(ranges, strings, negate, name_1.p(), name_2.p());
                if !result.success {
                    self.report_error(if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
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
        &self,
        normalized_string: Ptr<ZoneList<u32>>,
        mut regexp_string: Ptr<Tree>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
    ) -> bool {
        let is_string = normalized_string.length() != 1;
        // DCHECK_NOT_NULL(ranges);
        // DCHECK_NOT_NULL(strings);
        if !is_string {
            self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(*normalized_string.at(0)));
        } else {
            strings.emplace::<Vector<u32>, Vector<u32>, Tree, Ptr<Tree>>(
                Ptr::to(&mut normalized_string.to_vector()),
                regexp_string.p(),
            );
        }
        is_string
    }

    /// https://tc39.es/ecma262/#prod-ClassStringDisjunction
    pub unsafe fn parse_class_string_disjunction(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK(unicode_sets());
        // DCHECK_EQ(current(), '\\');
        // DCHECK_EQ(Next(), 'q');
        self.advance_with_dist(2);
        if self.current() != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResultBuildAST::new(self.report_error(Error::InvalidEscape), false);
        }
        self.advance();
        let mut string = self.zone().make(ZoneList::<u32>::new(4, self.zone()));
        rt::local!(
            SmallZoneVector<Ptr<Tree>, 8>,
            string_storage = SmallZoneVector::<Ptr<Tree>, 8>::construct::<{ INLINE_SIZE_8 }>(self.zone())
        );
        rt::local!(string_builder = TextBuilderBuildAST::construct(self.zone(), string_storage, self.flags()));
        let mut contains_strings = false;
        while self.has_more() && self.current() != b'}' as u32 {
            if self.current() == b'|' as u32 {
                contains_strings |= self.add_class_string(string, string_builder.to_regexp(), ranges, strings);
                string = self.zone().make(ZoneList::<u32>::new(4, self.zone()));
                string_storage.clear();
                self.advance();
            } else {
                let mut c = self.parse_class_set_character();
                if self.failed {
                    return ClassSetResultBuildAST::new(Ptr::null(), false);
                }
                if self.ignore_case() {
                    c = u_fold_case_78(c as i32, 0) as u32;
                }
                (*string).add_2(c, self.zone());
                string_builder.add_unicode_character(c);
            }
        }
        contains_strings |= self.add_class_string(string, string_builder.to_regexp(), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, parse_class_set_character will
        // report an error.
        self.advance();
        ClassSetResultBuildAST::new(Ptr::null(), contains_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSetOperand
    /// Tree returned based on type_out:
    ///  * NestedClass: ClassSetExpression
    ///  * For all other types: ClassSetOperand
    pub unsafe fn parse_class_set_operand(
        &self,
        builder: Ptr<BuilderBuildAST>,
        type_out: Ptr<ClassSetOperandType>,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        let ranges = self.zone().make(ZoneList::<CharacterRange>::new(1, self.zone()));
        let strings = self.zone().make_zone_map::<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>(self.zone());
        let mut character: u32 = 0;
        let mut operand = self.parse_class_set_operand_with_ranges(builder, type_out, ranges, strings, character.p());
        if self.failed {
            return ClassSetResultBuildAST::new(Ptr::null(), false);
        }
        // DCHECK_IMPLIES(*type_out != ClassSetOperandType::NestedClass, operand.tree == nullptr);
        // DCHECK_IMPLIES(*type_out == ClassSetOperandType::ClassSetCharacter, ranges->is_empty());
        // DCHECK_IMPLIES(*type_out == ClassSetOperandType::ClassSetCharacter, strings->empty());
        // DCHECK_IMPLIES(*type_out == ClassSetOperandType::NestedClass, ranges->is_empty());
        // DCHECK_IMPLIES(*type_out == ClassSetOperandType::NestedClass, strings->empty());
        // DCHECK_IMPLIES(*type_out == ClassSetOperandType::NestedClass, operand.tree->is_class_set_expression());
        // ClassSetRange is only used within ClassSetUnion().
        // DCHECK_NE(*type_out, ClassSetOperandType::ClassSetRange);
        // There are no restrictions for CharacterClassEscape.
        // CharacterClassEscape includes \p{}, which can contain ranges, strings or
        // both and \P{}, which could contain nothing (i.e. \P{Any}).
        if operand.tree.is_null() {
            if matches!(*type_out, ClassSetOperandType::ClassSetCharacter) {
                self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(character));
            }
            operand.tree = self.zone().make_class_set_operand(ranges, strings).cast();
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
        &self,
        builder: Ptr<BuilderBuildAST>,
        type_out: Ptr<ClassSetOperandType>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
        character: Ptr<u32>,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        let mut c = self.current();
        if c == 92 {
            let next = self.next();
            if next == b'q' as u32 {
                *type_out.m() = ClassSetOperandType::ClassStringDisjunction;
                return self.parse_class_string_disjunction(ranges, strings);
            }
            let escape_result = self.try_parse_character_class_escape(
                next,
                PARSE_CLASS_SET_OPERAND_IN_CLASS_ESCAPE,
                ranges,
                strings,
                self.zone(),
                self.add_unicode_case_equivalents(),
            );
            if self.failed {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            if escape_result.success {
                *type_out.m() = ClassSetOperandType::CharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out.m() = ClassSetOperandType::NestedClass;
            return self.parse_character_class(builder);
        }
        *type_out.m() = ClassSetOperandType::ClassSetCharacter;
        c = self.parse_class_set_character();
        if self.failed {
            return ClassSetResultBuildAST::new(Ptr::null(), false);
        }
        *character.m() = c;
        ClassSetResultBuildAST::new(Ptr::null(), false)
    }

    pub unsafe fn add_maybe_simple_case_folded_range(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        new_range: CharacterRange,
    ) {
        // DCHECK(unicode_sets());
        if self.ignore_case() {
            let new_ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
            (*new_ranges).add(new_range.p(), self.zone());
            CharacterRange::add_unicode_case_equivalents(new_ranges, self.zone());
            ranges.add_all(new_ranges, self.zone());
        } else {
            (*ranges).add(new_range.p(), self.zone());
        }
        CharacterRange::canonicalize(ranges);
    }

    /// https://tc39.es/ecma262/#prod-ClassUnion
    pub unsafe fn parse_class_union(
        &self,
        builder: Ptr<BuilderBuildAST>,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
        mut ranges: Ptr<ZoneList<CharacterRange>>,
        mut strings: Ptr<CharacterClassStrings>,
        mut character: u32,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        let operands = self.zone().make(ZoneList::<Ptr<Tree>>::new(2, self.zone()));
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        if !first_operand.tree.is_null() {
            (*operands).add_2(first_operand.tree, self.zone());
        }
        let mut last_type = first_operand_type;
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if self.next() == b'-' as u32 {
                    return ClassSetResultBuildAST::new(self.report_error(Error::InvalidClassSetOperation), false);
                }
                self.advance();
                if !self.has_more() {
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
                    return ClassSetResultBuildAST::new(self.report_error(Error::InvalidCharacterClass), false);
                }
                let from = character;
                self.parse_class_set_operand_with_ranges(builder, last_type.p(), ranges, strings, character.p());
                if self.failed {
                    return ClassSetResultBuildAST::new(Ptr::null(), false);
                }
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultBuildAST::new(self.report_error(Error::InvalidCharacterClass), false);
                }
                if from > character {
                    return ClassSetResultBuildAST::new(self.report_error(Error::OutOfOrderCharacterClass), false);
                }
                self.add_maybe_simple_case_folded_range(ranges, CharacterRange::range(from, character));
                last_type = ClassSetOperandType::ClassSetRange;
            } else {
                // DCHECK_NE(current(), '-');
                if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(character));
                }
                let operand =
                    self.parse_class_set_operand_with_ranges(builder, last_type.p(), ranges, strings, character.p());
                if self.failed {
                    return ClassSetResultBuildAST::new(Ptr::null(), false);
                }
                may_contain_strings |= may_contain_strings_build_ast(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
                if !operand.tree.is_null() {
                    if !ranges.is_empty() || !strings.empty() {
                        may_contain_strings |= !strings.empty();
                        (*operands).add_2(self.zone().make_class_set_operand(ranges, strings).cast(), self.zone());
                        ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
                        strings =
                            self.zone().make_zone_map::<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>(self.zone());
                    }
                    (*operands).add_2(operand.tree, self.zone());
                }
            }
        }
        if !self.has_more() {
            return ClassSetResultBuildAST::new(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
            self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(character));
        }
        // Add the range we started building as operand.
        if !ranges.is_empty() || !strings.empty() {
            may_contain_strings |= !strings.empty();
            (*operands).add_2(self.zone().make_class_set_operand(ranges, strings).cast(), self.zone());
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(self.report_error(Error::NegatedCharacterClassWithStrings), false);
        }
        let tree: Ptr<Tree> = if operands.is_empty() {
            // Return empty expression if no operands were added (e.g. [\P{Any}]
            // produces an empty range).
            // DCHECK(ranges->is_empty());
            // DCHECK(strings->empty());
            ClassSetExpression::empty(self.zone(), is_negated).cast()
        } else {
            self.zone()
                .make_class_set_expression(OperationType::Union, is_negated, may_contain_strings, operands)
                .cast()
        };
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassIntersection
    pub unsafe fn parse_class_intersection(
        &self,
        builder: Ptr<BuilderBuildAST>,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        // DCHECK(current() == '&' && Next() == '&');
        let mut may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        let operands = self.zone().make(ZoneList::<Ptr<Tree>>::new(2, self.zone()));
        // DCHECK_NOT_NULL(first_operand.tree);
        (*operands).add_2(first_operand.tree, self.zone());
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() != b'&' as u32 || self.next() != b'&' as u32 {
                return ClassSetResultBuildAST::new(self.report_error(Error::InvalidClassSetOperation), false);
            }
            self.advance_with_dist(2);
            // [lookahead ≠ &]
            if self.current() == b'&' as u32 {
                return ClassSetResultBuildAST::new(self.report_error(Error::InvalidCharacterInClass), false);
            }
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let operand = self.parse_class_set_operand(builder, operand_type.p());
            if self.failed {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            may_contain_strings &= may_contain_strings_build_ast(operand_type, operand);
            // DCHECK_NOT_NULL(operand.tree);
            (*operands).add_2(operand.tree, self.zone());
        }
        if !self.has_more() {
            return ClassSetResultBuildAST::new(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(self.report_error(Error::NegatedCharacterClassWithStrings), false);
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        let tree = self
            .zone()
            .make_class_set_expression(OperationType::Intersection, is_negated, may_contain_strings, operands)
            .cast::<Tree>();
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-ClassSubtraction
    pub unsafe fn parse_class_subtraction(
        &self,
        builder: Ptr<BuilderBuildAST>,
        is_negated: bool,
        first_operand: ClassSetResultBuildAST,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultBuildAST
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        // DCHECK(current() == '-' && Next() == '-');
        let may_contain_strings = may_contain_strings_build_ast(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResultBuildAST::new(self.report_error(Error::NegatedCharacterClassWithStrings), false);
        }
        let operands = self.zone().make(ZoneList::<Ptr<Tree>>::new(2, self.zone()));
        // DCHECK_NOT_NULL(first_operand.tree);
        (*operands).add_2(first_operand.tree, self.zone());
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() != b'-' as u32 || self.next() != b'-' as u32 {
                return ClassSetResultBuildAST::new(self.report_error(Error::InvalidClassSetOperation), false);
            }
            self.advance_with_dist(2);
            let mut dummy = ClassSetOperandType::ClassSetCharacter; // unused
            let operand = self.parse_class_set_operand(builder, dummy.p());
            if self.failed {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            // DCHECK_NOT_NULL(operand.tree);
            (*operands).add_2(operand.tree, self.zone());
        }
        if !self.has_more() {
            return ClassSetResultBuildAST::new(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        let tree = self
            .zone()
            .make_class_set_expression(OperationType::Subtraction, is_negated, may_contain_strings, operands)
            .cast::<Tree>();
        ClassSetResultBuildAST::new(tree, may_contain_strings)
    }

    /// https://tc39.es/ecma262/#prod-CharacterClass
    pub unsafe fn parse_character_class(&self, builder: Ptr<BuilderBuildAST>) -> ClassSetResultBuildAST
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK_EQ(current(), '[');
        self.advance();
        let mut is_negated = false;
        if self.current() == b'^' as u32 {
            is_negated = true;
            self.advance();
        }
        let ranges = self.zone().make(ZoneList::<CharacterRange>::new(2, self.zone()));
        if self.current() == b']' as u32 {
            self.advance();
            let tree: Ptr<Tree> = if self.unicode_sets() {
                ClassSetExpression::empty(self.zone(), is_negated).cast()
            } else {
                let mut class_ranges_flags = Flags::<u32, u32, u32>::new();
                if is_negated {
                    class_ranges_flags = Flags::from_flag(ClassRanges::NEGATED);
                }
                self.zone().make_class_ranges(self.zone(), ranges, class_ranges_flags).cast()
            };
            return ClassSetResultBuildAST::new(tree, false);
        }
        if !self.unicode_sets() {
            self.parse_class_ranges(ranges, self.add_unicode_case_equivalents());
            if self.failed {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            if !self.has_more() {
                return ClassSetResultBuildAST::new(self.report_error(Error::UnterminatedCharacterClass), false);
            }
            // DCHECK_EQ(current(), ']');
            self.advance();
            let mut character_class_flags = Flags::<u32, u32, u32>::new();
            if is_negated {
                character_class_flags = Flags::from_flag(ClassRanges::NEGATED);
            }
            if !self.ignore_case() {
                character_class_flags.bitor_assign(ClassRanges::NO_CASE_FOLDING_NEEDED);
            }
            if !self.is_unicode_mode() {
                // Outside of unicode mode, a character class always matches exactly
                // one code unit. In unicode mode, even a one-byte pattern source can
                // describe supplementary code points (e.g. \u{1F600}, \uD83D\uDE00,
                // \p{...}, or /iu case closure), which match a surrogate pair.
                character_class_flags.bitor_assign(ClassRanges::IS_CERTAINLY_ONE_CODE_POINT);
            }
            let tree = self.zone().make_class_ranges(self.zone(), ranges, character_class_flags).cast::<Tree>();
            ClassSetResultBuildAST::new(tree, false)
        } else {
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let strings = self.zone().make_zone_map::<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>(self.zone());
            let mut character: u32 = 0;
            let mut operand =
                self.parse_class_set_operand_with_ranges(builder, operand_type.p(), ranges, strings, character.p());
            if self.failed {
                return ClassSetResultBuildAST::new(Ptr::null(), false);
            }
            match self.current() {
                45 /* '-' */ => {
                    if self.next() == b'-' as u32 {
                        if operand.tree.is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(character));
                            }
                            operand.tree = self.zone().make_class_set_operand(ranges, strings).cast();
                        }
                        return self.parse_class_subtraction(builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if self.next() == b'&' as u32 {
                        if operand.tree.is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                self.add_maybe_simple_case_folded_range(ranges, CharacterRange::singleton(character));
                            }
                            operand.tree = self.zone().make_class_set_operand(ranges, strings).cast();
                        }
                        return self.parse_class_intersection(builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            self.parse_class_union(builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }

    pub unsafe fn parse(&self, result: Ptr<CompileData>) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK_NOT_NULL(result);
        let tree = self.parse_pattern();
        if self.failed() {
            // DCHECK_NULL(tree);
            // DCHECK_NE(error, Error::kNone);
            result.m().error = self.error;
            result.m().error_pos = self.error_pos;
            return false;
        }
        // DCHECK_EQ(error, Error::kNone);
        // DCHECK_NOT_NULL(tree);
        result.m().tree = tree;
        let capture_count = self.captures_started();
        result.m().simple = tree.dyn_is_atom() && self.simple() && capture_count == 0;
        result.m().contains_anchor = self.contains_anchor();
        result.m().capture_count = capture_count;
        result.m().named_captures = self.get_named_captures();
        true
    }
}

impl<CharT: Copy> ParserImpl<CharT, { ParseMode::VerifySyntax as i32 }> {
    #[inline]
    pub unsafe fn add_unicode_case_equivalents_2(&self) -> bool { false }

    pub unsafe fn parse_pattern_2(&self) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        let result = self.parse_disjunction_2();
        if self.failed {
            return Ptr::null();
        }
        self.patch_named_back_references_2();
        if self.failed {
            return Ptr::null();
        }
        // DCHECK(!has_more());
        result
    }

    pub unsafe fn parse_disjunction_2(&self) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        // Used to store current state while parsing subexpressions.
        rt::local!(
            initial_state = ParserState::<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>::construct(
                Ptr::null(),
                SubexpressionType::INITIAL,
                LookaroundType::LOOKAHEAD,
                0,
                Ptr::null(),
                self.flags(),
                self.zone()
            )
        );
        let mut state = initial_state;
        // Cache the builder in a local variable for quick access.
        let mut builder = initial_state.builder();
        'outer: loop {
            let on = self.current();
            match on {
                END_MARKER => {
                    if self.failed() {
                        // E.g. the initial Advance failed.
                        return Ptr::null();
                    }
                    if state.is_subexpression() {
                        // Inside a parenthesized group when hitting end of input.
                        return self.report_error(Error::UnterminatedGroup);
                    }
    // DCHECK_EQ(INITIAL, state->group_type());
                    // Parsing completed successfully.
                    return builder.to_regexp();
                }
                41 /* ')' */ => {
                    if !state.is_subexpression() {
                        return self.report_error(Error::UnmatchedParen);
                    }
    // DCHECK_NE(INITIAL, state->group_type());
                    self.advance();
                    // End disjunction parsing and convert builder content to new single
                    // regexp atom.
                    let capture_index = state.capture_index();
                    let group_type = state.group_type();
                    // Build result of subexpression.
                    if matches!(group_type, SubexpressionType::CAPTURE) {
                        if state.is_named_capture() {
                            self.create_named_capture_at_index(state, capture_index);
                            if self.failed {
                                return Ptr::null();
                            }
                        }
                    } else if !matches!(group_type, SubexpressionType::__GROUPING) {
    // DCHECK(group_type == POSITIVE_LOOKAROUND || group_type == NEGATIVE_LOOKAROUND);
                        self.m().lookaround_count = self.lookaround_count.wrapping_add(1);
                    }
                    // Restore previous state.
                    let prev_lookaround_type = state.lookaround_type();
                    state = state.previous_state();
                    builder = state.builder();
                    self.m().flags = builder.flags();
                    // Lookarounds need special treatment in verify_syntax node to enforce
                    // quantifier restrictions on lookaround assertions (without having an
                    // AST). See Builder<ParseMode::VerifySyntax>::add_quantifier_to_atom.
                    if matches!(group_type, SubexpressionType::POSITIVE_LOOKAROUND | SubexpressionType::NEGATIVE_LOOKAROUND) {
                        builder.add_lookaround(prev_lookaround_type);
                    } else {
                        builder.add_atom(Ptr::null());
                    }
                    // For compatibility with JSC and ES3, we allow quantifiers after
                    // lookaheads, and break in all cases.
                }
                124 /* '|' */ => {
                    self.advance();
                    state.new_alternative(self.captures_started());
                    builder.new_alternative();
                    continue;
                }
                42 /* '*' */ | 43 /* '+' */ | 63 /* '?' */ => return self.report_error(Error::NothingToRepeat),
                94 /* '^' */ => {
                    self.advance();
                    let assertion: Ptr<Assertion> = Ptr::null();
                    builder.add_assertion(assertion.cast());
                    self.set_contains_anchor();
                    continue;
                }
                36 /* '$' */ => {
                    self.advance();
                    let assertion: Ptr<Assertion> = Ptr::null();
                    builder.add_assertion(assertion.cast());
                    continue;
                }
                46 /* '.' */ => {
                    self.advance();
                    if builder.dotall() {
                        // Everything.
                    } else {
                        // Everything except \x0A, \x0D, \u2028 and \u2029.
                    }
                    let cc: Ptr<ClassRanges> = Ptr::null();
                    builder.add_class_ranges(cc);
                }
                40 /* '(' */ => {
                    state = self.parse_open_parenthesis_2(state);
                    if self.failed {
                        return Ptr::null();
                    }
                    builder = state.builder();
                    self.m().flags = builder.flags();
                    continue;
                }
                91 /* '[' */ => {
                    self.parse_character_class_2(builder);
                    if self.failed {
                        return Ptr::null();
                    }
                    builder.add_class_ranges(Ptr::null());
                }
                // Atom ::
                //   \ AtomEscape
                92 /* '\\' */ => {
                    let escaped_char = self.next();
                    if V8_FLAGS.js_regexp_buffer_boundaries.to_value() && self.is_unicode_mode() {
                        let mut is_buffer_boundary_assertion = true;
                        let mut assertion_type = AssertionType::START_OF_INPUT;
                        match escaped_char {
                            // Assertion ::
                            //   [+UnicodeMode] \A
                            //   [+UnicodeMode] \z
                            //   [+UnicodeMode] \Z
                            65 /* 'A' */ => {
                                assertion_type = AssertionType::START_OF_INPUT;
                                self.set_contains_anchor();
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
                            self.advance_with_dist(2);
                            let assertion: Ptr<Assertion> = Ptr::null();
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                    }
                    match escaped_char {
                        END_MARKER => return self.report_error(Error::EscapeAtEndOfPattern),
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
                                let is_backref = self.parse_back_reference_index(index.p());
                                if self.failed {
                                    return Ptr::null();
                                }
                                if is_backref {
                                    if state.is_inside_capture_group(index) {
                                        // The back reference is inside the capture group it refers to.
                                        // Nothing can possibly have been captured yet, so we use empty
                                        // instead. This ensures that, when checking a back reference,
                                        // the capture registers of the referenced capture are either
                                        // both set or both cleared.
                                        builder.add_empty();
                                    } else {
                                        let atom: Ptr<Tree> = Ptr::null();
                                        builder.add_atom(atom);
                                    }
                                    break 'switch;
                                }
                                // With /u and /v, no identity escapes except for syntax characters
                                // are allowed. Otherwise, all identity escapes are allowed.
                                if self.is_unicode_mode() {
                                    return self.report_error(Error::InvalidEscape);
                                }
                                let first_digit = self.next();
                                if first_digit == b'8' as u32 || first_digit == b'9' as u32 {
                                    builder.add_character(first_digit as u16);
                                    self.advance_with_dist(2);
                                    break 'switch;
                                }
                            }
                            self.advance();
                            if self.is_unicode_mode() && self.next() >= b'0' as u32 && self.next() <= b'9' as u32 {
                                // Decimal escape with leading 0 are not parsed as octal.
                                return self.report_error(Error::InvalidDecimalEscape);
                            }
                            let octal = self.parse_octal_literal();
                            builder.add_character(octal as u16);
                        }
                        98 /* 'b' */ => {
                            self.advance_with_dist(2);
                            let assertion: Ptr<Assertion> = Ptr::null();
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                        66 /* 'B' */ => {
                            self.advance_with_dist(2);
                            let assertion: Ptr<Assertion> = Ptr::null();
                            builder.add_assertion(assertion.cast());
                            continue;
                        }
                        // AtomEscape ::
                        //   CharacterClassEscape
                        100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                            let next = self.next();
                            let ranges: Ptr<ZoneList<CharacterRange>> = Ptr::null();
                            let parsed_character_class_escape = self.try_parse_character_class_escape_2(next, InClassEscapeState::NotInClass, ranges, Ptr::null(), self.zone(), self.add_unicode_case_equivalents_2());
                            if self.failed {
                                return Ptr::null();
                            }
                            if parsed_character_class_escape.success {
                                let cc: Ptr<ClassRanges> = Ptr::null();
                                builder.add_class_ranges(cc);
                            } else {
                                check!(!self.is_unicode_mode(), c"!IsUnicodeMode()");
                                self.advance_with_dist(2);
                                builder.add_character(next as u16);  // IdentityEscape.
                            }
                        }
                        112 /* 'p' */ | 80 /* 'P' */ => {
                            let next = self.next();
                            let ranges: Ptr<ZoneList<CharacterRange>> = Ptr::null();
                            let strings: Ptr<CharacterClassStrings> = Ptr::null();
                            let parsed_character_class_escape = self.try_parse_character_class_escape_2(next, InClassEscapeState::NotInClass, ranges, strings, self.zone(), self.add_unicode_case_equivalents_2());
                            if self.failed {
                                return Ptr::null();
                            }
                            if parsed_character_class_escape.success {
                                let term: Ptr<Tree> = Ptr::null();
                                builder.add_term(term);
                            } else {
                                check!(!self.is_unicode_mode(), c"!IsUnicodeMode()");
                                self.advance_with_dist(2);
                                builder.add_character(next as u16);  // IdentityEscape.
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
                                let has_named_captures = self.has_named_captures(InClassEscapeState::NotInClass);
                                if self.failed {
                                    return Ptr::null();
                                }
                                if self.is_unicode_mode() || has_named_captures {
                                    self.advance_with_dist(2);
                                    self.parse_named_back_reference_2(builder, state);
                                    if self.failed {
                                        return Ptr::null();
                                    }
                                    break 'switch;
                                }
                            }
                            let c = self.parse_character_escape(InClassEscapeState::NotInClass);
                            if self.failed {
                                return Ptr::null();
                            }
                            builder.add_unicode_character(c);
                        }
                    }
                }
                _ => {
                    if on == 123 /* '{' */ {
                        let mut dummy: i32 = 0;
                        let parsed = self.parse_interval_quantifier(dummy.p(), dummy.p());
                        if self.failed {
                            return Ptr::null();
                        }
                        if parsed {
                            return self.report_error(Error::NothingToRepeat);
                        }
                    }
                    if matches!(on, 123 /* '{' */ | 125 /* '}' */ | 93 /* ']' */) {
                        if self.is_unicode_mode() {
                            return self.report_error(Error::LoneQuantifierBrackets);
                        }
                    }
                    builder.add_unicode_character(self.current());
                    self.advance();
                }
            }
            let mut min: i32 = 0;
            let mut max: i32 = 0;
            match self.current() {
                // QuantifierPrefix ::
                //   *
                //   +
                //   ?
                //   {
                42 /* '*' */ => {
                    min = 0;
                    max = Tree::INFINITY;
                    self.advance();
                }
                43 /* '+' */ => {
                    min = 1;
                    max = Tree::INFINITY;
                    self.advance();
                }
                63 /* '?' */ => {
                    min = 0;
                    max = 1;
                    self.advance();
                }
                123 /* '{' */ => 'switch: {
                    if self.parse_interval_quantifier(min.p(), max.p()) {
                        if max < min {
                            return self.report_error(Error::RangeOutOfOrder);
                        }
                        break 'switch;
                    } else if self.is_unicode_mode() {
                        // Incomplete quantifiers are not allowed.
                        return self.report_error(Error::IncompleteQuantifier);
                    }
                    continue 'outer;
                }
                _ => continue,
            }
            let mut quantifier_type = QuantifierType::GREEDY;
            if self.current() == b'?' as u32 {
                quantifier_type = QuantifierType::NON_GREEDY;
                self.advance();
            } else if FlagValues::REGEXP_POSSESSIVE_QUANTIFIER.to_value() && self.current() == b'+' as u32 {
                // v8_flags.regexp_possessive_quantifier is a debug-only flag.
                quantifier_type = QuantifierType::POSSESSIVE;
                self.advance();
            }
            if !builder.add_quantifier_to_atom(min, max, self.quantifier_count, quantifier_type) {
                return self.report_error(Error::InvalidQuantifier);
            }
            self.m().quantifier_count = self.quantifier_count.wrapping_add(1);
        }
    }

    pub unsafe fn parse_open_parenthesis_2(
        &self,
        state: Ptr<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>,
    ) -> Ptr<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut lookaround_type = state.lookaround_type();
        let mut is_named_capture = false;
        let mut capture_name: Ptr<ZoneVector<u16>> = Ptr::null();
        let mut subexpr_type = SubexpressionType::CAPTURE;
        let flags = state.builder().flags();
        let mut parsing_modifiers = false;
        let mut modifiers_polarity = true;
        let modifiers = Flags::<i32, i32, i32>::new();
        self.advance();
        if self.current() == b'?' as u32 {
            loop {
                let next = self.next();
                match next {
                    45 /* '-' */ => {
                        self.advance();
                        parsing_modifiers = true;
                        if modifiers_polarity == false {
                            self.report_error(Error::MultipleFlagDashes);
                            return Ptr::null();
                        }
                        modifiers_polarity = false;
                    }
                    109 /* 'm' */ | 105 /* 'i' */ | 115 /* 's' */ => {
                        self.advance();
                        parsing_modifiers = true;
                        let flag = *Ptr::to(&mut try_flag_from_char(next as i8)).value_move();
                        if bitand_4(modifiers, flag).to_mask_type() != 0 {
                            self.report_error(Error::RepeatedFlag);
                            return Ptr::null();
                        }
                        modifiers.bitor_assign(flag);
                        flags.set(flag, modifiers_polarity);
                    }
                    58 /* ':' */ => {
                        self.advance_with_dist(2);
                        parsing_modifiers = false;
                        subexpr_type = SubexpressionType::__GROUPING;
                    }
                    61 /* '=' */ => {
                        self.advance_with_dist(2);
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                    }
                    33 /* '!' */ => {
                        self.advance_with_dist(2);
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        lookaround_type = LookaroundType::LOOKAHEAD;
                        subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                    }
                    60 /* '<' */ => 'switch: {
                        self.advance();
                        if parsing_modifiers {
                            self.report_error(Error::InvalidGroup);
                            return Ptr::null();
                        }
                        if self.next() == b'=' as u32 {
                            self.advance_with_dist(2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::POSITIVE_LOOKAROUND;
                            break 'switch;
                        } else if self.next() == b'!' as u32 {
                            self.advance_with_dist(2);
                            lookaround_type = LookaroundType::LOOKBEHIND;
                            subexpr_type = SubexpressionType::NEGATIVE_LOOKAROUND;
                            break 'switch;
                        }
                        is_named_capture = true;
                        self.m().has_named_captures = true;
                        self.advance();
                    }
                    _ => {
                        self.report_error(Error::InvalidGroup);
                        return Ptr::null();
                    }
                }
                if !parsing_modifiers {
                    break;
                }
            }
        }
        if modifiers_polarity == false {
            // We encountered a dash.
            if modifiers.to_mask_type() == 0 {
                self.report_error(Error::InvalidFlagGroup);
                return Ptr::null();
            }
        }
        if matches!(subexpr_type, SubexpressionType::CAPTURE) {
            if self.captures_started >= RegExpMacroAssembler::MAX_CAPTURES {
                self.report_error(Error::TooManyCaptures);
                return Ptr::null();
            }
            self.m().captures_started = self.captures_started.wrapping_add(1);
            if is_named_capture {
                capture_name = self.parse_capture_group_name();
                if self.failed {
                    return Ptr::null();
                }
            }
        }
        // Store current state and begin new disjunction parsing.
        self.zone().make_parser_state(
            state,
            subexpr_type,
            lookaround_type,
            self.captures_started,
            capture_name,
            flags,
            self.zone(),
        )
    }

    pub unsafe fn parse_named_back_reference_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        state: Ptr<ParserState<{ ParseMode::VerifySyntax as i32 }, BuilderVerifySyntax>>,
    ) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // The parser is assumed to be on the '<' in \k<name>.
        if self.current() != b'<' as u32 {
            self.report_error(Error::InvalidNamedReference);
            return false;
        }
        self.advance();
        let name = self.parse_capture_group_name();
        if name.is_null() {
            return false;
        }
        if state.is_inside_capture_group_u16(name) {
            builder.add_empty();
        } else {
            let atom = self.zone().make(BackReference::new(self.zone()));
            atom.set_name(name);
            builder.add_atom(atom.cast());
            if self.named_back_references.is_null() {
                self.m().named_back_references = self.zone().make(ZoneList::<Ptr<BackReference>>::new(1, self.zone()));
            }
            (*self.named_back_references).add_2(atom, self.zone());
        }
        true
    }

    pub unsafe fn patch_named_back_references_2(&self) {
        if self.named_back_references.is_null() {
            return;
        }
        if self.named_captures.is_null() {
            self.report_error(Error::InvalidNamedCaptureReference);
            return;
        }
        // Look up and patch the actual capture for each named back reference.

        let mut i: i32 = 0;
        while i < self.named_back_references.length() {
            let ref_ = *self.named_back_references.at(i);
            // Capture used to search the named_captures by name, index of the
            // capture is never used.
            let search_capture = self.zone().make(Capture::new(INVALID_INDEX));
            // DCHECK_NULL(search_capture->name());
            search_capture.set_name(ref_.name());
            let capture_it = self.named_captures.find_mut(search_capture.p());
            if map::eq(capture_it, self.named_captures.end_mut()) {
                self.report_error(Error::InvalidNamedCaptureReference);
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn add_property_class_range_2(
        &self,
        add_to_ranges: Ptr<ZoneList<CharacterRange>>,
        add_to_strings: Ptr<CharacterClassStrings>,
        negate: bool,
        name_1: Ptr<ZoneVector<i8>>,
        name_2: Ptr<ZoneVector<i8>>,
    ) -> ClassSetResultVerifySyntax {
        if name_2.empty() {
            // First attempt to interpret as general category property value name.
            let name = name_1.data();
            let result = lookup_property_value_name_verify_syntax(
                UCHAR_GENERAL_CATEGORY_MASK,
                name,
                negate,
                add_to_ranges,
                add_to_strings,
                self.flags(),
                self.zone(),
            );
            if result.success {
                return result;
            }
            // Interpret "Any", "ASCII", and "Assigned".
            if lookup_special_property_value_name_verify_syntax(name, add_to_ranges, negate, self.flags(), self.zone())
            {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
            // Then attempt to interpret as binary property name with value name 'Y'.
            let mut property = u_get_property_enum_78(name.raw());
            if !is_supported_binary_property(property, self.unicode_sets()) {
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
            if self.unicode_sets() {
                // In /v mode we can't simple lookup the "false" binary property values,
                // as the spec requires us to perform case folding before calculating the
                // complement.
                // See https://tc39.es/ecma262/#sec-compiletocharset
                // UnicodePropertyValueExpression :: LoneUnicodePropertyNameOrValue
                lookup_property_value_name_verify_syntax(
                    property,
                    c"Y".p(),
                    negate,
                    add_to_ranges,
                    add_to_strings,
                    self.flags(),
                    self.zone(),
                )
            } else {
                lookup_property_value_name_verify_syntax(
                    property,
                    (if negate { Ptr::new(rt::literal(b"N\0")) } else { Ptr::new(rt::literal(b"Y\0")) }).cast(),
                    false,
                    add_to_ranges,
                    add_to_strings,
                    self.flags(),
                    self.zone(),
                )
            }
        } else {
            // Both property name and value name are specified. Attempt to interpret
            // the property name as enumerated property.
            let property_name = name_1.data();
            let value_name = name_2.data();
            let mut property = u_get_property_enum_78(property_name.raw());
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
                self.flags(),
                self.zone(),
            )
        }
    }

    pub unsafe fn parse_class_ranges_2(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        add_unicode_case_equivalents: bool,
    ) -> Ptr<Tree>
    where
        Self: ReadNext + ReadNext_2,
    {
        let mut char_1: u32 = 0;
        let mut char_2: u32 = 0;
        let mut is_class_1 = false;
        let mut is_class_2 = false;
        while self.has_more() && self.current() != b']' as u32 {
            self.parse_class_escape_2(ranges, self.zone(), add_unicode_case_equivalents, char_1.p(), is_class_1.p());
            if self.failed {
                return Ptr::null();
            }
            // ClassAtom
            if self.current() == b'-' as u32 {
                self.advance();
                if !self.has_more() {
                    // If we reach the end we break out of the loop and let the
                    // following code report an error.
                    break;
                } else if self.current() == b']' as u32 {
                    break;
                }
                self.parse_class_escape_2(
                    ranges,
                    self.zone(),
                    add_unicode_case_equivalents,
                    char_2.p(),
                    is_class_2.p(),
                );
                if self.failed {
                    return Ptr::null();
                }
                if is_class_1 || is_class_2 {
                    // Either end is an escaped character class. Treat the '-' verbatim.
                    if self.is_unicode_mode() {
                        // ES2015 21.2.2.15.1 step 1.
                        return self.report_error(Error::InvalidCharacterClass);
                    }
                    continue;
                }
                // ES2015 21.2.2.15.1 step 6.
                if char_1 > char_2 {
                    return self.report_error(Error::OutOfOrderCharacterClass);
                }
            }
        }
        Ptr::null()
    }

    pub unsafe fn parse_class_escape_2(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        zone: Ptr<Zone>,
        add_unicode_case_equivalents: bool,
        char_out: Ptr<u32>,
        is_class_escape: Ptr<bool>,
    ) where
        Self: ReadNext + ReadNext_2,
    {
        *is_class_escape.m() = false;
        if self.current() != 92 {
            // Not a ClassEscape.
            *char_out.m() = self.current();
            self.advance();
            return;
        }
        let next = self.next();
        match next {
            98 /* 'b' */ => {
                *char_out.m() = 8;
                self.advance_with_dist(2);
                return;
            }
            45 /* '-' */ => {
                if self.is_unicode_mode() {
                    *char_out.m() = next;
                    self.advance_with_dist(2);
                    return;
                }
            }
            END_MARKER => {
                self.report_error(Error::EscapeAtEndOfPattern);
                return;
            }
            _ => {}
        }
        *is_class_escape.m() = self
            .try_parse_character_class_escape_2(
                next,
                IN_CLASS_ESCAPE,
                ranges,
                Ptr::null(),
                zone,
                add_unicode_case_equivalents,
            )
            .success;
        if self.failed() {
            return;
        }
        if *is_class_escape {
            return;
        }
        *char_out.m() = self.parse_character_escape(IN_CLASS_ESCAPE);
    }

    pub unsafe fn try_parse_character_class_escape_2(
        &self,
        next: u32,
        in_class_escape_state: InClassEscapeState,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
        zone: Ptr<Zone>,
        add_unicode_case_equivalents: bool,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext,
    {
        // DCHECK_EQ(current(), '\\');
        // DCHECK_EQ(Next(), next);
        match next {
            100 /* 'd' */ | 68 /* 'D' */ | 115 /* 's' */ | 83 /* 'S' */ | 119 /* 'w' */ | 87 /* 'W' */ => {
                self.advance_with_dist(2);
                ClassSetResultVerifySyntax::with_value(Ptr::null(), false)
            }
            112 /* 'p' */ | 80 /* 'P' */ => {
                if !self.is_unicode_mode() {
                    return ClassSetResultVerifySyntax::failure();
                }
                let negate = next == b'P' as u32;
                self.advance_with_dist(2);
                let mut name_1 = ZoneVector::<i8>::new(zone);
                let mut name_2 = ZoneVector::<i8>::new(zone);
                if !self.parse_property_class_name(name_1.p(), name_2.p()) {
                    self.report_error(if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultVerifySyntax::failure();
                }
                let result = self.add_property_class_range_2(ranges, strings, negate, name_1.p(), name_2.p());
                if !result.success {
                    self.report_error(if matches!(in_class_escape_state, InClassEscapeState::InClass) { Error::InvalidClassPropertyName } else { Error::InvalidPropertyName });
                    return ClassSetResultVerifySyntax::failure();
                }
                result
            }
            _ => ClassSetResultVerifySyntax::failure(),
        }
    }

    pub unsafe fn add_class_string_2(
        &self,
        normalized_string: Ptr<ZoneList<u32>>,
        regexp_string: Ptr<Tree>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
    ) -> bool {
        let is_string = normalized_string.length() != 1;
        is_string
    }

    pub unsafe fn parse_class_string_disjunction_2(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK(unicode_sets());
        // DCHECK_EQ(current(), '\\');
        // DCHECK_EQ(Next(), 'q');
        self.advance_with_dist(2);
        if self.current() != b'{' as u32 {
            // Identity escape of 'q' is not allowed in unicode mode.
            return ClassSetResultVerifySyntax::with_value(self.report_error(Error::InvalidEscape), false);
        }
        self.advance();
        let mut string = self.zone().make(ZoneList::<u32>::new(4, self.zone()));
        rt::local!(
            SmallZoneVector<Ptr<Tree>, 8>,
            string_storage = SmallZoneVector::<Ptr<Tree>, 8>::construct::<{ INLINE_SIZE_8 }>(self.zone())
        );
        let string_builder = TextBuilderVerifySyntax::new(self.zone(), string_storage, self.flags());
        let mut contains_strings = false;
        while self.has_more() && self.current() != b'}' as u32 {
            if self.current() == b'|' as u32 {
                contains_strings |= self.add_class_string_2(string, string_builder.to_regexp(), ranges, strings);
                string = self.zone().make(ZoneList::<u32>::new(4, self.zone()));
                string_storage.clear();
                self.advance();
            } else {
                let mut c = self.parse_class_set_character();
                if self.failed {
                    return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
                }
                if self.ignore_case() {
                    c = u_fold_case_78(c as i32, 0) as u32;
                }
                (*string).add_2(c, self.zone());
            }
        }
        contains_strings |= self.add_class_string_2(string, string_builder.to_regexp(), ranges, strings);
        // We don't need to handle missing closing '}' here.
        // If the character class is correctly closed, parse_class_set_character will
        // report an error.
        self.advance();
        ClassSetResultVerifySyntax::with_value(Ptr::null(), contains_strings)
    }

    pub unsafe fn parse_class_set_operand_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        type_out: Ptr<ClassSetOperandType>,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        let ranges: Ptr<ZoneList<CharacterRange>> = Ptr::null();
        let strings: Ptr<CharacterClassStrings> = Ptr::null();
        let mut character: u32 = 0;
        let operand = self.parse_class_set_operand_with_ranges_2(builder, type_out, ranges, strings, character.p());
        if self.failed {
            return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
        }
        operand
    }

    pub unsafe fn parse_class_set_operand_with_ranges_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        type_out: Ptr<ClassSetOperandType>,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
        character: Ptr<u32>,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        let mut c = self.current();
        if c == 92 {
            let next = self.next();
            if next == b'q' as u32 {
                *type_out.m() = ClassSetOperandType::ClassStringDisjunction;
                return self.parse_class_string_disjunction_2(ranges, strings);
            }
            let escape_result = self.try_parse_character_class_escape_2(
                next,
                PARSE_CLASS_SET_OPERAND_IN_CLASS_ESCAPE,
                ranges,
                strings,
                self.zone(),
                self.add_unicode_case_equivalents_2(),
            );
            if self.failed {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
            if escape_result.success {
                *type_out.m() = ClassSetOperandType::CharacterClassEscape;
                return escape_result;
            }
        }
        if c == b'[' as u32 {
            *type_out.m() = ClassSetOperandType::NestedClass;
            return self.parse_character_class_2(builder);
        }
        *type_out.m() = ClassSetOperandType::ClassSetCharacter;
        c = self.parse_class_set_character();
        if self.failed {
            return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
        }
        *character.m() = c;
        ClassSetResultVerifySyntax::with_value(Ptr::null(), false)
    }

    pub unsafe fn add_maybe_simple_case_folded_range_2(
        &self,
        ranges: Ptr<ZoneList<CharacterRange>>,
        new_range: CharacterRange,
    ) {
    }

    pub unsafe fn parse_class_union_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
        ranges: Ptr<ZoneList<CharacterRange>>,
        strings: Ptr<CharacterClassStrings>,
        mut character: u32,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        // Add the lhs to operands if necessary.
        // Either the lhs values were added to |ranges|/|strings| (in which case
        // first_operand.tree is nullptr), or the lhs was evaluated to a tree and
        // passed as |first_operand| (in which case |ranges| and |strings| are empty).
        let mut may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        let mut last_type = first_operand_type;
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() == b'-' as u32 {
                // Mix of ClassSetRange and ClassSubtraction is not allowed.
                if self.next() == b'-' as u32 {
                    return ClassSetResultVerifySyntax::with_value(
                        self.report_error(Error::InvalidClassSetOperation),
                        false,
                    );
                }
                self.advance();
                if !self.has_more() {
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
                    return ClassSetResultVerifySyntax::with_value(
                        self.report_error(Error::InvalidCharacterClass),
                        false,
                    );
                }
                let from = character;
                self.parse_class_set_operand_with_ranges_2(builder, last_type.p(), ranges, strings, character.p());
                if self.failed {
                    return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
                }
                if !matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    return ClassSetResultVerifySyntax::with_value(
                        self.report_error(Error::InvalidCharacterClass),
                        false,
                    );
                }
                if from > character {
                    return ClassSetResultVerifySyntax::with_value(
                        self.report_error(Error::OutOfOrderCharacterClass),
                        false,
                    );
                }
                self.add_maybe_simple_case_folded_range_2(ranges, CharacterRange::range(from, character));
                last_type = ClassSetOperandType::ClassSetRange;
            } else {
                // DCHECK_NE(current(), '-');
                if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
                    self.add_maybe_simple_case_folded_range_2(ranges, CharacterRange::singleton(character));
                }
                let operand =
                    self.parse_class_set_operand_with_ranges_2(builder, last_type.p(), ranges, strings, character.p());
                if self.failed {
                    return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
                }
                may_contain_strings |= may_contain_strings_verify_syntax(last_type, operand);
                // Add the range we started building as operand and reset the current
                // range.
            }
        }
        if !self.has_more() {
            return ClassSetResultVerifySyntax::with_value(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        if matches!(last_type, ClassSetOperandType::ClassSetCharacter) {
            self.add_maybe_simple_case_folded_range_2(ranges, CharacterRange::singleton(character));
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_value(
                self.report_error(Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        let tree: Ptr<Tree> = Ptr::null();
        ClassSetResultVerifySyntax::with_value(tree, may_contain_strings)
    }

    pub unsafe fn parse_class_intersection_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        // DCHECK(current() == '&' && Next() == '&');
        let mut may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() != b'&' as u32 || self.next() != b'&' as u32 {
                return ClassSetResultVerifySyntax::with_value(
                    self.report_error(Error::InvalidClassSetOperation),
                    false,
                );
            }
            self.advance_with_dist(2);
            // [lookahead ≠ &]
            if self.current() == b'&' as u32 {
                return ClassSetResultVerifySyntax::with_value(
                    self.report_error(Error::InvalidCharacterInClass),
                    false,
                );
            }
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let operand = self.parse_class_set_operand_2(builder, operand_type.p());
            if self.failed {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
            may_contain_strings &= may_contain_strings_verify_syntax(operand_type, operand);
        }
        if !self.has_more() {
            return ClassSetResultVerifySyntax::with_value(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_value(
                self.report_error(Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        let tree: Ptr<Tree> = Ptr::null();
        ClassSetResultVerifySyntax::with_value(tree, may_contain_strings)
    }

    pub unsafe fn parse_class_subtraction_2(
        &self,
        builder: Ptr<BuilderVerifySyntax>,
        is_negated: bool,
        first_operand: ClassSetResultVerifySyntax,
        first_operand_type: ClassSetOperandType,
    ) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        // DCHECK(current() == '-' && Next() == '-');
        let may_contain_strings = may_contain_strings_verify_syntax(first_operand_type, first_operand);
        if is_negated && may_contain_strings {
            return ClassSetResultVerifySyntax::with_value(
                self.report_error(Error::NegatedCharacterClassWithStrings),
                false,
            );
        }
        while self.has_more() && self.current() != b']' as u32 {
            if self.current() != b'-' as u32 || self.next() != b'-' as u32 {
                return ClassSetResultVerifySyntax::with_value(
                    self.report_error(Error::InvalidClassSetOperation),
                    false,
                );
            }
            self.advance_with_dist(2);
            let mut dummy = ClassSetOperandType::ClassSetCharacter; // unused
            self.parse_class_set_operand_2(builder, dummy.p());
            if self.failed {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
        }
        if !self.has_more() {
            return ClassSetResultVerifySyntax::with_value(self.report_error(Error::UnterminatedCharacterClass), false);
        }
        // DCHECK_EQ(current(), ']');
        self.advance();
        let tree: Ptr<Tree> = Ptr::null();
        ClassSetResultVerifySyntax::with_value(tree, may_contain_strings)
    }

    pub unsafe fn parse_character_class_2(&self, builder: Ptr<BuilderVerifySyntax>) -> ClassSetResultVerifySyntax
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK_EQ(current(), '[');
        self.advance();
        let mut is_negated = false;
        if self.current() == b'^' as u32 {
            is_negated = true;
            self.advance();
        }
        let ranges: Ptr<ZoneList<CharacterRange>> = Ptr::null();
        if self.current() == b']' as u32 {
            self.advance();
            let tree: Ptr<Tree> = Ptr::null();
            return ClassSetResultVerifySyntax::with_value(tree, false);
        }
        if !self.unicode_sets() {
            self.parse_class_ranges_2(ranges, self.add_unicode_case_equivalents_2());
            if self.failed {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
            if !self.has_more() {
                return ClassSetResultVerifySyntax::with_value(
                    self.report_error(Error::UnterminatedCharacterClass),
                    false,
                );
            }
            // DCHECK_EQ(current(), ']');
            self.advance();
            let tree: Ptr<Tree> = Ptr::null();
            ClassSetResultVerifySyntax::with_value(tree, false)
        } else {
            let mut operand_type = ClassSetOperandType::ClassSetCharacter;
            let strings: Ptr<CharacterClassStrings> = Ptr::null();
            let mut character: u32 = 0;
            let operand =
                self.parse_class_set_operand_with_ranges_2(builder, operand_type.p(), ranges, strings, character.p());
            if self.failed {
                return ClassSetResultVerifySyntax::with_value(Ptr::null(), false);
            }
            match self.current() {
                45 /* '-' */ => {
                    if self.next() == b'-' as u32 {
                        if (*CLASS_SET_RESULT_TREE.p()).is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                self.add_maybe_simple_case_folded_range_2(ranges, CharacterRange::singleton(character));
                            }
                        }
                        return self.parse_class_subtraction_2(builder, is_negated, operand, operand_type);
                    }
                }
                38 /* '&' */ => {
                    if self.next() == b'&' as u32 {
                        if (*CLASS_SET_RESULT_TREE.p()).is_null() {
                            if matches!(operand_type, ClassSetOperandType::ClassSetCharacter) {
                                self.add_maybe_simple_case_folded_range_2(ranges, CharacterRange::singleton(character));
                            }
                        }
                        return self.parse_class_intersection_2(builder, is_negated, operand, operand_type);
                    }
                }
                _ => {}
            }
            self.parse_class_union_2(builder, is_negated, operand, operand_type, ranges, strings, character)
        }
    }

    pub unsafe fn parse_2(&self, result: Ptr<CompileData>) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK_NOT_NULL(result);
        self.parse_pattern_2();
        if self.failed() {
            // DCHECK_NULL(tree);
            // DCHECK_NE(error, Error::kNone);
            result.m().error = self.error;
            result.m().error_pos = self.error_pos;
            return false;
        }
        // DCHECK_EQ(error, Error::kNone);
        true
    }
}

impl<CharT: Copy, const MODE: i32> ParserImpl<CharT, MODE> {
    #[inline]
    pub unsafe fn set_contains_anchor(&self) { self.m().contains_anchor = true; }

    #[inline]
    pub unsafe fn captures_started(&self) -> i32 { self.captures_started }

    #[inline]
    pub unsafe fn position(&self) -> i32 {
        let current_is_surrogate = self.current() != END_MARKER && self.current() > Utf16::MAX_NON_SURROGATE_CHAR_CODE;
        let rewind_bytes: i32 = if current_is_surrogate { 2 } else { 1 };
        self.next_pos.wrapping_sub(rewind_bytes)
    }

    #[inline]
    pub unsafe fn failed(&self) -> bool { self.failed }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<i32, i32, i32> { self.flags }

    #[inline]
    pub unsafe fn is_unicode_mode(&self) -> bool {
        // Either /v or /u enable UnicodeMode
        // https://tc39.es/ecma262/#sec-parsepattern
        is_unicode(self.flags()) || is_unicode_sets(self.flags()) || self.force_unicode
    }

    #[inline]
    pub unsafe fn unicode_sets(&self) -> bool { is_unicode_sets(self.flags()) }

    #[inline]
    pub unsafe fn ignore_case(&self) -> bool { is_ignore_case(self.flags()) }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn current(&self) -> u32 { self.current }

    #[inline]
    pub unsafe fn has_more(&self) -> bool { self.has_more }

    #[inline]
    pub unsafe fn has_next(&self) -> bool { self.next_pos < self.input_length() }

    #[inline]
    // DCHECK(0 <= index && index < input_length());
    pub unsafe fn input_at(&self, index: i32) -> CharT { *self.input.offset(index as isize) }

    #[inline]
    pub unsafe fn input_length(&self) -> i32 { self.input_length }

    pub unsafe fn construct(
        &self,
        input: Ptr<CharT>,
        input_length: i32,
        flags: Flags<i32, i32, i32>,
        stack_limit: usize,
        zone: Ptr<Zone>,
        no_gc: DisallowGarbageCollection,
    ) where
        Self: ReadNext,
    {
        _ = DisallowGarbageCollection::new();
        self.m().zone = zone;
        self.m().error = Error::None;
        self.m().error_pos = 0;
        self.m().captures = Ptr::null();
        self.m().named_captures = Ptr::null();
        self.m().named_back_references = Ptr::null();
        self.m().input = input;
        self.m().input_length = input_length;
        self.m().current = END_MARKER;
        self.m().flags = flags;
        self.m().force_unicode = false;
        self.m().next_pos = 0;
        self.m().captures_started = 0;
        self.m().capture_count = 0;
        self.m().quantifier_count = 0;
        self.m().lookaround_count = 0;
        self.m().has_more = true;
        self.m().simple = false;
        self.m().contains_anchor = false;
        self.m().is_scanned_for_captures = false;
        self.m().has_named_captures = false;
        self.m().failed = false;
        self.m().stack_limit = stack_limit;
        self.advance();
    }

    pub unsafe fn next(&self) -> u32
    where
        Self: ReadNext_2,
    {
        if self.has_next() { <Self as ReadNext_2>::read_next(self) } else { END_MARKER }
    }

    pub unsafe fn advance(&self)
    where
        Self: ReadNext,
    {
        if self.has_next() {
            if get_current_stack_position() < self.stack_limit {
                self.report_error(Error::StackOverflow);
            } else {
                self.m().current = <Self as ReadNext>::read_next(self);
            }
        } else {
            self.m().current = END_MARKER;
            // Advance so that position() points to 1-after-the-last-character. This is
            // important so that Reset() to this position works correctly.
            self.m().next_pos = self.input_length().wrapping_add(1);
            self.m().has_more = false;
        }
    }

    /// Rewinds to before the previous Advance().
    pub unsafe fn rewind_by_one_codepoint(&self)
    where
        Self: ReadNext,
    {
        if !self.has_more() {
            return;
        }
        // Rewinds by one code point, i.e.: two code units if `current` is outside
        // the basic multilingual plane (= composed of a lead and trail surrogate),
        // or one code unit otherwise.
        let rewind_by: i32 = if self.current() > Utf16::MAX_NON_SURROGATE_CHAR_CODE { -2 } else { -1 };
        self.advance_with_dist(rewind_by); // Undo the last Advance.
    }

    pub unsafe fn reset(&self, pos: i32)
    where
        Self: ReadNext,
    {
        self.m().next_pos = pos;
        self.m().has_more = pos < self.input_length();
        self.advance();
    }

    pub unsafe fn advance_with_dist(&self, dist: i32)
    where
        Self: ReadNext,
    {
        self.m().next_pos = self.next_pos.wrapping_add(dist.wrapping_sub(1));
        self.advance();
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

    pub unsafe fn is_class_set_reserved_double_punctuator(&self, c: u32) -> bool
    where
        Self: ReadNext_2,
    {
        match c {
            38 /* '&' */ => return self.next() == b'&' as u32,
            33 /* '!' */ => return self.next() == b'!' as u32,
            35 /* '#' */ => return self.next() == b'#' as u32,
            36 /* '$' */ => return self.next() == b'$' as u32,
            37 /* '%' */ => return self.next() == b'%' as u32,
            42 /* '*' */ => return self.next() == b'*' as u32,
            43 /* '+' */ => return self.next() == b'+' as u32,
            44 /* ',' */ => return self.next() == b',' as u32,
            46 /* '.' */ => return self.next() == b'.' as u32,
            58 /* ':' */ => return self.next() == b':' as u32,
            59 /* ';' */ => return self.next() == b';' as u32,
            60 /* '<' */ => return self.next() == b'<' as u32,
            61 /* '=' */ => return self.next() == b'=' as u32,
            62 /* '>' */ => return self.next() == b'>' as u32,
            63 /* '?' */ => return self.next() == b'?' as u32,
            64 /* '@' */ => return self.next() == b'@' as u32,
            94 /* '^' */ => return self.next() == b'^' as u32,
            96 /* '`' */ => return self.next() == b'`' as u32,
            126 /* '~' */ => return self.next() == b'~' as u32,
            _ => {}
        }
        false
    }

    pub unsafe fn report_error(&self, error: Error) -> Ptr<Tree> {
        if self.failed {
            // Do not overwrite any existing error.
            return Ptr::null();
        }
        self.m().failed = true;
        self.m().error = error;
        self.m().error_pos = self.position();
        // Zip to the end to make sure no more input is read.
        self.m().current = END_MARKER;
        self.m().next_pos = self.input_length();
        self.m().has_more = false;
        Ptr::null()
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
    pub unsafe fn scan_for_captures(&self, in_class_escape_state: InClassEscapeState)
    where
        Self: ReadNext,
    {
        // DCHECK(!is_scanned_for_captures);
        let saved_position = self.position();
        // Start with captures started previous to current position
        let mut capture_count = self.captures_started();
        // When we start inside a character class, skip everything inside the class.
        if matches!(in_class_escape_state, InClassEscapeState::InClass) {
            // \k is always invalid within a class in unicode mode, thus we should never
            // call scan_for_captures within a class.
            // DCHECK(!is_unicode_mode());
            let mut c: i32 = 0;
            while {
                c = self.current() as i32;
                c
            } as u32
                != END_MARKER
            {
                self.advance();
                if c == 92 {
                    self.advance();
                } else if c == b']' as i32 {
                    break;
                }
            }
        }
        // Add count of captures after this position.
        let mut n: i32 = 0;
        while {
            n = self.current() as i32;
            n
        } as u32
            != END_MARKER
        {
            self.advance();
            match n {
                92 /* '\\' */ => {
                    self.advance();
                }
                91 /* '[' */ => {
                    let mut class_nest_level: i32 = 0;
                    let mut c: i32 = 0;
                    while {
                        c = self.current() as i32;
                        c
                    } as u32 != END_MARKER {
                        self.advance();
                        if c == 92 {
                            self.advance();
                        } else if c == b'[' as i32 {
                            // With /v, '[' inside a class is treated as a nested class.
                            // Without /v, '[' is a normal character.
                            if self.unicode_sets() {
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
                    if self.current() == b'?' as u32 {
                        // At this point we could be in
                        // * a non-capturing group '(:',
                        // * a lookbehind assertion '(?<=' '(?<!'
                        // * or a named capture '(?<'.
                        //
                        // Of these, only named captures are capturing groups.

                        self.advance();
                        if self.current() != b'<' as u32 {
                            break 'switch;
                        }
                        self.advance();
                        if self.current() == b'=' as u32 || self.current() == b'!' as u32 {
                            break 'switch;
                        }
                        // Found a possible named capture. It could turn out to be a syntax
                        // error (e.g. an unterminated or invalid name), but that distinction
                        // does not matter for our purposes.
                        self.m().has_named_captures = true;
                    }
                    capture_count = capture_count.wrapping_add(1);
                }
                _ => {}
            }
        }
        self.m().capture_count = capture_count;
        self.m().is_scanned_for_captures = true;
        self.reset(saved_position);
    }

    /// Tries to parse the input as a back reference.  If successful it
    /// stores the result in the output parameter and returns true.  If
    /// it fails it will push back the characters read so the same characters
    /// can be reparsed.
    pub unsafe fn parse_back_reference_index(&self, index_out: Ptr<i32>) -> bool
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK_EQ('\\', current());
        // DCHECK('1' <= Next() && Next() <= '9');
        // Try to parse a decimal literal that is no greater than the total number
        // of left capturing parentheses in the input.
        let start = self.position();
        let mut value = self.next().wrapping_sub(b'0' as u32) as i32;
        self.advance_with_dist(2);
        loop {
            let c = self.current();
            if is_decimal_digit(c) {
                value = 10i32.wrapping_mul(value).wrapping_add((c as i32).wrapping_sub(b'0' as i32));
                if value > RegExpMacroAssembler::MAX_CAPTURES {
                    self.reset(start);
                    return false;
                }
                self.advance();
            } else {
                break;
            }
        }
        if value > self.captures_started() {
            if !self.is_scanned_for_captures {
                self.scan_for_captures(InClassEscapeState::NotInClass);
            }
            if value > self.capture_count {
                self.reset(start);
                return false;
            }
        }
        *index_out.m() = value;
        true
    }

    /// Parses the name of a capture group (?<name>pattern). The name must adhere
    /// to IdentifierName in the ECMAScript standard.
    pub unsafe fn parse_capture_group_name(&self) -> Ptr<ZoneVector<u16>>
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
        self.rewind_by_one_codepoint();
        let name = self.zone().make(ZoneVector::<u16>::new(self.zone()));
        {
            // Advance behavior inside this function is tricky since
            // RegExpIdentifierName explicitly enables unicode (in spec terms, sets +U)
            // and thus allows surrogate pairs and \u{}-style escapes even in
            // non-unicode patterns. Therefore Advance within the capture group name
            // has to force-enable unicode, and outside the name revert to default
            // behavior.
            let _force_unicode = rt::scoped(ForceUnicodeScope::new(self.p()));
            let mut at_start = true;
            loop {
                self.advance();
                let mut c = self.current();
                // Convert unicode escapes.
                if c == 92 && self.next() == b'u' as u32 {
                    self.advance_with_dist(2);
                    if !self.parse_unicode_escape(c.p()) {
                        self.report_error(Error::InvalidUnicodeEscape);
                        return Ptr::null();
                    }
                    self.rewind_by_one_codepoint();
                }
                // The backslash char is misclassified as both ID_Start and ID_Continue.
                if c == 92 {
                    self.report_error(Error::InvalidCaptureGroupName);
                    return Ptr::null();
                }
                if at_start {
                    if !is_identifier_start(c) {
                        self.report_error(Error::InvalidCaptureGroupName);
                        return Ptr::null();
                    }
                    push_code_unit(name, c);
                    at_start = false;
                } else if c == b'>' as u32 {
                    break;
                } else if is_identifier_part(c) {
                    push_code_unit(name, c);
                } else {
                    self.report_error(Error::InvalidCaptureGroupName);
                    return Ptr::null();
                }
            }
        }
        // This final advance goes back into the state of pointing at the next
        // relevant char, which the rest of the parser expects. See also the previous
        // comments in this function.
        self.advance();
        name
    }

    /// Creates a new named capture at the specified index. Must be called exactly
    /// once for each named capture. Fails if a capture with the same name is
    /// encountered.
    pub unsafe fn create_named_capture_at_index<T: Copy>(&self, state: Ptr<ParserState<MODE, T>>, index: i32) -> bool {
        let name = state.capture_name();
        let non_participating_capture_group_intervals = state.non_participating_capture_group_intervals();
        // DCHECK(0 < index && index <= captures_started);
        // DCHECK_NOT_NULL(name);
        let capture = self.get_capture(index);
        // DCHECK_NULL(capture->name());
        capture.set_name(name);
        if self.named_captures.is_null() {
            self.m().named_captures =
                self.zone.make_zone_map::<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<CharT, MODE>>(self.zone());
        } else {
            // Check for duplicates and bail if we find any.
            let named_capture_it = self.named_captures.find_mut(capture.p());
            if ne(named_capture_it, self.named_captures.end_mut()) {
                let named_capture_indices = named_capture_it.second;
                // DCHECK_NOT_NULL(named_capture_indices);
                // DCHECK(!named_capture_indices->is_empty());
                for named_index in rt::values(named_capture_indices.begin_mut(), named_capture_indices.end_mut()) {
                    let mut is_duplicate = true;
                    for interval in rt::values(
                        non_participating_capture_group_intervals.begin(),
                        non_participating_capture_group_intervals.end(),
                    ) {
                        // DCHECK(!interval.is_empty());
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
                        self.report_error(Error::DuplicateCaptureGroupName);
                        return false;
                    }
                }
            }
        }
        // Check for nested named captures. This is necessary to find duplicate
        // named captures within the same disjunct.
        let parent_state = state.previous_state();
        if !parent_state.is_null() && parent_state.is_inside_capture_group_u16(name) {
            self.report_error(Error::DuplicateCaptureGroupName);
            return false;
        }
        let entry = self.named_captures.try_emplace::<Ptr<ZoneList<i32>>>(
            capture.p(),
            Ptr::to(&mut self.zone().make(ZoneList::<i32>::new(1, self.zone()))),
        );
        (*entry.first.second).add_2(index, self.zone());
        true
    }

    /// Return the 1-indexed Capture object, allocate if necessary.
    pub unsafe fn get_capture(&self, index: i32) -> Ptr<Capture> {
        // The index for the capture groups are one-based. Its index in the list is
        // zero-based.
        let known_captures: i32 = if self.is_scanned_for_captures { self.capture_count } else { self.captures_started };
        sbxcheck!(index >= 1 && index <= known_captures, c"index >= 1 && index <= known_captures");
        if self.captures.is_null() {
            self.m().captures = self.zone().make(ZoneList::<Ptr<Capture>>::new(known_captures, self.zone()));
        }
        while self.captures.length() < known_captures {
            (*self.captures).add_2(self.zone().make(Capture::new(self.captures.length().wrapping_add(1))), self.zone());
        }
        *self.captures.at(index - 1)
    }

    /// Returns true iff the pattern contains named captures. May call
    /// scan_for_captures to look ahead at the remaining pattern.
    pub unsafe fn has_named_captures(&self, in_class_escape_state: InClassEscapeState) -> bool
    where
        Self: ReadNext,
    {
        if self.has_named_captures || self.is_scanned_for_captures {
            return self.has_named_captures;
        }
        self.scan_for_captures(in_class_escape_state);
        // DCHECK(is_scanned_for_captures);
        self.has_named_captures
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
    pub unsafe fn parse_interval_quantifier(&self, min_out: Ptr<i32>, max_out: Ptr<i32>) -> bool
    where
        Self: ReadNext,
    {
        // DCHECK_EQ(current(), '{');
        let start = self.position();
        self.advance();
        let mut min: i32 = 0;
        if !is_decimal_digit(self.current()) {
            self.reset(start);
            return false;
        }
        while is_decimal_digit(self.current()) {
            let next = self.current().wrapping_sub(b'0' as u32) as i32;
            if min > Tree::INFINITY.wrapping_sub(next) / 10 {
                // Overflow. Skip past remaining decimal digits and return -1.
                loop {
                    self.advance();
                    if !is_decimal_digit(self.current()) {
                        break;
                    }
                }
                min = Tree::INFINITY;
                break;
            }
            min = 10i32.wrapping_mul(min).wrapping_add(next);
            self.advance();
        }
        let mut max: i32 = 0;
        if self.current() == b'}' as u32 {
            max = min;
            self.advance();
        } else if self.current() == b',' as u32 {
            self.advance();
            if self.current() == b'}' as u32 {
                max = Tree::INFINITY;
                self.advance();
            } else {
                while is_decimal_digit(self.current()) {
                    let next = self.current().wrapping_sub(b'0' as u32) as i32;
                    if max > Tree::INFINITY.wrapping_sub(next) / 10 {
                        loop {
                            self.advance();
                            if !is_decimal_digit(self.current()) {
                                break;
                            }
                        }
                        max = Tree::INFINITY;
                        break;
                    }
                    max = 10i32.wrapping_mul(max).wrapping_add(next);
                    self.advance();
                }
                if self.current() != b'}' as u32 {
                    self.reset(start);
                    return false;
                }
                self.advance();
            }
        } else {
            self.reset(start);
            return false;
        }
        *min_out.m() = min;
        *max_out.m() = max;
        true
    }

    pub unsafe fn parse_octal_literal(&self) -> u32
    where
        Self: ReadNext,
    {
        // DCHECK(('0' <= current() && current() <= '7') || !has_more());
        // For compatibility with some other browsers (not all), we parse
        // up to three octal digits with a value below 256.
        // ES#prod-annexB-LegacyOctalEscapeSequence
        let mut value = self.current().wrapping_sub(b'0' as u32);
        self.advance();
        if b'0' as u32 <= self.current() && self.current() <= b'7' as u32 {
            value = value.wrapping_mul(8).wrapping_add(self.current()).wrapping_sub(b'0' as u32);
            self.advance();
            if value < 32 && b'0' as u32 <= self.current() && self.current() <= b'7' as u32 {
                value = value.wrapping_mul(8).wrapping_add(self.current()).wrapping_sub(b'0' as u32);
                self.advance();
            }
        }
        value
    }

    /// Checks whether the following is a length-digit hexadecimal number,
    /// and sets the value if it is.
    pub unsafe fn parse_hex_escape(&self, length: i32, value: Ptr<u32>) -> bool
    where
        Self: ReadNext,
    {
        let start = self.position();
        let mut val: u32 = 0;
        for _ in 0..length {
            let c = self.current();
            let d = hex_value(c);
            if d < 0 {
                self.reset(start);
                return false;
            }
            val = val.wrapping_mul(16).wrapping_add(d as u32);
            self.advance();
        }
        *value.m() = val;
        true
    }

    /// This parses RegExpUnicodeEscapeSequence as described in ECMA262.
    pub unsafe fn parse_unicode_escape(&self, value: Ptr<u32>) -> bool
    where
        Self: ReadNext + ReadNext_2,
    {
        // Accept both \uxxxx and \u{xxxxxx} (if harmony unicode escapes are
        // allowed). In the latter case, the number of hex digits between { } is
        // arbitrary. \ and u have already been read.
        if self.current() == b'{' as u32 && self.is_unicode_mode() {
            let start = self.position();
            self.advance();
            if self.parse_unlimited_length_hex_number(0x10FFFF, value) {
                if self.current() == b'}' as u32 {
                    self.advance();
                    return true;
                }
            }
            self.reset(start);
            return false;
        }
        // \u but no {, or \u{...} escapes not allowed.
        let result = self.parse_hex_escape(4, value);
        if result && self.is_unicode_mode() && Utf16::is_lead_surrogate(*value as i32) && self.current() == 92 {
            // Attempt to read trail surrogate.
            let start = self.position();
            if self.next() == b'u' as u32 {
                self.advance_with_dist(2);
                let mut trail: u32 = 0;
                if self.parse_hex_escape(4, trail.p()) && Utf16::is_trail_surrogate(trail as i32) {
                    *value.m() = Utf16::combine_surrogate_pair(*value as u16 as u32, trail as u16 as u32) as u32;
                    return true;
                }
            }
            self.reset(start);
        }
        result
    }

    pub unsafe fn parse_property_class_name(&self, name_1: Ptr<ZoneVector<i8>>, name_2: Ptr<ZoneVector<i8>>) -> bool
    where
        Self: ReadNext,
    {
        // DCHECK(name_1->empty());
        // DCHECK(name_2->empty());
        // Parse the property class as follows:
        // - In \p{name}, 'name' is interpreted
        //   - either as a general category property value name.
        //   - or as a binary property name.
        // - In \p{name=value}, 'name' is interpreted as an enumerated property name,
        //   and 'value' is interpreted as one of the available property value names.
        // - Aliases in PropertyAlias.txt and PropertyValueAlias.txt can be used.
        // - Loose matching is not applied.
        if self.current() == b'{' as u32 {
            // Parse \p{[property_name=]PropertyNameValue}
            self.advance();
            while self.current() != b'}' as u32 && self.current() != b'=' as u32 {
                if !is_unicode_property_value_character(self.current() as i8) {
                    return false;
                }
                if !self.has_next() {
                    return false;
                }
                name_1.push_back(Ptr::to(&mut (self.current() as i8)));
                self.advance();
            }
            if self.current() == b'=' as u32 {
                self.advance();
                while self.current() != b'}' as u32 {
                    if !is_unicode_property_value_character(self.current() as i8) {
                        return false;
                    }
                    if !self.has_next() {
                        return false;
                    }
                    name_2.push_back(Ptr::to(&mut (self.current() as i8)));
                    self.advance();
                }
                name_2.push_back(Ptr::to(&mut 0)); // null-terminate string.
            }
        } else {
            return false;
        }
        self.advance();
        name_1.push_back(Ptr::to(&mut 0)); // null-terminate string.
        // DCHECK(name_1->size() - 1 == std::strlen(name_1->data()));
        // DCHECK(name_2->empty() || name_2->size() - 1 == std::strlen(name_2->data()));
        true
    }

    pub unsafe fn parse_unlimited_length_hex_number(&self, max_value: i32, value: Ptr<u32>) -> bool
    where
        Self: ReadNext,
    {
        let mut x: u32 = 0;
        let mut d = hex_value(self.current());
        if d < 0 {
            return false;
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value as u32 {
                return false;
            }
            self.advance();
            d = hex_value(self.current());
        }
        *value.m() = x;
        true
    }

    /// Parses and returns a single escaped character.
    /// https://tc39.es/ecma262/#prod-CharacterEscape
    pub unsafe fn parse_character_escape(&self, in_class_escape_state: InClassEscapeState) -> u32
    where
        Self: ReadNext + ReadNext_2,
    {
        // DCHECK_EQ('\\', current());
        // DCHECK(has_next());
        self.advance();
        let c = self.current();
        match c {
            // CharacterEscape ::
            //   ControlEscape :: one of
            //     f n r t v
            102 /* 'f' */ => {
                self.advance();
                return 12;
            }
            110 /* 'n' */ => {
                self.advance();
                return b'\n' as u32;
            }
            114 /* 'r' */ => {
                self.advance();
                return 13;
            }
            116 /* 't' */ => {
                self.advance();
                return 9;
            }
            118 /* 'v' */ => {
                self.advance();
                return 11;
            }
            // CharacterEscape ::
            //   c ControlLetter
            99 /* 'c' */ => {
                let control_letter = self.next();
                let letter = control_letter & !(b'A' as u32 ^ b'a' as u32);
                if letter >= b'A' as u32 && letter <= b'Z' as u32 {
                    self.advance_with_dist(2);
                    // Control letters mapped to ASCII control characters in the range
                    // 0x00-0x1F.
                    return control_letter & 0x1F;
                }
                if self.is_unicode_mode() {
                    // With /u and /v, invalid escapes are not treated as identity escapes.
                    self.report_error(Error::InvalidUnicodeEscape);
                    return 0;
                }
                if matches!(in_class_escape_state, InClassEscapeState::InClass) {
                    // Inside a character class, we also accept digits and underscore as
                    // control characters, unless with /u or /v. See Annex B:
                    // ES#prod-annexB-ClassControlLetter
                    if (control_letter >= b'0' as u32 && control_letter <= b'9' as u32) || control_letter == b'_' as u32 {
                        self.advance_with_dist(2);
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
                    if self.next() < b'0' as u32 || self.next() > b'9' as u32 {
                        self.advance();
                        return 0;
                    }
                }
                // For compatibility, we interpret a decimal escape that isn't
                // a back reference (and therefore either \0 or not valid according
                // to the specification) as a 1..3 digit octal character code.
                // ES#prod-annexB-LegacyOctalEscapeSequence
                if self.is_unicode_mode() {
                    // With /u or /v, decimal escape is not interpreted as octal character
                    // code.
                    self.report_error(Error::InvalidDecimalEscape);
                    return 0;
                }
                return self.parse_octal_literal();
            }
            // CharacterEscape ::
            //   HexEscapeSequence
            120 /* 'x' */ => {
                self.advance();
                let mut value: u32 = 0;
                if self.parse_hex_escape(2, value.p()) {
                    return value;
                }
                if self.is_unicode_mode() {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    self.report_error(Error::InvalidEscape);
                    return 0;
                }
                // If \x is not followed by a two-digit hexadecimal, treat it
                // as an identity escape.
                return b'x' as u32;
            }
            // CharacterEscape ::
            //   RegExpUnicodeEscapeSequence [?UnicodeMode]
            117 /* 'u' */ => {
                self.advance();
                let mut value: u32 = 0;
                if self.parse_unicode_escape(value.p()) {
                    return value;
                }
                if self.is_unicode_mode() {
                    // With /u or /v, invalid escapes are not treated as identity escapes.
                    self.report_error(Error::InvalidUnicodeEscape);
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
        if self.unicode_sets() && matches!(in_class_escape_state, InClassEscapeState::InClass) {
            if Self::is_class_set_reserved_punctuator(c) {
                self.advance();
                return c;
            }
        }
        if self.is_unicode_mode() {
            if !Self::is_syntax_character_or_slash(c) {
                self.report_error(Error::InvalidEscape);
                return 0;
            }
            self.advance();
            return c;
        }
        // DCHECK(!is_unicode_mode());
        if c == b'c' as u32 {
            self.report_error(Error::InvalidEscape);
            return 0;
        }
        self.advance();
        // Note: It's important to Advance before the has_named_captures call s.t. we
        // don't start scanning in the middle of an escape.
        if c == b'k' as u32 && self.has_named_captures(in_class_escape_state) {
            self.report_error(Error::InvalidEscape);
            return 0;
        }
        c
    }

    pub unsafe fn parse_class_set_character(&self) -> u32
    where
        Self: ReadNext_2 + ReadNext,
    {
        // DCHECK(unicode_sets());
        let c = self.current();
        if c == 92 {
            let next = self.next();
            match next {
                98 /* 'b' */ => {
                    self.advance_with_dist(2);
                    return 8;
                }
                END_MARKER => {
                    self.report_error(Error::EscapeAtEndOfPattern);
                    return 0;
                }
                _ => {}
            }
            return self.parse_character_escape(PARSE_CLASS_SET_CHARACTER_IN_CLASS_ESCAPE);
        }
        if Self::is_class_set_syntax_character(c) {
            self.report_error(Error::InvalidCharacterInClass);
            return 0;
        }
        if self.is_class_set_reserved_double_punctuator(c) {
            self.report_error(Error::InvalidClassSetOperation);
            return 0;
        }
        self.advance();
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
    pub unsafe fn read_next(&self) -> u32 {
        let mut position = self.next_pos;
        let c0 = self.input_at(position) as u16;
        position = position.wrapping_add(1);
        // DCHECK(!unibrow::Utf16::is_lead_surrogate(c0));
        c0 as u32
    }

    #[inline]
    pub unsafe fn read_next_update_position(&self) -> u32 {
        let mut position = self.next_pos;
        let c0 = self.input_at(position) as u16;
        position = position.wrapping_add(1);
        // DCHECK(!unibrow::Utf16::is_lead_surrogate(c0));
        self.m().next_pos = position;
        c0 as u32
    }
}

impl<const MODE: i32> ParserImpl<u16, MODE> {
    #[inline]
    pub unsafe fn read_next(&self) -> u32 {
        let mut position = self.next_pos;
        let c0 = self.input_at(position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if self.is_unicode_mode() && position < self.input_length() && Utf16::is_lead_surrogate(c0 as i32) {
            let c1 = self.input_at(position);
            if Utf16::is_trail_surrogate(c1 as i32) {
                res = Utf16::combine_surrogate_pair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        res
    }

    #[inline]
    pub unsafe fn read_next_update_position(&self) -> u32 {
        let mut position = self.next_pos;
        let c0 = self.input_at(position);
        position = position.wrapping_add(1);
        let mut res = c0 as u32;
        if self.is_unicode_mode() && position < self.input_length() && Utf16::is_lead_surrogate(c0 as i32) {
            let c1 = self.input_at(position);
            if Utf16::is_trail_surrogate(c1 as i32) {
                res = Utf16::combine_surrogate_pair(c0 as u32, c1 as u32) as u32;
                position += 1;
            }
        }
        self.m().next_pos = position;
        res
    }
}

impl<const MODE: i32> ReadNext_2 for ParserImpl<u8, MODE> {
    #[inline(always)]
    unsafe fn read_next(&self) -> u32 { ParserImpl::<u8, MODE>::read_next(self) }
}

impl<const MODE: i32> ReadNext for ParserImpl<u8, MODE> {
    #[inline(always)]
    unsafe fn read_next(&self) -> u32 { ParserImpl::<u8, MODE>::read_next_update_position(self) }
}

impl<const MODE: i32> ReadNext_2 for ParserImpl<u16, MODE> {
    #[inline(always)]
    unsafe fn read_next(&self) -> u32 { ParserImpl::<u16, MODE>::read_next(self) }
}

impl<const MODE: i32> ReadNext for ParserImpl<u16, MODE> {
    #[inline(always)]
    unsafe fn read_next(&self) -> u32 { ParserImpl::<u16, MODE>::read_next_update_position(self) }
}

pub trait ReadNext_2: Sized {
    unsafe fn read_next(&self) -> u32;
}

pub trait ReadNext: Sized {
    unsafe fn read_next(&self) -> u32;
}

pub unsafe fn push_code_unit(v: Ptr<ZoneVector<u16>>, code_unit: u32) {
    if code_unit <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        v.push_back(Ptr::to(&mut (code_unit as u16)));
    } else {
        v.push_back(Ptr::to(&mut Utf16::lead_surrogate(code_unit)));
        v.push_back(Ptr::to(&mut Utf16::trail_surrogate(code_unit)));
    }
}

pub unsafe fn is_exact_property_alias(property_name: Ptr<i8>, property: UProperty) -> bool {
    let short_name = Ptr::new(u_get_property_name_78(property, U_SHORT_PROPERTY_NAME));
    if !short_name.is_null() && strcmp(property_name.raw(), short_name.raw()) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name =
            Ptr::new(u_get_property_name_78(property, U_LONG_PROPERTY_NAME.wrapping_add(i as UPropertyNameChoice)));
        if long_name.is_null() {
            break;
        }
        if strcmp(property_name.raw(), long_name.raw()) == 0 {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn is_exact_property_value_alias(
    property_value_name: Ptr<i8>,
    property: UProperty,
    property_value: i32,
) -> bool {
    let short_name = Ptr::new(u_get_property_value_name_78(property, property_value, U_SHORT_PROPERTY_NAME));
    if !short_name.is_null() && strcmp(property_value_name.raw(), short_name.raw()) == 0 {
        return true;
    }
    let mut i: i32 = 0;
    loop {
        let long_name = Ptr::new(u_get_property_value_name_78(
            property,
            property_value,
            U_LONG_PROPERTY_NAME.wrapping_add(i as UPropertyNameChoice),
        ));
        if long_name.is_null() {
            break;
        }
        if strcmp(property_value_name.raw(), long_name.raw()) == 0 {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

pub unsafe fn extract_strings_from_unicode_set(
    set: Ptr<UnicodeSet>,
    strings: Ptr<CharacterClassStrings>,
    flags: Flags<i32, i32, i32>,
    zone: Ptr<Zone>,
) {
    // DCHECK(set.hasStrings());
    rt::dcheck!(is_unicode_sets(flags));
    rt::dcheck!(!strings.is_null());
    rt::local!(
        SmallZoneVector<Ptr<Tree>, 8>,
        string_storage = SmallZoneVector::<Ptr<Tree>, 8>::construct::<{ INLINE_SIZE_8 }>(zone)
    );
    rt::local!(string_builder = TextBuilderBuildAST::construct(zone, string_storage, flags));
    let needs_case_folding = is_ignore_case(flags);
    rt::local!(iter, UnicodeSetIterator);
    construct_from_unicode_set(iter.raw(), set.raw());
    let _iter = rt::guard(iter);
    iter.skip_to_strings();
    while next(iter.raw()) != 0 {
        let s = Ptr::new(get_string(iter.raw()));
        let p = s.get_buffer();
        let length = s.length();
        let string = zone.make(ZoneList::<u32>::new(length, zone));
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
            string_builder.add_unicode_character(c as u32);
            if needs_case_folding {
                c = u_fold_case_78(c, 0);
            }
            (*string).add_2(c as u32, zone);
        }
        MapTree::emplace::<Vector<u32>, Vector<u32>, Tree, Tree>(
            &*strings,
            Ptr::to(&mut string.to_vector()),
            Ptr::to(&mut string_builder.to_regexp()),
        );
        string_storage.clear();
    }
}

/// Appends the ranges of |set| to |result_ranges|. In /vi mode, the set is
/// closed over simple case folding first; this must precede the complement.
pub unsafe fn add_unicode_set_ranges(
    set: Ptr<UnicodeSet>,
    negate: bool,
    flags: Flags<i32, i32, i32>,
    result_ranges: Ptr<ZoneList<CharacterRange>>,
    zone: Ptr<Zone>,
) {
    rt::dcheck!(!result_ranges.is_null());
    let needs_case_folding = is_unicode_sets(flags) && is_ignore_case(flags);
    if needs_case_folding {
        close_over(set.raw(), USET_SIMPLE_CASE_INSENSITIVE as i32);
    }
    remove_all_strings(set.raw());
    if negate {
        complement(set.raw());
    }
    let mut i: i32 = 0;
    while i < get_range_count(set.raw()) {
        (*result_ranges).add(
            Ptr::to(&mut CharacterRange::range(
                get_range_start(set.raw(), i) as u32,
                get_range_end(set.raw(), i) as u32,
            )),
            zone,
        );
        i += 1;
    }
}

pub unsafe fn lookup_property_value_name_build_ast(
    property: UProperty,
    property_value_name: Ptr<i8>,
    negate: bool,
    result_ranges: Ptr<ZoneList<CharacterRange>>,
    result_strings: Ptr<CharacterClassStrings>,
    flags: Flags<i32, i32, i32>,
    zone: Ptr<Zone>,
) -> ClassSetResultBuildAST {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_get_property_value_enum_78(property_for_lookup, property_value_name.raw());
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResultBuildAST::failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !is_exact_property_value_alias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResultBuildAST::failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::local!(set, UnicodeSet);
    construct_4(set.raw());
    let _set = rt::guard(set);
    apply_int_property_value(set.raw(), property, property_value, ec.p().raw());
    if u_failure(ec) != 0 || is_empty(set.raw()) != 0 {
        return ClassSetResultBuildAST::failure();
    }
    let contains_strings = has_strings(set.raw()) != 0;
    if contains_strings {
        extract_strings_from_unicode_set(set, result_strings, flags, zone);
    }
    add_unicode_set_ranges(set, negate, flags, result_ranges, zone);
    ClassSetResultBuildAST::new(Ptr::null(), contains_strings)
}

pub unsafe fn lookup_property_value_name_verify_syntax(
    property: UProperty,
    property_value_name: Ptr<i8>,
    negate: bool,
    result_ranges: Ptr<ZoneList<CharacterRange>>,
    result_strings: Ptr<CharacterClassStrings>,
    flags: Flags<i32, i32, i32>,
    zone: Ptr<Zone>,
) -> ClassSetResultVerifySyntax {
    let mut property_for_lookup = property;
    if property_for_lookup == UCHAR_SCRIPT_EXTENSIONS {
        // For the property Script_Extensions, we have to do the property value
        // name lookup as if the property is Script.
        property_for_lookup = UCHAR_SCRIPT;
    }
    let property_value = u_get_property_value_enum_78(property_for_lookup, property_value_name.raw());
    if property_value == UCHAR_INVALID_CODE {
        return ClassSetResultVerifySyntax::failure();
    }
    // We require the property name to match exactly to one of the property value
    // aliases. However, u_getPropertyValueEnum uses loose matching.
    if !is_exact_property_value_alias(property_value_name, property_for_lookup, property_value) {
        return ClassSetResultVerifySyntax::failure();
    }
    let mut ec = U_ZERO_ERROR;
    rt::local!(set, UnicodeSet);
    construct_4(set.raw());
    let _set = rt::guard(set);
    apply_int_property_value(set.raw(), property, property_value, ec.p().raw());
    if u_failure(ec) != 0 || is_empty(set.raw()) != 0 {
        return ClassSetResultVerifySyntax::failure();
    }
    let contains_strings = has_strings(set.raw()) != 0;
    ClassSetResultVerifySyntax::new(contains_strings)
}

#[inline]
pub unsafe fn name_equals<const N: usize>(name: Ptr<i8>, literal: Ptr<[i8; N]>) -> bool {
    strncmp(name.raw(), literal.raw() as *const i8, N + 1) == 0
}

pub unsafe fn lookup_special_property_value_name_build_ast(
    name: Ptr<i8>,
    result: Ptr<ZoneList<CharacterRange>>,
    negate: bool,
    flags: Flags<i32, i32, i32>,
    zone: Ptr<Zone>,
) -> bool {
    if name_equals::<4>(name, Ptr::new(rt::literal(b"Any\0"))) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        } else {
            (*result).add(Ptr::to(&mut CharacterRange::everything()), zone);
        }
    } else if name_equals::<6>(name, Ptr::new(rt::literal(b"ASCII\0"))) {
        rt::local!(set, UnicodeSet);
        construct_with_start(set.raw(), 0, 0x7F);
        let _set = rt::guard(set);
        add_unicode_set_ranges(set, negate, flags, result, zone);
    } else if name_equals::<9>(name, Ptr::new(rt::literal(b"Assigned\0"))) {
        return lookup_property_value_name_build_ast(
            UCHAR_GENERAL_CATEGORY,
            c"Unassigned".p(),
            !negate,
            result,
            Ptr::null(),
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
    name: Ptr<i8>,
    result: Ptr<ZoneList<CharacterRange>>,
    negate: bool,
    flags: Flags<i32, i32, i32>,
    zone: Ptr<Zone>,
) -> bool {
    if name_equals::<4>(name, Ptr::new(rt::literal(b"Any\0"))) {
        if negate {
            // Leave the list of character ranges empty, since the negation of 'Any'
            // is the empty set.
        }
    } else if !name_equals::<6>(name, Ptr::new(rt::literal(b"ASCII\0"))) {
        if name_equals::<9>(name, Ptr::new(rt::literal(b"Assigned\0"))) {
            return lookup_property_value_name_verify_syntax(
                UCHAR_GENERAL_CATEGORY,
                c"Unassigned".p(),
                !negate,
                result,
                Ptr::null(),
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

impl Parser {
    pub unsafe fn parse_regexp_from_heap_string(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        input: DirectHandle<String>,
        flags: Flags<i32, i32, i32>,
        result: Ptr<CompileData>,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        let stack_limit = isolate.stack_guard().real_climit();
        rt::local!(FlatContent, mut content = input.get_flat_content(no_gc.p()));
        if content.is_one_byte() {
            let v = content.to_one_byte_vector();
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
            t.parse(result)
        } else {
            let v = content.to_uc16_vector();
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
            t.parse(result)
        }
    }

    pub unsafe fn verify_regexp_syntax<CharT: Copy>(
        zone: Ptr<Zone>,
        stack_limit: usize,
        input: Ptr<CharT>,
        input_length: i32,
        flags: Flags<i32, i32, i32>,
        result: Ptr<CompileData>,
        no_gc: Ptr<DisallowGarbageCollection>,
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
        t.parse_2(result)
    }
}

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/special-case.h

use crate::imports::{
    addAll, add_i32, closeOver, contains, containsAll, containsNone, freeze, icu_78_ctor_UnicodeSet_ref_8a0f8,
    icu_78_ctor_cbc22, removeAll, remove_i32, retainAll, u_foldCase_78,
};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use std::sync::OnceLock;

// Case equivalence for ignoreCase matching.

// For non-unicode ignoreCase matches (aka "i", not "iu"), ECMA 262
// defines slightly different case-folding rules than Unicode. An
// input character should match a pattern character if the result of
// the Canonicalize algorithm is the same for both characters.
//
// Roughly speaking, for "i" regexps, Canonicalize(c) is the same as
// c.toUpperCase(), unless a) c.toUpperCase() is a multi-character
// string, or b) c is non-ASCII, and c.toUpperCase() is ASCII. See
// https://tc39.es/ecma262/#sec-runtime-semantics-canonicalize-ch for
// the precise definition.
//
// While compiling such regular expressions, we need to compute the
// set of characters that should match a given input character. (See
// GetCaseIndependentLetters and CharacterRange::AddCaseEquivalents.)
// For almost all characters, this can be efficiently computed using
// UnicodeSet::closeOver(USET_SIMPLE_CASE_INSENSITIVE). IgnoreSet represents
// the remaining exceptions: characters that must match only themselves.
//
// If c is in IgnoreSet, it should match only itself. For example,
// U+00DF LATIN SMALL LETTER SHARP S uppercases to "SS", so it
// canonicalizes to itself and must not match U+1E9E LATIN CAPITAL
// LETTER SHARP S, even though Unicode case closure connects them.
//
// Otherwise, closeOver produces the correct characters after removing
// IgnoreSet. For example, closing over 'k' adds U+212A KELVIN SIGN,
// which is in IgnoreSet and must not match 'k' in non-unicode mode.
//
// The contents of IgnoreSet are calculated at build time by
// src/regexp/gen-regexp-special-case.cc, which generates
// gen/src/regexp/special-case.cc. This is done by iterating over the
// result of closeOver for each BMP character, and finding sets for
// which at least one character has a different canonical value than
// another character. Characters that match no other characters in
// their equivalence class are added to IgnoreSet. The generator verifies
// that each Unicode class has at most one non-trivial JS class.
// Supplementary code points are ignored throughout: non-unicode matching
// compares UTF-16 code units, so they can never match a BMP character.
//
// The generator additionally emits SupplementaryEquivalentsSet, the BMP
// characters whose Unicode case closure contains supplementary code points.
// This set is used for unicode-mode matching, see HasSupplementaryEquivalents.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseFolding {
    pub _empty: u8,
}

pub type CaseFolding_Mode = i32;
pub mod case_folding_mode {
    pub const kNonUnicode: i32 = 0;
    pub const kUnicode: i32 = 1;
}

impl CaseFolding {
    /// Equal keys denote matching characters, but can diverge from the
    /// specification's Canonicalize operation. Non-unicode inputs are UTF-16 code
    /// units; Unicode inputs are code points.
    #[inline]
    pub unsafe fn EquivalenceKey(c: i32, mode: CaseFolding_Mode) -> i32 {
        if mode == case_folding_mode::kNonUnicode && contains(Self::IgnoreSet(), c) != 0 {
            return c;
        }
        u_foldCase_78(c, 0)
    }

    /// Close a set of characters under case equivalence, preserving its
    /// original members. Non-unicode inputs must be UTF-16 code units.
    #[inline]
    pub unsafe fn CloseOver(set: *mut UnicodeSet, mode: CaseFolding_Mode) {
        if mode == case_folding_mode::kUnicode {
            closeOver(set, USET_SIMPLE_CASE_INSENSITIVE as i32);
            return;
        }
        if containsNone(Self::IgnoreSet(), set) != 0 {
            Self::CloseOverNonUnicode(set);
            return;
        }
        if containsAll(Self::IgnoreSet(), set) != 0 {
            return;
        }
        // Ignored characters neither contribute nor acquire equivalents, but
        // must remain in the result if they were explicitly present.
        rt::local!(ignored, UnicodeSet);
        icu_78_ctor_UnicodeSet_ref_8a0f8(ignored, set);
        let _ignored = rt::guard(ignored);
        retainAll(ignored, Self::IgnoreSet());
        removeAll(set, Self::IgnoreSet());
        Self::CloseOverNonUnicode(set);
        addAll(set, ignored);
    }

    /// Whether c has supplementary Unicode case equivalents.
    #[inline]
    pub unsafe fn HasSupplementaryEquivalents(c: u16) -> bool {
        contains(Self::SupplementaryEquivalentsSet(), c as i32) != 0
    }

    /// Requires a set containing no IgnoreSet characters.
    #[inline]
    pub unsafe fn CloseOverNonUnicode(set: *mut UnicodeSet) {
        closeOver(set, USET_SIMPLE_CASE_INSENSITIVE as i32);
        removeAll(set, Self::IgnoreSet());
        remove_i32(set, 0x10000, 0x10ffff);
    }

    pub unsafe fn IgnoreSet() -> *const UnicodeSet {
        static SET: OnceLock<usize> = OnceLock::new();
        set_of(&SET, &crate::regexp_special_case::IGNORE_SET)
    }

    pub unsafe fn SupplementaryEquivalentsSet() -> *const UnicodeSet {
        static SET: OnceLock<usize> = OnceLock::new();
        set_of(&SET, &crate::regexp_special_case::SUPPLEMENTARY_EQUIVALENTS_SET)
    }
}

/// Where the set is, which the first call builds.
unsafe fn set_of(set: &'static OnceLock<usize>, ranges: &[(i32, i32)]) -> *const UnicodeSet {
    let address = set.get_or_init(|| unsafe {
        let it = rt::alloc::malloc(size_of::<UnicodeSet>()) as *mut UnicodeSet;
        icu_78_ctor_cbc22(it);
        for &(first, last) in ranges {
            add_i32(it, first, last);
        }
        freeze(it);
        it as usize
    });
    *address as *const UnicodeSet
}

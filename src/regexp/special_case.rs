// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/special-case.h

use crate::imports::{
    add_all, add_with_end, close_over, construct_4, construct_copy_unicode_set, contains, contains_all, contains_none,
    freeze, remove_all, remove_i32, retain_all, u_fold_case_78,
};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use std::sync::OnceLock;
use rt::{Place as _, Ptr, Text as _};

// Case equivalence for ignoreCase matching.

// For non-unicode ignoreCase matches (aka "i", not "iu"), ECMA 262
// defines slightly different case-folding rules than Unicode. An
// input character should match a pattern character if the result of
// the Canonicalize algorithm is the same for both characters.
//
// Roughly speaking, for "i" regexps, canonicalize(c) is the same as
// c.toUpperCase(), unless a) c.toUpperCase() is a multi-character
// string, or b) c is non-ASCII, and c.toUpperCase() is ASCII. See
// https://tc39.es/ecma262/#sec-runtime-semantics-canonicalize-ch for
// the precise definition.
//
// While compiling such regular expressions, we need to compute the
// set of characters that should match a given input character. (See
// get_case_independent_letters and CharacterRange::add_case_equivalents.)
// For almost all characters, this can be efficiently computed using
// UnicodeSet::closeOver(USET_SIMPLE_CASE_INSENSITIVE). ignore_set represents
// the remaining exceptions: characters that must match only themselves.
//
// If c is in ignore_set, it should match only itself. For example,
// U+00DF LATIN SMALL LETTER SHARP S uppercases to "SS", so it
// canonicalizes to itself and must not match U+1E9E LATIN CAPITAL
// LETTER SHARP S, even though Unicode case closure connects them.
//
// Otherwise, closeOver produces the correct characters after removing
// ignore_set. For example, closing over 'k' adds U+212A KELVIN SIGN,
// which is in ignore_set and must not match 'k' in non-unicode mode.
//
// The contents of ignore_set are calculated at build time by
// src/regexp/gen-regexp-special-case.cc, which generates
// gen/src/regexp/special-case.cc. This is done by iterating over the
// result of closeOver for each BMP character, and finding sets for
// which at least one character has a different canonical value than
// another character. Characters that match no other characters in
// their equivalence class are added to ignore_set. The generator verifies
// that each Unicode class has at most one non-trivial JS class.
// Supplementary code points are ignored throughout: non-unicode matching
// compares UTF-16 code units, so they can never match a BMP character.
//
// The generator additionally emits supplementary_equivalents_set, the BMP
// characters whose Unicode case closure contains supplementary code points.
// This set is used for unicode-mode matching, see has_supplementary_equivalents.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseFolding {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CaseFoldingMode {
    NonUnicode,
    Unicode,
}

impl CaseFolding {
    /// Equal keys denote matching characters, but can diverge from the
    /// specification's Canonicalize operation. Non-unicode inputs are UTF-16 code
    /// units; Unicode inputs are code points.
    #[inline]
    pub unsafe fn equivalence_key(c: i32, mode: CaseFoldingMode) -> i32 {
        rt::dcheck!(c >= 0);
        rt::dcheck!(c <= if matches!(mode, CaseFoldingMode::NonUnicode) { 0xffff } else { 0x10ffff });
        if matches!(mode, CaseFoldingMode::NonUnicode) && contains(Self::ignore_set(), c) != 0 {
            return c;
        }
        u_fold_case_78(c, 0)
    }

    /// Close a set of characters under case equivalence, preserving its
    /// original members. Non-unicode inputs must be UTF-16 code units.
    #[inline]
    pub unsafe fn close_over(set: Ptr<UnicodeSet>, mode: CaseFoldingMode) {
        if matches!(mode, CaseFoldingMode::Unicode) {
            close_over(set.raw(), USET_SIMPLE_CASE_INSENSITIVE as i32);
            return;
        }
        rt::dcheck!(set.contains_some(0x10000, 0x10ffff) == 0);
        if contains_none(Self::ignore_set(), set.raw()) != 0 {
            Self::close_over_non_unicode(set);
            return;
        }
        if contains_all(Self::ignore_set(), set.raw()) != 0 {
            return;
        }
        // Ignored characters neither contribute nor acquire equivalents, but
        // must remain in the result if they were explicitly present.
        rt::local!(ignored, UnicodeSet);
        construct_copy_unicode_set(ignored.raw(), set.raw());
        let _ignored = rt::guard(ignored);
        retain_all(ignored.raw(), Self::ignore_set());
        remove_all(set.raw(), Self::ignore_set());
        Self::close_over_non_unicode(set);
        add_all(set.raw(), ignored.raw());
    }

    /// Whether c has supplementary Unicode case equivalents.
    #[inline]
    pub unsafe fn has_supplementary_equivalents(c: u16) -> bool {
        contains(Self::supplementary_equivalents_set(), c as i32) != 0
    }

    /// Requires a set containing no ignore_set characters.
    #[inline]
    pub unsafe fn close_over_non_unicode(set: Ptr<UnicodeSet>) {
        close_over(set.raw(), USET_SIMPLE_CASE_INSENSITIVE as i32);
        remove_all(set.raw(), Self::ignore_set());
        remove_i32(set.raw(), 0x10000, 0x10ffff);
    }
}

/// Where the set is, which the first call builds.
unsafe fn set_of(set: &'static OnceLock<usize>, ranges: &[(i32, i32)]) -> *const UnicodeSet {
    let address = set.get_or_init(|| unsafe {
        let it = rt::alloc::malloc(size_of::<UnicodeSet>()) as *mut UnicodeSet;
        construct_4(it);
        for &(first, last) in ranges {
            add_with_end(it, first, last);
        }
        freeze(it);
        it as usize
    });
    *address as *const UnicodeSet
}

impl CaseFolding {
    pub unsafe fn ignore_set() -> *const UnicodeSet {
        static SET: OnceLock<usize> = OnceLock::new();
        set_of(&SET, &crate::regexp_special_case::IGNORE_SET)
    }

    pub unsafe fn supplementary_equivalents_set() -> *const UnicodeSet {
        static SET: OnceLock<usize> = OnceLock::new();
        set_of(&SET, &crate::regexp_special_case::SUPPLEMENTARY_EQUIVALENTS_SET)
    }
}

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/special-case.h, src/regexp/special-case.rs

use crate::imports::{
    addAll, add_i32, closeOver, contains, containsAll, containsNone, freeze, icu_78_ctor_UnicodeSet_ref_8a0f8,
    icu_78_ctor_cbc22, removeAll, remove_i32, retainAll, u_foldCase_78,
};
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::uset::USET_SIMPLE_CASE_INSENSITIVE;
use std::sync::OnceLock;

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
    // Equal keys denote matching characters, but can diverge from the
    // specification's Canonicalize operation. Non-unicode inputs are UTF-16 code
    // units; Unicode inputs are code points.
    #[inline]
    pub unsafe fn EquivalenceKey(c: i32, mode: CaseFolding_Mode) -> i32 {
        if mode == case_folding_mode::kNonUnicode && contains(Self::IgnoreSet(), c) != 0 {
            return c;
        }
        u_foldCase_78(c, 0)
    }

    // Close a set of characters under case equivalence, preserving its
    // original members. Non-unicode inputs must be UTF-16 code units.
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

    // Whether c has supplementary Unicode case equivalents.
    #[inline]
    pub unsafe fn HasSupplementaryEquivalents(c: u16) -> bool {
        contains(Self::SupplementaryEquivalentsSet(), c as i32) != 0
    }

    // Requires a set containing no IgnoreSet characters.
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

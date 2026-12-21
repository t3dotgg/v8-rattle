// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2009-2013, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  normalizer2.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2009nov22
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/normalizer2.h

use crate::lib::third_party::icu::source::common::unicode::bytestream::ByteSink;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::unorm2::UNormalizationCheckResult;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::opaque::Edits;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Unicode normalization functionality for standard Unicode normalization or
/// for using custom mapping tables.
/// All instances of this class are unmodifiable/immutable.
/// Instances returned by getInstance() are singletons that must not be deleted by the caller.
/// The Normalizer2 class is not intended for public subclassing.
///
/// The primary functions are to produce a normalized string and to detect whether
/// a string is already normalized.
/// The most commonly used normalization forms are those defined in
/// http://www.unicode.org/unicode/reports/tr15/
/// However, this API supports additional normalization forms for specialized purposes.
/// For example, NFKC_Casefold is provided via getInstance("nfkc_cf", COMPOSE)
/// and can be used in implementations of UTS #46.
///
/// Not only are the standard compose and decompose modes supplied,
/// but additional modes are provided as documented in the Mode enum.
///
/// Some of the functions in this class identify normalization boundaries.
/// At a normalization boundary, the portions of the string
/// before it and starting from it do not interact and can be handled independently.
///
/// The spanQuickCheckYes() stops at a normalization boundary.
/// When the goal is a normalized string, then the text before the boundary
/// can be copied, and the remainder can be processed with normalizeSecondAndAppend().
///
/// The hasBoundaryBefore(), hasBoundaryAfter() and isInert() functions test whether
/// a character is guaranteed to be at a normalization boundary,
/// regardless of context.
/// This is used for moving from one normalization boundary to the next
/// or preceding boundary, and for performing iterative normalization.
///
/// Iterative normalization is useful when only a small portion of a
/// longer string needs to be processed.
/// For example, in ICU, iterative normalization is used by the NormalizationTransliterator
/// (to avoid replacing already-normalized text) and ucol_nextSortKeyPart()
/// (to process only the substring for which sort key bytes are computed).
///
/// The set of normalization boundaries returned by these functions may not be
/// complete: There may be more boundaries that could be returned.
/// Different functions may return different boundaries.
/// @stable ICU 4.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Normalizer2 {
    pub base: UObject,
}

rt::derives!(Normalizer2, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Normalizer2Vtable {
    pub destroy: unsafe extern "C" fn(*mut Normalizer2),
    pub delete: unsafe extern "C" fn(*mut Normalizer2),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const Normalizer2) -> *mut rt::c_void,
    pub normalize: unsafe extern "C" fn(
        *const Normalizer2,
        *const UnicodeString,
        *mut UnicodeString,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub normalize_utf8:
        unsafe extern "C" fn(*const Normalizer2, u32, rt::Words<u64, u64>, *mut ByteSink, *mut Edits, *mut UErrorCode),
    pub normalize_second_and_append: unsafe extern "C" fn(
        *const Normalizer2,
        *mut UnicodeString,
        *const UnicodeString,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub append: unsafe extern "C" fn(
        *const Normalizer2,
        *mut UnicodeString,
        *const UnicodeString,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub get_decomposition: unsafe extern "C" fn(*const Normalizer2, i32, *mut UnicodeString) -> i8,
    pub get_raw_decomposition: unsafe extern "C" fn(*const Normalizer2, i32, *mut UnicodeString) -> i8,
    pub compose_pair: unsafe extern "C" fn(*const Normalizer2, i32, i32) -> i32,
    pub get_combining_class: unsafe extern "C" fn(*const Normalizer2, i32) -> u8,
    pub is_normalized: unsafe extern "C" fn(*const Normalizer2, *const UnicodeString, *mut UErrorCode) -> i8,
    pub is_normalized_utf8: unsafe extern "C" fn(*const Normalizer2, rt::Words<u64, u64>, *mut UErrorCode) -> i8,
    pub quick_check:
        unsafe extern "C" fn(*const Normalizer2, *const UnicodeString, *mut UErrorCode) -> UNormalizationCheckResult,
    pub span_quick_check_yes: unsafe extern "C" fn(*const Normalizer2, *const UnicodeString, *mut UErrorCode) -> i32,
    pub has_boundary_before: unsafe extern "C" fn(*const Normalizer2, i32) -> i8,
    pub has_boundary_after: unsafe extern "C" fn(*const Normalizer2, i32) -> i8,
    pub is_inert: unsafe extern "C" fn(*const Normalizer2, i32) -> i8,
}

// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//   Copyright (C) 1996-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *****************************************************************************
//
// From third_party/icu/source/i18n/unicode/coll.h

use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::uiter::UCharIterator;
use crate::lib::third_party::icu::source::common::unicode::uloc::ULocDataLocaleType;
use crate::lib::third_party::icu::source::common::unicode::uniset::UnicodeSet;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::ucol::{
    UCOL_EQUAL, UCOL_GREATER, UCOL_IDENTICAL, UCOL_LESS, UCOL_PRIMARY, UCOL_QUATERNARY, UCOL_SECONDARY, UCOL_TERTIARY,
    UColAttribute, UColAttributeValue, UColReorderCode, UCollationResult,
};
use crate::opaque::CollationKey;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collator {
    pub base: UObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Collator_vtable {
    pub destroy: unsafe extern "C" fn(*mut Collator),
    pub delete: unsafe extern "C" fn(*mut Collator),
    pub getDynamicClassID: unsafe extern "C" fn(*const Collator) -> *mut rt::c_void,
    pub op_eq: unsafe extern "C" fn(*const Collator, *const Collator) -> bool,
    pub op_ne: unsafe extern "C" fn(*const Collator, *const Collator) -> bool,
    pub clone: unsafe extern "C" fn(*const Collator) -> *mut Collator,
    pub compare:
        unsafe extern "C" fn(*const Collator, *const UnicodeString, *const UnicodeString) -> Collator_EComparisonResult,
    pub compare_2: unsafe extern "C" fn(
        *const Collator,
        *const UnicodeString,
        *const UnicodeString,
        *mut UErrorCode,
    ) -> UCollationResult,
    pub compare_3: unsafe extern "C" fn(
        *const Collator,
        *const UnicodeString,
        *const UnicodeString,
        i32,
    ) -> Collator_EComparisonResult,
    pub compare_4: unsafe extern "C" fn(
        *const Collator,
        *const UnicodeString,
        *const UnicodeString,
        i32,
        *mut UErrorCode,
    ) -> UCollationResult,
    pub compare_5:
        unsafe extern "C" fn(*const Collator, *const u16, i32, *const u16, i32) -> Collator_EComparisonResult,
    pub compare_6:
        unsafe extern "C" fn(*const Collator, *const u16, i32, *const u16, i32, *mut UErrorCode) -> UCollationResult,
    pub compare_7: unsafe extern "C" fn(
        *const Collator,
        *mut UCharIterator,
        *mut UCharIterator,
        *mut UErrorCode,
    ) -> UCollationResult,
    pub compareUTF8: unsafe extern "C" fn(
        *const Collator,
        *const StringPiece,
        *const StringPiece,
        *mut UErrorCode,
    ) -> UCollationResult,
    pub getCollationKey: unsafe extern "C" fn(
        *const Collator,
        *const UnicodeString,
        *mut CollationKey,
        *mut UErrorCode,
    ) -> *mut CollationKey,
    pub getCollationKey_2:
        unsafe extern "C" fn(*const Collator, *const u16, i32, *mut CollationKey, *mut UErrorCode) -> *mut CollationKey,
    pub hashCode: unsafe extern "C" fn(*const Collator) -> i32,
    pub getLocale: unsafe extern "C" fn(*mut Locale, *const Collator, ULocDataLocaleType, *mut UErrorCode),
    pub getStrength: unsafe extern "C" fn(*const Collator) -> Collator_ECollationStrength,
    pub setStrength: unsafe extern "C" fn(*mut Collator, Collator_ECollationStrength),
    pub getReorderCodes: unsafe extern "C" fn(*const Collator, *mut i32, i32, *mut UErrorCode) -> i32,
    pub setReorderCodes: unsafe extern "C" fn(*mut Collator, *const i32, i32, *mut UErrorCode),
    pub getVersion: unsafe extern "C" fn(*const Collator, *mut u8),
    pub setAttribute: unsafe extern "C" fn(*mut Collator, UColAttribute, UColAttributeValue, *mut UErrorCode),
    pub getAttribute: unsafe extern "C" fn(*const Collator, UColAttribute, *mut UErrorCode) -> UColAttributeValue,
    pub setMaxVariable: unsafe extern "C" fn(*mut Collator, UColReorderCode, *mut UErrorCode) -> *mut Collator,
    pub getMaxVariable: unsafe extern "C" fn(*const Collator) -> UColReorderCode,
    pub setVariableTop: unsafe extern "C" fn(*mut Collator, *const u16, i32, *mut UErrorCode) -> u32,
    pub setVariableTop_2: unsafe extern "C" fn(*mut Collator, *const UnicodeString, *mut UErrorCode) -> u32,
    pub setVariableTop_3: unsafe extern "C" fn(*mut Collator, u32, *mut UErrorCode),
    pub getVariableTop: unsafe extern "C" fn(*const Collator, *mut UErrorCode) -> u32,
    pub getTailoredSet: unsafe extern "C" fn(*const Collator, *mut UErrorCode) -> *mut UnicodeSet,
    pub safeClone: unsafe extern "C" fn(*const Collator) -> *mut Collator,
    pub getSortKey: unsafe extern "C" fn(*const Collator, *const UnicodeString, *mut u8, i32) -> i32,
    pub getSortKey_2: unsafe extern "C" fn(*const Collator, *const u16, i32, *mut u8, i32) -> i32,
    pub setLocales: unsafe extern "C" fn(*mut Collator, *const Locale, *const Locale, *const Locale),
    pub internalGetShortDefinitionString:
        unsafe extern "C" fn(*const Collator, *const i8, *mut i8, i32, *mut UErrorCode) -> i32,
    pub internalCompareUTF8:
        unsafe extern "C" fn(*const Collator, *const i8, i32, *const i8, i32, *mut UErrorCode) -> UCollationResult,
    pub internalNextSortKeyPart:
        unsafe extern "C" fn(*const Collator, *mut UCharIterator, *mut u32, *mut u8, i32, *mut UErrorCode) -> i32,
}

// *
// Base letter represents a primary difference. Set comparison level to
// PRIMARY to ignore secondary and tertiary differences.<br>
// Use this to set the strength of a Collator object.<br>
// Example of primary difference, "abc" &lt; "abd"
//
// Diacritical differences on the same base letter represent a secondary
// difference. Set comparison level to SECONDARY to ignore tertiary
// differences. Use this to set the strength of a Collator object.<br>
// Example of secondary difference, "&auml;" >> "a".
//
// Uppercase and lowercase versions of the same character represents a
// tertiary difference.  Set comparison level to TERTIARY to include all
// comparison differences. Use this to set the strength of a Collator
// object.<br>
// Example of tertiary difference, "abc" &lt;&lt;&lt; "ABC".
//
// Two characters are considered "identical" when they have the same unicode
// spellings.<br>
// For example, "&auml;" == "&auml;".
//
// UCollationStrength is also used to determine the strength of sort keys
// generated from Collator objects.
// @stable ICU 2.0
pub type Collator_ECollationStrength = u32;
impl Collator {
    pub const PRIMARY: Collator_ECollationStrength = UCOL_PRIMARY as u32;
    pub const SECONDARY: Collator_ECollationStrength = UCOL_SECONDARY as u32;
    pub const TERTIARY: Collator_ECollationStrength = UCOL_TERTIARY as u32;
    pub const QUATERNARY: Collator_ECollationStrength = UCOL_QUATERNARY as u32;
    pub const IDENTICAL: Collator_ECollationStrength = UCOL_IDENTICAL as u32;
}

// *
// LESS is returned if source string is compared to be less than target
// string in the compare() method.
// EQUAL is returned if source string is compared to be equal to target
// string in the compare() method.
// GREATER is returned if source string is compared to be greater than
// target string in the compare() method.
// @see Collator#compare
// @deprecated ICU 2.6. Use C enum UCollationResult defined in ucol.h
pub type Collator_EComparisonResult = i32;
impl Collator {
    pub const LESS: Collator_EComparisonResult = UCOL_LESS;
    pub const EQUAL: Collator_EComparisonResult = UCOL_EQUAL;
    pub const GREATER: Collator_EComparisonResult = UCOL_GREATER;
}

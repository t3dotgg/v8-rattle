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

// *
// The <code>Collator</code> class performs locale-sensitive string
// comparison.<br>
// You use this class to build searching and sorting routines for natural
// language text.
// <p>
// <code>Collator</code> is an abstract base class. Subclasses implement
// specific collation strategies. One subclass,
// <code>RuleBasedCollator</code>, is currently provided and is applicable
// to a wide set of languages. Other subclasses may be created to handle more
// specialized needs.
// <p>
// Like other locale-sensitive classes, you can use the static factory method,
// <code>createInstance</code>, to obtain the appropriate
// <code>Collator</code> object for a given locale. You will only need to
// look at the subclasses of <code>Collator</code> if you need to
// understand the details of a particular collation strategy or if you need to
// modify that strategy.
// <p>
// The following example shows how to compare two strings using the
// <code>Collator</code> for the default locale.
// \htmlonly<blockquote>\endhtmlonly
// <pre>
// \code
// // Compare two strings in the default locale
// UErrorCode success = U_ZERO_ERROR;
// Collator* myCollator = Collator::createInstance(success);
// if (myCollator->compare("abc", "ABC") < 0)
//  cout << "abc is less than ABC" << endl;
// else
//  cout << "abc is greater than or equal to ABC" << endl;
// \endcode
// </pre>
// \htmlonly</blockquote>\endhtmlonly
// <p>
// You can set a <code>Collator</code>'s <em>strength</em> attribute to
// determine the level of difference considered significant in comparisons.
// Five strengths are provided: <code>PRIMARY</code>, <code>SECONDARY</code>,
// <code>TERTIARY</code>, <code>QUATERNARY</code> and <code>IDENTICAL</code>.
// The exact assignment of strengths to language features is locale dependent.
// For example, in Czech, "e" and "f" are considered primary differences,
// while "e" and "\u00EA" are secondary differences, "e" and "E" are tertiary
// differences and "e" and "e" are identical. The following shows how both case
// and accents could be ignored for US English.
// \htmlonly<blockquote>\endhtmlonly
// <pre>
// \code
// //Get the Collator for US English and set its strength to PRIMARY
// UErrorCode success = U_ZERO_ERROR;
// Collator* usCollator = Collator::createInstance(Locale::getUS(), success);
// usCollator->setStrength(Collator::PRIMARY);
// if (usCollator->compare("abc", "ABC") == 0)
//    cout << "'abc' and 'ABC' strings are equivalent with strength PRIMARY" << endl;
// \endcode
// </pre>
// \htmlonly</blockquote>\endhtmlonly
//
// The <code>getSortKey</code> methods
// convert a string to a series of bytes that can be compared bitwise against
// other sort keys using <code>strcmp()</code>. Sort keys are written as
// zero-terminated byte strings.
//
// Another set of APIs returns a <code>CollationKey</code> object that wraps
// the sort key bytes instead of returning the bytes themselves.
// </p>
// <p>
// <strong>Note:</strong> <code>Collator</code>s with different Locale,
// and CollationStrength settings will return different sort
// orders for the same set of strings. Locales have specific collation rules,
// and the way in which secondary and tertiary differences are taken into
// account, for example, will result in a different sorting order for same
// strings.
// </p>
// @see         RuleBasedCollator
// @see         CollationKey
// @see         CollationElementIterator
// @see         Locale
// @see         Normalizer2
// @version     2.0 11/15/01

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

// Collator public enums -----------------------------------------------

/// *
/// Base letter represents a primary difference. Set comparison level to
/// PRIMARY to ignore secondary and tertiary differences.<br>
/// Use this to set the strength of a Collator object.<br>
/// Example of primary difference, "abc" &lt; "abd"
///
/// Diacritical differences on the same base letter represent a secondary
/// difference. Set comparison level to SECONDARY to ignore tertiary
/// differences. Use this to set the strength of a Collator object.<br>
/// Example of secondary difference, "&auml;" >> "a".
///
/// Uppercase and lowercase versions of the same character represents a
/// tertiary difference.  Set comparison level to TERTIARY to include all
/// comparison differences. Use this to set the strength of a Collator
/// object.<br>
/// Example of tertiary difference, "abc" &lt;&lt;&lt; "ABC".
///
/// Two characters are considered "identical" when they have the same unicode
/// spellings.<br>
/// For example, "&auml;" == "&auml;".
///
/// UCollationStrength is also used to determine the strength of sort keys
/// generated from Collator objects.
/// @stable ICU 2.0
pub type Collator_ECollationStrength = u32;
impl Collator {
    /// 0
    pub const PRIMARY: Collator_ECollationStrength = UCOL_PRIMARY as u32;
    /// 1
    pub const SECONDARY: Collator_ECollationStrength = UCOL_SECONDARY as u32;
    /// 2
    pub const TERTIARY: Collator_ECollationStrength = UCOL_TERTIARY as u32;
    /// 3
    pub const QUATERNARY: Collator_ECollationStrength = UCOL_QUATERNARY as u32;
    /// 15
    pub const IDENTICAL: Collator_ECollationStrength = UCOL_IDENTICAL as u32;
}

// Cannot use #ifndef U_HIDE_DEPRECATED_API for the following, it is
// used by virtual methods that cannot have that conditional.

/// *
/// LESS is returned if source string is compared to be less than target
/// string in the compare() method.
/// EQUAL is returned if source string is compared to be equal to target
/// string in the compare() method.
/// GREATER is returned if source string is compared to be greater than
/// target string in the compare() method.
/// @see Collator#compare
/// @deprecated ICU 2.6. Use C enum UCollationResult defined in ucol.h
pub type Collator_EComparisonResult = i32;
impl Collator {
    /// -1
    pub const LESS: Collator_EComparisonResult = UCOL_LESS;
    /// 0
    pub const EQUAL: Collator_EComparisonResult = UCOL_EQUAL;
    /// 1
    pub const GREATER: Collator_EComparisonResult = UCOL_GREATER;
}

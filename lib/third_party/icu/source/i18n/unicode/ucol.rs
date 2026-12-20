// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (c) 1996-2015, International Business Machines Corporation and others.
// All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/ucol.h

use crate::lib::third_party::icu::source::common::unicode::uscript::USCRIPT_UNKNOWN;

pub type UCollationResult = i32;
/// * string a == string b
pub const UCOL_EQUAL: UCollationResult = 0;
/// * string a > string b
pub const UCOL_GREATER: UCollationResult = 1;
/// * string a < string b
pub const UCOL_LESS: UCollationResult = -1;

pub type UColAttributeValue = i32;
/// * accepted by most attributes
pub const UCOL_DEFAULT: UColAttributeValue = -1;
/// * Primary collation strength
pub const UCOL_PRIMARY: UColAttributeValue = 0;
/// * Secondary collation strength
pub const UCOL_SECONDARY: UColAttributeValue = 1;
/// * Tertiary collation strength
pub const UCOL_TERTIARY: UColAttributeValue = 2;
/// * Default collation strength
pub const UCOL_DEFAULT_STRENGTH: UColAttributeValue = UCOL_TERTIARY;
pub const UCOL_CE_STRENGTH_LIMIT: UColAttributeValue = UCOL_DEFAULT_STRENGTH + 1;
/// * Quaternary collation strength
pub const UCOL_QUATERNARY: UColAttributeValue = 3;
/// * Identical collation strength
pub const UCOL_IDENTICAL: UColAttributeValue = 15;
pub const UCOL_STRENGTH_LIMIT: UColAttributeValue = 16;
/// * Turn the feature off - works for UCOL_FRENCH_COLLATION,
/// UCOL_CASE_LEVEL, UCOL_HIRAGANA_QUATERNARY_MODE
/// & UCOL_DECOMPOSITION_MODE
pub const UCOL_OFF: UColAttributeValue = 16;
/// * Turn the feature on - works for UCOL_FRENCH_COLLATION,
/// UCOL_CASE_LEVEL, UCOL_HIRAGANA_QUATERNARY_MODE
/// & UCOL_DECOMPOSITION_MODE
pub const UCOL_ON: UColAttributeValue = 17;
/// * Valid for UCOL_ALTERNATE_HANDLING. Alternate handling will be shifted
pub const UCOL_SHIFTED: UColAttributeValue = 20;
/// * Valid for UCOL_ALTERNATE_HANDLING. Alternate handling will be non ignorable
pub const UCOL_NON_IGNORABLE: UColAttributeValue = 21;
/// * Valid for UCOL_CASE_FIRST -
/// lower case sorts before upper case
pub const UCOL_LOWER_FIRST: UColAttributeValue = 24;
/// * upper case sorts before lower case
pub const UCOL_UPPER_FIRST: UColAttributeValue = 25;
/// *
/// One more than the highest normal UColAttributeValue value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCOL_ATTRIBUTE_VALUE_COUNT: UColAttributeValue = 26;

pub type UColReorderCode = i32;
/// *
/// A special reordering code that is used to specify the default
/// reordering codes for a locale.
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_DEFAULT: UColReorderCode = -1;
/// *
/// A special reordering code that is used to specify no reordering codes.
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_NONE: UColReorderCode = USCRIPT_UNKNOWN;
/// *
/// A special reordering code that is used to specify all other codes used for
/// reordering except for the codes lised as UColReorderCode values and those
/// listed explicitly in a reordering.
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_OTHERS: UColReorderCode = USCRIPT_UNKNOWN;
/// *
/// Characters with the space property.
/// This is equivalent to the rule value "space".
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_SPACE: UColReorderCode = 0x1000;
/// *
/// The first entry in the enumeration of reordering groups. This is intended for use in
/// range checking and enumeration of the reorder codes.
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_FIRST: UColReorderCode = UCOL_REORDER_CODE_SPACE;
/// *
/// Characters with the punctuation property.
/// This is equivalent to the rule value "punct".
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_PUNCTUATION: UColReorderCode = 0x1001;
/// *
/// Characters with the symbol property.
/// This is equivalent to the rule value "symbol".
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_SYMBOL: UColReorderCode = 0x1002;
/// *
/// Characters with the currency property.
/// This is equivalent to the rule value "currency".
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_CURRENCY: UColReorderCode = 0x1003;
/// *
/// Characters with the digit property.
/// This is equivalent to the rule value "digit".
/// @stable ICU 4.8
pub const UCOL_REORDER_CODE_DIGIT: UColReorderCode = 0x1004;
/// *
/// One more than the highest normal UColReorderCode value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCOL_REORDER_CODE_LIMIT: UColReorderCode = 0x1005;

pub type UColAttribute = u32;
/// * Attribute for direction of secondary weights - used in Canadian French.
/// Acceptable values are UCOL_ON, which results in secondary weights
/// being considered backwards and UCOL_OFF which treats secondary
/// weights in the order they appear.
/// @stable ICU 2.0
pub const UCOL_FRENCH_COLLATION: UColAttribute = 0;
/// * Attribute for handling variable elements.
/// Acceptable values are UCOL_NON_IGNORABLE
/// which treats all the codepoints with non-ignorable
/// primary weights in the same way,
/// and UCOL_SHIFTED which causes codepoints with primary
/// weights that are equal or below the variable top value
/// to be ignored on primary level and moved to the quaternary
/// level. The default setting in a Collator object depends on the
/// locale data loaded from the resources. For most locales, the
/// default is UCOL_NON_IGNORABLE, but for others, such as "th",
/// the default could be UCOL_SHIFTED.
/// @stable ICU 2.0
pub const UCOL_ALTERNATE_HANDLING: UColAttribute = 1;
/// * Controls the ordering of upper and lower case letters.
/// Acceptable values are UCOL_OFF, which orders
/// upper and lower case letters in accordance to their tertiary
/// weights, UCOL_UPPER_FIRST which forces upper case letters to
/// sort before lower case letters, and UCOL_LOWER_FIRST which does
/// the opposite. The default setting in a Collator object depends on the
/// locale data loaded from the resources. For most locales, the
/// default is UCOL_OFF, but for others, such as "da" or "mt",
/// the default could be UCOL_UPPER.
/// @stable ICU 2.0
pub const UCOL_CASE_FIRST: UColAttribute = 2;
/// * Controls whether an extra case level (positioned before the third
/// level) is generated or not. Acceptable values are UCOL_OFF,
/// when case level is not generated, and UCOL_ON which causes the case
/// level to be generated. Contents of the case level are affected by
/// the value of UCOL_CASE_FIRST attribute. A simple way to ignore
/// accent differences in a string is to set the strength to UCOL_PRIMARY
/// and enable case level. The default setting in a Collator object depends
/// on the locale data loaded from the resources.
/// @stable ICU 2.0
pub const UCOL_CASE_LEVEL: UColAttribute = 3;
/// * Controls whether the normalization check and necessary normalizations
/// are performed. When set to UCOL_OFF no normalization check
/// is performed. The correctness of the result is guaranteed only if the
/// input data is in so-called FCD form (see users manual for more info).
/// When set to UCOL_ON, an incremental check is performed to see whether
/// the input data is in the FCD form. If the data is not in the FCD form,
/// incremental NFD normalization is performed. The default setting in a
/// Collator object depends on the locale data loaded from the resources.
/// For many locales, the default is UCOL_OFF, but for others, such as "hi"
/// "vi', or "bn", * the default could be UCOL_ON.
/// @stable ICU 2.0
pub const UCOL_NORMALIZATION_MODE: UColAttribute = 4;
/// * An alias for UCOL_NORMALIZATION_MODE attribute.
/// @stable ICU 2.0
pub const UCOL_DECOMPOSITION_MODE: UColAttribute = UCOL_NORMALIZATION_MODE;
/// * The strength attribute. Can be either UCOL_PRIMARY, UCOL_SECONDARY,
/// UCOL_TERTIARY, UCOL_QUATERNARY or UCOL_IDENTICAL. The usual strength
/// for most locales (except Japanese) is tertiary.
///
/// Quaternary strength
/// is useful when combined with shifted setting for alternate handling
/// attribute and for JIS X 4061 collation, when it is used to distinguish
/// between Katakana and Hiragana.
/// Otherwise, quaternary level
/// is affected only by the number of non-ignorable code points in
/// the string.
///
/// Identical strength is rarely useful, as it amounts
/// to codepoints of the NFD form of the string.
/// @stable ICU 2.0
pub const UCOL_STRENGTH: UColAttribute = UCOL_DECOMPOSITION_MODE + 1;
/// * When turned on, this attribute positions Hiragana before all
/// non-ignorables on quaternary level This is a sneaky way to produce JIS
/// sort order.
///
/// This attribute was an implementation detail of the CLDR Japanese tailoring.
/// Since ICU 50, this attribute is not settable any more via API functions.
/// Since CLDR 25/ICU 53, explicit quaternary relations are used
/// to achieve the same Japanese sort order.
///
/// @deprecated ICU 50 Implementation detail, cannot be set via API, was removed from implementation.
pub const UCOL_HIRAGANA_QUATERNARY_MODE: UColAttribute = (UCOL_STRENGTH as i32 + 1) as u32;
/// *
/// When turned on, this attribute makes
/// substrings of digits sort according to their numeric values.
///
/// This is a way to get '100' to sort AFTER '2'. Note that the longest
/// digit substring that can be treated as a single unit is
/// 254 digits (not counting leading zeros). If a digit substring is
/// longer than that, the digits beyond the limit will be treated as a
/// separate digit substring.
///
/// A "digit" in this sense is a code point with General_Category=Nd,
/// which does not include circled numbers, roman numerals, etc.
/// Only a contiguous digit substring is considered, that is,
/// non-negative integers without separators.
/// There is no support for plus/minus signs, decimals, exponents, etc.
///
/// @stable ICU 2.8
pub const UCOL_NUMERIC_COLLATION: UColAttribute = (UCOL_STRENGTH as i32 + 2) as u32;
// Do not conditionalize the following with #ifndef U_HIDE_DEPRECATED_API,
// it is needed for layout of RuleBasedCollator object.

/// *
/// One more than the highest normal UColAttribute value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCOL_ATTRIBUTE_COUNT: UColAttribute = UCOL_NUMERIC_COLLATION + 1;

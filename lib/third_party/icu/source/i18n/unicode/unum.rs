// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 1997-2015, International Business Machines Corporation and others.
// All Rights Reserved.
// Modification History:
//
//   Date        Name        Description
//   06/24/99    helena      Integrated Alan's NF enhancements and Java2 bug fixes
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/unum.h

pub type UNumberFormatStyle = u32;
/// *
/// Decimal format defined by a pattern string.
/// @stable ICU 3.0
pub const UNUM_PATTERN_DECIMAL: UNumberFormatStyle = 0;
/// *
/// Decimal format ("normal" style).
/// @stable ICU 2.0
pub const UNUM_DECIMAL: UNumberFormatStyle = 1;
/// *
/// Currency format (generic).
/// Defaults to UNUM_CURRENCY_STANDARD style
/// (using currency symbol, e.g., "$1.00", with non-accounting
/// style for negative values e.g. using minus sign).
/// The specific style may be specified using the -cf- locale key.
/// @stable ICU 2.0
pub const UNUM_CURRENCY: UNumberFormatStyle = 2;
/// *
/// Percent format
/// @stable ICU 2.0
pub const UNUM_PERCENT: UNumberFormatStyle = 3;
/// *
/// Scientific format
/// @stable ICU 2.1
pub const UNUM_SCIENTIFIC: UNumberFormatStyle = 4;
/// *
/// Spellout rule-based format. The default ruleset can be specified/changed using
/// unum_setTextAttribute with UNUM_DEFAULT_RULESET; the available public rulesets
/// can be listed using unum_getTextAttribute with UNUM_PUBLIC_RULESETS.
/// @stable ICU 2.0
pub const UNUM_SPELLOUT: UNumberFormatStyle = 5;
/// *
/// Ordinal rule-based format . The default ruleset can be specified/changed using
/// unum_setTextAttribute with UNUM_DEFAULT_RULESET; the available public rulesets
/// can be listed using unum_getTextAttribute with UNUM_PUBLIC_RULESETS.
/// @stable ICU 3.0
pub const UNUM_ORDINAL: UNumberFormatStyle = 6;
/// *
/// Duration rule-based format
/// @stable ICU 3.0
pub const UNUM_DURATION: UNumberFormatStyle = 7;
/// *
/// Numbering system rule-based format
/// @stable ICU 4.2
pub const UNUM_NUMBERING_SYSTEM: UNumberFormatStyle = 8;
/// *
/// Rule-based format defined by a pattern string.
/// @stable ICU 3.0
pub const UNUM_PATTERN_RULEBASED: UNumberFormatStyle = 9;
/// *
/// Currency format with an ISO currency code, e.g., "USD1.00".
/// @stable ICU 4.8
pub const UNUM_CURRENCY_ISO: UNumberFormatStyle = 10;
/// *
/// Currency format with a pluralized currency name,
/// e.g., "1.00 US dollar" and "3.00 US dollars".
/// @stable ICU 4.8
pub const UNUM_CURRENCY_PLURAL: UNumberFormatStyle = 11;
/// *
/// Currency format for accounting, e.g., "($3.00)" for
/// negative currency amount instead of "-$3.00" ({@link #UNUM_CURRENCY}).
/// Overrides any style specified using -cf- key in locale.
/// @stable ICU 53
pub const UNUM_CURRENCY_ACCOUNTING: UNumberFormatStyle = 12;
/// *
/// Currency format with a currency symbol given CASH usage, e.g.,
/// "NT$3" instead of "NT$3.23".
/// @stable ICU 54
pub const UNUM_CASH_CURRENCY: UNumberFormatStyle = 13;
/// *
/// Decimal format expressed using compact notation
/// (short form, corresponds to UNumberCompactStyle=UNUM_SHORT)
/// e.g. "23K", "45B"
/// @stable ICU 56
pub const UNUM_DECIMAL_COMPACT_SHORT: UNumberFormatStyle = 14;
/// *
/// Decimal format expressed using compact notation
/// (long form, corresponds to UNumberCompactStyle=UNUM_LONG)
/// e.g. "23 thousand", "45 billion"
/// @stable ICU 56
pub const UNUM_DECIMAL_COMPACT_LONG: UNumberFormatStyle = 15;
/// *
/// Currency format with a currency symbol, e.g., "$1.00",
/// using non-accounting style for negative values (e.g. minus sign).
/// Overrides any style specified using -cf- key in locale.
/// @stable ICU 56
pub const UNUM_CURRENCY_STANDARD: UNumberFormatStyle = 16;
/// *
/// One more than the highest normal UNumberFormatStyle value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UNUM_FORMAT_STYLE_COUNT: UNumberFormatStyle = 17;
/// *
/// Default format
/// @stable ICU 2.0
pub const UNUM_DEFAULT: UNumberFormatStyle = UNUM_DECIMAL;
/// *
/// Alias for UNUM_PATTERN_DECIMAL
/// @stable ICU 3.0
pub const UNUM_IGNORE: UNumberFormatStyle = UNUM_PATTERN_DECIMAL;

pub type UNumberFormatPadPosition = u32;
pub const UNUM_PAD_BEFORE_PREFIX: UNumberFormatPadPosition = 0;
pub const UNUM_PAD_AFTER_PREFIX: UNumberFormatPadPosition = 1;
pub const UNUM_PAD_BEFORE_SUFFIX: UNumberFormatPadPosition = 2;
pub const UNUM_PAD_AFTER_SUFFIX: UNumberFormatPadPosition = 3;

pub type UNumberCompactStyle = u32;
/// * @stable ICU 51
pub const UNUM_SHORT: UNumberCompactStyle = 0;
/// * @stable ICU 51
pub const UNUM_LONG: UNumberCompactStyle = 1;

/// *
/// Constants for specifying currency spacing
/// @stable ICU 4.8
pub type UCurrencySpacing = u32;
/// * @stable ICU 4.8
pub const UNUM_CURRENCY_MATCH: UCurrencySpacing = 0;
/// * @stable ICU 4.8
pub const UNUM_CURRENCY_SURROUNDING_MATCH: UCurrencySpacing = 1;
/// * @stable ICU 4.8
pub const UNUM_CURRENCY_INSERT: UCurrencySpacing = 2;
// Do not conditionalize the following with #ifndef U_HIDE_DEPRECATED_API,
// it is needed for layout of DecimalFormatSymbols object.

/// *
/// One more than the highest normal UCurrencySpacing value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UNUM_CURRENCY_SPACING_COUNT: UCurrencySpacing = 3;

pub type UNumberFormatFields = u32;
/// * @stable ICU 49
pub const UNUM_INTEGER_FIELD: UNumberFormatFields = 0;
/// * @stable ICU 49
pub const UNUM_FRACTION_FIELD: UNumberFormatFields = 1;
/// * @stable ICU 49
pub const UNUM_DECIMAL_SEPARATOR_FIELD: UNumberFormatFields = 2;
/// * @stable ICU 49
pub const UNUM_EXPONENT_SYMBOL_FIELD: UNumberFormatFields = 3;
/// * @stable ICU 49
pub const UNUM_EXPONENT_SIGN_FIELD: UNumberFormatFields = 4;
/// * @stable ICU 49
pub const UNUM_EXPONENT_FIELD: UNumberFormatFields = 5;
/// * @stable ICU 49
pub const UNUM_GROUPING_SEPARATOR_FIELD: UNumberFormatFields = 6;
/// * @stable ICU 49
pub const UNUM_CURRENCY_FIELD: UNumberFormatFields = 7;
/// * @stable ICU 49
pub const UNUM_PERCENT_FIELD: UNumberFormatFields = 8;
/// * @stable ICU 49
pub const UNUM_PERMILL_FIELD: UNumberFormatFields = 9;
/// * @stable ICU 49
pub const UNUM_SIGN_FIELD: UNumberFormatFields = 10;
/// * @stable ICU 64
pub const UNUM_MEASURE_UNIT_FIELD: UNumberFormatFields = 11;
/// * @stable ICU 64
pub const UNUM_COMPACT_FIELD: UNumberFormatFields = 12;
/// *
/// Approximately sign. In ICU 70, this was categorized under the generic SIGN field.
/// @stable ICU 71
pub const UNUM_APPROXIMATELY_SIGN_FIELD: UNumberFormatFields = 13;
/// *
/// One more than the highest normal UNumberFormatFields value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UNUM_FIELD_COUNT: UNumberFormatFields = 14;

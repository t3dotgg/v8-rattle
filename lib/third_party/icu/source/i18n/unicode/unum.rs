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
pub const UNUM_PATTERN_DECIMAL: UNumberFormatStyle = 0;
pub const UNUM_DECIMAL: UNumberFormatStyle = 1;
pub const UNUM_CURRENCY: UNumberFormatStyle = 2;
pub const UNUM_PERCENT: UNumberFormatStyle = 3;
pub const UNUM_SCIENTIFIC: UNumberFormatStyle = 4;
pub const UNUM_SPELLOUT: UNumberFormatStyle = 5;
pub const UNUM_ORDINAL: UNumberFormatStyle = 6;
pub const UNUM_DURATION: UNumberFormatStyle = 7;
pub const UNUM_NUMBERING_SYSTEM: UNumberFormatStyle = 8;
pub const UNUM_PATTERN_RULEBASED: UNumberFormatStyle = 9;
pub const UNUM_CURRENCY_ISO: UNumberFormatStyle = 10;
pub const UNUM_CURRENCY_PLURAL: UNumberFormatStyle = 11;
pub const UNUM_CURRENCY_ACCOUNTING: UNumberFormatStyle = 12;
pub const UNUM_CASH_CURRENCY: UNumberFormatStyle = 13;
pub const UNUM_DECIMAL_COMPACT_SHORT: UNumberFormatStyle = 14;
pub const UNUM_DECIMAL_COMPACT_LONG: UNumberFormatStyle = 15;
pub const UNUM_CURRENCY_STANDARD: UNumberFormatStyle = 16;
pub const UNUM_FORMAT_STYLE_COUNT: UNumberFormatStyle = 17;
pub const UNUM_DEFAULT: UNumberFormatStyle = UNUM_DECIMAL;
pub const UNUM_IGNORE: UNumberFormatStyle = UNUM_PATTERN_DECIMAL;

pub type UNumberFormatPadPosition = u32;
pub const UNUM_PAD_BEFORE_PREFIX: UNumberFormatPadPosition = 0;
pub const UNUM_PAD_AFTER_PREFIX: UNumberFormatPadPosition = 1;
pub const UNUM_PAD_BEFORE_SUFFIX: UNumberFormatPadPosition = 2;
pub const UNUM_PAD_AFTER_SUFFIX: UNumberFormatPadPosition = 3;

pub type UNumberCompactStyle = u32;
pub const UNUM_SHORT: UNumberCompactStyle = 0;
pub const UNUM_LONG: UNumberCompactStyle = 1;

// *
// Constants for specifying currency spacing
// @stable ICU 4.8
pub type UCurrencySpacing = u32;
pub const UNUM_CURRENCY_MATCH: UCurrencySpacing = 0;
pub const UNUM_CURRENCY_SURROUNDING_MATCH: UCurrencySpacing = 1;
pub const UNUM_CURRENCY_INSERT: UCurrencySpacing = 2;
pub const UNUM_CURRENCY_SPACING_COUNT: UCurrencySpacing = 3;

pub type UNumberFormatFields = u32;
pub const UNUM_INTEGER_FIELD: UNumberFormatFields = 0;
pub const UNUM_FRACTION_FIELD: UNumberFormatFields = 1;
pub const UNUM_DECIMAL_SEPARATOR_FIELD: UNumberFormatFields = 2;
pub const UNUM_EXPONENT_SYMBOL_FIELD: UNumberFormatFields = 3;
pub const UNUM_EXPONENT_SIGN_FIELD: UNumberFormatFields = 4;
pub const UNUM_EXPONENT_FIELD: UNumberFormatFields = 5;
pub const UNUM_GROUPING_SEPARATOR_FIELD: UNumberFormatFields = 6;
pub const UNUM_CURRENCY_FIELD: UNumberFormatFields = 7;
pub const UNUM_PERCENT_FIELD: UNumberFormatFields = 8;
pub const UNUM_PERMILL_FIELD: UNumberFormatFields = 9;
pub const UNUM_SIGN_FIELD: UNumberFormatFields = 10;
pub const UNUM_MEASURE_UNIT_FIELD: UNumberFormatFields = 11;
pub const UNUM_COMPACT_FIELD: UNumberFormatFields = 12;
pub const UNUM_APPROXIMATELY_SIGN_FIELD: UNumberFormatFields = 13;
pub const UNUM_FIELD_COUNT: UNumberFormatFields = 14;

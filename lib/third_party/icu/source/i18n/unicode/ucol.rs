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
pub const UCOL_EQUAL: UCollationResult = 0;
pub const UCOL_GREATER: UCollationResult = 1;
pub const UCOL_LESS: UCollationResult = -1;

pub type UColAttributeValue = i32;
pub const UCOL_DEFAULT: UColAttributeValue = -1;
pub const UCOL_PRIMARY: UColAttributeValue = 0;
pub const UCOL_SECONDARY: UColAttributeValue = 1;
pub const UCOL_TERTIARY: UColAttributeValue = 2;
pub const UCOL_DEFAULT_STRENGTH: UColAttributeValue = UCOL_TERTIARY;
pub const UCOL_CE_STRENGTH_LIMIT: UColAttributeValue = 3;
pub const UCOL_QUATERNARY: UColAttributeValue = 3;
pub const UCOL_IDENTICAL: UColAttributeValue = 15;
pub const UCOL_STRENGTH_LIMIT: UColAttributeValue = 16;
pub const UCOL_OFF: UColAttributeValue = 16;
pub const UCOL_ON: UColAttributeValue = 17;
pub const UCOL_SHIFTED: UColAttributeValue = 20;
pub const UCOL_NON_IGNORABLE: UColAttributeValue = 21;
pub const UCOL_LOWER_FIRST: UColAttributeValue = 24;
pub const UCOL_UPPER_FIRST: UColAttributeValue = 25;
pub const UCOL_ATTRIBUTE_VALUE_COUNT: UColAttributeValue = 26;

pub type UColReorderCode = i32;
pub const UCOL_REORDER_CODE_DEFAULT: UColReorderCode = -1;
pub const UCOL_REORDER_CODE_NONE: UColReorderCode = USCRIPT_UNKNOWN;
pub const UCOL_REORDER_CODE_OTHERS: UColReorderCode = USCRIPT_UNKNOWN;
pub const UCOL_REORDER_CODE_SPACE: UColReorderCode = 0x1000;
pub const UCOL_REORDER_CODE_FIRST: UColReorderCode = UCOL_REORDER_CODE_SPACE;
pub const UCOL_REORDER_CODE_PUNCTUATION: UColReorderCode = 0x1001;
pub const UCOL_REORDER_CODE_SYMBOL: UColReorderCode = 0x1002;
pub const UCOL_REORDER_CODE_CURRENCY: UColReorderCode = 0x1003;
pub const UCOL_REORDER_CODE_DIGIT: UColReorderCode = 0x1004;
pub const UCOL_REORDER_CODE_LIMIT: UColReorderCode = 0x1005;

pub type UColAttribute = u32;
pub const UCOL_FRENCH_COLLATION: UColAttribute = 0;
pub const UCOL_ALTERNATE_HANDLING: UColAttribute = 1;
pub const UCOL_CASE_FIRST: UColAttribute = 2;
pub const UCOL_CASE_LEVEL: UColAttribute = 3;
pub const UCOL_NORMALIZATION_MODE: UColAttribute = 4;
pub const UCOL_DECOMPOSITION_MODE: UColAttribute = UCOL_NORMALIZATION_MODE;
pub const UCOL_STRENGTH: UColAttribute = 5;
pub const UCOL_HIRAGANA_QUATERNARY_MODE: UColAttribute = (UCOL_STRENGTH as i32 + 1) as u32;
pub const UCOL_NUMERIC_COLLATION: UColAttribute = (UCOL_STRENGTH as i32 + 2) as u32;
pub const UCOL_ATTRIBUTE_COUNT: UColAttribute = 8;

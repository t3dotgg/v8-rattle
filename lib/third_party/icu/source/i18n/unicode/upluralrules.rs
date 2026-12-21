// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************************
// Copyright (C) 2010-2013, International Business Machines
// Corporation and others. All Rights Reserved.
// ****************************************************************************************
//
// From third_party/icu/source/i18n/unicode/upluralrules.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// \file
// \brief C API: Plural rules, select plural keywords for numeric values.
//
// A UPluralRules object defines rules for mapping non-negative numeric
// values onto a small set of keywords. Rules are constructed from a text
// description, consisting of a series of keywords and conditions.
// The uplrules_select function examines each condition in order and
// returns the keyword for the first condition that matches the number.
// If none match, the default rule(other) is returned.
//
// For more information, see the
// LDML spec, Part 3.5 Language Plural Rules:
// https://www.unicode.org/reports/tr35/tr35-numbers.html#Language_Plural_Rules
//
// Keywords: ICU locale data has 6 predefined values -
// 'zero', 'one', 'two', 'few', 'many' and 'other'. Callers need to check
// the value of keyword returned by the uplrules_select function.
//
// These are based on CLDR <i>Language Plural Rules</i>. For these
// predefined rules, see the CLDR page at
// https://unicode-org.github.io/cldr-staging/charts/latest/supplemental/language_plural_rules.html

/// Type of plurals and PluralRules.
/// @stable ICU 50
pub type UPluralType = u32;
/// Plural rules for cardinal numbers: 1 file vs. 2 files.
/// @stable ICU 50
pub const UPLURAL_TYPE_CARDINAL: UPluralType = 0;
/// Plural rules for ordinal numbers: 1st file, 2nd file, 3rd file, 4th file, etc.
/// @stable ICU 50
pub const UPLURAL_TYPE_ORDINAL: UPluralType = 1;
/// One more than the highest normal UPluralType value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UPLURAL_TYPE_COUNT: UPluralType = 2;

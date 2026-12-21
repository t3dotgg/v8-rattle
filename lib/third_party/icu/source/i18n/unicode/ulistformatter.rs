// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************************
// Copyright (C) 2015-2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ****************************************************************************************
//
// From third_party/icu/source/i18n/unicode/ulistformatter.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UListFormatterField = u32;
/// The literal text in the result which came from the resources.
/// @stable ICU 63
pub const ULISTFMT_LITERAL_FIELD: UListFormatterField = 0;
/// The element text in the result which came from the input strings.
/// @stable ICU 63
pub const ULISTFMT_ELEMENT_FIELD: UListFormatterField = 1;

pub type UListFormatterType = u32;
/// Conjunction formatting, e.g. "Alice, Bob, Charlie, and Delta".
///
/// @stable ICU 67
pub const ULISTFMT_TYPE_AND: UListFormatterType = 0;
/// Disjunction (or alternative, or simply one of) formatting, e.g.
/// "Alice, Bob, Charlie, or Delta".
///
/// @stable ICU 67
pub const ULISTFMT_TYPE_OR: UListFormatterType = 1;
/// Formatting of a list of values with units, e.g. "5 pounds, 12 ounces".
///
/// @stable ICU 67
pub const ULISTFMT_TYPE_UNITS: UListFormatterType = 2;

pub type UListFormatterWidth = u32;
/// Use list formatting with full words (no abbreviations) when possible.
///
/// @stable ICU 67
pub const ULISTFMT_WIDTH_WIDE: UListFormatterWidth = 0;
/// Use list formatting of typical length.
/// @stable ICU 67
pub const ULISTFMT_WIDTH_SHORT: UListFormatterWidth = 1;
/// Use list formatting of the shortest possible length.
/// @stable ICU 67
pub const ULISTFMT_WIDTH_NARROW: UListFormatterWidth = 2;

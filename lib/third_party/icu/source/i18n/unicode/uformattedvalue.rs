// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/uformattedvalue.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UFieldCategory = u32;
/// For an undefined field category.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_UNDEFINED: UFieldCategory = 0;
/// For fields in UDateFormatField (udat.h), from ICU 3.0.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_DATE: UFieldCategory = 1;
/// For fields in UNumberFormatFields (unum.h), from ICU 49.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_NUMBER: UFieldCategory = 2;
/// For fields in UListFormatterField (ulistformatter.h), from ICU 63.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_LIST: UFieldCategory = 3;
/// For fields in URelativeDateTimeFormatterField (ureldatefmt.h), from ICU 64.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_RELATIVE_DATETIME: UFieldCategory = 4;
/// Reserved for possible future fields in UDateIntervalFormatField.
///
/// @internal
pub const UFIELD_CATEGORY_DATE_INTERVAL: UFieldCategory = 5;
/// @internal
pub const UFIELD_CATEGORY_COUNT: UFieldCategory = 6;
/// Category for spans in a list.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_LIST_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_LIST as i32) as u32;
/// Category for spans in a date interval.
///
/// @stable ICU 64
pub const UFIELD_CATEGORY_DATE_INTERVAL_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_DATE_INTERVAL as i32) as u32;
/// Category for spans in a number range.
///
/// @stable ICU 69
pub const UFIELD_CATEGORY_NUMBER_RANGE_SPAN: UFieldCategory = (0x1000 + UFIELD_CATEGORY_NUMBER as i32) as u32;

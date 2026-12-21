// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2007-2015, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  udatpg.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2007jul30
//   created by: Markus W. Scherer
//
// From third_party/icu/source/i18n/unicode/udatpg.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type UDateTimePatternField = u32;
/// @stable ICU 3.8
pub const UDATPG_ERA_FIELD: UDateTimePatternField = 0;
/// @stable ICU 3.8
pub const UDATPG_YEAR_FIELD: UDateTimePatternField = 1;
/// @stable ICU 3.8
pub const UDATPG_QUARTER_FIELD: UDateTimePatternField = 2;
/// @stable ICU 3.8
pub const UDATPG_MONTH_FIELD: UDateTimePatternField = 3;
/// @stable ICU 3.8
pub const UDATPG_WEEK_OF_YEAR_FIELD: UDateTimePatternField = 4;
/// @stable ICU 3.8
pub const UDATPG_WEEK_OF_MONTH_FIELD: UDateTimePatternField = 5;
/// @stable ICU 3.8
pub const UDATPG_WEEKDAY_FIELD: UDateTimePatternField = 6;
/// @stable ICU 3.8
pub const UDATPG_DAY_OF_YEAR_FIELD: UDateTimePatternField = 7;
/// @stable ICU 3.8
pub const UDATPG_DAY_OF_WEEK_IN_MONTH_FIELD: UDateTimePatternField = 8;
/// @stable ICU 3.8
pub const UDATPG_DAY_FIELD: UDateTimePatternField = 9;
/// @stable ICU 3.8
pub const UDATPG_DAYPERIOD_FIELD: UDateTimePatternField = 10;
/// @stable ICU 3.8
pub const UDATPG_HOUR_FIELD: UDateTimePatternField = 11;
/// @stable ICU 3.8
pub const UDATPG_MINUTE_FIELD: UDateTimePatternField = 12;
/// @stable ICU 3.8
pub const UDATPG_SECOND_FIELD: UDateTimePatternField = 13;
/// @stable ICU 3.8
pub const UDATPG_FRACTIONAL_SECOND_FIELD: UDateTimePatternField = 14;
/// @stable ICU 3.8
pub const UDATPG_ZONE_FIELD: UDateTimePatternField = 15;
// Do not conditionalize the following with #ifndef U_HIDE_DEPRECATED_API,
// it is needed for layout of DateTimePatternGenerator object.

/// One more than the highest normal UDateTimePatternField value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDATPG_FIELD_COUNT: UDateTimePatternField = 16;

pub type UDateTimePGDisplayWidth = u32;
/// @stable ICU 61
pub const UDATPG_WIDE: UDateTimePGDisplayWidth = 0;
/// @stable ICU 61
pub const UDATPG_ABBREVIATED: UDateTimePGDisplayWidth = 1;
/// @stable ICU 61
pub const UDATPG_NARROW: UDateTimePGDisplayWidth = 2;

pub type UDateTimePatternMatchOptions = u32;
/// @stable ICU 4.4
pub const UDATPG_MATCH_NO_OPTIONS: UDateTimePatternMatchOptions = 0;
/// @stable ICU 4.4
pub const UDATPG_MATCH_HOUR_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_HOUR_FIELD as i32) as u32;
/// @internal ICU 4.4
pub const UDATPG_MATCH_MINUTE_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_MINUTE_FIELD as i32) as u32;
/// @internal ICU 4.4
pub const UDATPG_MATCH_SECOND_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_SECOND_FIELD as i32) as u32;
/// @stable ICU 4.4
pub const UDATPG_MATCH_ALL_FIELDS_LENGTH: UDateTimePatternMatchOptions =
    ((1i32 << UDATPG_FIELD_COUNT as i32) - 1) as u32;

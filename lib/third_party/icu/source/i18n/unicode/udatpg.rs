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

pub type UDateTimePatternField = u32;
pub const UDATPG_ERA_FIELD: UDateTimePatternField = 0;
pub const UDATPG_YEAR_FIELD: UDateTimePatternField = 1;
pub const UDATPG_QUARTER_FIELD: UDateTimePatternField = 2;
pub const UDATPG_MONTH_FIELD: UDateTimePatternField = 3;
pub const UDATPG_WEEK_OF_YEAR_FIELD: UDateTimePatternField = 4;
pub const UDATPG_WEEK_OF_MONTH_FIELD: UDateTimePatternField = 5;
pub const UDATPG_WEEKDAY_FIELD: UDateTimePatternField = 6;
pub const UDATPG_DAY_OF_YEAR_FIELD: UDateTimePatternField = 7;
pub const UDATPG_DAY_OF_WEEK_IN_MONTH_FIELD: UDateTimePatternField = 8;
pub const UDATPG_DAY_FIELD: UDateTimePatternField = 9;
pub const UDATPG_DAYPERIOD_FIELD: UDateTimePatternField = 10;
pub const UDATPG_HOUR_FIELD: UDateTimePatternField = 11;
pub const UDATPG_MINUTE_FIELD: UDateTimePatternField = 12;
pub const UDATPG_SECOND_FIELD: UDateTimePatternField = 13;
pub const UDATPG_FRACTIONAL_SECOND_FIELD: UDateTimePatternField = 14;
pub const UDATPG_ZONE_FIELD: UDateTimePatternField = 15;
pub const UDATPG_FIELD_COUNT: UDateTimePatternField = 16;

pub type UDateTimePGDisplayWidth = u32;
pub const UDATPG_WIDE: UDateTimePGDisplayWidth = 0;
pub const UDATPG_ABBREVIATED: UDateTimePGDisplayWidth = 1;
pub const UDATPG_NARROW: UDateTimePGDisplayWidth = 2;

pub type UDateTimePatternMatchOptions = u32;
pub const UDATPG_MATCH_NO_OPTIONS: UDateTimePatternMatchOptions = 0;
pub const UDATPG_MATCH_HOUR_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_HOUR_FIELD as i32) as u32;
pub const UDATPG_MATCH_MINUTE_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_MINUTE_FIELD as i32) as u32;
pub const UDATPG_MATCH_SECOND_FIELD_LENGTH: UDateTimePatternMatchOptions = (1i32 << UDATPG_SECOND_FIELD as i32) as u32;
pub const UDATPG_MATCH_ALL_FIELDS_LENGTH: UDateTimePatternMatchOptions =
    ((1i32 << UDATPG_FIELD_COUNT as i32) - 1) as u32;

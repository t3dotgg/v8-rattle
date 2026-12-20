// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 1996-2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/udat.h

pub type UDateFormatField = u32;
pub const UDAT_ERA_FIELD: UDateFormatField = 0;
pub const UDAT_YEAR_FIELD: UDateFormatField = 1;
pub const UDAT_MONTH_FIELD: UDateFormatField = 2;
pub const UDAT_DATE_FIELD: UDateFormatField = 3;
pub const UDAT_HOUR_OF_DAY1_FIELD: UDateFormatField = 4;
pub const UDAT_HOUR_OF_DAY0_FIELD: UDateFormatField = 5;
pub const UDAT_MINUTE_FIELD: UDateFormatField = 6;
pub const UDAT_SECOND_FIELD: UDateFormatField = 7;
pub const UDAT_FRACTIONAL_SECOND_FIELD: UDateFormatField = 8;
pub const UDAT_DAY_OF_WEEK_FIELD: UDateFormatField = 9;
pub const UDAT_DAY_OF_YEAR_FIELD: UDateFormatField = 10;
pub const UDAT_DAY_OF_WEEK_IN_MONTH_FIELD: UDateFormatField = 11;
pub const UDAT_WEEK_OF_YEAR_FIELD: UDateFormatField = 12;
pub const UDAT_WEEK_OF_MONTH_FIELD: UDateFormatField = 13;
pub const UDAT_AM_PM_FIELD: UDateFormatField = 14;
pub const UDAT_HOUR1_FIELD: UDateFormatField = 15;
pub const UDAT_HOUR0_FIELD: UDateFormatField = 16;
pub const UDAT_TIMEZONE_FIELD: UDateFormatField = 17;
pub const UDAT_YEAR_WOY_FIELD: UDateFormatField = 18;
pub const UDAT_DOW_LOCAL_FIELD: UDateFormatField = 19;
pub const UDAT_EXTENDED_YEAR_FIELD: UDateFormatField = 20;
pub const UDAT_JULIAN_DAY_FIELD: UDateFormatField = 21;
pub const UDAT_MILLISECONDS_IN_DAY_FIELD: UDateFormatField = 22;
pub const UDAT_TIMEZONE_RFC_FIELD: UDateFormatField = 23;
pub const UDAT_TIMEZONE_GENERIC_FIELD: UDateFormatField = 24;
pub const UDAT_STANDALONE_DAY_FIELD: UDateFormatField = 25;
pub const UDAT_STANDALONE_MONTH_FIELD: UDateFormatField = 26;
pub const UDAT_QUARTER_FIELD: UDateFormatField = 27;
pub const UDAT_STANDALONE_QUARTER_FIELD: UDateFormatField = 28;
pub const UDAT_TIMEZONE_SPECIAL_FIELD: UDateFormatField = 29;
pub const UDAT_YEAR_NAME_FIELD: UDateFormatField = 30;
pub const UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD: UDateFormatField = 31;
pub const UDAT_TIMEZONE_ISO_FIELD: UDateFormatField = 32;
pub const UDAT_TIMEZONE_ISO_LOCAL_FIELD: UDateFormatField = 33;
pub const UDAT_RELATED_YEAR_FIELD: UDateFormatField = 34;
pub const UDAT_AM_PM_MIDNIGHT_NOON_FIELD: UDateFormatField = 35;
pub const UDAT_FLEXIBLE_DAY_PERIOD_FIELD: UDateFormatField = 36;
pub const UDAT_TIME_SEPARATOR_FIELD: UDateFormatField = 37;
pub const UDAT_FIELD_COUNT: UDateFormatField = 38;

pub type UDateFormatBooleanAttribute = u32;
pub const UDAT_PARSE_ALLOW_WHITESPACE: UDateFormatBooleanAttribute = 0;
pub const UDAT_PARSE_ALLOW_NUMERIC: UDateFormatBooleanAttribute = 1;
pub const UDAT_PARSE_PARTIAL_LITERAL_MATCH: UDateFormatBooleanAttribute = 2;
pub const UDAT_PARSE_MULTIPLE_PATTERNS_FOR_MATCH: UDateFormatBooleanAttribute = 3;
pub const UDAT_BOOLEAN_ATTRIBUTE_COUNT: UDateFormatBooleanAttribute = 4;

pub type UDateFormatHourCycle = u32;
pub const UDAT_HOUR_CYCLE_11: UDateFormatHourCycle = 0;
pub const UDAT_HOUR_CYCLE_12: UDateFormatHourCycle = 1;
pub const UDAT_HOUR_CYCLE_23: UDateFormatHourCycle = 2;
pub const UDAT_HOUR_CYCLE_24: UDateFormatHourCycle = 3;

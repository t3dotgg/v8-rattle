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
/// *
/// FieldPosition and UFieldPosition selector for 'G' field alignment,
/// corresponding to the UCAL_ERA field.
/// @stable ICU 3.0
pub const UDAT_ERA_FIELD: UDateFormatField = 0;
/// *
/// FieldPosition and UFieldPosition selector for 'y' field alignment,
/// corresponding to the UCAL_YEAR field.
/// @stable ICU 3.0
pub const UDAT_YEAR_FIELD: UDateFormatField = 1;
/// *
/// FieldPosition and UFieldPosition selector for 'M' field alignment,
/// corresponding to the UCAL_MONTH field.
/// @stable ICU 3.0
pub const UDAT_MONTH_FIELD: UDateFormatField = 2;
/// *
/// FieldPosition and UFieldPosition selector for 'd' field alignment,
/// corresponding to the UCAL_DATE field.
/// @stable ICU 3.0
pub const UDAT_DATE_FIELD: UDateFormatField = 3;
/// *
/// FieldPosition and UFieldPosition selector for 'k' field alignment,
/// corresponding to the UCAL_HOUR_OF_DAY field.
/// UDAT_HOUR_OF_DAY1_FIELD is used for the one-based 24-hour clock.
/// For example, 23:59 + 01:00 results in 24:59.
/// @stable ICU 3.0
pub const UDAT_HOUR_OF_DAY1_FIELD: UDateFormatField = 4;
/// *
/// FieldPosition and UFieldPosition selector for 'H' field alignment,
/// corresponding to the UCAL_HOUR_OF_DAY field.
/// UDAT_HOUR_OF_DAY0_FIELD is used for the zero-based 24-hour clock.
/// For example, 23:59 + 01:00 results in 00:59.
/// @stable ICU 3.0
pub const UDAT_HOUR_OF_DAY0_FIELD: UDateFormatField = 5;
/// *
/// FieldPosition and UFieldPosition selector for 'm' field alignment,
/// corresponding to the UCAL_MINUTE field.
/// @stable ICU 3.0
pub const UDAT_MINUTE_FIELD: UDateFormatField = 6;
/// *
/// FieldPosition and UFieldPosition selector for 's' field alignment,
/// corresponding to the UCAL_SECOND field.
/// @stable ICU 3.0
pub const UDAT_SECOND_FIELD: UDateFormatField = 7;
/// *
/// FieldPosition and UFieldPosition selector for 'S' field alignment,
/// corresponding to the UCAL_MILLISECOND field.
///
/// Note: Time formats that use 'S' can display a maximum of three
/// significant digits for fractional seconds, corresponding to millisecond
/// resolution and a fractional seconds sub-pattern of SSS. If the
/// sub-pattern is S or SS, the fractional seconds value will be truncated
/// (not rounded) to the number of display places specified. If the
/// fractional seconds sub-pattern is longer than SSS, the additional
/// display places will be filled with zeros.
/// @stable ICU 3.0
pub const UDAT_FRACTIONAL_SECOND_FIELD: UDateFormatField = 8;
/// *
/// FieldPosition and UFieldPosition selector for 'E' field alignment,
/// corresponding to the UCAL_DAY_OF_WEEK field.
/// @stable ICU 3.0
pub const UDAT_DAY_OF_WEEK_FIELD: UDateFormatField = 9;
/// *
/// FieldPosition and UFieldPosition selector for 'D' field alignment,
/// corresponding to the UCAL_DAY_OF_YEAR field.
/// @stable ICU 3.0
pub const UDAT_DAY_OF_YEAR_FIELD: UDateFormatField = 10;
/// *
/// FieldPosition and UFieldPosition selector for 'F' field alignment,
/// corresponding to the UCAL_DAY_OF_WEEK_IN_MONTH field.
/// @stable ICU 3.0
pub const UDAT_DAY_OF_WEEK_IN_MONTH_FIELD: UDateFormatField = 11;
/// *
/// FieldPosition and UFieldPosition selector for 'w' field alignment,
/// corresponding to the UCAL_WEEK_OF_YEAR field.
/// @stable ICU 3.0
pub const UDAT_WEEK_OF_YEAR_FIELD: UDateFormatField = 12;
/// *
/// FieldPosition and UFieldPosition selector for 'W' field alignment,
/// corresponding to the UCAL_WEEK_OF_MONTH field.
/// @stable ICU 3.0
pub const UDAT_WEEK_OF_MONTH_FIELD: UDateFormatField = 13;
/// *
/// FieldPosition and UFieldPosition selector for 'a' field alignment,
/// corresponding to the UCAL_AM_PM field.
/// @stable ICU 3.0
pub const UDAT_AM_PM_FIELD: UDateFormatField = 14;
/// *
/// FieldPosition and UFieldPosition selector for 'h' field alignment,
/// corresponding to the UCAL_HOUR field.
/// UDAT_HOUR1_FIELD is used for the one-based 12-hour clock.
/// For example, 11:30 PM + 1 hour results in 12:30 AM.
/// @stable ICU 3.0
pub const UDAT_HOUR1_FIELD: UDateFormatField = 15;
/// *
/// FieldPosition and UFieldPosition selector for 'K' field alignment,
/// corresponding to the UCAL_HOUR field.
/// UDAT_HOUR0_FIELD is used for the zero-based 12-hour clock.
/// For example, 11:30 PM + 1 hour results in 00:30 AM.
/// @stable ICU 3.0
pub const UDAT_HOUR0_FIELD: UDateFormatField = 16;
/// *
/// FieldPosition and UFieldPosition selector for 'z' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET and
/// UCAL_DST_OFFSET fields.
/// @stable ICU 3.0
pub const UDAT_TIMEZONE_FIELD: UDateFormatField = 17;
/// *
/// FieldPosition and UFieldPosition selector for 'Y' field alignment,
/// corresponding to the UCAL_YEAR_WOY field.
/// @stable ICU 3.0
pub const UDAT_YEAR_WOY_FIELD: UDateFormatField = 18;
/// *
/// FieldPosition and UFieldPosition selector for 'e' field alignment,
/// corresponding to the UCAL_DOW_LOCAL field.
/// @stable ICU 3.0
pub const UDAT_DOW_LOCAL_FIELD: UDateFormatField = 19;
/// *
/// FieldPosition and UFieldPosition selector for 'u' field alignment,
/// corresponding to the UCAL_EXTENDED_YEAR field.
/// @stable ICU 3.0
pub const UDAT_EXTENDED_YEAR_FIELD: UDateFormatField = 20;
/// *
/// FieldPosition and UFieldPosition selector for 'g' field alignment,
/// corresponding to the UCAL_JULIAN_DAY field.
/// @stable ICU 3.0
pub const UDAT_JULIAN_DAY_FIELD: UDateFormatField = 21;
/// *
/// FieldPosition and UFieldPosition selector for 'A' field alignment,
/// corresponding to the UCAL_MILLISECONDS_IN_DAY field.
/// @stable ICU 3.0
pub const UDAT_MILLISECONDS_IN_DAY_FIELD: UDateFormatField = 22;
/// *
/// FieldPosition and UFieldPosition selector for 'Z' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET and
/// UCAL_DST_OFFSET fields.
/// @stable ICU 3.0
pub const UDAT_TIMEZONE_RFC_FIELD: UDateFormatField = 23;
/// *
/// FieldPosition and UFieldPosition selector for 'v' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET field.
/// @stable ICU 3.4
pub const UDAT_TIMEZONE_GENERIC_FIELD: UDateFormatField = 24;
/// *
/// FieldPosition selector for 'c' field alignment,
/// corresponding to the {@link #UCAL_DOW_LOCAL} field.
/// This displays the stand alone day name, if available.
/// @stable ICU 3.4
pub const UDAT_STANDALONE_DAY_FIELD: UDateFormatField = 25;
/// *
/// FieldPosition selector for 'L' field alignment,
/// corresponding to the {@link #UCAL_MONTH} field.
/// This displays the stand alone month name, if available.
/// @stable ICU 3.4
pub const UDAT_STANDALONE_MONTH_FIELD: UDateFormatField = 26;
/// *
/// FieldPosition selector for "Q" field alignment,
/// corresponding to quarters. This is implemented
/// using the {@link #UCAL_MONTH} field. This
/// displays the quarter.
/// @stable ICU 3.6
pub const UDAT_QUARTER_FIELD: UDateFormatField = 27;
/// *
/// FieldPosition selector for the "q" field alignment,
/// corresponding to stand-alone quarters. This is
/// implemented using the {@link #UCAL_MONTH} field.
/// This displays the stand-alone quarter.
/// @stable ICU 3.6
pub const UDAT_STANDALONE_QUARTER_FIELD: UDateFormatField = 28;
/// *
/// FieldPosition and UFieldPosition selector for 'V' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET field.
/// @stable ICU 3.8
pub const UDAT_TIMEZONE_SPECIAL_FIELD: UDateFormatField = 29;
/// *
/// FieldPosition selector for "U" field alignment,
/// corresponding to cyclic year names. This is implemented
/// using the {@link #UCAL_YEAR} field. This displays
/// the cyclic year name, if available.
/// @stable ICU 49
pub const UDAT_YEAR_NAME_FIELD: UDateFormatField = 30;
/// *
/// FieldPosition selector for 'O' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET and UCAL_DST_OFFSETfields.
/// This displays the localized GMT format.
/// @stable ICU 51
pub const UDAT_TIMEZONE_LOCALIZED_GMT_OFFSET_FIELD: UDateFormatField = 31;
/// *
/// FieldPosition selector for 'X' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET and UCAL_DST_OFFSETfields.
/// This displays the ISO 8601 local time offset format or UTC indicator ("Z").
/// @stable ICU 51
pub const UDAT_TIMEZONE_ISO_FIELD: UDateFormatField = 32;
/// *
/// FieldPosition selector for 'x' field alignment,
/// corresponding to the UCAL_ZONE_OFFSET and UCAL_DST_OFFSET fields.
/// This displays the ISO 8601 local time offset format.
/// @stable ICU 51
pub const UDAT_TIMEZONE_ISO_LOCAL_FIELD: UDateFormatField = 33;
/// *
/// FieldPosition and UFieldPosition selector for 'r' field alignment,
/// no directly corresponding UCAL_ field.
/// @internal ICU 53
pub const UDAT_RELATED_YEAR_FIELD: UDateFormatField = 34;
/// *
/// FieldPosition selector for 'b' field alignment.
/// Displays midnight and noon for 12am and 12pm, respectively, if available;
/// otherwise fall back to AM / PM.
/// @stable ICU 57
pub const UDAT_AM_PM_MIDNIGHT_NOON_FIELD: UDateFormatField = 35;
/// FieldPosition selector for 'B' field alignment.
/// Displays flexible day periods, such as "in the morning", if available.
/// @stable ICU 57
pub const UDAT_FLEXIBLE_DAY_PERIOD_FIELD: UDateFormatField = 36;
/// *
/// FieldPosition and UFieldPosition selector for time separator,
/// no corresponding UCAL_ field. No pattern character is currently
/// defined for this.
/// @internal
pub const UDAT_TIME_SEPARATOR_FIELD: UDateFormatField = 37;
/// *
/// Number of FieldPosition and UFieldPosition selectors for
/// DateFormat and UDateFormat.
/// Valid selectors range from 0 to UDAT_FIELD_COUNT-1.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDAT_FIELD_COUNT: UDateFormatField = 38;

pub type UDateFormatBooleanAttribute = u32;
/// *
/// indicates whether whitespace is allowed. Includes trailing dot tolerance.
/// @stable ICU 53
pub const UDAT_PARSE_ALLOW_WHITESPACE: UDateFormatBooleanAttribute = 0;
/// *
/// indicates tolerance of numeric data when String data may be assumed. eg: UDAT_YEAR_NAME_FIELD,
/// UDAT_STANDALONE_MONTH_FIELD, UDAT_DAY_OF_WEEK_FIELD
/// @stable ICU 53
pub const UDAT_PARSE_ALLOW_NUMERIC: UDateFormatBooleanAttribute = 1;
/// *
/// indicates tolerance of a partial literal match
/// e.g. accepting "--mon-02-march-2011" for a pattern of "'--: 'EEE-WW-MMMM-yyyy"
/// @stable ICU 56
pub const UDAT_PARSE_PARTIAL_LITERAL_MATCH: UDateFormatBooleanAttribute = 2;
/// *
/// indicates tolerance of pattern mismatch between input data and specified format pattern.
/// e.g. accepting "September" for a month pattern of MMM ("Sep")
/// @stable ICU 56
pub const UDAT_PARSE_MULTIPLE_PATTERNS_FOR_MATCH: UDateFormatBooleanAttribute = 3;
// Do not conditionalize the following with #ifndef U_HIDE_DEPRECATED_API,
// it is needed for layout of DateFormat object.

/// *
/// One more than the highest normal UDateFormatBooleanAttribute value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDAT_BOOLEAN_ATTRIBUTE_COUNT: UDateFormatBooleanAttribute = 4;

pub type UDateFormatHourCycle = u32;
/// *
/// Hour in am/pm (0~11)
/// @stable ICU 67
pub const UDAT_HOUR_CYCLE_11: UDateFormatHourCycle = 0;
/// *
/// Hour in am/pm (1~12)
/// @stable ICU 67
pub const UDAT_HOUR_CYCLE_12: UDateFormatHourCycle = 1;
/// *
/// Hour in day (0~23)
/// @stable ICU 67
pub const UDAT_HOUR_CYCLE_23: UDateFormatHourCycle = 2;
/// *
/// Hour in day (1~24)
/// @stable ICU 67
pub const UDAT_HOUR_CYCLE_24: UDateFormatHourCycle = 3;

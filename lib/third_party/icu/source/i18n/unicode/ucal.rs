// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 1996-2015, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/ucal.h

// * Possible fields in a UCalendar
// @stable ICU 2.0
pub type UCalendarDateFields = u32;
pub const UCAL_ERA: UCalendarDateFields = 0;
pub const UCAL_YEAR: UCalendarDateFields = 1;
pub const UCAL_MONTH: UCalendarDateFields = 2;
pub const UCAL_WEEK_OF_YEAR: UCalendarDateFields = 3;
pub const UCAL_WEEK_OF_MONTH: UCalendarDateFields = 4;
pub const UCAL_DATE: UCalendarDateFields = 5;
pub const UCAL_DAY_OF_YEAR: UCalendarDateFields = 6;
pub const UCAL_DAY_OF_WEEK: UCalendarDateFields = 7;
pub const UCAL_DAY_OF_WEEK_IN_MONTH: UCalendarDateFields = 8;
pub const UCAL_AM_PM: UCalendarDateFields = 9;
pub const UCAL_HOUR: UCalendarDateFields = 10;
pub const UCAL_HOUR_OF_DAY: UCalendarDateFields = 11;
pub const UCAL_MINUTE: UCalendarDateFields = 12;
pub const UCAL_SECOND: UCalendarDateFields = 13;
pub const UCAL_MILLISECOND: UCalendarDateFields = 14;
pub const UCAL_ZONE_OFFSET: UCalendarDateFields = 15;
pub const UCAL_DST_OFFSET: UCalendarDateFields = 16;
pub const UCAL_YEAR_WOY: UCalendarDateFields = 17;
pub const UCAL_DOW_LOCAL: UCalendarDateFields = 18;
pub const UCAL_EXTENDED_YEAR: UCalendarDateFields = 19;
pub const UCAL_JULIAN_DAY: UCalendarDateFields = 20;
pub const UCAL_MILLISECONDS_IN_DAY: UCalendarDateFields = 21;
pub const UCAL_IS_LEAP_MONTH: UCalendarDateFields = 22;
pub const UCAL_ORDINAL_MONTH: UCalendarDateFields = 23;
pub const UCAL_FIELD_COUNT: UCalendarDateFields = (UCAL_ORDINAL_MONTH as i32 + 1) as u32;
pub const UCAL_DAY_OF_MONTH: UCalendarDateFields = UCAL_DATE;

// *
// Useful constant for days of week. Note: Calendar day-of-week is 1-based. Clients
// who create locale resources for the field of first-day-of-week should be aware of
// this. For instance, in US locale, first-day-of-week is set to 1, i.e., UCAL_SUNDAY.
// * Possible days of the week in a UCalendar
// @stable ICU 2.0
pub type UCalendarDaysOfWeek = u32;
pub const UCAL_SUNDAY: UCalendarDaysOfWeek = 1;
pub const UCAL_MONDAY: UCalendarDaysOfWeek = 2;
pub const UCAL_TUESDAY: UCalendarDaysOfWeek = 3;
pub const UCAL_WEDNESDAY: UCalendarDaysOfWeek = 4;
pub const UCAL_THURSDAY: UCalendarDaysOfWeek = 5;
pub const UCAL_FRIDAY: UCalendarDaysOfWeek = 6;
pub const UCAL_SATURDAY: UCalendarDaysOfWeek = 7;

// *
// System time zone type constants used by filtering zones
// in ucal_openTimeZoneIDEnumeration.
// @see ucal_openTimeZoneIDEnumeration
// @stable ICU 4.8
pub type USystemTimeZoneType = u32;
pub const UCAL_ZONE_TYPE_ANY: USystemTimeZoneType = 0;
pub const UCAL_ZONE_TYPE_CANONICAL: USystemTimeZoneType = 1;
pub const UCAL_ZONE_TYPE_CANONICAL_LOCATION: USystemTimeZoneType = 2;

// *
// Options for handling ambiguous wall time at time zone
// offset transitions.
// @stable ICU 49
pub type UCalendarWallTimeOption = u32;
pub const UCAL_WALLTIME_LAST: UCalendarWallTimeOption = 0;
pub const UCAL_WALLTIME_FIRST: UCalendarWallTimeOption = 1;
pub const UCAL_WALLTIME_NEXT_VALID: UCalendarWallTimeOption = 2;

// * Weekday types, as returned by ucal_getDayOfWeekType().
// @stable ICU 4.4
pub type UCalendarWeekdayType = u32;
pub const UCAL_WEEKDAY: UCalendarWeekdayType = 0;
pub const UCAL_WEEKEND: UCalendarWeekdayType = 1;
pub const UCAL_WEEKEND_ONSET: UCalendarWeekdayType = 2;
pub const UCAL_WEEKEND_CEASE: UCalendarWeekdayType = 3;

// *
// Options used by ucal_getTimeZoneOffsetFromLocal and BasicTimeZone::getOffsetFromLocal()
// to specify how to interpret an input time when it does not exist, or when it is ambiguous,
// around a time zone transition.
// @stable ICU 69
pub type UTimeZoneLocalOption = u32;
pub const UCAL_TZ_LOCAL_FORMER: UTimeZoneLocalOption = 4;
pub const UCAL_TZ_LOCAL_LATTER: UTimeZoneLocalOption = 0x0C;
pub const UCAL_TZ_LOCAL_STANDARD_FORMER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_FORMER | 1;
pub const UCAL_TZ_LOCAL_STANDARD_LATTER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_LATTER | 1;
pub const UCAL_TZ_LOCAL_DAYLIGHT_FORMER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_FORMER | 3;
pub const UCAL_TZ_LOCAL_DAYLIGHT_LATTER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_LATTER | 3;

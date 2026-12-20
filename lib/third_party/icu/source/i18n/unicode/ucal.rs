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

/// * Possible fields in a UCalendar
/// @stable ICU 2.0
pub type UCalendarDateFields = u32;
/// *
/// Field number indicating the era, e.g., AD or BC in the Gregorian (Julian) calendar.
/// This is a calendar-specific value.
/// @stable ICU 2.6
pub const UCAL_ERA: UCalendarDateFields = 0;
/// *
/// Field number indicating the year. This is a calendar-specific value.
/// @stable ICU 2.6
pub const UCAL_YEAR: UCalendarDateFields = 1;
/// *
/// Field number indicating the month. This is a calendar-specific value.
/// The first month of the year is
/// <code>JANUARY</code>; the last depends on the number of months in a year.
/// @see #UCAL_JANUARY
/// @see #UCAL_FEBRUARY
/// @see #UCAL_MARCH
/// @see #UCAL_APRIL
/// @see #UCAL_MAY
/// @see #UCAL_JUNE
/// @see #UCAL_JULY
/// @see #UCAL_AUGUST
/// @see #UCAL_SEPTEMBER
/// @see #UCAL_OCTOBER
/// @see #UCAL_NOVEMBER
/// @see #UCAL_DECEMBER
/// @see #UCAL_UNDECIMBER
/// @stable ICU 2.6
pub const UCAL_MONTH: UCalendarDateFields = 2;
/// *
/// Field number indicating the
/// week number within the current year.  The first week of the year, as
/// defined by <code>UCAL_FIRST_DAY_OF_WEEK</code> and <code>UCAL_MINIMAL_DAYS_IN_FIRST_WEEK</code>
/// attributes, has value 1.  Subclasses define
/// the value of <code>UCAL_WEEK_OF_YEAR</code> for days before the first week of
/// the year.
/// @see ucal_getAttribute
/// @see ucal_setAttribute
/// @stable ICU 2.6
pub const UCAL_WEEK_OF_YEAR: UCalendarDateFields = 3;
/// *
/// Field number indicating the
/// week number within the current month.  The first week of the month, as
/// defined by <code>UCAL_FIRST_DAY_OF_WEEK</code> and <code>UCAL_MINIMAL_DAYS_IN_FIRST_WEEK</code>
/// attributes, has value 1.  Subclasses define
/// the value of <code>WEEK_OF_MONTH</code> for days before the first week of
/// the month.
/// @see ucal_getAttribute
/// @see ucal_setAttribute
/// @see #UCAL_FIRST_DAY_OF_WEEK
/// @see #UCAL_MINIMAL_DAYS_IN_FIRST_WEEK
/// @stable ICU 2.6
pub const UCAL_WEEK_OF_MONTH: UCalendarDateFields = 4;
/// *
/// Field number indicating the
/// day of the month. This is a synonym for <code>DAY_OF_MONTH</code>.
/// The first day of the month has value 1.
/// @see #UCAL_DAY_OF_MONTH
/// @stable ICU 2.6
pub const UCAL_DATE: UCalendarDateFields = 5;
/// *
/// Field number indicating the day
/// number within the current year.  The first day of the year has value 1.
/// @stable ICU 2.6
pub const UCAL_DAY_OF_YEAR: UCalendarDateFields = 6;
/// *
/// Field number indicating the day
/// of the week.  This field takes values <code>SUNDAY</code>,
/// <code>MONDAY</code>, <code>TUESDAY</code>, <code>WEDNESDAY</code>,
/// <code>THURSDAY</code>, <code>FRIDAY</code>, and <code>SATURDAY</code>.
/// @see #UCAL_SUNDAY
/// @see #UCAL_MONDAY
/// @see #UCAL_TUESDAY
/// @see #UCAL_WEDNESDAY
/// @see #UCAL_THURSDAY
/// @see #UCAL_FRIDAY
/// @see #UCAL_SATURDAY
/// @stable ICU 2.6
pub const UCAL_DAY_OF_WEEK: UCalendarDateFields = 7;
/// *
/// Field number indicating the
/// ordinal number of the day of the week within the current month. Together
/// with the <code>DAY_OF_WEEK</code> field, this uniquely specifies a day
/// within a month.  Unlike <code>WEEK_OF_MONTH</code> and
/// <code>WEEK_OF_YEAR</code>, this field's value does <em>not</em> depend on
/// <code>getFirstDayOfWeek()</code> or
/// <code>getMinimalDaysInFirstWeek()</code>.  <code>DAY_OF_MONTH 1</code>
/// through <code>7</code> always correspond to <code>DAY_OF_WEEK_IN_MONTH
/// 1</code>; <code>8</code> through <code>15</code> correspond to
/// <code>DAY_OF_WEEK_IN_MONTH 2</code>, and so on.
/// <code>DAY_OF_WEEK_IN_MONTH 0</code> indicates the week before
/// <code>DAY_OF_WEEK_IN_MONTH 1</code>.  Negative values count back from the
/// end of the month, so the last Sunday of a month is specified as
/// <code>DAY_OF_WEEK = SUNDAY, DAY_OF_WEEK_IN_MONTH = -1</code>.  Because
/// negative values count backward they will usually be aligned differently
/// within the month than positive values.  For example, if a month has 31
/// days, <code>DAY_OF_WEEK_IN_MONTH -1</code> will overlap
/// <code>DAY_OF_WEEK_IN_MONTH 5</code> and the end of <code>4</code>.
/// @see #UCAL_DAY_OF_WEEK
/// @see #UCAL_WEEK_OF_MONTH
/// @stable ICU 2.6
pub const UCAL_DAY_OF_WEEK_IN_MONTH: UCalendarDateFields = 8;
/// *
/// Field number indicating
/// whether the <code>HOUR</code> is before or after noon.
/// E.g., at 10:04:15.250 PM the <code>AM_PM</code> is <code>PM</code>.
/// @see #UCAL_AM
/// @see #UCAL_PM
/// @see #UCAL_HOUR
/// @stable ICU 2.6
pub const UCAL_AM_PM: UCalendarDateFields = 9;
/// *
/// Field number indicating the
/// hour of the morning or afternoon. <code>HOUR</code> is used for the 12-hour
/// clock.
/// E.g., at 10:04:15.250 PM the <code>HOUR</code> is 10.
/// @see #UCAL_AM_PM
/// @see #UCAL_HOUR_OF_DAY
/// @stable ICU 2.6
pub const UCAL_HOUR: UCalendarDateFields = 10;
/// *
/// Field number indicating the
/// hour of the day. <code>HOUR_OF_DAY</code> is used for the 24-hour clock.
/// E.g., at 10:04:15.250 PM the <code>HOUR_OF_DAY</code> is 22.
/// @see #UCAL_HOUR
/// @stable ICU 2.6
pub const UCAL_HOUR_OF_DAY: UCalendarDateFields = 11;
/// *
/// Field number indicating the
/// minute within the hour.
/// E.g., at 10:04:15.250 PM the <code>UCAL_MINUTE</code> is 4.
/// @stable ICU 2.6
pub const UCAL_MINUTE: UCalendarDateFields = 12;
/// *
/// Field number indicating the
/// second within the minute.
/// E.g., at 10:04:15.250 PM the <code>UCAL_SECOND</code> is 15.
/// @stable ICU 2.6
pub const UCAL_SECOND: UCalendarDateFields = 13;
/// *
/// Field number indicating the
/// millisecond within the second.
/// E.g., at 10:04:15.250 PM the <code>UCAL_MILLISECOND</code> is 250.
/// @stable ICU 2.6
pub const UCAL_MILLISECOND: UCalendarDateFields = 14;
/// *
/// Field number indicating the
/// raw offset from GMT in milliseconds.
/// @stable ICU 2.6
pub const UCAL_ZONE_OFFSET: UCalendarDateFields = 15;
/// *
/// Field number indicating the
/// daylight savings offset in milliseconds.
/// @stable ICU 2.6
pub const UCAL_DST_OFFSET: UCalendarDateFields = 16;
/// *
/// Field number
/// indicating the extended year corresponding to the
/// <code>UCAL_WEEK_OF_YEAR</code> field.  This may be one greater or less
/// than the value of <code>UCAL_EXTENDED_YEAR</code>.
/// @stable ICU 2.6
pub const UCAL_YEAR_WOY: UCalendarDateFields = 17;
/// *
/// Field number
/// indicating the localized day of week.  This will be a value from 1
/// to 7 inclusive, with 1 being the localized first day of the week.
/// @stable ICU 2.6
pub const UCAL_DOW_LOCAL: UCalendarDateFields = 18;
/// *
/// Year of this calendar system, encompassing all supra-year fields. For example,
/// in Gregorian/Julian calendars, positive Extended Year values indicate years AD,
/// 1 BC = 0 extended, 2 BC = -1 extended, and so on.
/// @stable ICU 2.8
pub const UCAL_EXTENDED_YEAR: UCalendarDateFields = 19;
/// *
/// Field number
/// indicating the modified Julian day number.  This is different from
/// the conventional Julian day number in two regards.  First, it
/// demarcates days at local zone midnight, rather than noon GMT.
/// Second, it is a local number; that is, it depends on the local time
/// zone.  It can be thought of as a single number that encompasses all
/// the date-related fields.
/// @stable ICU 2.8
pub const UCAL_JULIAN_DAY: UCalendarDateFields = 20;
/// *
/// Ranges from 0 to 23:59:59.999 (regardless of DST).  This field behaves <em>exactly</em>
/// like a composite of all time-related fields, not including the zone fields.  As such,
/// it also reflects discontinuities of those fields on DST transition days.  On a day
/// of DST onset, it will jump forward.  On a day of DST cessation, it will jump
/// backward.  This reflects the fact that it must be combined with the DST_OFFSET field
/// to obtain a unique local time value.
/// @stable ICU 2.8
pub const UCAL_MILLISECONDS_IN_DAY: UCalendarDateFields = 21;
/// *
/// Whether or not the current month is a leap month (0 or 1). See the Chinese calendar for
/// an example of this.
pub const UCAL_IS_LEAP_MONTH: UCalendarDateFields = 22;
/// *
/// Field number indicating the month. This is a calendar-specific value.
/// Differ from UCAL_MONTH, this value is continuous and unique within a
/// year and range from 0 to 11 or 0 to 12 depending on how many months in a
/// year, the calendar system has leap month or not, and in leap year or not.
/// It is the ordinal position of that month in the corresponding year of
/// the calendar. For Chinese, Dangi, and Hebrew calendar, the range is
/// 0 to 11 in non-leap years and 0 to 12 in leap years. For Coptic and Ethiopian
/// calendar, the range is always 0 to 12. For other calendars supported by
/// ICU now, the range is 0 to 11. When the number of months in a year of the
/// identified calendar is variable, a different UCAL_ORDINAL_MONTH value can
/// be used for dates that are part of the same named month in different years.
/// For example, in the Hebrew calendar, "1 Nisan 5781" is associated with
/// UCAL_ORDINAL_MONTH value 6 while "1 Nisan 5782" is associated with
/// UCAL_ORDINAL_MONTH value 7 because 5782 is a leap year and Nisan follows
/// the insertion of Adar I. In Chinese calendar, "Year 4664 Month 6 Day 2"
/// is associated with UCAL_ORDINAL_MONTH value 5 while "Year 4665 Month 6 Day 2"
/// is associated with UCAL_ORDINAL_MONTH value 6 because 4665 is a leap year
/// and there is an extra "Leap Month 5" which associated with UCAL_ORDINAL_MONTH
/// value 5 before "Month 6" of year 4664.
///
/// @stable ICU 73
pub const UCAL_ORDINAL_MONTH: UCalendarDateFields = 23;
// Do not conditionalize the following with #ifndef U_HIDE_DEPRECATED_API,
// it is needed for layout of Calendar, DateFormat, and other objects

/// *
/// One more than the highest normal UCalendarDateFields value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCAL_FIELD_COUNT: UCalendarDateFields = (UCAL_ORDINAL_MONTH as i32 + 1) as u32;
/// *
/// Field number indicating the
/// day of the month. This is a synonym for <code>UCAL_DATE</code>.
/// The first day of the month has value 1.
/// @see #UCAL_DATE
/// Synonym for UCAL_DATE
/// @stable ICU 2.8
pub const UCAL_DAY_OF_MONTH: UCalendarDateFields = UCAL_DATE;

/// *
/// Useful constant for days of week. Note: Calendar day-of-week is 1-based. Clients
/// who create locale resources for the field of first-day-of-week should be aware of
/// this. For instance, in US locale, first-day-of-week is set to 1, i.e., UCAL_SUNDAY.
/// /
/// * Possible days of the week in a UCalendar
/// @stable ICU 2.0
pub type UCalendarDaysOfWeek = u32;
/// * Sunday
pub const UCAL_SUNDAY: UCalendarDaysOfWeek = 1;
/// * Monday
pub const UCAL_MONDAY: UCalendarDaysOfWeek = 2;
/// * Tuesday
pub const UCAL_TUESDAY: UCalendarDaysOfWeek = 3;
/// * Wednesday
pub const UCAL_WEDNESDAY: UCalendarDaysOfWeek = 4;
/// * Thursday
pub const UCAL_THURSDAY: UCalendarDaysOfWeek = 5;
/// * Friday
pub const UCAL_FRIDAY: UCalendarDaysOfWeek = 6;
/// * Saturday
pub const UCAL_SATURDAY: UCalendarDaysOfWeek = 7;

/// *
/// System time zone type constants used by filtering zones
/// in ucal_openTimeZoneIDEnumeration.
/// @see ucal_openTimeZoneIDEnumeration
/// @stable ICU 4.8
pub type USystemTimeZoneType = u32;
/// *
/// Any system zones.
/// @stable ICU 4.8
pub const UCAL_ZONE_TYPE_ANY: USystemTimeZoneType = 0;
/// *
/// Canonical system zones.
/// @stable ICU 4.8
pub const UCAL_ZONE_TYPE_CANONICAL: USystemTimeZoneType = 1;
/// *
/// Canonical system zones associated with actual locations.
/// @stable ICU 4.8
pub const UCAL_ZONE_TYPE_CANONICAL_LOCATION: USystemTimeZoneType = 2;

/// *
/// Options for handling ambiguous wall time at time zone
/// offset transitions.
/// @stable ICU 49
pub type UCalendarWallTimeOption = u32;
/// *
/// An ambiguous wall time to be interpreted as the latest.
/// This option is valid for UCAL_REPEATED_WALL_TIME and
/// UCAL_SKIPPED_WALL_TIME.
/// @stable ICU 49
pub const UCAL_WALLTIME_LAST: UCalendarWallTimeOption = 0;
/// *
/// An ambiguous wall time to be interpreted as the earliest.
/// This option is valid for UCAL_REPEATED_WALL_TIME and
/// UCAL_SKIPPED_WALL_TIME.
/// @stable ICU 49
pub const UCAL_WALLTIME_FIRST: UCalendarWallTimeOption = 1;
/// *
/// An ambiguous wall time to be interpreted as the next valid
/// wall time. This option is valid for UCAL_SKIPPED_WALL_TIME.
/// @stable ICU 49
pub const UCAL_WALLTIME_NEXT_VALID: UCalendarWallTimeOption = 2;

/// * Weekday types, as returned by ucal_getDayOfWeekType().
/// @stable ICU 4.4
pub type UCalendarWeekdayType = u32;
/// *
/// Designates a full weekday (no part of the day is included in the weekend).
/// @stable ICU 4.4
pub const UCAL_WEEKDAY: UCalendarWeekdayType = 0;
/// *
/// Designates a full weekend day (the entire day is included in the weekend).
/// @stable ICU 4.4
pub const UCAL_WEEKEND: UCalendarWeekdayType = 1;
/// *
/// Designates a day that starts as a weekday and transitions to the weekend.
/// Call ucal_getWeekendTransition() to get the time of transition.
/// @stable ICU 4.4
pub const UCAL_WEEKEND_ONSET: UCalendarWeekdayType = 2;
/// *
/// Designates a day that starts as the weekend and transitions to a weekday.
/// Call ucal_getWeekendTransition() to get the time of transition.
/// @stable ICU 4.4
pub const UCAL_WEEKEND_CEASE: UCalendarWeekdayType = 3;

/// *
/// Options used by ucal_getTimeZoneOffsetFromLocal and BasicTimeZone::getOffsetFromLocal()
/// to specify how to interpret an input time when it does not exist, or when it is ambiguous,
/// around a time zone transition.
/// @stable ICU 69
pub type UTimeZoneLocalOption = u32;
/// *
/// An input time is always interpreted as local time before
/// a time zone transition.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_FORMER: UTimeZoneLocalOption = 4;
/// *
/// An input time is always interpreted as local time after
/// a time zone transition.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_LATTER: UTimeZoneLocalOption = 0x0C;
/// *
/// An input time is interpreted as standard time when local
/// time is switched to/from daylight saving time. When both
/// sides of a time zone transition are standard time,
/// or daylight saving time, the local time before the
/// transition is used.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_STANDARD_FORMER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_FORMER | 1;
/// *
/// An input time is interpreted as standard time when local
/// time is switched to/from daylight saving time. When both
/// sides of a time zone transition are standard time,
/// or daylight saving time, the local time after the
/// transition is used.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_STANDARD_LATTER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_LATTER | 1;
/// *
/// An input time is interpreted as daylight saving time when
/// local time is switched to/from standard time. When both
/// sides of a time zone transition are standard time,
/// or daylight saving time, the local time before the
/// transition is used.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_DAYLIGHT_FORMER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_FORMER | 3;
/// *
/// An input time is interpreted as daylight saving time when
/// local time is switched to/from standard time. When both
/// sides of a time zone transition are standard time,
/// or daylight saving time, the local time after the
/// transition is used.
/// @stable ICU 69
pub const UCAL_TZ_LOCAL_DAYLIGHT_LATTER: UTimeZoneLocalOption = UCAL_TZ_LOCAL_LATTER | 3;

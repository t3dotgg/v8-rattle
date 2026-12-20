// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2014, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File CALENDAR.H
//
// Modification History:
//
//   Date        Name        Description
//   04/22/97    aliu        Expanded and corrected comments and other header
//                           contents.
//   05/01/97    aliu        Made equals(), before(), after() arguments const.
//   05/20/97    aliu        Replaced fAreFieldsSet with fAreFieldsInSync and
//                           fAreAllFieldsSet.
//   07/27/98    stephen     Sync up with JDK 1.2
//   11/15/99    weiv        added YEAR_WOY and DOW_LOCAL
//                           to EDateFields
//    8/19/2002  srl         Removed Javaisms
//   11/07/2003  srl         Update, clean up documentation.
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/calendar.h

use crate::imports::setTimeInMillis;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_FIELD_COUNT, UCalendarDateFields, UCalendarDaysOfWeek, UCalendarWallTimeOption, UCalendarWeekdayType,
};

/// *
/// `Calendar` is an abstract base class for converting between
/// a `UDate` object and a set of integer fields such as
/// `YEAR`, `MONTH`, `DAY`, `HOUR`, and so on.
/// (A `UDate` object represents a specific instant in
/// time with millisecond precision. See UDate
/// for information about the `UDate` class.)
///
/// Subclasses of `Calendar` interpret a `UDate`
/// according to the rules of a specific calendar system.
/// The most commonly used subclass of `Calendar` is
/// `GregorianCalendar`. Other subclasses could represent
/// the various types of lunar calendars in use in many parts of the world.
///
/// **NOTE**: (ICU 2.6) The subclass interface should be considered unstable -
/// it WILL change.
///
/// Like other locale-sensitive classes, `Calendar` provides a
/// static method, `createInstance`, for getting a generally useful
/// object of this type. `Calendar`'s `createInstance` method
/// returns the appropriate `Calendar` subclass whose
/// time fields have been initialized with the current date and time:
///
///    Calendar *rightNow = Calendar::createInstance(errCode);
///
/// A `Calendar` object can produce all the time field values
/// needed to implement the date-time formatting for a particular language
/// and calendar style (for example, Japanese-Gregorian, Japanese-Traditional).
///
/// When computing a `UDate` from time fields, some special circumstances
/// may arise: there may be insufficient information to compute the
/// `UDate` (such as only year and month but no day in the month),
/// there may be inconsistent information (such as "Tuesday, July 15, 1996"
/// -- July 15, 1996 is actually a Monday), or the input time might be ambiguous
/// because of time zone transition.
///
/// **Insufficient information.** The calendar will use default
/// information to specify the missing fields. This may vary by calendar; for
/// the Gregorian calendar, the default for a field is the same as that of the
/// start of the epoch: i.e., YEAR = 1970, MONTH = JANUARY, DATE = 1, etc.
///
/// **Inconsistent information.** If fields conflict, the calendar
/// will give preference to fields set more recently. For example, when
/// determining the day, the calendar will look for one of the following
/// combinations of fields.  The most recent combination, as determined by the
/// most recently set single field, will be used.
///
///    MONTH + DAY_OF_MONTH
///    MONTH + WEEK_OF_MONTH + DAY_OF_WEEK
///    MONTH + DAY_OF_WEEK_IN_MONTH + DAY_OF_WEEK
///    DAY_OF_YEAR
///    DAY_OF_WEEK + WEEK_OF_YEAR
///
/// For the time of day:
///
///    HOUR_OF_DAY
///    AM_PM + HOUR
///
/// **Ambiguous Wall Clock Time.** When time offset from UTC has
/// changed, it produces an ambiguous time slot around the transition. For example,
/// many US locations observe daylight saving time. On the date switching to daylight
/// saving time in US, wall clock time jumps from 12:59 AM (standard) to 2:00 AM
/// (daylight). Therefore, wall clock time from 1:00 AM to 1:59 AM do not exist on
/// the date. When the input wall time fall into this missing time slot, the ICU
/// Calendar resolves the time using the UTC offset before the transition by default.
/// In this example, 1:30 AM is interpreted as 1:30 AM standard time (non-exist),
/// so the final result will be 2:30 AM daylight time.
///
/// On the date switching back to standard time, wall clock time is moved back one
/// hour at 2:00 AM. So wall clock time from 1:00 AM to 1:59 AM occur twice. In this
/// case, the ICU Calendar resolves the time using the UTC offset after the transition
/// by default. For example, 1:30 AM on the date is resolved as 1:30 AM standard time.
///
/// Ambiguous wall clock time resolution behaviors can be customized by Calendar APIs
/// {@link #setRepeatedWallTimeOption} and {@link #setSkippedWallTimeOption}.
/// These methods are available in ICU 49 or later versions.
///
/// **Note:** for some non-Gregorian calendars, different
/// fields may be necessary for complete disambiguation. For example, a full
/// specification of the historical Arabic astronomical calendar requires year,
/// month, day-of-month *and* day-of-week in some cases.
///
/// **Note:** There are certain possible ambiguities in
/// interpretation of certain singular times, which are resolved in the
/// following ways:
///
///  1. 24:00:00 "belongs" to the following day. That is,
///     23:59 on Dec 31, 1969 < 24:00 on Jan 1, 1970 < 24:01:00 on Jan 1, 1970
///  2. Although historically not precise, midnight also belongs to "am",
///     and noon belongs to "pm", so on the same day,
///     12:00 am (midnight) < 12:01 am, and 12:00 pm (noon) < 12:01 pm
///
/// The date or time format strings are not part of the definition of a
/// calendar, as those must be modifiable or overridable by the user at
/// runtime. Use `DateFormat` to format dates.
///
/// `Calendar` provides an API for field "rolling", where fields
/// can be incremented or decremented, but wrap around. For example, rolling the
/// month up in the date December 12, **1996** results in
/// January 12, **1996**.
///
/// `Calendar` also provides a date arithmetic function for
/// adding the specified (signed) amount of time to a particular time field.
/// For example, subtracting 5 days from the date `September 12, 1996`
/// results in `September 7, 1996`.
///
/// ***Supported range***
///
/// The allowable range of `Calendar` has been narrowed. `GregorianCalendar` used
/// to attempt to support the range of dates with millisecond values from
/// `Long.MIN_VALUE` to `Long.MAX_VALUE`. The new `Calendar` protocol specifies the
/// maximum range of supportable dates as those having Julian day numbers
/// of `-0x7F000000` to `+0x7F000000`. This corresponds to years from ~5,800,000 BCE
/// to ~5,800,000 CE. Programmers should use the protected constants in `Calendar` to
/// specify an extremely early or extremely late date.
///
/// <p>
/// The Japanese calendar uses a combination of era name and year number.
/// When an emperor of Japan abdicates and a new emperor ascends the throne,
/// a new era is declared and year number is reset to 1. Even if the date of
/// abdication is scheduled ahead of time, the new era name might not be
/// announced until just before the date. In such case, ICU4C may include
/// a start date of future era without actual era name, but not enabled
/// by default. ICU4C users who want to test the behavior of the future era
/// can enable the tentative era by:
/// <ul>
/// <li>Environment variable <code>ICU_ENABLE_TENTATIVE_ERA=true</code>.</li>
/// </ul>
///
/// @stable ICU 2.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Calendar {
    pub base: UObject,
    /// *
    /// The time fields containing values into which the millis is computed.
    /// @stable ICU 2.0
    pub fFields: [i32; UCAL_FIELD_COUNT as usize],
    /// *
    /// Pseudo-time-stamps which specify when each field was set. There
    /// are two special values, UNSET and INTERNALLY_SET. Values from
    /// MINIMUM_USER_SET to STAMP_MAX are legal user set values.
    pub fStamp: [i8; UCAL_FIELD_COUNT as usize],
    /// *
    /// The next available value for fStamp[]
    pub fNextStamp: i8,
    /// *
    /// The current time set for the calendar.
    pub fTime: f64,
    /// *
    /// Time zone affects the time calculation done by Calendar. Calendar subclasses use
    /// the time zone data to produce the local time. Always set; never nullptr.
    pub fZone: *mut TimeZone,
    pub bits_152: u8,
    pub bits_153: [u8; 2],
    pub fMinimalDaysInFirstWeek: u8,
    pub fWeekendOnsetMillis: i32,
    pub fWeekendCeaseMillis: i32,
    /// *
    /// The Gregorian year, as computed by computeGregorianFields() and
    /// returned by getGregorianYear().
    /// @see #computeGregorianFields
    pub fGregorianYear: i32,
    /// *
    /// The Gregorian month, as computed by computeGregorianFields() and
    /// returned by getGregorianMonth().
    /// @see #computeGregorianFields
    pub fGregorianMonth: i8,
    /// *
    /// The Gregorian day of the month, as computed by
    /// computeGregorianFields() and returned by getGregorianDayOfMonth().
    /// @see #computeGregorianFields
    pub fGregorianDayOfMonth: i8,
    /// *
    /// The Gregorian day of the year, as computed by
    /// computeGregorianFields() and returned by getGregorianDayOfYear().
    /// @see #computeGregorianFields
    pub fGregorianDayOfYear: i16,
    pub validLocale: Locale,
    pub actualLocale: Locale,
}

impl Calendar {
    /// *
    /// The flag which indicates if the current time is set in the calendar.
    #[inline(always)]
    pub unsafe fn fIsTimeSet(&self) -> bool { rt::bits_get(&raw const self.bits_152, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_fIsTimeSet(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_152, 0, 1, value as u8) }

    /// *
    /// True if the fields are in sync with the currently set time of this Calendar.
    /// If false, then the next attempt to get the value of a field will
    /// force a recomputation of all fields from the current value of the time
    /// field.
    /// <P>
    /// This should really be named areFieldsInSync, but the old name is retained
    /// for backward compatibility.
    #[inline(always)]
    pub unsafe fn fAreFieldsSet(&self) -> bool { rt::bits_get(&raw const self.bits_152, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_fAreFieldsSet(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_152, 1, 1, value as u8) }

    /// *
    /// True if all of the fields have been set.  This is initially false, and set to
    /// true by computeFields().
    #[inline(always)]
    pub unsafe fn fAreAllFieldsSet(&self) -> bool { rt::bits_get(&raw const self.bits_152, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_fAreAllFieldsSet(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_152, 2, 1, value as u8)
    }

    /// *
    /// True if all fields have been virtually set, but have not yet been
    /// computed.  This occurs only in setTimeInMillis().  A calendar set
    /// to this state will compute all fields from the time if it becomes
    /// necessary, but otherwise will delay such computation.
    #[inline(always)]
    pub unsafe fn fAreFieldsVirtuallySet(&self) -> bool { rt::bits_get(&raw const self.bits_152, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_fAreFieldsVirtuallySet(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_152, 3, 1, value as u8)
    }

    /// *
    /// @see   #setLenient
    #[inline(always)]
    pub unsafe fn fLenient(&self) -> bool { rt::bits_get(&raw const self.bits_152, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_fLenient(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_152, 4, 1, value as u8) }

    /// *
    /// Option for repeated wall time
    /// @see #setRepeatedWallTimeOption
    /// Somehow MSVC need 3 bits for UCalendarWallTimeOption
    #[inline(always)]
    pub unsafe fn fRepeatedWallTime(&self) -> UCalendarWallTimeOption {
        rt::bits_get(&raw const self.bits_152, 5, 3) as UCalendarWallTimeOption
    }

    #[inline(always)]
    pub unsafe fn set_fRepeatedWallTime(&mut self, value: UCalendarWallTimeOption) {
        rt::bits_set(&raw mut self.bits_152, 5, 3, value as u8)
    }

    /// *
    /// Option for skipped wall time
    /// @see #setSkippedWallTimeOption
    /// Somehow MSVC need 3 bits for UCalendarWallTimeOption
    #[inline(always)]
    pub unsafe fn fSkippedWallTime(&self) -> UCalendarWallTimeOption {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 0, 3) as UCalendarWallTimeOption
    }

    #[inline(always)]
    pub unsafe fn set_fSkippedWallTime(&mut self, value: UCalendarWallTimeOption) {
        rt::bits_set_wide((&raw mut self.bits_153).cast(), 0, 3, value as u64)
    }

    /// *
    /// Both firstDayOfWeek and minimalDaysInFirstWeek are locale-dependent. They are
    /// used to figure out the week count for a specific date for a given locale. These
    /// must be set when a Calendar is constructed. For example, in US locale,
    /// firstDayOfWeek is SUNDAY; minimalDaysInFirstWeek is 1. They are used to figure
    /// out the week count for a specific date for a given locale. These must be set when
    /// a Calendar is constructed.
    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn fFirstDayOfWeek(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 3, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_fFirstDayOfWeek(&mut self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw mut self.bits_153).cast(), 3, 4, value as u64)
    }

    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn fWeekendOnset(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 7, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_fWeekendOnset(&mut self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw mut self.bits_153).cast(), 7, 4, value as u64)
    }

    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn fWeekendCease(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 11, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_fWeekendCease(&mut self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw mut self.bits_153).cast(), 11, 4, value as u64)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Calendar_vtable {
    pub destroy: unsafe extern "C" fn(*mut Calendar),
    pub delete: unsafe extern "C" fn(*mut Calendar),
    pub getDynamicClassID: unsafe extern "C" fn(*const Calendar) -> *mut rt::c_void,
    pub clone: unsafe extern "C" fn(*const Calendar) -> *mut Calendar,
    pub op_eq: unsafe extern "C" fn(*const Calendar, *const Calendar) -> bool,
    pub isEquivalentTo: unsafe extern "C" fn(*const Calendar, *const Calendar) -> i8,
    pub add: unsafe extern "C" fn(*mut Calendar, Calendar_EDateFields, i32, *mut UErrorCode),
    pub add_2: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i32, *mut UErrorCode),
    pub roll: unsafe extern "C" fn(*mut Calendar, Calendar_EDateFields, i32, *mut UErrorCode),
    pub roll_2: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i32, *mut UErrorCode),
    pub fieldDifference: unsafe extern "C" fn(*mut Calendar, f64, Calendar_EDateFields, *mut UErrorCode) -> i32,
    pub fieldDifference_2: unsafe extern "C" fn(*mut Calendar, f64, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub inDaylightTime: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i8,
    pub getMinimum: unsafe extern "C" fn(*const Calendar, Calendar_EDateFields) -> i32,
    pub getMinimum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub getMaximum: unsafe extern "C" fn(*const Calendar, Calendar_EDateFields) -> i32,
    pub getMaximum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub getGreatestMinimum: unsafe extern "C" fn(*const Calendar, Calendar_EDateFields) -> i32,
    pub getGreatestMinimum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub getLeastMaximum: unsafe extern "C" fn(*const Calendar, Calendar_EDateFields) -> i32,
    pub getLeastMaximum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub getActualMinimum: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub getActualMaximum: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub getType: unsafe extern "C" fn(*const Calendar) -> *const i8,
    pub getDayOfWeekType:
        unsafe extern "C" fn(*const Calendar, UCalendarDaysOfWeek, *mut UErrorCode) -> UCalendarWeekdayType,
    pub getWeekendTransition: unsafe extern "C" fn(*const Calendar, UCalendarDaysOfWeek, *mut UErrorCode) -> i32,
    pub isWeekend: unsafe extern "C" fn(*const Calendar, f64, *mut UErrorCode) -> i8,
    pub isWeekend_2: unsafe extern "C" fn(*const Calendar) -> i8,
    pub inTemporalLeapYear: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> bool,
    pub getTemporalMonthCode: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> *const i8,
    pub setTemporalMonthCode: unsafe extern "C" fn(*mut Calendar, *const i8, *mut UErrorCode),
    pub computeTime: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode),
    pub computeFields: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode),
    pub isEra0CountingBackward: unsafe extern "C" fn(*const Calendar) -> bool,
    pub getRelatedYearDifference: unsafe extern "C" fn(*const Calendar) -> i32,
    pub internalGetMonth: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i32,
    pub internalGetMonth_2: unsafe extern "C" fn(*const Calendar, i32, *mut UErrorCode) -> i32,
    pub prepareGetActual: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i8, *mut UErrorCode),
    pub handleGetLimit: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, Calendar_ELimitType) -> i32,
    pub getLimit: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, Calendar_ELimitType) -> i32,
    pub handleComputeMonthStart: unsafe extern "C" fn(*const Calendar, i32, i32, i8, *mut UErrorCode) -> isize,
    pub handleGetMonthLength: unsafe extern "C" fn(*const Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub handleGetYearLength: unsafe extern "C" fn(*const Calendar, i32, *mut UErrorCode) -> i32,
    pub handleGetExtendedYear: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode) -> i32,
    pub handleComputeJulianDay: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub handleGetExtendedYearFromWeekFields: unsafe extern "C" fn(*mut Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub validateField: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode),
    pub getFieldResolutionTable: unsafe extern "C" fn(*const Calendar) -> *const [[i32; 8]; 12],
    pub handleComputeFields: unsafe extern "C" fn(*mut Calendar, i32, *mut UErrorCode),
    pub getDefaultMonthInYear: unsafe extern "C" fn(*mut Calendar, i32, *mut UErrorCode) -> i32,
    pub getDefaultDayInMonth: unsafe extern "C" fn(*mut Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub pinField: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode),
    pub haveDefaultCentury: unsafe extern "C" fn(*const Calendar) -> i8,
    pub defaultCenturyStart: unsafe extern "C" fn(*const Calendar) -> f64,
    pub defaultCenturyStartYear: unsafe extern "C" fn(*const Calendar) -> i32,
    pub getRelatedYear: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i32,
    pub setRelatedYear: unsafe extern "C" fn(*mut Calendar, i32),
}

/// *
/// Field IDs for date and time. Used to specify date/time fields. ERA is calendar
/// specific. Example ranges given are for illustration only; see specific Calendar
/// subclasses for actual ranges.
/// @deprecated ICU 2.6. Use C enum UCalendarDateFields defined in ucal.h
pub type Calendar_EDateFields = u32;
impl Calendar {
    // ERA may be defined on other platforms. To avoid any potential problems undefined it here.

    /// Example: 0..1
    pub const ERA: Calendar_EDateFields = 0;
    /// Example: 1..big number
    pub const YEAR: Calendar_EDateFields = 1;
    /// Example: 0..11
    pub const MONTH: Calendar_EDateFields = 2;
    /// Example: 1..53
    pub const WEEK_OF_YEAR: Calendar_EDateFields = 3;
    /// Example: 1..4
    pub const WEEK_OF_MONTH: Calendar_EDateFields = 4;
    /// Example: 1..31
    pub const DATE: Calendar_EDateFields = 5;
    /// Example: 1..365
    pub const DAY_OF_YEAR: Calendar_EDateFields = 6;
    /// Example: 1..7
    pub const DAY_OF_WEEK: Calendar_EDateFields = 7;
    /// Example: 1..4, may be specified as -1
    pub const DAY_OF_WEEK_IN_MONTH: Calendar_EDateFields = 8;
    /// Example: 0..1
    pub const AM_PM: Calendar_EDateFields = 9;
    /// Example: 0..11
    pub const HOUR: Calendar_EDateFields = 10;
    /// Example: 0..23
    pub const HOUR_OF_DAY: Calendar_EDateFields = 11;
    /// Example: 0..59
    pub const MINUTE: Calendar_EDateFields = 12;
    /// Example: 0..59
    pub const SECOND: Calendar_EDateFields = 13;
    /// Example: 0..999
    pub const MILLISECOND: Calendar_EDateFields = 14;
    /// Example: -12*U_MILLIS_PER_HOUR..12*U_MILLIS_PER_HOUR
    pub const ZONE_OFFSET: Calendar_EDateFields = 15;
    /// Example: 0 or U_MILLIS_PER_HOUR
    pub const DST_OFFSET: Calendar_EDateFields = 16;
    /// 'Y' Example: 1..big number - Year of Week of Year
    pub const YEAR_WOY: Calendar_EDateFields = 17;
    /// 'e' Example: 1..7 - Day of Week / Localized
    pub const DOW_LOCAL: Calendar_EDateFields = 18;
    pub const EXTENDED_YEAR: Calendar_EDateFields = 19;
    pub const JULIAN_DAY: Calendar_EDateFields = 20;
    pub const MILLISECONDS_IN_DAY: Calendar_EDateFields = 21;
    pub const IS_LEAP_MONTH: Calendar_EDateFields = 22;
    /// See ucal.h for other fields.
    pub const FIELD_COUNT: Calendar_EDateFields = UCAL_FIELD_COUNT;
}

/// *
/// Useful constant for days of week. Note: Calendar day-of-week is 1-based. Clients
/// who create locale resources for the field of first-day-of-week should be aware of
/// this. For instance, in US locale, first-day-of-week is set to 1, i.e., SUNDAY.
/// @deprecated ICU 2.6. Use C enum UCalendarDaysOfWeek defined in ucal.h
pub type Calendar_EDaysOfWeek = u32;
impl Calendar {
    pub const SUNDAY: Calendar_EDaysOfWeek = 1;
    pub const MONDAY: Calendar_EDaysOfWeek = 2;
    pub const TUESDAY: Calendar_EDaysOfWeek = 3;
    pub const WEDNESDAY: Calendar_EDaysOfWeek = 4;
    pub const THURSDAY: Calendar_EDaysOfWeek = 5;
    pub const FRIDAY: Calendar_EDaysOfWeek = 6;
    pub const SATURDAY: Calendar_EDaysOfWeek = 7;

    #[inline]
    pub unsafe fn setTime(this: *mut Self, date: f64, status: *mut UErrorCode) { setTimeInMillis(this, date, status); }
}

/// *
/// Limit enums. Not in sync with UCalendarLimitType (refers to internal fields).
/// @internal
pub type Calendar_ELimitType = u32;
impl Calendar {
    pub const UCAL_LIMIT_MINIMUM: Calendar_ELimitType = 0;
    pub const UCAL_LIMIT_GREATEST_MINIMUM: Calendar_ELimitType = 1;
    pub const UCAL_LIMIT_LEAST_MAXIMUM: Calendar_ELimitType = 2;
    pub const UCAL_LIMIT_MAXIMUM: Calendar_ELimitType = 3;
    pub const UCAL_LIMIT_COUNT: Calendar_ELimitType = 4;
}

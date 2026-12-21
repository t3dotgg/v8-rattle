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

use crate::imports::set_time_in_millis;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::{
    UCAL_FIELD_COUNT, UCalendarDateFields, UCalendarDaysOfWeek, UCalendarWallTimeOption, UCalendarWeekdayType,
};
use rt::{Place as _, Ptr, Text as _};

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
    /// The time fields containing values into which the millis is computed.
    /// @stable ICU 2.0
    pub f_fields: [i32; UCAL_FIELD_COUNT as usize],
    /// Pseudo-time-stamps which specify when each field was set. There
    /// are two special values, UNSET and INTERNALLY_SET. Values from
    /// MINIMUM_USER_SET to STAMP_MAX are legal user set values.
    pub f_stamp: [i8; UCAL_FIELD_COUNT as usize],
    /// The next available value for fStamp[]
    pub f_next_stamp: i8,
    /// The current time set for the calendar.
    pub f_time: f64,
    /// Time zone affects the time calculation done by Calendar. Calendar subclasses use
    /// the time zone data to produce the local time. Always set; never nullptr.
    pub f_zone: Ptr<TimeZone>,
    pub bits_152: u8,
    pub bits_153: [u8; 2],
    pub f_minimal_days_in_first_week: u8,
    pub f_weekend_onset_millis: i32,
    pub f_weekend_cease_millis: i32,
    /// The Gregorian year, as computed by computeGregorianFields() and
    /// returned by getGregorianYear().
    /// @see #computeGregorianFields
    pub f_gregorian_year: i32,
    /// The Gregorian month, as computed by computeGregorianFields() and
    /// returned by getGregorianMonth().
    /// @see #computeGregorianFields
    pub f_gregorian_month: i8,
    /// The Gregorian day of the month, as computed by
    /// computeGregorianFields() and returned by getGregorianDayOfMonth().
    /// @see #computeGregorianFields
    pub f_gregorian_day_of_month: i8,
    /// The Gregorian day of the year, as computed by
    /// computeGregorianFields() and returned by getGregorianDayOfYear().
    /// @see #computeGregorianFields
    pub f_gregorian_day_of_year: i16,
    pub valid_locale: Locale,
    pub actual_locale: Locale,
}

impl Calendar {
    /// The flag which indicates if the current time is set in the calendar.
    #[inline(always)]
    pub unsafe fn f_is_time_set(&self) -> bool { rt::bits_get(&raw const self.bits_152, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_f_is_time_set(&self, value: bool) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 0, 1, value as u8)
    }

    /// True if the fields are in sync with the currently set time of this Calendar.
    /// If false, then the next attempt to get the value of a field will
    /// force a recomputation of all fields from the current value of the time
    /// field.
    /// <P>
    /// This should really be named areFieldsInSync, but the old name is retained
    /// for backward compatibility.
    #[inline(always)]
    pub unsafe fn f_are_fields_set(&self) -> bool { rt::bits_get(&raw const self.bits_152, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_f_are_fields_set(&self, value: bool) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 1, 1, value as u8)
    }

    /// True if all of the fields have been set.  This is initially false, and set to
    /// true by computeFields().
    #[inline(always)]
    pub unsafe fn f_are_all_fields_set(&self) -> bool { rt::bits_get(&raw const self.bits_152, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_f_are_all_fields_set(&self, value: bool) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 2, 1, value as u8)
    }

    /// True if all fields have been virtually set, but have not yet been
    /// computed.  This occurs only in setTimeInMillis().  A calendar set
    /// to this state will compute all fields from the time if it becomes
    /// necessary, but otherwise will delay such computation.
    #[inline(always)]
    pub unsafe fn f_are_fields_virtually_set(&self) -> bool { rt::bits_get(&raw const self.bits_152, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_f_are_fields_virtually_set(&self, value: bool) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 3, 1, value as u8)
    }

    /// @see   #setLenient
    #[inline(always)]
    pub unsafe fn f_lenient(&self) -> bool { rt::bits_get(&raw const self.bits_152, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_f_lenient(&self, value: bool) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 4, 1, value as u8)
    }

    /// Option for repeated wall time
    /// @see #setRepeatedWallTimeOption
    /// Somehow MSVC need 3 bits for UCalendarWallTimeOption
    #[inline(always)]
    pub unsafe fn f_repeated_wall_time(&self) -> UCalendarWallTimeOption {
        rt::bits_get(&raw const self.bits_152, 5, 3) as UCalendarWallTimeOption
    }

    #[inline(always)]
    pub unsafe fn set_f_repeated_wall_time(&self, value: UCalendarWallTimeOption) {
        rt::bits_set((&raw const self.bits_152).cast_mut(), 5, 3, value as u8)
    }

    /// Option for skipped wall time
    /// @see #setSkippedWallTimeOption
    /// Somehow MSVC need 3 bits for UCalendarWallTimeOption
    #[inline(always)]
    pub unsafe fn f_skipped_wall_time(&self) -> UCalendarWallTimeOption {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 0, 3) as UCalendarWallTimeOption
    }

    #[inline(always)]
    pub unsafe fn set_f_skipped_wall_time(&self, value: UCalendarWallTimeOption) {
        rt::bits_set_wide((&raw const self.bits_153).cast_mut().cast(), 0, 3, value as u64)
    }

    /// Both firstDayOfWeek and minimalDaysInFirstWeek are locale-dependent. They are
    /// used to figure out the week count for a specific date for a given locale. These
    /// must be set when a Calendar is constructed. For example, in US locale,
    /// firstDayOfWeek is SUNDAY; minimalDaysInFirstWeek is 1. They are used to figure
    /// out the week count for a specific date for a given locale. These must be set when
    /// a Calendar is constructed.
    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn f_first_day_of_week(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 3, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_f_first_day_of_week(&self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw const self.bits_153).cast_mut().cast(), 3, 4, value as u64)
    }

    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn f_weekend_onset(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 7, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_f_weekend_onset(&self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw const self.bits_153).cast_mut().cast(), 7, 4, value as u64)
    }

    /// Somehow MSVC need 4 bits for
    /// UCalendarDaysOfWeek
    #[inline(always)]
    pub unsafe fn f_weekend_cease(&self) -> UCalendarDaysOfWeek {
        rt::bits_get_wide((&raw const self.bits_153).cast(), 11, 4) as UCalendarDaysOfWeek
    }

    #[inline(always)]
    pub unsafe fn set_f_weekend_cease(&self, value: UCalendarDaysOfWeek) {
        rt::bits_set_wide((&raw const self.bits_153).cast_mut().cast(), 11, 4, value as u64)
    }
}

rt::derives!(Calendar, base: UObject);

/// Field IDs for date and time. Used to specify date/time fields. ERA is calendar
/// specific. Example ranges given are for illustration only; see specific Calendar
/// subclasses for actual ranges.
/// @deprecated ICU 2.6. Use C enum UCalendarDateFields defined in ucal.h
pub type EDateFields = u32;
impl Calendar {
    // ERA may be defined on other platforms. To avoid any potential problems undefined it here.

    /// Example: 0..1
    pub const ERA: EDateFields = 0;
    /// Example: 1..big number
    pub const YEAR: EDateFields = 1;
    /// Example: 0..11
    pub const MONTH: EDateFields = 2;
    /// Example: 1..53
    pub const WEEK_OF_YEAR: EDateFields = 3;
    /// Example: 1..4
    pub const WEEK_OF_MONTH: EDateFields = 4;
    /// Example: 1..31
    pub const DATE: EDateFields = 5;
    /// Example: 1..365
    pub const DAY_OF_YEAR: EDateFields = 6;
    /// Example: 1..7
    pub const DAY_OF_WEEK: EDateFields = 7;
    /// Example: 1..4, may be specified as -1
    pub const DAY_OF_WEEK_IN_MONTH: EDateFields = 8;
    /// Example: 0..1
    pub const AM_PM: EDateFields = 9;
    /// Example: 0..11
    pub const HOUR: EDateFields = 10;
    /// Example: 0..23
    pub const HOUR_OF_DAY: EDateFields = 11;
    /// Example: 0..59
    pub const MINUTE: EDateFields = 12;
    /// Example: 0..59
    pub const SECOND: EDateFields = 13;
    /// Example: 0..999
    pub const MILLISECOND: EDateFields = 14;
    /// Example: -12*U_MILLIS_PER_HOUR..12*U_MILLIS_PER_HOUR
    pub const ZONE_OFFSET: EDateFields = 15;
    /// Example: 0 or U_MILLIS_PER_HOUR
    pub const DST_OFFSET: EDateFields = 16;
    /// 'Y' Example: 1..big number - Year of Week of Year
    pub const YEAR_WOY: EDateFields = 17;
    /// 'e' Example: 1..7 - Day of Week / Localized
    pub const DOW_LOCAL: EDateFields = 18;
    pub const EXTENDED_YEAR: EDateFields = 19;
    pub const JULIAN_DAY: EDateFields = 20;
    pub const MILLISECONDS_IN_DAY: EDateFields = 21;
    pub const IS_LEAP_MONTH: EDateFields = 22;
    /// See ucal.h for other fields.
    pub const FIELD_COUNT: EDateFields = UCAL_FIELD_COUNT;
}

/// Useful constant for days of week. Note: Calendar day-of-week is 1-based. Clients
/// who create locale resources for the field of first-day-of-week should be aware of
/// this. For instance, in US locale, first-day-of-week is set to 1, i.e., SUNDAY.
/// @deprecated ICU 2.6. Use C enum UCalendarDaysOfWeek defined in ucal.h
pub type EDaysOfWeek = u32;
impl Calendar {
    pub const SUNDAY: EDaysOfWeek = 1;
    pub const MONDAY: EDaysOfWeek = 2;
    pub const TUESDAY: EDaysOfWeek = 3;
    pub const WEDNESDAY: EDaysOfWeek = 4;
    pub const THURSDAY: EDaysOfWeek = 5;
    pub const FRIDAY: EDaysOfWeek = 6;
    pub const SATURDAY: EDaysOfWeek = 7;
}

/// Limit enums. Not in sync with UCalendarLimitType (refers to internal fields).
/// @internal
pub type ELimitType = u32;
impl Calendar {
    pub const UCAL_LIMIT_MINIMUM: ELimitType = 0;
    pub const UCAL_LIMIT_GREATEST_MINIMUM: ELimitType = 1;
    pub const UCAL_LIMIT_LEAST_MAXIMUM: ELimitType = 2;
    pub const UCAL_LIMIT_MAXIMUM: ELimitType = 3;
    pub const UCAL_LIMIT_COUNT: ELimitType = 4;

    #[inline]
    pub unsafe fn set_time(&self, date: f64, status: Ptr<UErrorCode>) {
        set_time_in_millis(self.p().raw(), date, status.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarVtable {
    pub destroy: unsafe extern "C" fn(*mut Calendar),
    pub delete: unsafe extern "C" fn(*mut Calendar),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const Calendar) -> *mut rt::c_void,
    pub clone: unsafe extern "C" fn(*const Calendar) -> *mut Calendar,
    pub eq: unsafe extern "C" fn(*const Calendar, *const Calendar) -> bool,
    pub is_equivalent_to: unsafe extern "C" fn(*const Calendar, *const Calendar) -> i8,
    pub add: unsafe extern "C" fn(*mut Calendar, EDateFields, i32, *mut UErrorCode),
    pub add_2: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i32, *mut UErrorCode),
    pub roll: unsafe extern "C" fn(*mut Calendar, EDateFields, i32, *mut UErrorCode),
    pub roll_2: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i32, *mut UErrorCode),
    pub field_difference: unsafe extern "C" fn(*mut Calendar, f64, EDateFields, *mut UErrorCode) -> i32,
    pub field_difference_2: unsafe extern "C" fn(*mut Calendar, f64, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub in_daylight_time: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i8,
    pub get_minimum: unsafe extern "C" fn(*const Calendar, EDateFields) -> i32,
    pub get_minimum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub get_maximum: unsafe extern "C" fn(*const Calendar, EDateFields) -> i32,
    pub get_maximum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub get_greatest_minimum: unsafe extern "C" fn(*const Calendar, EDateFields) -> i32,
    pub get_greatest_minimum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub get_least_maximum: unsafe extern "C" fn(*const Calendar, EDateFields) -> i32,
    pub get_least_maximum_2: unsafe extern "C" fn(*const Calendar, UCalendarDateFields) -> i32,
    pub get_actual_minimum: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub get_actual_maximum: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub get_type: unsafe extern "C" fn(*const Calendar) -> *const i8,
    pub get_day_of_week_type:
        unsafe extern "C" fn(*const Calendar, UCalendarDaysOfWeek, *mut UErrorCode) -> UCalendarWeekdayType,
    pub get_weekend_transition: unsafe extern "C" fn(*const Calendar, UCalendarDaysOfWeek, *mut UErrorCode) -> i32,
    pub is_weekend: unsafe extern "C" fn(*const Calendar, f64, *mut UErrorCode) -> i8,
    pub is_weekend_2: unsafe extern "C" fn(*const Calendar) -> i8,
    pub in_temporal_leap_year: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> bool,
    pub get_temporal_month_code: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> *const i8,
    pub set_temporal_month_code: unsafe extern "C" fn(*mut Calendar, *const i8, *mut UErrorCode),
    pub compute_time: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode),
    pub compute_fields: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode),
    pub is_era0_counting_backward: unsafe extern "C" fn(*const Calendar) -> bool,
    pub get_related_year_difference: unsafe extern "C" fn(*const Calendar) -> i32,
    pub internal_get_month: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i32,
    pub internal_get_month_2: unsafe extern "C" fn(*const Calendar, i32, *mut UErrorCode) -> i32,
    pub prepare_get_actual: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, i8, *mut UErrorCode),
    pub handle_get_limit: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, ELimitType) -> i32,
    pub get_limit: unsafe extern "C" fn(*const Calendar, UCalendarDateFields, ELimitType) -> i32,
    pub handle_compute_month_start: unsafe extern "C" fn(*const Calendar, i32, i32, i8, *mut UErrorCode) -> isize,
    pub handle_get_month_length: unsafe extern "C" fn(*const Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub handle_get_year_length: unsafe extern "C" fn(*const Calendar, i32, *mut UErrorCode) -> i32,
    pub handle_get_extended_year: unsafe extern "C" fn(*mut Calendar, *mut UErrorCode) -> i32,
    pub handle_compute_julian_day: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode) -> i32,
    pub handle_get_extended_year_from_week_fields:
        unsafe extern "C" fn(*mut Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub validate_field: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode),
    pub get_field_resolution_table: unsafe extern "C" fn(*const Calendar) -> *const [[i32; 8]; 12],
    pub handle_compute_fields: unsafe extern "C" fn(*mut Calendar, i32, *mut UErrorCode),
    pub get_default_month_in_year: unsafe extern "C" fn(*mut Calendar, i32, *mut UErrorCode) -> i32,
    pub get_default_day_in_month: unsafe extern "C" fn(*mut Calendar, i32, i32, *mut UErrorCode) -> i32,
    pub pin_field: unsafe extern "C" fn(*mut Calendar, UCalendarDateFields, *mut UErrorCode),
    pub have_default_century: unsafe extern "C" fn(*const Calendar) -> i8,
    pub default_century_start: unsafe extern "C" fn(*const Calendar) -> f64,
    pub default_century_start_year: unsafe extern "C" fn(*const Calendar) -> i32,
    pub get_related_year: unsafe extern "C" fn(*const Calendar, *mut UErrorCode) -> i32,
    pub set_related_year: unsafe extern "C" fn(*mut Calendar, i32),
}

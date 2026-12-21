// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// Copyright (C) 2008-2016, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// File DTITVFMT.H
//
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/dtitvfmt.h

use crate::imports::dispose_16;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::parsepos::ParsePosition;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{UDisplayContext, UDisplayContextType};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::dtitvinf::DateIntervalInfo;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::format::Format;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::opaque::FormattedDateIntervalData;
use rt::{Place as _, Ptr, Text as _};

/// An immutable class containing the result of a date interval formatting operation.
///
/// Instances of this class are immutable and thread-safe.
///
/// When calling nextPosition():
/// The fields are returned from left to right. The special field category
/// UFIELD_CATEGORY_DATE_INTERVAL_SPAN is used to indicate which datetime
/// primitives came from which arguments: 0 means fromCalendar, and 1 means
/// toCalendar. The span category will always occur before the
/// corresponding fields in UFIELD_CATEGORY_DATE
/// in the nextPosition() iterator.
///
/// Not intended for public subclassing.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedDateInterval {
    pub base: FormattedValue,
    pub f_data: Ptr<FormattedDateIntervalData>,
    pub f_error_code: UErrorCode,
}

rt::derives!(FormattedDateInterval, base: FormattedValue);

impl rt::Destroy for FormattedDateInterval {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedDateInterval) { dispose_16(this) }
}

/// DateIntervalFormat is a class for formatting and parsing date
/// intervals in a language-independent manner.
/// Only formatting is supported, parsing is not supported.
///
/// <P>
/// Date interval means from one date to another date,
/// for example, from "Jan 11, 2008" to "Jan 18, 2008".
/// We introduced class DateInterval to represent it.
/// DateInterval is a pair of UDate, which is
/// the standard milliseconds since 24:00 GMT, Jan 1, 1970.
///
/// <P>
/// DateIntervalFormat formats a DateInterval into
/// text as compactly as possible.
/// For example, the date interval format from "Jan 11, 2008" to "Jan 18,. 2008"
/// is "Jan 11-18, 2008" for English.
/// And it parses text into DateInterval,
/// although initially, parsing is not supported.
///
/// <P>
/// There is no structural information in date time patterns.
/// For any punctuations and string literals inside a date time pattern,
/// we do not know whether it is just a separator, or a prefix, or a suffix.
/// Without such information, so, it is difficult to generate a sub-pattern
/// (or super-pattern) by algorithm.
/// So, formatting a DateInterval is pattern-driven. It is very
/// similar to formatting in SimpleDateFormat.
/// We introduce class DateIntervalInfo to save date interval
/// patterns, similar to date time pattern in SimpleDateFormat.
///
/// <P>
/// Logically, the interval patterns are mappings
/// from (skeleton, the_largest_different_calendar_field)
/// to (date_interval_pattern).
///
/// <P>
/// A skeleton
/// <ol>
/// <li>
/// only keeps the field pattern letter and ignores all other parts
/// in a pattern, such as space, punctuations, and string literals.
/// </li>
/// <li>
/// hides the order of fields.
/// </li>
/// <li>
/// might hide a field's pattern letter length.
/// </li>
/// </ol>
///
/// For those non-digit calendar fields, the pattern letter length is
/// important, such as MMM, MMMM, and MMMMM; EEE and EEEE,
/// and the field's pattern letter length is honored.
///
/// For the digit calendar fields,  such as M or MM, d or dd, yy or yyyy,
/// the field pattern length is ignored and the best match, which is defined
/// in date time patterns, will be returned without honor the field pattern
/// letter length in skeleton.
///
/// <P>
/// The calendar fields we support for interval formatting are:
/// year, month, date, day-of-week, am-pm, hour, hour-of-day, minute, second,
/// and millisecond.
/// (though we do not currently have specific intervalFormat date for skeletons
/// with seconds and millisecond).
/// Those calendar fields can be defined in the following order:
/// year >  month > date > hour (in day) >  minute > second > millisecond
///
/// The largest different calendar fields between 2 calendars is the
/// first different calendar field in above order.
///
/// For example: the largest different calendar fields between "Jan 10, 2007"
/// and "Feb 20, 2008" is year.
///
/// <P>
/// For other calendar fields, the compact interval formatting is not
/// supported. And the interval format will be fall back to fall-back
/// patterns, which is mostly "{date0} - {date1}".
///
/// <P>
/// There is a set of pre-defined static skeleton strings.
/// There are pre-defined interval patterns for those pre-defined skeletons
/// in locales' resource files.
/// For example, for a skeleton UDAT_YEAR_ABBR_MONTH_DAY, which is  &quot;yMMMd&quot;,
/// in  en_US, if the largest different calendar field between date1 and date2
/// is &quot;year&quot;, the date interval pattern  is &quot;MMM d, yyyy - MMM d, yyyy&quot;,
/// such as &quot;Jan 10, 2007 - Jan 10, 2008&quot;.
/// If the largest different calendar field between date1 and date2 is &quot;month&quot;,
/// the date interval pattern is &quot;MMM d - MMM d, yyyy&quot;,
/// such as &quot;Jan 10 - Feb 10, 2007&quot;.
/// If the largest different calendar field between date1 and date2 is &quot;day&quot;,
/// the date interval pattern is &quot;MMM d-d, yyyy&quot;, such as &quot;Jan 10-20, 2007&quot;.
///
/// For date skeleton, the interval patterns when year, or month, or date is
/// different are defined in resource files.
/// For time skeleton, the interval patterns when am/pm, or hour, or minute is
/// different are defined in resource files.
///
/// <P>
/// If a skeleton is not found in a locale's DateIntervalInfo, which means
/// the interval patterns for the skeleton is not defined in resource file,
/// the interval pattern will falls back to the interval "fallback" pattern
/// defined in resource file.
/// If the interval "fallback" pattern is not defined, the default fall-back
/// is "{date0} - {data1}".
///
/// <P>
/// For the combination of date and time,
/// The rule to generate interval patterns are:
/// <ol>
/// <li>
///   when the year, month, or day differs, falls back to fall-back
///   interval pattern, which mostly is the concatenate the two original
///   expressions with a separator between,
///   For example, interval pattern from "Jan 10, 2007 10:10 am"
///   to "Jan 11, 2007 10:10am" is
///   "Jan 10, 2007 10:10 am - Jan 11, 2007 10:10am"
/// </li>
/// <li>
///   otherwise, present the date followed by the range expression
///   for the time.
///   For example, interval pattern from "Jan 10, 2007 10:10 am"
///   to "Jan 10, 2007 11:10am" is "Jan 10, 2007 10:10 am - 11:10am"
/// </li>
/// </ol>
///
///
/// <P>
/// If two dates are the same, the interval pattern is the single date pattern.
/// For example, interval pattern from "Jan 10, 2007" to "Jan 10, 2007" is
/// "Jan 10, 2007".
///
/// Or if the presenting fields between 2 dates have the exact same values,
/// the interval pattern is the  single date pattern.
/// For example, if user only requests year and month,
/// the interval pattern from "Jan 10, 2007" to "Jan 20, 2007" is "Jan 2007".
///
/// <P>
/// DateIntervalFormat needs the following information for correct
/// formatting: time zone, calendar type, pattern, date format symbols,
/// and date interval patterns.
/// It can be instantiated in 2 ways:
/// <ol>
/// <li>
///   create an instance using default or given locale plus given skeleton.
///   Users are encouraged to created date interval formatter this way and
///   to use the pre-defined skeleton macros, such as
///   UDAT_YEAR_NUM_MONTH, which consists the calendar fields and
///   the format style.
/// </li>
/// <li>
///   create an instance using default or given locale plus given skeleton
///   plus a given DateIntervalInfo.
///   This factory method is for powerful users who want to provide their own
///   interval patterns.
///   Locale provides the timezone, calendar, and format symbols information.
///   Local plus skeleton provides full pattern information.
///   DateIntervalInfo provides the date interval patterns.
/// </li>
/// </ol>
///
/// <P>
/// For the calendar field pattern letter, such as G, y, M, d, a, h, H, m, s etc.
/// DateIntervalFormat uses the same syntax as that of
/// DateTime format.
///
/// <P>
/// Code Sample: general usage
/// <pre>
/// \code
///  // the date interval object which the DateIntervalFormat formats on
///  // and parses into
///  DateInterval*  dtInterval = new DateInterval(1000*3600*24, 1000*3600*24*2);
///  UErrorCode status = U_ZERO_ERROR;
///  DateIntervalFormat* dtIntervalFmt = DateIntervalFormat::createInstance(
///                          UDAT_YEAR_MONTH_DAY,
///                          Locale("en", "GB", ""), status);
///  UnicodeUnicodeString dateIntervalString;
///  FieldPosition pos = 0;
///  // formatting
///  dtIntervalFmt->format(dtInterval, dateIntervalUnicodeString, pos, status);
///  delete dtIntervalFmt;
/// \endcode
/// </pre>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateIntervalFormat {
    pub base: Format,
    /// The interval patterns for this locale.
    pub f_info: Ptr<DateIntervalInfo>,
    /// The DateFormat object used to format single pattern
    pub f_date_format: Ptr<SimpleDateFormat>,
    /// The 2 calendars with the from and to date.
    /// could re-use the calendar in fDateFormat,
    /// but keeping 2 calendars make it clear and clean.
    pub f_from_calendar: Ptr<Calendar>,
    pub f_to_calendar: Ptr<Calendar>,
    pub f_locale: Locale,
    /// Following are interval information relevant (locale) to this formatter.
    pub f_skeleton: UnicodeString,
    pub f_interval_patterns: [PatternInfo; DateIntervalInfo::IPI_MAX_INDEX as usize],
    /// Patterns for fallback formatting.
    pub f_date_pattern: Ptr<UnicodeString>,
    pub f_time_pattern: Ptr<UnicodeString>,
    pub f_date_time_format: Ptr<UnicodeString>,
    /// Other formatting information
    pub f_capitalization_context: UDisplayContext,
}

rt::derives!(DateIntervalFormat, base: Format);

/// This is for ICU internal use only. Please do not use.
/// Save the interval pattern information.
/// Interval pattern consists of 2 single date patterns and the separator.
/// For example, interval pattern "MMM d - MMM d, yyyy" consists
/// a single date pattern "MMM d", another single date pattern "MMM d, yyyy",
/// and a separator "-".
/// The pattern is divided into 2 parts. For above example,
/// the first part is "MMM d - ", and the second part is "MMM d, yyyy".
/// Also, the first date appears in an interval pattern could be
/// the earlier date or the later date.
/// And such information is saved in the interval pattern as well.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PatternInfo {
    pub first_part: UnicodeString,
    pub second_part: UnicodeString,
    /// Whether the first date in interval pattern is later date or not.
    /// Fallback format set the default ordering.
    /// And for a particular interval pattern, the order can be
    /// overridden by prefixing the interval pattern with "latestFirst:" or
    /// "earliestFirst:"
    /// For example, given 2 date, Jan 10, 2007 to Feb 10, 2007.
    /// if the fallback format is "{0} - {1}",
    /// and the pattern is "d MMM - d MMM yyyy", the interval format is
    /// "10 Jan - 10 Feb, 2007".
    /// If the pattern is "latestFirst:d MMM - d MMM yyyy",
    /// the interval format is "10 Feb - 10 Jan, 2007"
    pub later_date_first: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateIntervalFormatVtable {
    pub destroy: unsafe extern "C" fn(*mut DateIntervalFormat),
    pub delete: unsafe extern "C" fn(*mut DateIntervalFormat),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const DateIntervalFormat) -> *mut rt::c_void,
    pub eq: unsafe extern "C" fn(*const DateIntervalFormat, *const Format) -> bool,
    pub clone: unsafe extern "C" fn(*const DateIntervalFormat) -> *mut DateIntervalFormat,
    pub format: unsafe extern "C" fn(
        *const DateIntervalFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_2: unsafe extern "C" fn(
        *const DateIntervalFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse_object:
        unsafe extern "C" fn(*const DateIntervalFormat, *const UnicodeString, *mut Formattable, *mut ParsePosition),
    pub get_time_zone: unsafe extern "C" fn(*const DateIntervalFormat) -> *const TimeZone,
    pub adopt_time_zone: unsafe extern "C" fn(*mut DateIntervalFormat, *mut TimeZone),
    pub set_time_zone: unsafe extern "C" fn(*mut DateIntervalFormat, *const TimeZone),
    pub set_context: unsafe extern "C" fn(*mut DateIntervalFormat, UDisplayContext, *mut UErrorCode),
    pub get_context:
        unsafe extern "C" fn(*const DateIntervalFormat, UDisplayContextType, *mut UErrorCode) -> UDisplayContext,
}

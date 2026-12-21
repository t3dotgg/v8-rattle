// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File DATEFMT.H
//
// Modification History:
//
//   Date        Name        Description
//   02/19/97    aliu        Converted from java.
//   04/01/97    aliu        Added support for centuries.
//   07/23/98    stephen     JDK 1.2 sync
//   11/15/99    weiv        Added support for week of year/day of week formatting
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/datefmt.h

use crate::lib::third_party::icu::source::common::unicode::enumset::EnumSet;
use crate::lib::third_party::icu::source::common::unicode::parsepos::ParsePosition;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{UDisplayContext, UDisplayContextType};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::format::Format;
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::lib::third_party::icu::source::i18n::unicode::udat::UDateFormatBooleanAttribute;
use rt::{Place as _, Ptr, Text as _};

/// DateFormat is an abstract class for a family of classes that convert dates and
/// times from their internal representations to textual form and back again in a
/// language-independent manner. Converting from the internal representation (milliseconds
/// since midnight, January 1, 1970) to text is known as "formatting," and converting
/// from text to millis is known as "parsing."  We currently define only one concrete
/// subclass of DateFormat: SimpleDateFormat, which can handle pretty much all normal
/// date formatting and parsing actions.
/// <P>
/// DateFormat helps you to format and parse dates for any locale. Your code can
/// be completely independent of the locale conventions for months, days of the
/// week, or even the calendar format: lunar vs. solar.
/// <P>
/// To format a date for the current Locale, use one of the static factory
/// methods:
/// <pre>
/// \code
///     DateFormat* dfmt = DateFormat::createDateInstance();
///     UDate myDate = Calendar::getNow();
///     UnicodeString myString;
///     myString = dfmt->format( myDate, myString );
/// \endcode
/// </pre>
/// If you are formatting multiple numbers, it is more efficient to get the
/// format and use it multiple times so that the system doesn't have to fetch the
/// information about the local language and country conventions multiple times.
/// <pre>
/// \code
///     DateFormat* df = DateFormat::createDateInstance();
///     UnicodeString myString;
///     UDate myDateArr[] = { 0.0, 100000000.0, 2000000000.0 }; // test values
///     for (int32_t i = 0; i < 3; ++i) {
///         myString.remove();
///         cout << df->format( myDateArr[i], myString ) << endl;
///     }
/// \endcode
/// </pre>
/// To get specific fields of a date, you can use UFieldPosition to
/// get specific fields.
/// <pre>
/// \code
///     DateFormat* dfmt = DateFormat::createDateInstance();
///     FieldPosition pos(DateFormat::YEAR_FIELD);
///     UnicodeString myString;
///     myString = dfmt->format( myDate, myString );
///     cout << myString << endl;
///     cout << pos.getBeginIndex() << "," << pos. getEndIndex() << endl;
/// \endcode
/// </pre>
/// To format a date for a different Locale, specify it in the call to
/// createDateInstance().
/// <pre>
/// \code
///      DateFormat* df =
///          DateFormat::createDateInstance( DateFormat::SHORT, Locale::getFrance());
/// \endcode
/// </pre>
/// You can use a DateFormat to parse also.
/// <pre>
/// \code
///      UErrorCode status = U_ZERO_ERROR;
///      UDate myDate = df->parse(myString, status);
/// \endcode
/// </pre>
/// Use createDateInstance() to produce the normal date format for that country.
/// There are other static factory methods available. Use createTimeInstance()
/// to produce the normal time format for that country. Use createDateTimeInstance()
/// to produce a DateFormat that formats both date and time. You can pass in
/// different options to these factory methods to control the length of the
/// result; from SHORT to MEDIUM to LONG to FULL. The exact result depends on the
/// locale, but generally:
/// <ul type=round>
///  <li>   SHORT is completely numeric, such as 12/13/52 or 3:30pm
///  <li>   MEDIUM is longer, such as Jan 12, 1952
///  <li>   LONG is longer, such as January 12, 1952 or 3:30:32pm
///  <li>   FULL is pretty completely specified, such as
///         Tuesday, April 12, 1952 AD or 3:30:42pm PST.
/// </ul>
/// You can also set the time zone on the format if you wish. If you want even
/// more control over the format or parsing, (or want to give your users more
/// control), you can try casting the DateFormat you get from the factory methods
/// to a SimpleDateFormat. This will work for the majority of countries; just
/// remember to check getDynamicClassID() before carrying out the cast.
/// <P>
/// You can also use forms of the parse and format methods with ParsePosition and
/// FieldPosition to allow you to
/// <ul type=round>
///  <li>   Progressively parse through pieces of a string.
///  <li>   Align any particular field, or find out where it is for selection
///         on the screen.
/// </ul>
///
/// <p><em>User subclasses are not supported.</em> While clients may write
/// subclasses, such code will not necessarily work and will not be
/// guaranteed to work stably from release to release.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormat {
    pub base: Format,
    /// The calendar that DateFormat uses to produce the time field values needed
    /// to implement date/time formatting. Subclasses should generally initialize
    /// this to the default calendar for the locale associated with this DateFormat.
    /// @stable ICU 2.4
    pub f_calendar: Ptr<Calendar>,
    /// The number formatter that DateFormat uses to format numbers in dates and
    /// times. Subclasses should generally initialize this to the default number
    /// format for the locale associated with this DateFormat.
    /// @stable ICU 2.4
    pub f_number_format: Ptr<NumberFormat>,
    /// enum set of active boolean attributes for this instance
    pub f_bool_flags: EnumSet,
    pub f_capitalization_context: UDisplayContext,
}

rt::derives!(DateFormat, base: Format);

/// Constants for various style patterns. These reflect the order of items in
/// the DateTimePatterns resource. There are 4 time patterns, 4 date patterns,
/// the default date-time pattern, and 4 date-time patterns. Each block of 4 values
/// in the resource occurs in the order full, long, medium, short.
/// @stable ICU 2.4
pub type EStyle = i32;
impl DateFormat {
    pub const NONE: EStyle = -1;
    pub const FULL: EStyle = 0;
    pub const LONG: EStyle = 1;
    pub const MEDIUM: EStyle = 2;
    pub const SHORT: EStyle = 3;
    pub const DATE_OFFSET: EStyle = Self::SHORT + 1;
    // kFull   + DATE_OFFSET = 4
    // kLong   + DATE_OFFSET = 5
    // kMedium + DATE_OFFSET = 6
    // kShort  + DATE_OFFSET = 7

    pub const DATE_TIME: EStyle = 8;
    // Default DateTime

    pub const DATE_TIME_OFFSET: EStyle = Self::DATE_TIME + 1;
    // kFull   + DATE_TIME_OFFSET = 9
    // kLong   + DATE_TIME_OFFSET = 10
    // kMedium + DATE_TIME_OFFSET = 11
    // kShort  + DATE_TIME_OFFSET = 12

    /// relative dates
    pub const RELATIVE: EStyle = 1 << 7;
    pub const FULL_RELATIVE: EStyle = Self::FULL | Self::RELATIVE;
    pub const LONG_RELATIVE: EStyle = Self::LONG | Self::RELATIVE;
    pub const MEDIUM_RELATIVE: EStyle = Self::MEDIUM | Self::RELATIVE;
    pub const SHORT_RELATIVE: EStyle = Self::SHORT | Self::RELATIVE;
    pub const DEFAULT: EStyle = Self::MEDIUM;
    /// These constants are provided for backwards compatibility only.
    /// Please use the C++ style constants defined above.
    pub const E_STYLE_FULL: EStyle = Self::FULL;
    pub const E_STYLE_LONG: EStyle = Self::LONG;
    pub const E_STYLE_MEDIUM: EStyle = Self::MEDIUM;
    pub const E_STYLE_SHORT: EStyle = Self::SHORT;
    pub const E_STYLE_DEFAULT: EStyle = Self::DEFAULT;
    pub const E_STYLE_DATE_OFFSET: EStyle = Self::DATE_OFFSET;
    pub const E_STYLE_NONE: EStyle = Self::NONE;
    pub const E_STYLE_DATE_TIME: EStyle = Self::DATE_TIME;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateFormatVtable {
    pub destroy: unsafe extern "C" fn(*mut DateFormat),
    pub delete: unsafe extern "C" fn(*mut DateFormat),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const DateFormat) -> *mut rt::c_void,
    pub eq: unsafe extern "C" fn(*const DateFormat, *const Format) -> bool,
    pub clone: unsafe extern "C" fn(*const DateFormat) -> *mut DateFormat,
    pub format: unsafe extern "C" fn(
        *const DateFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_2: unsafe extern "C" fn(
        *const DateFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse_object:
        unsafe extern "C" fn(*const DateFormat, *const UnicodeString, *mut Formattable, *mut ParsePosition),
    pub format_3: unsafe extern "C" fn(
        *const DateFormat,
        *mut Calendar,
        *mut UnicodeString,
        *mut FieldPosition,
    ) -> *mut UnicodeString,
    pub format_4: unsafe extern "C" fn(
        *const DateFormat,
        *mut Calendar,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse: unsafe extern "C" fn(*const DateFormat, *const UnicodeString, *mut UErrorCode) -> f64,
    pub parse_2: unsafe extern "C" fn(*const DateFormat, *const UnicodeString, *mut Calendar, *mut ParsePosition),
    pub is_lenient: unsafe extern "C" fn(*const DateFormat) -> i8,
    pub set_lenient: unsafe extern "C" fn(*mut DateFormat, i8),
    pub is_calendar_lenient: unsafe extern "C" fn(*const DateFormat) -> i8,
    pub set_calendar_lenient: unsafe extern "C" fn(*mut DateFormat, i8),
    pub get_calendar: unsafe extern "C" fn(*const DateFormat) -> *const Calendar,
    pub adopt_calendar: unsafe extern "C" fn(*mut DateFormat, *mut Calendar),
    pub set_calendar: unsafe extern "C" fn(*mut DateFormat, *const Calendar),
    pub get_number_format: unsafe extern "C" fn(*const DateFormat) -> *const NumberFormat,
    pub adopt_number_format: unsafe extern "C" fn(*mut DateFormat, *mut NumberFormat),
    pub set_number_format: unsafe extern "C" fn(*mut DateFormat, *const NumberFormat),
    pub get_time_zone: unsafe extern "C" fn(*const DateFormat) -> *const TimeZone,
    pub adopt_time_zone: unsafe extern "C" fn(*mut DateFormat, *mut TimeZone),
    pub set_time_zone: unsafe extern "C" fn(*mut DateFormat, *const TimeZone),
    pub set_context: unsafe extern "C" fn(*mut DateFormat, UDisplayContext, *mut UErrorCode),
    pub get_context: unsafe extern "C" fn(*const DateFormat, UDisplayContextType, *mut UErrorCode) -> UDisplayContext,
    pub set_boolean_attribute:
        unsafe extern "C" fn(*mut DateFormat, UDateFormatBooleanAttribute, i8, *mut UErrorCode) -> *mut DateFormat,
    pub get_boolean_attribute:
        unsafe extern "C" fn(*const DateFormat, UDateFormatBooleanAttribute, *mut UErrorCode) -> i8,
}

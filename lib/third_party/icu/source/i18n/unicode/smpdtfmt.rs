// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// Copyright (C) 1997-2016, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// File SMPDTFMT.H
//
// Modification History:
//
//   Date        Name        Description
//   02/19/97    aliu        Converted from java.
//   07/09/97    helena      Make ParsePosition into a class.
//   07/21/98    stephen     Added GMT_PLUS, GMT_MINUS
//                            Changed setTwoDigitStartDate to set2DigitYearStart
//                            Changed getTwoDigitStartDate to get2DigitYearStart
//                            Removed subParseLong
//                            Removed getZoneIndex (added in DateFormatSymbols)
//   06/14/99    stephen     Removed fgTimeZoneDataSuffix
//   10/14/99    aliu        Updated class doc to describe 2-digit year parsing
//                           {j28 4182066}.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/smpdtfmt.h

use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::parsepos::ParsePosition;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{UDisplayContext, UDisplayContextType};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::datefmt::DateFormat;
use crate::lib::third_party::icu::source::i18n::unicode::dtfmtsym::DateFormatSymbols;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::format::Format;
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::lib::third_party::icu::source::i18n::unicode::tzfmt::TimeZoneFormat;
use crate::lib::third_party::icu::source::i18n::unicode::udat::UDateFormatBooleanAttribute;
use crate::opaque::{SharedNumberFormat, SimpleNumberFormatter};

/// *
///
/// SimpleDateFormat is a concrete class for formatting and parsing dates in a
/// language-independent manner. It allows for formatting (millis -> text),
/// parsing (text -> millis), and normalization. Formats/Parses a date or time,
/// which is the standard milliseconds since 24:00 GMT, Jan 1, 1970.
/// <P>
/// Clients are encouraged to create a date-time formatter using DateFormat::getInstance(),
/// getDateInstance(), getDateInstance(), or getDateTimeInstance() rather than
/// explicitly constructing an instance of SimpleDateFormat.  This way, the client
/// is guaranteed to get an appropriate formatting pattern for whatever locale the
/// program is running in.  If the client needs more control, they should consider using
/// DateFormat::createInstanceForSkeleton().  However, if the client needs something more unusual than
/// the default patterns in the locales, he can construct a SimpleDateFormat directly
/// and give it an appropriate pattern (or use one of the factory methods on DateFormat
/// and modify the pattern after the fact with toPattern() and applyPattern().
///
/// <p><strong>Date and Time Patterns:</strong></p>
///
/// <p>Date and time formats are specified by <em>date and time pattern</em> strings.
/// The full syntax for date and time patterns can be found at
/// <a href="https://unicode.org/reports/tr35/tr35-dates.html#Date_Format_Patterns">https://unicode.org/reports/tr35/tr35-dates.html#Date_Format_Patterns</a>.
///
/// Within date and time pattern strings, all unquoted ASCII letters [A-Za-z] are reserved
/// as pattern letters representing calendar fields. Some of the most commonly used pattern letters are:</p>
///
/// <table border="1">
///    <tr>
///        <th style="text-align: center">Sym.</th>
///        <th style="text-align: center">No.</th>
///        <th>Example</th>
///        <th>Description</th>
///    </tr>
///    <tr>
///        <td style="text-align: center">G</td>
///        <td style="text-align: center">1..3</td>
///        <td>AD</td>
///        <td>Era - Replaced with the Era string for the current date. One to three letters for the
///        abbreviated form, four letters for the long (wide) form, five for the narrow form.</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">y</td>
///        <td style="text-align: center">1..n</td>
///        <td>1996</td>
///        <td>Year. Normally the length specifies the padding, but for two letters it also specifies the maximum
///        length. Example:<div style="text-align: center">
///            <center>
///            <table border="1" cellpadding="2" cellspacing="0">
///                <tr>
///                    <th>Year</th>
///                    <th style="text-align: right">y</th>
///                    <th style="text-align: right">yy</th>
///                    <th style="text-align: right">yyy</th>
///                    <th style="text-align: right">yyyy</th>
///                    <th style="text-align: right">yyyyy</th>
///                </tr>
///                <tr>
///                    <td>AD 1</td>
///                    <td style="text-align: right">1</td>
///                    <td style="text-align: right">01</td>
///                    <td style="text-align: right">001</td>
///                    <td style="text-align: right">0001</td>
///                    <td style="text-align: right">00001</td>
///                </tr>
///                <tr>
///                    <td>AD 12</td>
///                    <td style="text-align: right">12</td>
///                    <td style="text-align: right">12</td>
///                    <td style="text-align: right">012</td>
///                    <td style="text-align: right">0012</td>
///                    <td style="text-align: right">00012</td>
///                </tr>
///                <tr>
///                    <td>AD 123</td>
///                    <td style="text-align: right">123</td>
///                    <td style="text-align: right">23</td>
///                    <td style="text-align: right">123</td>
///                    <td style="text-align: right">0123</td>
///                    <td style="text-align: right">00123</td>
///                </tr>
///                <tr>
///                    <td>AD 1234</td>
///                    <td style="text-align: right">1234</td>
///                    <td style="text-align: right">34</td>
///                    <td style="text-align: right">1234</td>
///                    <td style="text-align: right">1234</td>
///                    <td style="text-align: right">01234</td>
///                </tr>
///                <tr>
///                    <td>AD 12345</td>
///                    <td style="text-align: right">12345</td>
///                    <td style="text-align: right">45</td>
///                    <td style="text-align: right">12345</td>
///                    <td style="text-align: right">12345</td>
///                    <td style="text-align: right">12345</td>
///                </tr>
///            </table>
///            </center></div>
///        </td>
///    </tr>
///    <tr>
///        <td rowspan="3" style="text-align: center">Q</td>
///        <td style="text-align: center">1..2</td>
///        <td>02</td>
///        <td rowspan="3">Quarter - Use one or two for the numerical quarter, three for the abbreviation, or four
///        for the full (wide) name (five for the narrow name is not yet supported).</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">3</td>
///        <td>Q2</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">4</td>
///        <td>2nd quarter</td>
///    </tr>
///    <tr>
///        <td rowspan="4" style="text-align: center">M</td>
///        <td style="text-align: center">1..2</td>
///        <td>09</td>
///        <td rowspan="4">Month - Use one or two for the numerical month, three for the abbreviation, four for
///        the full (wide) name, or five for the narrow name. With two ("MM"), the month number is zero-padded
///        if necessary (e.g. "08").</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">3</td>
///        <td>Sep</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">4</td>
///        <td>September</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">5</td>
///        <td>S</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">d</td>
///        <td style="text-align: center">1..2</td>
///        <td>1</td>
///        <td>Date - Day of the month. Use "d" to show the minimum number of digits, or "dd" to always show
///        two digits (zero-padding if necessary, e.g. "08").</td>
///    </tr>
///    <tr>
///        <td rowspan="4" style="text-align: center">E</td>
///        <td style="text-align: center">1..3</td>
///        <td>Tue</td>
///        <td rowspan="4">Day of week - Use one through three letters for the short day, four for the full (wide) name,
///        five for the narrow name, or six for the short name.</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">4</td>
///        <td>Tuesday</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">5</td>
///        <td>T</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">6</td>
///        <td>Tu</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">a</td>
///        <td style="text-align: center">1</td>
///        <td>AM</td>
///        <td>AM or PM</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">h</td>
///        <td style="text-align: center">1..2</td>
///        <td>11</td>
///        <td>Hour [1-12]. When used in skeleton data or in a skeleton passed in an API for flexible data pattern
///        generation, it should match the 12-hour-cycle format preferred by the locale (h or K); it should not match
///        a 24-hour-cycle format (H or k). Use hh for zero padding.</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">H</td>
///        <td style="text-align: center">1..2</td>
///        <td>13</td>
///        <td>Hour [0-23]. When used in skeleton data or in a skeleton passed in an API for flexible data pattern
///        generation, it should match the 24-hour-cycle format preferred by the locale (H or k); it should not match a
///        12-hour-cycle format (h or K). Use HH for zero padding.</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">m</td>
///        <td style="text-align: center">1..2</td>
///        <td>59</td>
///        <td>Minute. Use "m" to show the minimum number of digits, or "mm" to always show two digits
///        (zero-padding if necessary, e.g. "08")..</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">s</td>
///        <td style="text-align: center">1..2</td>
///        <td>12</td>
///        <td>Second. Use "s" to show the minimum number of digits, or "ss" to always show two digits
///        (zero-padding if necessary, e.g. "08").</td>
///    </tr>
///    <tr>
///        <td rowspan="2" style="text-align: center">z</td>
///        <td style="text-align: center">1..3</td>
///        <td>PDT</td>
///        <td>Time zone.  The <i>short specific non-location format</i>.
///        Where that is unavailable, falls back to the <i>short localized GMT format</i> ("O").</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">4</td>
///        <td>Pacific Daylight Time</td>
///        <td>The <i>long specific non-location format</i>.
///        Where that is unavailable, falls back to the <i>long localized GMT format</i> ("OOOO").</td>
///    </tr>
///    <tr>
///        <td rowspan="2" style="text-align: center">v</td>
///        <td style="text-align: center">1</td>
///        <td>PT</td>
///        <td>Time zone. The <i>short generic non-location format</i>.
///        Where that is unavailable, falls back to the <i>generic location format</i> ("VVVV"),
///        then the <i>short localized GMT format</i> as the final fallback.</td>
///    </tr>
///    <tr>
///        <td style="text-align: center">4</td>
///        <td>Pacific Time</td>
///        <td>The <i>long generic non-location format</i>.
///        Where that is unavailable, falls back to <i>generic location format</i> ("VVVV").
///    </tr>
/// </table>
///
/// <P>
/// Any characters in the pattern that are not in the ranges of ['a'..'z'] and
/// ['A'..'Z'] will be treated as quoted text. For instance, characters
/// like ':', '.', ' ', '#' and '@' will appear in the resulting time text
/// even they are not embraced within single quotes.
/// <P>
/// A pattern containing any invalid pattern letter will result in a failing
/// UErrorCode result during formatting or parsing.
/// <P>
/// Examples using the US locale:
/// <pre>
/// \code
///   Format Pattern                         Result
///   --------------                         -------
///   "yyyy.MM.dd G 'at' HH:mm:ss vvvv" ->>  1996.07.10 AD at 15:08:56 Pacific Time
///   "EEE, MMM d, ''yy"                ->>  Wed, July 10, '96
///   "h:mm a"                          ->>  12:08 PM
///   "hh 'o''clock' a, zzzz"           ->>  12 o'clock PM, Pacific Daylight Time
///   "K:mm a, vvv"                     ->>  0:00 PM, PT
///   "yyyyy.MMMMM.dd GGG hh:mm aaa"    ->>  1996.July.10 AD 12:08 PM
/// \endcode
/// </pre>
/// Code Sample:
/// <pre>
/// \code
///    UErrorCode success = U_ZERO_ERROR;
///    SimpleTimeZone* pdt = new SimpleTimeZone(-8 * 60 * 60 * 1000, "PST");
///    pdt->setStartRule( Calendar::APRIL, 1, Calendar::SUNDAY, 2*60*60*1000);
///    pdt->setEndRule( Calendar::OCTOBER, -1, Calendar::SUNDAY, 2*60*60*1000);
///
///    // Format the current time.
///    SimpleDateFormat* formatter
///        = new SimpleDateFormat ("yyyy.MM.dd G 'at' hh:mm:ss a zzz", success );
///    GregorianCalendar cal(success);
///    UDate currentTime_1 = cal.getTime(success);
///    FieldPosition fp(FieldPosition::DONT_CARE);
///    UnicodeString dateString;
///    formatter->format( currentTime_1, dateString, fp );
///    cout << "result: " << dateString << endl;
///
///    // Parse the previous string back into a Date.
///    ParsePosition pp(0);
///    UDate currentTime_2 = formatter->parse(dateString, pp );
/// \endcode
/// </pre>
/// In the above example, the time value "currentTime_2" obtained from parsing
/// will be equal to currentTime_1. However, they may not be equal if the am/pm
/// marker 'a' is left out from the format pattern while the "hour in am/pm"
/// pattern symbol is used. This information loss can happen when formatting the
/// time in PM.
///
/// <p>
/// When parsing a date string using the abbreviated year pattern ("y" or "yy"),
/// SimpleDateFormat must interpret the abbreviated year
/// relative to some century.  It does this by adjusting dates to be
/// within 80 years before and 20 years after the time the SimpleDateFormat
/// instance is created. For example, using a pattern of "MM/dd/yy" and a
/// SimpleDateFormat instance created on Jan 1, 1997,  the string
/// "01/11/12" would be interpreted as Jan 11, 2012 while the string "05/04/64"
/// would be interpreted as May 4, 1964.
/// During parsing, only strings consisting of exactly two digits, as defined by
/// <code>Unicode::isDigit()</code>, will be parsed into the default century.
/// Any other numeric string, such as a one digit string, a three or more digit
/// string, or a two digit string that isn't all digits (for example, "-1"), is
/// interpreted literally.  So "01/02/3" or "01/02/003" are parsed (for the
/// Gregorian calendar), using the same pattern, as Jan 2, 3 AD.  Likewise (but
/// only in lenient parse mode, the default) "01/02/-3" is parsed as Jan 2, 4 BC.
///
/// <p>
/// If the year pattern has more than two 'y' characters, the year is
/// interpreted literally, regardless of the number of digits.  So using the
/// pattern "MM/dd/yyyy", "01/11/12" parses to Jan 11, 12 A.D.
///
/// <p>
/// When numeric fields abut one another directly, with no intervening delimiter
/// characters, they constitute a run of abutting numeric fields.  Such runs are
/// parsed specially.  For example, the format "HHmmss" parses the input text
/// "123456" to 12:34:56, parses the input text "12345" to 1:23:45, and fails to
/// parse "1234".  In other words, the leftmost field of the run is flexible,
/// while the others keep a fixed width.  If the parse fails anywhere in the run,
/// then the leftmost field is shortened by one character, and the entire run is
/// parsed again. This is repeated until either the parse succeeds or the
/// leftmost field is one character in length.  If the parse still fails at that
/// point, the parse of the run fails.
///
/// <P>
/// For time zones that have no names, SimpleDateFormat uses strings GMT+hours:minutes or
/// GMT-hours:minutes.
/// <P>
/// The calendar defines what is the first day of the week, the first week of the
/// year, whether hours are zero based or not (0 vs 12 or 24), and the timezone.
/// There is one common number format to handle all the numbers; the digit count
/// is handled programmatically according to the pattern.
///
/// <p><em>User subclasses are not supported.</em> While clients may write
/// subclasses, such code will not necessarily work and will not be
/// guaranteed to work stably from release to release.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleDateFormat {
    pub base: DateFormat,
    /// *
    /// The formatting pattern for this formatter.
    pub f_pattern: UnicodeString,
    /// *
    /// The numbering system override for dates.
    pub f_date_override: UnicodeString,
    /// *
    /// The numbering system override for times.
    pub f_time_override: UnicodeString,
    /// *
    /// The original locale used (for reloading symbols)
    pub f_locale: Locale,
    /// *
    /// A pointer to an object containing the strings to use in formatting (e.g.,
    /// month and day names, AM and PM strings, time zone names, etc.)
    /// Owned
    pub f_symbols: *mut DateFormatSymbols,
    /// *
    /// The time zone formatter
    pub f_time_zone_format: *mut TimeZoneFormat,
    /// *
    /// If dates have ambiguous years, we map them into the century starting
    /// at defaultCenturyStart, which may be any date.  If defaultCenturyStart is
    /// set to SYSTEM_DEFAULT_CENTURY, which it is by default, then the system
    /// values are used.  The instance values defaultCenturyStart and
    /// defaultCenturyStartYear are only used if explicitly set by the user
    /// through the API method parseAmbiguousDatesAsAfter().
    pub f_default_century_start: f64,
    pub f_has_minute: i8,
    pub f_has_second: i8,
    /// pattern contains the Han year character \u5E74
    pub f_has_han_year_char: i8,
    /// *
    /// See documentation for defaultCenturyStart.
    /// /
    /// transient
    pub f_default_century_start_year: i32,
    /// *
    /// The number format in use for each date field. nullptr means fall back
    /// to fNumberFormat in DateFormat.
    pub f_shared_number_formatters: *mut *const SharedNumberFormat,
    /// *
    /// Number formatter pre-allocated for fast performance
    ///
    /// This references the decimal symbols from fNumberFormatter if it is an instance
    /// of DecimalFormat (and is otherwise null). This should always be cleaned up before
    /// destroying fNumberFormatter.
    pub f_simple_number_formatter: *const SimpleNumberFormatter,
    pub f_have_default_century: i8,
    pub f_capitalization_brk_iter: *const BreakIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleDateFormatVtable {
    pub destroy: unsafe extern "C" fn(*mut SimpleDateFormat),
    pub delete: unsafe extern "C" fn(*mut SimpleDateFormat),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const SimpleDateFormat) -> *mut rt::c_void,
    pub eq: unsafe extern "C" fn(*const SimpleDateFormat, *const Format) -> bool,
    pub clone: unsafe extern "C" fn(*const SimpleDateFormat) -> *mut SimpleDateFormat,
    pub format: unsafe extern "C" fn(
        *const SimpleDateFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_2: unsafe extern "C" fn(
        *const SimpleDateFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse_object:
        unsafe extern "C" fn(*const SimpleDateFormat, *const UnicodeString, *mut Formattable, *mut ParsePosition),
    pub format_3: unsafe extern "C" fn(
        *const SimpleDateFormat,
        *mut Calendar,
        *mut UnicodeString,
        *mut FieldPosition,
    ) -> *mut UnicodeString,
    pub format_4: unsafe extern "C" fn(
        *const SimpleDateFormat,
        *mut Calendar,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse: unsafe extern "C" fn(*const SimpleDateFormat, *const UnicodeString, *mut UErrorCode) -> f64,
    pub parse_2: unsafe extern "C" fn(*const SimpleDateFormat, *const UnicodeString, *mut Calendar, *mut ParsePosition),
    pub is_lenient: unsafe extern "C" fn(*const SimpleDateFormat) -> i8,
    pub set_lenient: unsafe extern "C" fn(*mut SimpleDateFormat, i8),
    pub is_calendar_lenient: unsafe extern "C" fn(*const SimpleDateFormat) -> i8,
    pub set_calendar_lenient: unsafe extern "C" fn(*mut SimpleDateFormat, i8),
    pub get_calendar: unsafe extern "C" fn(*const SimpleDateFormat) -> *const Calendar,
    pub adopt_calendar: unsafe extern "C" fn(*mut SimpleDateFormat, *mut Calendar),
    pub set_calendar: unsafe extern "C" fn(*mut SimpleDateFormat, *const Calendar),
    pub get_number_format: unsafe extern "C" fn(*const SimpleDateFormat) -> *const NumberFormat,
    pub adopt_number_format: unsafe extern "C" fn(*mut SimpleDateFormat, *mut NumberFormat),
    pub set_number_format: unsafe extern "C" fn(*mut SimpleDateFormat, *const NumberFormat),
    pub get_time_zone: unsafe extern "C" fn(*const SimpleDateFormat) -> *const TimeZone,
    pub adopt_time_zone: unsafe extern "C" fn(*mut SimpleDateFormat, *mut TimeZone),
    pub set_time_zone: unsafe extern "C" fn(*mut SimpleDateFormat, *const TimeZone),
    pub set_context: unsafe extern "C" fn(*mut SimpleDateFormat, UDisplayContext, *mut UErrorCode),
    pub get_context:
        unsafe extern "C" fn(*const SimpleDateFormat, UDisplayContextType, *mut UErrorCode) -> UDisplayContext,
    pub set_boolean_attribute: unsafe extern "C" fn(
        *mut SimpleDateFormat,
        UDateFormatBooleanAttribute,
        i8,
        *mut UErrorCode,
    ) -> *mut DateFormat,
    pub get_boolean_attribute:
        unsafe extern "C" fn(*const SimpleDateFormat, UDateFormatBooleanAttribute, *mut UErrorCode) -> i8,
    pub set2_digit_year_start: unsafe extern "C" fn(*mut SimpleDateFormat, f64, *mut UErrorCode),
    pub to_pattern: unsafe extern "C" fn(*const SimpleDateFormat, *mut UnicodeString) -> *mut UnicodeString,
    pub to_localized_pattern:
        unsafe extern "C" fn(*const SimpleDateFormat, *mut UnicodeString, *mut UErrorCode) -> *mut UnicodeString,
    pub apply_pattern: unsafe extern "C" fn(*mut SimpleDateFormat, *const UnicodeString),
    pub apply_localized_pattern: unsafe extern "C" fn(*mut SimpleDateFormat, *const UnicodeString, *mut UErrorCode),
    pub get_date_format_symbols: unsafe extern "C" fn(*const SimpleDateFormat) -> *const DateFormatSymbols,
    pub adopt_date_format_symbols: unsafe extern "C" fn(*mut SimpleDateFormat, *mut DateFormatSymbols),
    pub set_date_format_symbols: unsafe extern "C" fn(*mut SimpleDateFormat, *const DateFormatSymbols),
    pub adopt_time_zone_format: unsafe extern "C" fn(*mut SimpleDateFormat, *mut TimeZoneFormat),
    pub set_time_zone_format: unsafe extern "C" fn(*mut SimpleDateFormat, *const TimeZoneFormat),
    pub get_time_zone_format: unsafe extern "C" fn(*const SimpleDateFormat) -> *const TimeZoneFormat,
}

// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
// Copyright (C) 1997-2016, International Business Machines Corporation and others.
// All Rights Reserved.
// *******************************************************************************
//
// File NUMFMT.H
//
// Modification History:
//
//   Date        Name        Description
//   02/19/97    aliu        Converted from java.
//   03/18/97    clhuang     Updated per C++ implementation.
//   04/17/97    aliu        Changed DigitCount to int per code review.
//    07/20/98    stephen        JDK 1.2 sync up. Added scientific support.
//                            Changed naming conventions to match C++ guidelines
//                            Deprecated Java style constants (eg, INTEGER_FIELD)
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/numfmt.h

use crate::lib::third_party::icu::source::common::unicode::parsepos::ParsePosition;
use crate::lib::third_party::icu::source::common::unicode::stringpiece::StringPiece;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::{UDisplayContext, UDisplayContextType};
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::curramt::CurrencyAmount;
use crate::lib::third_party::icu::source::i18n::unicode::fieldpos::FieldPosition;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::format::Format;
use crate::lib::third_party::icu::source::i18n::unicode::fpositer::FieldPositionIterator;
use crate::opaque::DecimalQuantity;

/// *
/// <p><strong>IMPORTANT:</strong> New users are strongly encouraged to see if
/// numberformatter.h fits their use case.  Although not deprecated, this header
/// is provided for backwards compatibility only.
///
/// Abstract base class for all number formats.  Provides interface for
/// formatting and parsing a number.  Also provides methods for
/// determining which locales have number formats, and what their names
/// are.
///
/// \headerfile unicode/numfmt.h "unicode/numfmt.h"
/// <P>
/// NumberFormat helps you to format and parse numbers for any locale.
/// Your code can be completely independent of the locale conventions
/// for decimal points, thousands-separators, or even the particular
/// decimal digits used, or whether the number format is even decimal.
/// <P>
/// To format a number for the current Locale, use one of the static
/// factory methods:
/// \code
///   #include <iostream>
///   #include "unicode/numfmt.h"
///   #include "unicode/unistr.h"
///   #include "unicode/ustream.h"
///   using namespace std;
///
///   int main() {
///       double myNumber = 7.0;
///       UnicodeString myString;
///       UErrorCode success = U_ZERO_ERROR;
///       NumberFormat* nf = NumberFormat::createInstance(success);
///       nf->format(myNumber, myString);
///       cout << " Example 1: " << myString << endl;
///   }
/// \endcode
/// Note that there are additional factory methods within subclasses of
/// NumberFormat.
/// <P>
/// If you are formatting multiple numbers, it is more efficient to get
/// the format and use it multiple times so that the system doesn't
/// have to fetch the information about the local language and country
/// conventions multiple times.
/// \code
///    UnicodeString myString;
///    UErrorCode success = U_ZERO_ERROR;
///    NumberFormat *nf = NumberFormat::createInstance( success );
///    for (int32_t number: {123, 3333, -1234567}) {
///        nf->format(number, myString);
///        myString += "; ";
///    }
///    cout << " Example 2: " << myString << endl;
/// \endcode
/// To format a number for a different Locale, specify it in the
/// call to \c createInstance().
/// \code
///    nf = NumberFormat::createInstance(Locale::getFrench(), success);
/// \endcode
/// You can use a \c NumberFormat to parse also.
/// \code
///   UErrorCode success;
///   Formattable result(-999);  // initialized with error code
///   nf->parse(myString, result, success);
/// \endcode
/// Use \c createInstance() to get the normal number format for a \c Locale.
/// There are other static factory methods available.  Use \c createCurrencyInstance()
/// to get the currency number format for that country.  Use \c createPercentInstance()
/// to get a format for displaying percentages. With this format, a
/// fraction from 0.53 is displayed as 53%.
/// <P>
/// The type of number formatting can be specified by passing a 'style' parameter to \c createInstance().
/// For example, use\n
/// \c createInstance(locale, UNUM_DECIMAL, errorCode) to get the normal number format,\n
/// \c createInstance(locale, UNUM_PERCENT, errorCode) to get a format for displaying percentage,\n
/// \c createInstance(locale, UNUM_SCIENTIFIC, errorCode) to get a format for displaying scientific number,\n
/// \c createInstance(locale, UNUM_CURRENCY, errorCode) to get the currency number format,
/// in which the currency is represented by its symbol, for example, "$3.00".\n
/// \c createInstance(locale, UNUM_CURRENCY_ISO, errorCode)  to get the currency number format,
/// in which the currency is represented by its ISO code, for example "USD3.00".\n
/// \c createInstance(locale, UNUM_CURRENCY_PLURAL, errorCode) to get the currency number format,
/// in which the currency is represented by its full name in plural format,
/// for example, "3.00 US dollars" or "1.00 US dollar".
/// <P>
/// You can also control the display of numbers with such methods as
/// \c getMinimumFractionDigits().  If you want even more control over the
/// format or parsing, or want to give your users more control, you can
/// try dynamic_casting the \c NumberFormat you get from the factory methods to a
/// \c DecimalFormat. This will work for the vast majority of
/// countries; just remember to test for nullptr in case you
/// encounter an unusual one.
/// <P>
/// You can also use forms of the parse and format methods with
/// \c ParsePosition and \c FieldPosition to allow you to:
/// <ul type=round>
///  <li>(a) progressively parse through pieces of a string.
///  <li>(b) align the decimal point and other areas.
/// </ul>
/// For example, you can align numbers in two ways.
/// <P>
/// If you are using a monospaced font with spacing for alignment, you
/// can pass the \c FieldPosition in your format call, with field =
/// \c UNUM_INTEGER_FIELD. On output, \c getEndIndex will be set to the offset
/// between the last character of the integer and the decimal. Add
/// (desiredSpaceCount - getEndIndex) spaces at the front of the
/// string.
/// <P>
/// If you are using proportional fonts, instead of padding with
/// spaces, measure the width of the string in pixels from the start to
/// getEndIndex.  Then move the pen by (desiredPixelWidth -
/// widthToAlignmentPoint) before drawing the text.  It also works
/// where there is no decimal, but possibly additional characters at
/// the end, e.g. with parentheses in negative numbers: "(12)" for -12.
/// <p>
/// <em>User subclasses are not supported.</em> While clients may write
/// subclasses, such code will not necessarily work and will not be
/// guaranteed to work stably from release to release.
///
/// @stable ICU 2.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormat {
    pub base: Format,
    pub fGroupingUsed: i8,
    pub fMaxIntegerDigits: i32,
    pub fMinIntegerDigits: i32,
    pub fMaxFractionDigits: i32,
    pub fMinFractionDigits: i32,
    pub fParseIntegerOnly: i8,
    /// true => lenient parse is enabled
    pub fLenient: i8,
    /// ISO currency code
    pub fCurrency: [u16; 4],
    pub fCapitalizationContext: UDisplayContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberFormat_vtable {
    pub destroy: unsafe extern "C" fn(*mut NumberFormat),
    pub delete: unsafe extern "C" fn(*mut NumberFormat),
    pub getDynamicClassID: unsafe extern "C" fn(*const NumberFormat) -> *mut rt::c_void,
    pub op_eq: unsafe extern "C" fn(*const NumberFormat, *const Format) -> bool,
    pub clone: unsafe extern "C" fn(*const NumberFormat) -> *mut NumberFormat,
    pub format: unsafe extern "C" fn(
        *const NumberFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_2: unsafe extern "C" fn(
        *const NumberFormat,
        *const Formattable,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parseObject:
        unsafe extern "C" fn(*const NumberFormat, *const UnicodeString, *mut Formattable, *mut ParsePosition),
    pub format_3:
        unsafe extern "C" fn(*const NumberFormat, f64, *mut UnicodeString, *mut FieldPosition) -> *mut UnicodeString,
    pub format_4: unsafe extern "C" fn(
        *const NumberFormat,
        f64,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_5: unsafe extern "C" fn(
        *const NumberFormat,
        f64,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_6:
        unsafe extern "C" fn(*const NumberFormat, i32, *mut UnicodeString, *mut FieldPosition) -> *mut UnicodeString,
    pub format_7: unsafe extern "C" fn(
        *const NumberFormat,
        i32,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_8: unsafe extern "C" fn(
        *const NumberFormat,
        i32,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_9:
        unsafe extern "C" fn(*const NumberFormat, isize, *mut UnicodeString, *mut FieldPosition) -> *mut UnicodeString,
    pub format_10: unsafe extern "C" fn(
        *const NumberFormat,
        isize,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_11: unsafe extern "C" fn(
        *const NumberFormat,
        isize,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_12: unsafe extern "C" fn(
        *const NumberFormat,
        StringPiece,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_13: unsafe extern "C" fn(
        *const NumberFormat,
        *const DecimalQuantity,
        *mut UnicodeString,
        *mut FieldPositionIterator,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub format_14: unsafe extern "C" fn(
        *const NumberFormat,
        *const DecimalQuantity,
        *mut UnicodeString,
        *mut FieldPosition,
        *mut UErrorCode,
    ) -> *mut UnicodeString,
    pub parse: unsafe extern "C" fn(*const NumberFormat, *const UnicodeString, *mut Formattable, *mut ParsePosition),
    pub parse_2: unsafe extern "C" fn(*const NumberFormat, *const UnicodeString, *mut Formattable, *mut UErrorCode),
    pub parseCurrency:
        unsafe extern "C" fn(*const NumberFormat, *const UnicodeString, *mut ParsePosition) -> *mut CurrencyAmount,
    pub setParseIntegerOnly: unsafe extern "C" fn(*mut NumberFormat, i8),
    pub setLenient: unsafe extern "C" fn(*mut NumberFormat, i8),
    pub isLenient: unsafe extern "C" fn(*const NumberFormat) -> i8,
    pub setGroupingUsed: unsafe extern "C" fn(*mut NumberFormat, i8),
    pub setMaximumIntegerDigits: unsafe extern "C" fn(*mut NumberFormat, i32),
    pub setMinimumIntegerDigits: unsafe extern "C" fn(*mut NumberFormat, i32),
    pub setMaximumFractionDigits: unsafe extern "C" fn(*mut NumberFormat, i32),
    pub setMinimumFractionDigits: unsafe extern "C" fn(*mut NumberFormat, i32),
    pub setCurrency: unsafe extern "C" fn(*mut NumberFormat, *const u16, *mut UErrorCode),
    pub setContext: unsafe extern "C" fn(*mut NumberFormat, UDisplayContext, *mut UErrorCode),
    pub getContext: unsafe extern "C" fn(*const NumberFormat, UDisplayContextType, *mut UErrorCode) -> UDisplayContext,
    pub getRoundingMode: unsafe extern "C" fn(*const NumberFormat) -> NumberFormat_ERoundingMode,
    pub setRoundingMode: unsafe extern "C" fn(*mut NumberFormat, NumberFormat_ERoundingMode),
    pub getEffectiveCurrency: unsafe extern "C" fn(*const NumberFormat, *mut u16, *mut UErrorCode),
}

/// *
/// Rounding mode.
///
/// <p>
/// For more detail on rounding modes, see:
/// https://unicode-org.github.io/icu/userguide/format_parse/numbers/rounding-modes
///
/// @stable ICU 2.4
pub type NumberFormat_ERoundingMode = u32;
impl NumberFormat {
    /// *< Round towards positive infinity
    pub const kRoundCeiling: NumberFormat_ERoundingMode = 0;
    /// *< Round towards negative infinity
    pub const kRoundFloor: NumberFormat_ERoundingMode = 1;
    /// *< Round towards zero
    pub const kRoundDown: NumberFormat_ERoundingMode = 2;
    /// *< Round away from zero
    pub const kRoundUp: NumberFormat_ERoundingMode = 3;
    /// *< Round towards the nearest integer, or
    /// towards the nearest even integer if equidistant
    pub const kRoundHalfEven: NumberFormat_ERoundingMode = 4;
    /// *< Round towards the nearest integer, or
    /// towards zero if equidistant
    pub const kRoundHalfDown: NumberFormat_ERoundingMode = 5;
    /// *< Round towards the nearest integer, or
    /// away from zero if equidistant
    pub const kRoundHalfUp: NumberFormat_ERoundingMode = 6;
    /// *
    /// Return U_FORMAT_INEXACT_ERROR if number does not format exactly.
    /// @stable ICU 4.8
    pub const kRoundUnnecessary: NumberFormat_ERoundingMode = 7;
    /// *
    /// Rounds ties toward the odd number.
    /// @stable ICU 73
    pub const kRoundHalfOdd: NumberFormat_ERoundingMode = 8;
    /// *
    /// Rounds ties toward +∞.
    /// @stable ICU 73
    pub const kRoundHalfCeiling: NumberFormat_ERoundingMode = 9;
    /// *
    /// Rounds ties toward -∞.
    /// @stable ICU 73
    pub const kRoundHalfFloor: NumberFormat_ERoundingMode = 10;
}

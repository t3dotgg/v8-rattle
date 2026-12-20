// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File DCFMTSYM.H
//
// Modification History:
//
//   Date        Name        Description
//   02/19/97    aliu        Converted from java.
//   03/18/97    clhuang     Updated per C++ implementation.
//   03/27/97    helena      Updated to pass the simple test after code review.
//   08/26/97    aliu        Added currency/intl currency symbol support.
//   07/22/98    stephen     Changed to match C++ style
//                            currencySymbol -> fCurrencySymbol
//                            Constants changed from CAPS to kCaps
//   06/24/99    helena      Integrated Alan's NF enhancements and Java2 bug fixes
//   09/22/00    grhoten     Marked deprecation tags with a pointer to replacement
//                            functions.
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/dcfmtsym.h

use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::INTERNAL_NUM_SYS_NAME_CAPACITY;
use crate::lib::third_party::icu::source::i18n::unicode::unum::UNUM_CURRENCY_SPACING_COUNT;

/// *
/// This class represents the set of symbols needed by DecimalFormat
/// to format numbers. DecimalFormat creates for itself an instance of
/// DecimalFormatSymbols from its locale data.  If you need to change any
/// of these symbols, you can get the DecimalFormatSymbols object from
/// your DecimalFormat and modify it.
/// <P>
/// Here are the special characters used in the parts of the
/// subpattern, with notes on their usage.
/// <pre>
/// \code
///       Symbol   Meaning
///         0      a digit
///         #      a digit, zero shows as absent
///         .      placeholder for decimal separator
///         ,      placeholder for grouping separator.
///         ;      separates formats.
///         -      default negative prefix.
///         %      divide by 100 and show as percentage
///         X      any other characters can be used in the prefix or suffix
///         '      used to quote special characters in a prefix or suffix.
/// \endcode
/// </pre>
/// [Notes]
/// <P>
/// If there is no explicit negative subpattern, - is prefixed to the
/// positive form. That is, "0.00" alone is equivalent to "0.00;-0.00".
/// <P>
/// The grouping separator is commonly used for thousands, but in some
/// countries for ten-thousands. The interval is a constant number of
/// digits between the grouping characters, such as 100,000,000 or 1,0000,0000.
/// If you supply a pattern with multiple grouping characters, the interval
/// between the last one and the end of the integer is the one that is
/// used. So "#,##,###,####" == "######,####" == "##,####,####".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalFormatSymbols {
    pub base: UObject,
    /// *
    /// Private symbol strings.
    /// They are either loaded from a resource bundle or otherwise owned.
    /// setSymbol() clones the symbol string.
    /// Readonly aliases can only come from a resource bundle, so that we can always
    /// use fastCopyFrom() with them.
    ///
    /// If DecimalFormatSymbols becomes subclassable and the status of fSymbols changes
    /// from private to protected,
    /// or when fSymbols can be set any other way that allows them to be readonly aliases
    /// to non-resource bundle strings,
    /// then regular UnicodeString copies must be used instead of fastCopyFrom().
    ///
    pub f_symbols: [UnicodeString; DecimalFormatSymbols::FORMAT_SYMBOL_COUNT as usize],
    /// *
    /// Non-symbol variable for getConstSymbol(). Always empty.
    pub f_no_symbol: UnicodeString,
    /// *
    /// Dealing with code points is faster than dealing with strings when formatting. Because of
    /// this, we maintain a value containing the zero code point that is used whenever digitStrings
    /// represents a sequence of ten code points in order.
    ///
    /// <p>If the value stored here is positive, it means that the code point stored in this value
    /// corresponds to the digitStrings array, and codePointZero can be used instead of the
    /// digitStrings array for the purposes of efficient formatting; if -1, then digitStrings does
    /// *not* contain a sequence of code points, and it must be used directly.
    ///
    /// <p>It is assumed that codePointZero always shadows the value in digitStrings. codePointZero
    /// should never be set directly; rather, it should be updated only when digitStrings mutates.
    /// That is, the flow of information is digitStrings -> codePointZero, not the other way.
    pub f_code_point_zero: i32,
    pub locale: Locale,
    pub actual_locale: Locale,
    pub valid_locale: Locale,
    pub curr_pattern: *const u16,
    pub currency_spc_before_sym: [UnicodeString; UNUM_CURRENCY_SPACING_COUNT as usize],
    pub currency_spc_after_sym: [UnicodeString; UNUM_CURRENCY_SPACING_COUNT as usize],
    pub f_is_custom_currency_symbol: i8,
    pub f_is_custom_intl_currency_symbol: i8,
    pub ns_name: [i8; INTERNAL_NUM_SYS_NAME_CAPACITY + 1],
}

/// *
/// Constants for specifying a number format symbol.
/// @stable ICU 2.0
pub type ENumberFormatSymbol = u32;
impl DecimalFormatSymbols {
    /// * The decimal separator
    pub const DECIMAL_SEPARATOR_SYMBOL: ENumberFormatSymbol = 0;
    /// * The grouping separator
    pub const GROUPING_SEPARATOR_SYMBOL: ENumberFormatSymbol = 1;
    /// * The pattern separator
    pub const PATTERN_SEPARATOR_SYMBOL: ENumberFormatSymbol = 2;
    /// * The percent sign
    pub const PERCENT_SYMBOL: ENumberFormatSymbol = 3;
    /// * Zero
    pub const ZERO_DIGIT_SYMBOL: ENumberFormatSymbol = 4;
    /// * Character representing a digit in the pattern
    pub const DIGIT_SYMBOL: ENumberFormatSymbol = 5;
    /// * The minus sign
    pub const MINUS_SIGN_SYMBOL: ENumberFormatSymbol = 6;
    /// * The plus sign
    pub const PLUS_SIGN_SYMBOL: ENumberFormatSymbol = 7;
    /// * The currency symbol
    pub const CURRENCY_SYMBOL: ENumberFormatSymbol = 8;
    /// * The international currency symbol
    pub const INTL_CURRENCY_SYMBOL: ENumberFormatSymbol = 9;
    /// * The monetary separator
    pub const MONETARY_SEPARATOR_SYMBOL: ENumberFormatSymbol = 10;
    /// * The exponential symbol
    pub const EXPONENTIAL_SYMBOL: ENumberFormatSymbol = 11;
    /// * Per mill symbol - replaces kPermillSymbol
    pub const PER_MILL_SYMBOL: ENumberFormatSymbol = 12;
    /// * Escape padding character
    pub const PAD_ESCAPE_SYMBOL: ENumberFormatSymbol = 13;
    /// * Infinity symbol
    pub const INFINITY_SYMBOL: ENumberFormatSymbol = 14;
    /// * Nan symbol
    pub const NAN_SYMBOL: ENumberFormatSymbol = 15;
    /// * Significant digit symbol
    /// @stable ICU 3.0
    pub const SIGNIFICANT_DIGIT_SYMBOL: ENumberFormatSymbol = 16;
    /// * The monetary grouping separator
    /// @stable ICU 3.6
    pub const MONETARY_GROUPING_SEPARATOR_SYMBOL: ENumberFormatSymbol = 17;
    /// * One
    /// @stable ICU 4.6
    pub const ONE_DIGIT_SYMBOL: ENumberFormatSymbol = 18;
    /// * Two
    /// @stable ICU 4.6
    pub const TWO_DIGIT_SYMBOL: ENumberFormatSymbol = 19;
    /// * Three
    /// @stable ICU 4.6
    pub const THREE_DIGIT_SYMBOL: ENumberFormatSymbol = 20;
    /// * Four
    /// @stable ICU 4.6
    pub const FOUR_DIGIT_SYMBOL: ENumberFormatSymbol = 21;
    /// * Five
    /// @stable ICU 4.6
    pub const FIVE_DIGIT_SYMBOL: ENumberFormatSymbol = 22;
    /// * Six
    /// @stable ICU 4.6
    pub const SIX_DIGIT_SYMBOL: ENumberFormatSymbol = 23;
    /// * Seven
    /// @stable ICU 4.6
    pub const SEVEN_DIGIT_SYMBOL: ENumberFormatSymbol = 24;
    /// * Eight
    /// @stable ICU 4.6
    pub const EIGHT_DIGIT_SYMBOL: ENumberFormatSymbol = 25;
    /// * Nine
    /// @stable ICU 4.6
    pub const NINE_DIGIT_SYMBOL: ENumberFormatSymbol = 26;
    /// * Multiplication sign.
    /// @stable ICU 54
    pub const EXPONENT_MULTIPLICATION_SYMBOL: ENumberFormatSymbol = 27;
    /// * Approximately sign.
    /// @internal
    pub const APPROXIMATELY_SIGN_SYMBOL: ENumberFormatSymbol = 28;
    pub const FORMAT_SYMBOL_COUNT: ENumberFormatSymbol = Self::EXPONENT_MULTIPLICATION_SYMBOL.wrapping_add(2);
}

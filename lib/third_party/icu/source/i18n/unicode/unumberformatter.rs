// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/unumberformatter.h

pub type UNumberRoundingPriority = u32;
/// *
/// Favor greater precision by relaxing one of the rounding constraints.
///
/// @stable ICU 69
pub const UNUM_ROUNDING_PRIORITY_RELAXED: UNumberRoundingPriority = 0;
/// *
/// Favor adherence to all rounding constraints by producing lower precision.
///
/// @stable ICU 69
pub const UNUM_ROUNDING_PRIORITY_STRICT: UNumberRoundingPriority = 1;

pub type UNumberUnitWidth = u32;
/// *
/// Print an abbreviated version of the unit name. Similar to SHORT, but always use the shortest available
/// abbreviation or symbol. This option can be used when the context hints at the identity of the unit. For more
/// information on the difference between NARROW and SHORT, see SHORT.
///
/// <p>
/// In CLDR, this option corresponds to the "Narrow" format for measure units and the "¤¤¤¤¤" placeholder for
/// currencies.
///
/// @stable ICU 60
pub const UNUM_UNIT_WIDTH_NARROW: UNumberUnitWidth = 0;
/// *
/// Print an abbreviated version of the unit name. Similar to NARROW, but use a slightly wider abbreviation or
/// symbol when there may be ambiguity. This is the default behavior.
///
/// <p>
/// For example, in <em>es-US</em>, the SHORT form for Fahrenheit is "{0} °F", but the NARROW form is "{0}°",
/// since Fahrenheit is the customary unit for temperature in that locale.
///
/// <p>
/// In CLDR, this option corresponds to the "Short" format for measure units and the "¤" placeholder for
/// currencies.
///
/// @stable ICU 60
pub const UNUM_UNIT_WIDTH_SHORT: UNumberUnitWidth = 1;
/// *
/// Print the full name of the unit, without any abbreviations.
///
/// <p>
/// In CLDR, this option corresponds to the default format for measure units and the "¤¤¤" placeholder for
/// currencies.
///
/// @stable ICU 60
pub const UNUM_UNIT_WIDTH_FULL_NAME: UNumberUnitWidth = 2;
/// *
/// Use the three-digit ISO XXX code in place of the symbol for displaying currencies. The behavior of this
/// option is currently undefined for use with measure units.
///
/// <p>
/// In CLDR, this option corresponds to the "¤¤" placeholder for currencies.
///
/// @stable ICU 60
pub const UNUM_UNIT_WIDTH_ISO_CODE: UNumberUnitWidth = 3;
/// *
/// Use the formal variant of the currency symbol; for example, "NT$" for the New Taiwan
/// dollar in zh-TW.
///
/// <p>
/// Behavior of this option with non-currency units is not defined at this time.
///
/// @stable ICU 68
pub const UNUM_UNIT_WIDTH_FORMAL: UNumberUnitWidth = 4;
/// *
/// Use the alternate variant of the currency symbol; for example, "TL" for the Turkish
/// lira (TRY).
///
/// <p>
/// Behavior of this option with non-currency units is not defined at this time.
///
/// @stable ICU 68
pub const UNUM_UNIT_WIDTH_VARIANT: UNumberUnitWidth = 5;
/// *
/// Format the number according to the specified unit, but do not display the unit. For currencies, apply
/// monetary symbols and formats as with SHORT, but omit the currency symbol. For measure units, the behavior is
/// equivalent to not specifying the unit at all.
///
/// @stable ICU 60
pub const UNUM_UNIT_WIDTH_HIDDEN: UNumberUnitWidth = 6;
/// Do not conditionalize the following with #ifndef U_HIDE_INTERNAL_API,
/// needed for unconditionalized struct MacroProps
/// *
/// One more than the highest UNumberUnitWidth value.
///
/// @internal ICU 60: The numeric value may change over time; see ICU ticket #12420.
pub const UNUM_UNIT_WIDTH_COUNT: UNumberUnitWidth = 7;

pub type UNumberSignDisplay = u32;
/// *
/// Show the minus sign on negative numbers, and do not show the sign on positive numbers. This is the default
/// behavior.
///
/// If using this option, a sign will be displayed on negative zero, including negative numbers
/// that round to zero. To hide the sign on negative zero, use the NEGATIVE option.
///
/// @stable ICU 60
pub const UNUM_SIGN_AUTO: UNumberSignDisplay = 0;
/// *
/// Show the minus sign on negative numbers and the plus sign on positive numbers, including zero.
/// To hide the sign on zero, see {@link UNUM_SIGN_EXCEPT_ZERO}.
///
/// @stable ICU 60
pub const UNUM_SIGN_ALWAYS: UNumberSignDisplay = 1;
/// *
/// Do not show the sign on positive or negative numbers.
///
/// @stable ICU 60
pub const UNUM_SIGN_NEVER: UNumberSignDisplay = 2;
/// *
/// Use the locale-dependent accounting format on negative numbers, and do not show the sign on positive numbers.
///
/// <p>
/// The accounting format is defined in CLDR and varies by locale; in many Western locales, the format is a pair
/// of parentheses around the number.
///
/// <p>
/// Note: Since CLDR defines the accounting format in the monetary context only, this option falls back to the
/// AUTO sign display strategy when formatting without a currency unit. This limitation may be lifted in the
/// future.
///
/// @stable ICU 60
pub const UNUM_SIGN_ACCOUNTING: UNumberSignDisplay = 3;
/// *
/// Use the locale-dependent accounting format on negative numbers, and show the plus sign on
/// positive numbers, including zero. For more information on the accounting format, see the
/// ACCOUNTING sign display strategy. To hide the sign on zero, see
/// {@link UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO}.
///
/// @stable ICU 60
pub const UNUM_SIGN_ACCOUNTING_ALWAYS: UNumberSignDisplay = 4;
/// *
/// Show the minus sign on negative numbers and the plus sign on positive numbers. Do not show a
/// sign on zero, numbers that round to zero, or NaN.
///
/// @stable ICU 61
pub const UNUM_SIGN_EXCEPT_ZERO: UNumberSignDisplay = 5;
/// *
/// Use the locale-dependent accounting format on negative numbers, and show the plus sign on
/// positive numbers. Do not show a sign on zero, numbers that round to zero, or NaN. For more
/// information on the accounting format, see the ACCOUNTING sign display strategy.
///
/// @stable ICU 61
pub const UNUM_SIGN_ACCOUNTING_EXCEPT_ZERO: UNumberSignDisplay = 6;
/// *
/// Same as AUTO, but do not show the sign on negative zero.
///
/// @stable ICU 69
pub const UNUM_SIGN_NEGATIVE: UNumberSignDisplay = 7;
/// *
/// Same as ACCOUNTING, but do not show the sign on negative zero.
///
/// @stable ICU 69
pub const UNUM_SIGN_ACCOUNTING_NEGATIVE: UNumberSignDisplay = 8;
/// Do not conditionalize the following with #ifndef U_HIDE_INTERNAL_API,
/// needed for unconditionalized struct MacroProps
/// *
/// One more than the highest UNumberSignDisplay value.
///
/// @internal ICU 60: The numeric value may change over time; see ICU ticket #12420.
pub const UNUM_SIGN_COUNT: UNumberSignDisplay = 9;

pub type UNumberDecimalSeparatorDisplay = u32;
/// *
/// Show the decimal separator when there are one or more digits to display after the separator, and do not show
/// it otherwise. This is the default behavior.
///
/// @stable ICU 60
pub const UNUM_DECIMAL_SEPARATOR_AUTO: UNumberDecimalSeparatorDisplay = 0;
/// *
/// Always show the decimal separator, even if there are no digits to display after the separator.
///
/// @stable ICU 60
pub const UNUM_DECIMAL_SEPARATOR_ALWAYS: UNumberDecimalSeparatorDisplay = 1;
/// Do not conditionalize the following with #ifndef U_HIDE_INTERNAL_API,
/// needed for unconditionalized struct MacroProps
/// *
/// One more than the highest UNumberDecimalSeparatorDisplay value.
///
/// @internal ICU 60: The numeric value may change over time; see ICU ticket #12420.
pub const UNUM_DECIMAL_SEPARATOR_COUNT: UNumberDecimalSeparatorDisplay = 2;

pub type UNumberTrailingZeroDisplay = u32;
/// *
/// Display trailing zeros according to the settings for minimum fraction and significant digits.
///
/// @stable ICU 69
pub const UNUM_TRAILING_ZERO_AUTO: UNumberTrailingZeroDisplay = 0;
/// *
/// Same as AUTO, but hide trailing zeros after the decimal separator if they are all zero.
///
/// @stable ICU 69
pub const UNUM_TRAILING_ZERO_HIDE_IF_WHOLE: UNumberTrailingZeroDisplay = 1;

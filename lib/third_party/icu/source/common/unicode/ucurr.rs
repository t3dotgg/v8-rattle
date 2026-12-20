// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (c) 2002-2016, International Business Machines
// Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// From third_party/icu/source/common/unicode/ucurr.h

// *
// \file
// \brief C API: Encapsulates information about a currency.
//
// The ucurr API encapsulates information about a currency, as defined by
// ISO 4217.  A currency is represented by a 3-character string
// containing its ISO 4217 code.  This API can return various data
// necessary the proper display of a currency:
//
// <ul><li>A display symbol, for a specific locale
// <li>The number of fraction digits to display
// <li>A rounding increment
// </ul>
//
// The <tt>DecimalFormat</tt> class uses these data to display
// currencies.
// @author Alan Liu
// @since ICU 2.2

/// *
/// Currency Usage used for Decimal Format
/// @stable ICU 54
pub type UCurrencyUsage = u32;
/// *
/// a setting to specify currency usage which determines currency digit
/// and rounding for standard usage, for example: "50.00 NT$"
/// used as DEFAULT value
/// @stable ICU 54
pub const UCURR_USAGE_STANDARD: UCurrencyUsage = 0;
/// *
/// a setting to specify currency usage which determines currency digit
/// and rounding for cash usage, for example: "50 NT$"
/// @stable ICU 54
pub const UCURR_USAGE_CASH: UCurrencyUsage = 1;
/// *
/// One higher than the last enum UCurrencyUsage constant.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UCURR_USAGE_COUNT: UCurrencyUsage = 2;

pub type UCurrNameStyle = u32;
/// *
/// Selector for ucurr_getName indicating a symbolic name for a
/// currency, such as "$" for USD.
/// @stable ICU 2.6
pub const UCURR_SYMBOL_NAME: UCurrNameStyle = 0;
/// *
/// Selector for ucurr_getName indicating the long name for a
/// currency, such as "US Dollar" for USD.
/// @stable ICU 2.6
pub const UCURR_LONG_NAME: UCurrNameStyle = 1;
/// *
/// Selector for getName() indicating the narrow currency symbol.
/// The narrow currency symbol is similar to the regular currency
/// symbol, but it always takes the shortest form: for example,
/// "$" instead of "US$" for USD in en-CA.
///
/// @stable ICU 61
pub const UCURR_NARROW_SYMBOL_NAME: UCurrNameStyle = 2;
/// *
/// Selector for getName() indicating the formal currency symbol.
/// The formal currency symbol is similar to the regular currency
/// symbol, but it always takes the form used in formal settings
/// such as banking; for example, "NT$" instead of "$" for TWD in zh-TW.
///
/// @stable ICU 68
pub const UCURR_FORMAL_SYMBOL_NAME: UCurrNameStyle = 3;
/// *
/// Selector for getName() indicating the variant currency symbol.
/// The variant symbol for a currency is an alternative symbol
/// that is not necessarily as widely used as the regular symbol.
///
/// @stable ICU 68
pub const UCURR_VARIANT_SYMBOL_NAME: UCurrNameStyle = 4;

pub type UCurrCurrencyType = u32;
/// *
/// Select all ISO-4217 currency codes.
/// @stable ICU 3.2
pub const UCURR_ALL: UCurrCurrencyType = 2147483647;
/// *
/// Select only ISO-4217 commonly used currency codes.
/// These currencies can be found in common use, and they usually have
/// bank notes or coins associated with the currency code.
/// This does not include fund codes, precious metals and other
/// various ISO-4217 codes limited to special financial products.
/// @stable ICU 3.2
pub const UCURR_COMMON: UCurrCurrencyType = 1;
/// *
/// Select ISO-4217 uncommon currency codes.
/// These codes respresent fund codes, precious metals and other
/// various ISO-4217 codes limited to special financial products.
/// A fund code is a monetary resource associated with a currency.
/// @stable ICU 3.2
pub const UCURR_UNCOMMON: UCurrCurrencyType = 2;
/// *
/// Select only deprecated ISO-4217 codes.
/// These codes are no longer in general public use.
/// @stable ICU 3.2
pub const UCURR_DEPRECATED: UCurrCurrencyType = 4;
/// *
/// Select only non-deprecated ISO-4217 codes.
/// These codes are in general public use.
/// @stable ICU 3.2
pub const UCURR_NON_DEPRECATED: UCurrCurrencyType = 8;

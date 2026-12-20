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
// Currency Usage used for Decimal Format
// @stable ICU 54
pub type UCurrencyUsage = u32;
pub const UCURR_USAGE_STANDARD: UCurrencyUsage = 0;
pub const UCURR_USAGE_CASH: UCurrencyUsage = 1;
pub const UCURR_USAGE_COUNT: UCurrencyUsage = 2;

pub type UCurrNameStyle = u32;
pub const UCURR_SYMBOL_NAME: UCurrNameStyle = 0;
pub const UCURR_LONG_NAME: UCurrNameStyle = 1;
pub const UCURR_NARROW_SYMBOL_NAME: UCurrNameStyle = 2;
pub const UCURR_FORMAL_SYMBOL_NAME: UCurrNameStyle = 3;
pub const UCURR_VARIANT_SYMBOL_NAME: UCurrNameStyle = 4;

pub type UCurrCurrencyType = u32;
pub const UCURR_ALL: UCurrCurrencyType = 2147483647;
pub const UCURR_COMMON: UCurrCurrencyType = 1;
pub const UCURR_UNCOMMON: UCurrCurrencyType = 2;
pub const UCURR_DEPRECATED: UCurrCurrencyType = 4;
pub const UCURR_NON_DEPRECATED: UCurrCurrencyType = 8;

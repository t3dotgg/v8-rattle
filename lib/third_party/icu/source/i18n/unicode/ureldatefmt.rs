// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ****************************************************************************************
// Copyright (C) 2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ****************************************************************************************
//
// From third_party/icu/source/i18n/unicode/ureldatefmt.h

pub type UDateRelativeDateTimeFormatterStyle = u32;
/// *
/// Everything spelled out.
/// @stable ICU 54
pub const UDAT_STYLE_LONG: UDateRelativeDateTimeFormatterStyle = 0;
/// *
/// Abbreviations used when possible.
/// @stable ICU 54
pub const UDAT_STYLE_SHORT: UDateRelativeDateTimeFormatterStyle = 1;
/// *
/// Use the shortest possible form.
/// @stable ICU 54
pub const UDAT_STYLE_NARROW: UDateRelativeDateTimeFormatterStyle = 2;
/// *
/// One more than the highest normal UDateRelativeDateTimeFormatterStyle value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDAT_STYLE_COUNT: UDateRelativeDateTimeFormatterStyle = 3;

pub type URelativeDateTimeUnit = u32;
/// *
/// Specifies that relative unit is year, e.g. "last year",
/// "in 5 years".
/// @stable ICU 57
pub const UDAT_REL_UNIT_YEAR: URelativeDateTimeUnit = 0;
/// *
/// Specifies that relative unit is quarter, e.g. "last quarter",
/// "in 5 quarters".
/// @stable ICU 57
pub const UDAT_REL_UNIT_QUARTER: URelativeDateTimeUnit = 1;
/// *
/// Specifies that relative unit is month, e.g. "last month",
/// "in 5 months".
/// @stable ICU 57
pub const UDAT_REL_UNIT_MONTH: URelativeDateTimeUnit = 2;
/// *
/// Specifies that relative unit is week, e.g. "last week",
/// "in 5 weeks".
/// @stable ICU 57
pub const UDAT_REL_UNIT_WEEK: URelativeDateTimeUnit = 3;
/// *
/// Specifies that relative unit is day, e.g. "yesterday",
/// "in 5 days".
/// @stable ICU 57
pub const UDAT_REL_UNIT_DAY: URelativeDateTimeUnit = 4;
/// *
/// Specifies that relative unit is hour, e.g. "1 hour ago",
/// "in 5 hours".
/// @stable ICU 57
pub const UDAT_REL_UNIT_HOUR: URelativeDateTimeUnit = 5;
/// *
/// Specifies that relative unit is minute, e.g. "1 minute ago",
/// "in 5 minutes".
/// @stable ICU 57
pub const UDAT_REL_UNIT_MINUTE: URelativeDateTimeUnit = 6;
/// *
/// Specifies that relative unit is second, e.g. "1 second ago",
/// "in 5 seconds".
/// @stable ICU 57
pub const UDAT_REL_UNIT_SECOND: URelativeDateTimeUnit = 7;
/// *
/// Specifies that relative unit is Sunday, e.g. "last Sunday",
/// "this Sunday", "next Sunday", "in 5 Sundays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_SUNDAY: URelativeDateTimeUnit = 8;
/// *
/// Specifies that relative unit is Monday, e.g. "last Monday",
/// "this Monday", "next Monday", "in 5 Mondays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_MONDAY: URelativeDateTimeUnit = 9;
/// *
/// Specifies that relative unit is Tuesday, e.g. "last Tuesday",
/// "this Tuesday", "next Tuesday", "in 5 Tuesdays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_TUESDAY: URelativeDateTimeUnit = 10;
/// *
/// Specifies that relative unit is Wednesday, e.g. "last Wednesday",
/// "this Wednesday", "next Wednesday", "in 5 Wednesdays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_WEDNESDAY: URelativeDateTimeUnit = 11;
/// *
/// Specifies that relative unit is Thursday, e.g. "last Thursday",
/// "this Thursday", "next Thursday", "in 5 Thursdays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_THURSDAY: URelativeDateTimeUnit = 12;
/// *
/// Specifies that relative unit is Friday, e.g. "last Friday",
/// "this Friday", "next Friday", "in 5 Fridays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_FRIDAY: URelativeDateTimeUnit = 13;
/// *
/// Specifies that relative unit is Saturday, e.g. "last Saturday",
/// "this Saturday", "next Saturday", "in 5 Saturdays".
/// @stable ICU 57
pub const UDAT_REL_UNIT_SATURDAY: URelativeDateTimeUnit = 14;
/// *
/// One more than the highest normal URelativeDateTimeUnit value.
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const UDAT_REL_UNIT_COUNT: URelativeDateTimeUnit = 15;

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
pub const UDAT_STYLE_LONG: UDateRelativeDateTimeFormatterStyle = 0;
pub const UDAT_STYLE_SHORT: UDateRelativeDateTimeFormatterStyle = 1;
pub const UDAT_STYLE_NARROW: UDateRelativeDateTimeFormatterStyle = 2;
pub const UDAT_STYLE_COUNT: UDateRelativeDateTimeFormatterStyle = 3;

pub type URelativeDateTimeUnit = u32;
pub const UDAT_REL_UNIT_YEAR: URelativeDateTimeUnit = 0;
pub const UDAT_REL_UNIT_QUARTER: URelativeDateTimeUnit = 1;
pub const UDAT_REL_UNIT_MONTH: URelativeDateTimeUnit = 2;
pub const UDAT_REL_UNIT_WEEK: URelativeDateTimeUnit = 3;
pub const UDAT_REL_UNIT_DAY: URelativeDateTimeUnit = 4;
pub const UDAT_REL_UNIT_HOUR: URelativeDateTimeUnit = 5;
pub const UDAT_REL_UNIT_MINUTE: URelativeDateTimeUnit = 6;
pub const UDAT_REL_UNIT_SECOND: URelativeDateTimeUnit = 7;
pub const UDAT_REL_UNIT_SUNDAY: URelativeDateTimeUnit = 8;
pub const UDAT_REL_UNIT_MONDAY: URelativeDateTimeUnit = 9;
pub const UDAT_REL_UNIT_TUESDAY: URelativeDateTimeUnit = 10;
pub const UDAT_REL_UNIT_WEDNESDAY: URelativeDateTimeUnit = 11;
pub const UDAT_REL_UNIT_THURSDAY: URelativeDateTimeUnit = 12;
pub const UDAT_REL_UNIT_FRIDAY: URelativeDateTimeUnit = 13;
pub const UDAT_REL_UNIT_SATURDAY: URelativeDateTimeUnit = 14;
pub const UDAT_REL_UNIT_COUNT: URelativeDateTimeUnit = 15;

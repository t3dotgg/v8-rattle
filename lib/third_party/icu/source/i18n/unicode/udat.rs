// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 1996-2016, International Business Machines
// Corporation and others. All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/udat.h

pub type UDateFormatBooleanAttribute = u32;
pub const UDAT_PARSE_ALLOW_WHITESPACE: UDateFormatBooleanAttribute = 0;
pub const UDAT_PARSE_ALLOW_NUMERIC: UDateFormatBooleanAttribute = 1;
pub const UDAT_PARSE_PARTIAL_LITERAL_MATCH: UDateFormatBooleanAttribute = 2;
pub const UDAT_PARSE_MULTIPLE_PATTERNS_FOR_MATCH: UDateFormatBooleanAttribute = 3;
pub const UDAT_BOOLEAN_ATTRIBUTE_COUNT: UDateFormatBooleanAttribute = 4;

pub type UDateFormatHourCycle = u32;
pub const UDAT_HOUR_CYCLE_11: UDateFormatHourCycle = 0;
pub const UDAT_HOUR_CYCLE_12: UDateFormatHourCycle = 1;
pub const UDAT_HOUR_CYCLE_23: UDateFormatHourCycle = 2;
pub const UDAT_HOUR_CYCLE_24: UDateFormatHourCycle = 3;

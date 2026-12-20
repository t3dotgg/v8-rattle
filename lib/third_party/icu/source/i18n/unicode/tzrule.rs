// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2007-2008, International Business Machines Corporation and    *
// others. All Rights Reserved.                                                *
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/tzrule.h

use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::i18n::unicode::dtrule::DateTimeRule;

/// *
/// <code>TimeZoneRule</code> is a class representing a rule for time zone.
/// <code>TimeZoneRule</code> has a set of time zone attributes, such as zone name,
/// raw offset (UTC offset for standard time) and daylight saving time offset.
///
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneRule {
    pub base: UObject,
    /// time name
    pub fName: UnicodeString,
    /// UTC offset of the standard time in milliseconds
    pub fRawOffset: i32,
    /// DST saving amount in milliseconds
    pub fDSTSavings: i32,
}

/// *
/// <code>InitialTimeZoneRule</code> represents a time zone rule
/// representing a time zone effective from the beginning and
/// has no actual start times.
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialTimeZoneRule {
    pub base: TimeZoneRule,
}

/// *
/// <code>AnnualTimeZoneRule</code> is a class used for representing a time zone
/// rule which takes effect annually.  The calendar system used for the rule is
/// is based on Gregorian calendar
///
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnualTimeZoneRule {
    pub base: TimeZoneRule,
    pub fDateTimeRule: *mut DateTimeRule,
    pub fStartYear: i32,
    pub fEndYear: i32,
}

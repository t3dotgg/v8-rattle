// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2007-2008, International Business Machines Corporation and         *
// others. All Rights Reserved.                                                *
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/dtrule.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// <code>DateTimeRule</code> is a class representing a time in a year by
/// a rule specified by month, day of month, day of week and
/// time in the day.
///
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeRule {
    pub base: UObject,
    pub f_month: i32,
    pub f_day_of_month: i32,
    pub f_day_of_week: i32,
    pub f_week_in_month: i32,
    pub f_millis_in_day: i32,
    pub f_date_rule_type: DateRuleType,
    pub f_time_rule_type: TimeRuleType,
}

rt::derives!(DateTimeRule, base: UObject);

/// Date rule type constants.
/// @stable ICU 3.8
pub type DateRuleType = u32;
impl DateTimeRule {
    /// < The exact day of month,
    /// for example, March 11.
    pub const DOM: DateRuleType = 0;
    /// < The Nth occurrence of the day of week,
    /// for example, 2nd Sunday in March.
    pub const DOW: DateRuleType = 1;
    /// < The first occurrence of the day of week on or after the day of monnth,
    /// for example, first Sunday on or after March 8.
    pub const DOW_GEQ_DOM: DateRuleType = 2;
    /// < The last occurrence of the day of week on or before the day of month,
    /// for example, first Sunday on or before March 14.
    pub const DOW_LEQ_DOM: DateRuleType = 3;
}

/// Time rule type constants.
/// @stable ICU 3.8
pub type TimeRuleType = u32;
impl DateTimeRule {
    /// < The local wall clock time
    pub const WALL_TIME: TimeRuleType = 0;
    /// < The local standard time
    pub const STANDARD_TIME: TimeRuleType = 1;
    /// < The UTC time
    pub const UTC_TIME: TimeRuleType = 2;
}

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

// *
// <code>DateTimeRule</code> is a class representing a time in a year by
// a rule specified by month, day of month, day of week and
// time in the day.
//
// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeRule {
    pub base: UObject,
    pub fMonth: i32,
    pub fDayOfMonth: i32,
    pub fDayOfWeek: i32,
    pub fWeekInMonth: i32,
    pub fMillisInDay: i32,
    pub fDateRuleType: DateTimeRule_DateRuleType,
    pub fTimeRuleType: DateTimeRule_TimeRuleType,
}

// *
// Date rule type constants.
// @stable ICU 3.8
pub type DateTimeRule_DateRuleType = u32;
impl DateTimeRule {
    pub const DOM: DateTimeRule_DateRuleType = 0;
    pub const DOW: DateTimeRule_DateRuleType = 1;
    pub const DOW_GEQ_DOM: DateTimeRule_DateRuleType = 2;
    pub const DOW_LEQ_DOM: DateTimeRule_DateRuleType = 3;
}

// *
// Time rule type constants.
// @stable ICU 3.8
pub type DateTimeRule_TimeRuleType = u32;
impl DateTimeRule {
    pub const WALL_TIME: DateTimeRule_TimeRuleType = 0;
    pub const STANDARD_TIME: DateTimeRule_TimeRuleType = 1;
    pub const UTC_TIME: DateTimeRule_TimeRuleType = 2;
}

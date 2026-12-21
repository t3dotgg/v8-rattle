// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2007-2013, International Business Machines Corporation and
// others. All Rights Reserved.
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/basictz.h

use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::timezone::TimeZone;
use crate::lib::third_party::icu::source::i18n::unicode::tzrule::{AnnualTimeZoneRule, InitialTimeZoneRule, TimeZoneRule};
use crate::lib::third_party::icu::source::i18n::unicode::tztrans::TimeZoneTransition;
use crate::lib::third_party::icu::source::i18n::unicode::ucal::UTimeZoneLocalOption;
use rt::{Place as _, Ptr, Text as _};

/// <code>BasicTimeZone</code> is an abstract class extending <code>TimeZone</code>.
/// This class provides some additional methods to access time zone transitions and rules.
/// All ICU <code>TimeZone</code> concrete subclasses extend this class.
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTimeZone {
    pub base: TimeZone,
}

rt::derives!(BasicTimeZone, base: TimeZone);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTimeZoneVtable {
    pub destroy: unsafe extern "C" fn(*mut BasicTimeZone),
    pub delete: unsafe extern "C" fn(*mut BasicTimeZone),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const BasicTimeZone) -> *mut rt::c_void,
    pub eq: unsafe extern "C" fn(*const BasicTimeZone, *const TimeZone) -> bool,
    pub get_offset: unsafe extern "C" fn(*const BasicTimeZone, u8, i32, i32, i32, u8, i32, *mut UErrorCode) -> i32,
    pub get_offset_2:
        unsafe extern "C" fn(*const BasicTimeZone, u8, i32, i32, i32, u8, i32, i32, *mut UErrorCode) -> i32,
    pub get_offset_3: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut i32, *mut i32, *mut UErrorCode),
    pub set_raw_offset: unsafe extern "C" fn(*mut BasicTimeZone, i32),
    pub get_raw_offset: unsafe extern "C" fn(*const BasicTimeZone) -> i32,
    pub use_daylight_time: unsafe extern "C" fn(*const BasicTimeZone) -> i8,
    pub in_daylight_time: unsafe extern "C" fn(*const BasicTimeZone, f64, *mut UErrorCode) -> i8,
    pub has_same_rules: unsafe extern "C" fn(*const BasicTimeZone, *const TimeZone) -> i8,
    pub clone: unsafe extern "C" fn(*const BasicTimeZone) -> *mut BasicTimeZone,
    pub get_dst_savings: unsafe extern "C" fn(*const BasicTimeZone) -> i32,
    pub get_next_transition: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut TimeZoneTransition) -> i8,
    pub get_previous_transition: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut TimeZoneTransition) -> i8,
    pub has_equivalent_transitions:
        unsafe extern "C" fn(*const BasicTimeZone, *const BasicTimeZone, f64, f64, i8, *mut UErrorCode) -> i8,
    pub count_transition_rules: unsafe extern "C" fn(*const BasicTimeZone, *mut UErrorCode) -> i32,
    pub get_time_zone_rules: unsafe extern "C" fn(
        *const BasicTimeZone,
        *mut Ptr<InitialTimeZoneRule>,
        *mut Ptr<TimeZoneRule>,
        *mut i32,
        *mut UErrorCode,
    ),
    pub get_simple_rules_near: unsafe extern "C" fn(
        *const BasicTimeZone,
        f64,
        *mut Ptr<InitialTimeZoneRule>,
        *mut Ptr<AnnualTimeZoneRule>,
        *mut Ptr<AnnualTimeZoneRule>,
        *mut UErrorCode,
    ),
    pub get_offset_from_local: unsafe extern "C" fn(
        *const BasicTimeZone,
        f64,
        UTimeZoneLocalOption,
        UTimeZoneLocalOption,
        *mut i32,
        *mut i32,
        *mut UErrorCode,
    ),
}

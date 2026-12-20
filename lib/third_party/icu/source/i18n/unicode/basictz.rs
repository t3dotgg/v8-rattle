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

/// *
/// <code>BasicTimeZone</code> is an abstract class extending <code>TimeZone</code>.
/// This class provides some additional methods to access time zone transitions and rules.
/// All ICU <code>TimeZone</code> concrete subclasses extend this class.
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTimeZone {
    pub base: TimeZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTimeZone_vtable {
    pub destroy: unsafe extern "C" fn(*mut BasicTimeZone),
    pub delete: unsafe extern "C" fn(*mut BasicTimeZone),
    pub getDynamicClassID: unsafe extern "C" fn(*const BasicTimeZone) -> *mut rt::c_void,
    pub op_eq: unsafe extern "C" fn(*const BasicTimeZone, *const TimeZone) -> bool,
    pub getOffset: unsafe extern "C" fn(*const BasicTimeZone, u8, i32, i32, i32, u8, i32, *mut UErrorCode) -> i32,
    pub getOffset_2:
        unsafe extern "C" fn(*const BasicTimeZone, u8, i32, i32, i32, u8, i32, i32, *mut UErrorCode) -> i32,
    pub getOffset_3: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut i32, *mut i32, *mut UErrorCode),
    pub setRawOffset: unsafe extern "C" fn(*mut BasicTimeZone, i32),
    pub getRawOffset: unsafe extern "C" fn(*const BasicTimeZone) -> i32,
    pub useDaylightTime: unsafe extern "C" fn(*const BasicTimeZone) -> i8,
    pub inDaylightTime: unsafe extern "C" fn(*const BasicTimeZone, f64, *mut UErrorCode) -> i8,
    pub hasSameRules: unsafe extern "C" fn(*const BasicTimeZone, *const TimeZone) -> i8,
    pub clone: unsafe extern "C" fn(*const BasicTimeZone) -> *mut BasicTimeZone,
    pub getDSTSavings: unsafe extern "C" fn(*const BasicTimeZone) -> i32,
    pub getNextTransition: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut TimeZoneTransition) -> i8,
    pub getPreviousTransition: unsafe extern "C" fn(*const BasicTimeZone, f64, i8, *mut TimeZoneTransition) -> i8,
    pub hasEquivalentTransitions:
        unsafe extern "C" fn(*const BasicTimeZone, *const BasicTimeZone, f64, f64, i8, *mut UErrorCode) -> i8,
    pub countTransitionRules: unsafe extern "C" fn(*const BasicTimeZone, *mut UErrorCode) -> i32,
    pub getTimeZoneRules: unsafe extern "C" fn(
        *const BasicTimeZone,
        *mut *const InitialTimeZoneRule,
        *mut *const TimeZoneRule,
        *mut i32,
        *mut UErrorCode,
    ),
    pub getSimpleRulesNear: unsafe extern "C" fn(
        *const BasicTimeZone,
        f64,
        *mut *mut InitialTimeZoneRule,
        *mut *mut AnnualTimeZoneRule,
        *mut *mut AnnualTimeZoneRule,
        *mut UErrorCode,
    ),
    pub getOffsetFromLocal: unsafe extern "C" fn(
        *const BasicTimeZone,
        f64,
        UTimeZoneLocalOption,
        UTimeZoneLocalOption,
        *mut i32,
        *mut i32,
        *mut UErrorCode,
    ),
}

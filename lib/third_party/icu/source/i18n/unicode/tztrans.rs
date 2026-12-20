// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
// Copyright (C) 2007-2008, International Business Machines Corporation and         *
// others. All Rights Reserved.                                                *
// ******************************************************************************
//
// From third_party/icu/source/i18n/unicode/tztrans.h

use crate::imports::icu_78_dtor_8918d;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::i18n::unicode::tzrule::TimeZoneRule;

/// *
/// <code>TimeZoneTransition</code> is a class representing a time zone transition.
/// An instance has a time of transition and rules for both before and after the transition.
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneTransition {
    pub base: UObject,
    pub fTime: f64,
    pub fFrom: *mut TimeZoneRule,
    pub fTo: *mut TimeZoneRule,
}

impl rt::Destroy for TimeZoneTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimeZoneTransition) { icu_78_dtor_8918d(this) }
}

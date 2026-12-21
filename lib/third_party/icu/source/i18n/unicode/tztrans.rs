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

use crate::imports::dispose_31;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::i18n::unicode::tzrule::TimeZoneRule;
use rt::{Place as _, Ptr, Text as _};

/// <code>TimeZoneTransition</code> is a class representing a time zone transition.
/// An instance has a time of transition and rules for both before and after the transition.
/// @stable ICU 3.8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneTransition {
    pub base: UObject,
    pub f_time: f64,
    pub f_from: Ptr<TimeZoneRule>,
    pub f_to: Ptr<TimeZoneRule>,
}

rt::derives!(TimeZoneTransition, base: UObject);

impl rt::Destroy for TimeZoneTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimeZoneTransition) { dispose_31(this) }
}

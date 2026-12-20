// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (c) 2004-2014, International Business Machines
// Corporation and others.  All Rights Reserved.
// *********************************************************************
// Author: Alan Liu
// Created: April 26, 2004
// Since: ICU 3.0
// *********************************************************************
//
// From third_party/icu/source/i18n/unicode/currunit.h

use crate::imports::icu_78_dtor_007ec;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::MeasureUnitImpl;

/// *
/// A unit of currency, such as USD (U.S. dollars) or JPY (Japanese
/// yen).  This class is a thin wrapper over a char16_t string that
/// subclasses MeasureUnit, for use with Measure and MeasureFormat.
///
/// @author Alan Liu
/// @stable ICU 3.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrencyUnit {
    pub base: UObject,
    /// Used by new draft APIs in ICU 67. If non-null, fImpl is owned by the
    /// MeasureUnit.
    pub fImpl: *mut MeasureUnitImpl,
    /// An index into a static string list in measunit.cpp. If set to -1, fImpl
    /// is in use instead of fTypeId and fSubTypeId.
    pub fSubTypeId: i16,
    /// An index into a static string list in measunit.cpp. If set to -1, fImpl
    /// is in use instead of fTypeId and fSubTypeId.
    pub fTypeId: i8,
    /// *
    /// The ISO 4217 code of this object.
    pub isoCode: [u16; 4],
}

impl rt::Destroy for CurrencyUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut CurrencyUnit) { icu_78_dtor_007ec(this) }
}

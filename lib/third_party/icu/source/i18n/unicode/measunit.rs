// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (c) 2004-2016, International Business Machines
// Corporation and others.  All Rights Reserved.
// *********************************************************************
// Author: Alan Liu
// Created: April 26, 2004
// Since: ICU 3.0
// *********************************************************************
//
// From third_party/icu/source/i18n/unicode/measunit.h

use crate::imports::destroy_24;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::MeasureUnitImpl;

/// *
/// A unit such as length, mass, volume, currency, etc.  A unit is
/// coupled with a numeric amount to produce a Measure.
///
/// @author Alan Liu
/// @stable ICU 3.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureUnit {
    pub base: UObject,
    /// Used by new draft APIs in ICU 67. If non-null, fImpl is owned by the
    /// MeasureUnit.
    pub f_impl: *mut MeasureUnitImpl,
    /// An index into a static string list in measunit.cpp. If set to -1, fImpl
    /// is in use instead of fTypeId and fSubTypeId.
    pub f_sub_type_id: i16,
    /// An index into a static string list in measunit.cpp. If set to -1, fImpl
    /// is in use instead of fTypeId and fSubTypeId.
    pub f_type_id: i8,
}

impl MeasureUnit {
    /// *
    /// Inequality operator.  Return true if this object is not equal
    /// to the given object.
    /// @stable ICU 53
    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const UObject) -> bool {
        !((**(this as *const *const MeasureUnitVtable)).eq)(this, other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureUnitVtable {
    pub destroy: unsafe extern "C" fn(*mut MeasureUnit),
    pub delete: unsafe extern "C" fn(*mut MeasureUnit),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const MeasureUnit) -> *mut rt::c_void,
    pub clone: unsafe extern "C" fn(*const MeasureUnit) -> *mut MeasureUnit,
    pub eq: unsafe extern "C" fn(*const MeasureUnit, *const UObject) -> bool,
}

impl rt::Destroy for MeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MeasureUnit) { destroy_24(this) }
}

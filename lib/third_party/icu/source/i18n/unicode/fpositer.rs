// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 2010-2012, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File attiter.h
//
// Modification History:
//
//   Date        Name        Description
//   12/15/2009  dougfelt    Created
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/fpositer.h

use crate::imports::icu_78_dtor_dc434;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::UVector32;

/// *
/// FieldPositionIterator returns the field ids and their start/limit positions generated
/// by a call to Format::format.  See Format, NumberFormat, DecimalFormat.
/// @stable ICU 4.4
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldPositionIterator {
    pub base: UObject,
    pub data: *mut UVector32,
    pub pos: i32,
}

impl rt::Destroy for FieldPositionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldPositionIterator) { icu_78_dtor_dc434(this) }
}

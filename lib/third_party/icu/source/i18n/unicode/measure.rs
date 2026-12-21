// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
// Copyright (c) 2004-2015, International Business Machines
// Corporation and others.  All Rights Reserved.
// *********************************************************************
// Author: Alan Liu
// Created: April 26, 2004
// Since: ICU 3.0
// *********************************************************************
//
// From third_party/icu/source/i18n/unicode/measure.h

use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::i18n::unicode::fmtable::Formattable;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use rt::{Place as _, Ptr, Text as _};

/// An amount of a specified unit, consisting of a number and a Unit.
/// For example, a length measure consists of a number and a length
/// unit, such as feet or meters.
///
/// <p>Measure objects are formatted by MeasureFormat.
///
/// <p>Measure objects are immutable.
///
/// @author Alan Liu
/// @stable ICU 3.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Measure {
    pub base: UObject,
    /// The numeric value of this object, e.g. 2.54 or 100.
    pub number: Formattable,
    /// The unit of this object, e.g., "millimeter" or "JPY".  This is
    /// owned by this object.
    pub unit: Ptr<MeasureUnit>,
}

rt::derives!(Measure, base: UObject);

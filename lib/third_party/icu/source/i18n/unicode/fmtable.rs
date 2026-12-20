// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2014, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File FMTABLE.H
//
// Modification History:
//
//   Date        Name        Description
//   02/29/97    aliu        Creation.
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/fmtable.h

use crate::imports::icu_78_dtor_ea704;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::{DecimalQuantity, FixedString};

/// *
/// Formattable objects can be passed to the Format class or
/// its subclasses for formatting.  Formattable is a thin wrapper
/// class which interconverts between the primitive numeric types
/// (double, long, etc.) as well as UDate and UnicodeString.
///
/// <p>Internally, a Formattable object is a union of primitive types.
/// As such, it can only store one flavor of data at a time.  To
/// determine what flavor of data it contains, use the getType method.
///
/// <p>As of ICU 3.0, Formattable may also wrap a UObject pointer,
/// which it owns.  This allows an instance of any ICU class to be
/// encapsulated in a Formattable.  For legacy reasons and for
/// efficiency, primitive numeric types are still stored directly
/// within a Formattable.
///
/// <p>The Formattable class is not suitable for subclassing.
///
/// <p>See UFormattable for a C wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Formattable {
    pub base: UObject,
    pub fValue: Formattable_Union,
    pub fDecimalStr: *mut FixedString,
    pub fDecimalQuantity: *mut DecimalQuantity,
    pub fType: Formattable_Type,
    /// Bogus string when it's needed.
    pub fBogus: UnicodeString,
}

impl rt::Destroy for Formattable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Formattable) { icu_78_dtor_ea704(this) }
}

/// *
/// Selector for flavor of data type contained within a
/// Formattable object.  Formattable is a union of several
/// different types, and at any time contains exactly one type.
/// @stable ICU 2.4
pub type Formattable_Type = u32;
impl Formattable {
    /// *
    /// Selector indicating a UDate value.  Use getDate to retrieve
    /// the value.
    /// @stable ICU 2.4
    pub const kDate: Formattable_Type = 0;
    /// *
    /// Selector indicating a double value.  Use getDouble to
    /// retrieve the value.
    /// @stable ICU 2.4
    pub const kDouble: Formattable_Type = 1;
    /// *
    /// Selector indicating a 32-bit integer value.  Use getLong to
    /// retrieve the value.
    /// @stable ICU 2.4
    pub const kLong: Formattable_Type = 2;
    /// *
    /// Selector indicating a UnicodeString value.  Use getString
    /// to retrieve the value.
    /// @stable ICU 2.4
    pub const kString: Formattable_Type = 3;
    /// *
    /// Selector indicating an array of Formattables.  Use getArray
    /// to retrieve the value.
    /// @stable ICU 2.4
    pub const kArray: Formattable_Type = 4;
    /// *
    /// Selector indicating a 64-bit integer value.  Use getInt64
    /// to retrieve the value.
    /// @stable ICU 2.8
    pub const kInt64: Formattable_Type = 5;
    /// *
    /// Selector indicating a UObject value.  Use getObject to
    /// retrieve the value.
    /// @stable ICU 3.0
    pub const kObject: Formattable_Type = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Formattable_Union {
    pub fArrayAndCount: Formattable_Union_Struct,
}

impl Formattable_Union {
    #[inline(always)]
    pub unsafe fn fObject(&self) -> *mut *mut UObject { &raw const self.fArrayAndCount as *mut *mut UObject }

    #[inline(always)]
    pub unsafe fn fString(&self) -> *mut *mut UnicodeString {
        &raw const self.fArrayAndCount as *mut *mut UnicodeString
    }

    #[inline(always)]
    pub unsafe fn fDouble(&self) -> *mut f64 { &raw const self.fArrayAndCount as *mut f64 }

    #[inline(always)]
    pub unsafe fn fInt64(&self) -> *mut isize { &raw const self.fArrayAndCount as *mut isize }

    #[inline(always)]
    pub unsafe fn fDate(&self) -> *mut f64 { &raw const self.fArrayAndCount as *mut f64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Formattable_Union_Struct {
    pub fArray: *mut Formattable,
    pub fCount: i32,
}

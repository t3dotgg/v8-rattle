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

use crate::imports::dispose_18;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::opaque::{DecimalQuantity, FixedString};
use rt::{Place as _, Ptr, Text as _};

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
    pub f_value: FormattableUnion,
    pub f_decimal_str: Ptr<FixedString>,
    pub f_decimal_quantity: Ptr<DecimalQuantity>,
    pub f_type: FormattableType,
    /// Bogus string when it's needed.
    pub f_bogus: UnicodeString,
}

rt::derives!(Formattable, base: UObject);

/// Selector for flavor of data type contained within a
/// Formattable object.  Formattable is a union of several
/// different types, and at any time contains exactly one type.
/// @stable ICU 2.4
pub type FormattableType = u32;
impl Formattable {
    /// Selector indicating a UDate value.  Use getDate to retrieve
    /// the value.
    /// @stable ICU 2.4
    pub const DATE: FormattableType = 0;
    /// Selector indicating a double value.  Use getDouble to
    /// retrieve the value.
    /// @stable ICU 2.4
    pub const DOUBLE: FormattableType = 1;
    /// Selector indicating a 32-bit integer value.  Use getLong to
    /// retrieve the value.
    /// @stable ICU 2.4
    pub const LONG: FormattableType = 2;
    /// Selector indicating a UnicodeString value.  Use getString
    /// to retrieve the value.
    /// @stable ICU 2.4
    pub const STRING: FormattableType = 3;
    /// Selector indicating an array of Formattables.  Use getArray
    /// to retrieve the value.
    /// @stable ICU 2.4
    pub const ARRAY: FormattableType = 4;
    /// Selector indicating a 64-bit integer value.  Use getInt64
    /// to retrieve the value.
    /// @stable ICU 2.8
    pub const INT64: FormattableType = 5;
    /// Selector indicating a UObject value.  Use getObject to
    /// retrieve the value.
    /// @stable ICU 3.0
    pub const OBJECT: FormattableType = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattableUnion {
    pub f_array_and_count: FormattableUnionStruct,
}

impl FormattableUnion {
    #[inline(always)]
    pub unsafe fn f_object(&self) -> Ptr<Ptr<UObject>> {
        Ptr::new(&raw const self.f_array_and_count as *mut Ptr<UObject>)
    }

    #[inline(always)]
    pub unsafe fn f_string(&self) -> Ptr<Ptr<UnicodeString>> {
        Ptr::new(&raw const self.f_array_and_count as *mut Ptr<UnicodeString>)
    }

    #[inline(always)]
    pub unsafe fn f_double(&self) -> Ptr<f64> { Ptr::new(&raw const self.f_array_and_count as *mut f64) }

    #[inline(always)]
    pub unsafe fn f_int64(&self) -> Ptr<isize> { Ptr::new(&raw const self.f_array_and_count as *mut isize) }

    #[inline(always)]
    pub unsafe fn f_date(&self) -> Ptr<f64> { Ptr::new(&raw const self.f_array_and_count as *mut f64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattableUnionStruct {
    pub f_array: Ptr<Formattable>,
    pub f_count: i32,
}

impl rt::Destroy for Formattable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Formattable) { dispose_18(this) }
}

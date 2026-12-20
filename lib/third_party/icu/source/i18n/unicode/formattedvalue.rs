// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/formattedvalue.h

use crate::imports::{FormattedValue_VTABLE, icu_78_dtor_93c83};
use crate::lib::third_party::icu::source::common::unicode::appendable::Appendable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;

// *
// \file
// \brief C++ API: Abstract operations for localized strings.
//
// This file contains declarations for classes that deal with formatted strings. A number
// of APIs throughout ICU use these classes for expressing their localized output.

/// *
/// Represents a span of a string containing a given field.
///
/// This class differs from FieldPosition in the following ways:
///
///  1. It has information on the field category.
///  2. It allows you to set constraints to use when iterating over field positions.
///  3. It is used for the newer FormattedValue APIs.
///
/// This class is not intended for public subclassing.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstrainedFieldPosition {
    pub fContext: isize,
    pub fField: i32,
    pub fStart: i32,
    pub fLimit: i32,
    pub fCategory: i32,
    pub fConstraint: i8,
}

impl rt::Destroy for ConstrainedFieldPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstrainedFieldPosition) { icu_78_dtor_93c83(this) }
}

impl ConstrainedFieldPosition {
    /// *
    /// Gets the field category for the current position.
    ///
    /// The return value is well-defined only after
    /// FormattedValue#nextPosition returns true.
    ///
    /// @return The field category saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn getCategory(this: *const Self) -> i32 { (*this).fCategory }

    /// *
    /// Gets the field for the current position.
    ///
    /// The return value is well-defined only after
    /// FormattedValue#nextPosition returns true.
    ///
    /// @return The field saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn getField(this: *const Self) -> i32 { (*this).fField }

    /// *
    /// Gets the INCLUSIVE start index for the current position.
    ///
    /// The return value is well-defined only after FormattedValue#nextPosition returns true.
    ///
    /// @return The start index saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn getStart(this: *const Self) -> i32 { (*this).fStart }

    /// *
    /// Gets the EXCLUSIVE end index stored for the current position.
    ///
    /// The return value is well-defined only after FormattedValue#nextPosition returns true.
    ///
    /// @return The end index saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn getLimit(this: *const Self) -> i32 { (*this).fLimit }
}

/// *
/// An abstract formatted value: a string with associated field attributes.
/// Many formatters format to classes implementing FormattedValue.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedValue_vtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedValue),
    pub delete: unsafe extern "C" fn(*mut FormattedValue),
    pub toString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedValue, *mut UErrorCode),
    pub toTempString: unsafe extern "C" fn(*mut UnicodeString, *const FormattedValue, *mut UErrorCode),
    pub appendTo: unsafe extern "C" fn(*const FormattedValue, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub nextPosition: unsafe extern "C" fn(*const FormattedValue, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedValue {
    pub vptr: *const rt::Table,
}

impl FormattedValue {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: (FormattedValue_VTABLE.p() as *const usize).add(2) as *const rt::Table }
    }
}

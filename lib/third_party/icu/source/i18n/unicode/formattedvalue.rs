// © 2018 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/i18n/unicode/formattedvalue.h

use crate::imports::{destroy_21, formatted_value_vtable};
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
    pub f_context: isize,
    pub f_field: i32,
    pub f_start: i32,
    pub f_limit: i32,
    pub f_category: i32,
    pub f_constraint: i8,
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
    pub unsafe fn get_category(this: *const Self) -> i32 { (*this).f_category }

    /// *
    /// Gets the field for the current position.
    ///
    /// The return value is well-defined only after
    /// FormattedValue#nextPosition returns true.
    ///
    /// @return The field saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn get_field(this: *const Self) -> i32 { (*this).f_field }

    /// *
    /// Gets the INCLUSIVE start index for the current position.
    ///
    /// The return value is well-defined only after FormattedValue#nextPosition returns true.
    ///
    /// @return The start index saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn get_start(this: *const Self) -> i32 { (*this).f_start }

    /// *
    /// Gets the EXCLUSIVE end index stored for the current position.
    ///
    /// The return value is well-defined only after FormattedValue#nextPosition returns true.
    ///
    /// @return The end index saved in the instance.
    /// @stable ICU 64
    #[inline]
    pub unsafe fn get_limit(this: *const Self) -> i32 { (*this).f_limit }
}

impl rt::Destroy for ConstrainedFieldPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstrainedFieldPosition) { destroy_21(this) }
}

/// *
/// An abstract formatted value: a string with associated field attributes.
/// Many formatters format to classes implementing FormattedValue.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedValue {
    pub vptr: *const rt::Table,
}

impl FormattedValue {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: (formatted_value_vtable.p() as *const usize).add(2) as *const rt::Table }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedValueVtable {
    pub destroy: unsafe extern "C" fn(*mut FormattedValue),
    pub delete: unsafe extern "C" fn(*mut FormattedValue),
    pub to_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedValue, *mut UErrorCode),
    pub to_temp_string: unsafe extern "C" fn(*mut UnicodeString, *const FormattedValue, *mut UErrorCode),
    pub append_to: unsafe extern "C" fn(*const FormattedValue, *mut Appendable, *mut UErrorCode) -> *mut Appendable,
    pub next_position:
        unsafe extern "C" fn(*const FormattedValue, *mut ConstrainedFieldPosition, *mut UErrorCode) -> i8,
}

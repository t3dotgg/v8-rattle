// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *******************************************************************************
//   Copyright (C) 1997-2006, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *******************************************************************************
//
// File FIELDPOS.H
//
// Modification History:
//
//   Date        Name        Description
//   02/25/97    aliu        Converted from java.
//   03/17/97    clhuang     Updated per Format implementation.
//    07/17/98    stephen        Added default/copy ctors, and operators =, ==, !=
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/fieldpos.h

use crate::imports::{destroy_18, field_position_vtable};
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;

/// *
/// <code>FieldPosition</code> is a simple class used by <code>Format</code>
/// and its subclasses to identify fields in formatted output. Fields are
/// identified by constants, whose names typically end with <code>_FIELD</code>,
/// defined in the various subclasses of <code>Format</code>. See
/// <code>ERA_FIELD</code> and its friends in <code>DateFormat</code> for
/// an example.
///
/// <p>
/// <code>FieldPosition</code> keeps track of the position of the
/// field within the formatted output with two indices: the index
/// of the first character of the field and the index of the last
/// character of the field.
///
/// <p>
/// One version of the <code>format</code> method in the various
/// <code>Format</code> classes requires a <code>FieldPosition</code>
/// object as an argument. You use this <code>format</code> method
/// to perform partial formatting or to get information about the
/// formatted output (such as the position of a field).
///
/// The FieldPosition class is not intended for public subclassing.
///
/// <p>
/// Below is an example of using <code>FieldPosition</code> to aid
/// alignment of an array of formatted floating-point numbers on
/// their decimal points:
/// <pre>
/// \code
///      double doubleNum[] = {123456789.0, -12345678.9, 1234567.89, -123456.789,
///                 12345.6789, -1234.56789, 123.456789, -12.3456789, 1.23456789};
///      int dNumSize = (int)(sizeof(doubleNum)/sizeof(double));
///
///      UErrorCode status = U_ZERO_ERROR;
///      DecimalFormat* fmt = (DecimalFormat*) NumberFormat::createInstance(status);
///      fmt->setDecimalSeparatorAlwaysShown(true);
///
///      const int tempLen = 20;
///      char temp[tempLen];
///
///      for (int i=0; i<dNumSize; i++) {
///          FieldPosition pos(NumberFormat::INTEGER_FIELD);
///          UnicodeString buf;
///          char fmtText[tempLen];
///          ToCharString(fmt->format(doubleNum[i], buf, pos), fmtText);
///          for (int j=0; j<tempLen; j++) temp[j] = ' '; // clear with spaces
///          temp[__min(tempLen, tempLen-pos.getEndIndex())] = '\0';
///          cout << temp << fmtText   << endl;
///      }
///      delete fmt;
/// \endcode
/// </pre>
/// <p>
/// The code will generate the following output:
/// <pre>
/// \code
///          123,456,789.000
///          -12,345,678.900
///            1,234,567.880
///             -123,456.789
///               12,345.678
///               -1,234.567
///                  123.456
///                  -12.345
///                    1.234
/// \endcode
/// </pre>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldPosition {
    pub base: UObject,
    /// *
    /// Input: Desired field to determine start and end offsets for.
    /// The meaning depends on the subclass of Format.
    pub f_field: i32,
    /// *
    /// Output: Start offset of field in text.
    /// If the field does not occur in the text, 0 is returned.
    pub f_begin_index: i32,
    /// *
    /// Output: End offset of field in text.
    /// If the field does not occur in the text, 0 is returned.
    pub f_end_index: i32,
}

/// *
/// DONT_CARE may be specified as the field to indicate that the
/// caller doesn't need to specify a field.
/// @stable ICU 2.0
pub type FieldPositionEnum = i32;
impl FieldPosition {
    pub const DONT_CARE: FieldPositionEnum = -1;

    /// *
    /// Creates a FieldPosition object with a non-specified field.
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UObject::new(), f_field: Self::DONT_CARE, f_begin_index: 0, f_end_index: 0 };
        this.base.vptr = (field_position_vtable.p() as *const usize).add(2) as *const rt::Table;
        this
    }

    /// *
    /// Retrieve the field identifier.
    /// @return    the field identifier.
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn get_field(this: *const Self) -> i32 { (*this).f_field }

    /// *
    /// Retrieve the index of the first character in the requested field.
    /// @return    the index of the first character in the requested field.
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn get_begin_index(this: *const Self) -> i32 { (*this).f_begin_index }

    /// *
    /// Retrieve the index of the character following the last character in the
    /// requested field.
    /// @return    the index of the character following the last character in the
    ///           requested field.
    /// @stable ICU 2.0
    #[inline]
    pub unsafe fn get_end_index(this: *const Self) -> i32 { (*this).f_end_index }
}

impl rt::Destroy for FieldPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldPosition) { destroy_18(this) }
}

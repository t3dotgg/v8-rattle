// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1999-2005, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//   Date        Name        Description
//   03/14/00    aliu        Creation.
//   06/27/00    aliu        Change from C++ class to C struct
// *********************************************************************
//
// From third_party/icu/source/common/unicode/parseerr.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// \file
/// \brief C API: Parse Error Information
/// /
/// *
/// The capacity of the context strings in UParseError.
/// @stable ICU 2.0
pub type Enum = u32;
pub const U_PARSE_CONTEXT_LEN: Enum = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UParseError {
    /// The line on which the error occurred.  If the parser uses this
    /// field, it sets it to the line number of the source text line on
    /// which the error appears, which will be a value >= 1.  If the
    /// parse does not support line numbers, the value will be <= 0.
    /// @stable ICU 2.0
    pub line: i32,
    /// The character offset to the error.  If the line field is >= 1,
    /// then this is the offset from the start of the line.  Otherwise,
    /// this is the offset from the start of the text.  If the parser
    /// does not support this field, it will have a value < 0.
    /// @stable ICU 2.0
    pub offset: i32,
    /// Textual context before the error.  Null-terminated.  The empty
    /// string if not supported by parser.
    /// @stable ICU 2.0
    pub pre_context: [u16; U_PARSE_CONTEXT_LEN as usize],
    /// The error itself and/or textual context after the error.
    /// Null-terminated.  The empty string if not supported by parser.
    /// @stable ICU 2.0
    pub post_context: [u16; U_PARSE_CONTEXT_LEN as usize],
}

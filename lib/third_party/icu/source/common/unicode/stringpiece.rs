// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
// Copyright (C) 2009-2013, International Business Machines
// Corporation and others. All Rights Reserved.
//
// Copyright 2001 and onwards Google Inc.
// Author: Sanjay Ghemawat
//
// From third_party/icu/source/common/unicode/stringpiece.h

use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

/// A string-like object that points to a sized piece of memory.
///
/// We provide non-explicit singleton constructors so users can pass
/// in a "const char*" or a "string" wherever a "StringPiece" is
/// expected.
///
/// Functions or methods may use StringPiece parameters to accept either a
/// "const char*" or a "string" value that will be implicitly converted to a
/// StringPiece.
///
/// Systematic usage of StringPiece is encouraged as it will reduce unnecessary
/// conversions from "const char*" to "string" and back again.
///
/// @stable ICU 4.2
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPiece {
    pub ptr: Ptr<i8>,
    pub length: i32,
}

impl StringPiece {
    /// Default constructor, creates an empty StringPiece.
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: Ptr::null(), length: 0 } }

    /// Constructs an empty StringPiece.
    /// Needed for type disambiguation from multiple other overloads.
    /// @param p nullptr
    /// @stable ICU 67
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p: Ptr<rt::c_void>) -> Self { Self { ptr: Ptr::null(), length: 0 } }

    /// Constructs from a std::string.
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn from_string(str_: Ptr<string>) -> Self { Self { ptr: str_.data(), length: str_.size() as i32 } }

    /// Constructs from a const char * pointer and a specified length.
    /// @param offset a const char * pointer (need not be terminated)
    /// @param len the length of the string; must be non-negative
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn with_offset(offset: Ptr<i8>, len: i32) -> Self { Self { ptr: offset, length: len } }

    /// Returns whether the string is empty.
    /// @return true if the string is empty
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn empty(self) -> i8 { (self.length == 0) as i8 }
}

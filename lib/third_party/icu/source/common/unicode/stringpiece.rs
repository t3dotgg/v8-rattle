// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
// Copyright (C) 2009-2013, International Business Machines
// Corporation and others. All Rights Reserved.
//
// Copyright 2001 and onwards Google Inc.
// Author: Sanjay Ghemawat
//
// From third_party/icu/source/common/unicode/stringpiece.h

use crate::lib::string::basic_string;

/// *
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
    pub ptr_: *const i8,
    pub length_: i32,
}

impl StringPiece {
    /// *
    /// Default constructor, creates an empty StringPiece.
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: std::ptr::null::<i8>(), length_: 0 } }

    /// *
    /// Constructs an empty StringPiece.
    /// Needed for type disambiguation from multiple other overloads.
    /// @param p nullptr
    /// @stable ICU 67
    #[inline]
    pub unsafe fn new_mutrtcvoid(p: *mut rt::c_void) -> Self { Self { ptr_: std::ptr::null::<i8>(), length_: 0 } }

    /// *
    /// Constructs from a std::string.
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new_string_ref(str_: *const basic_string<i8>) -> Self {
        Self {
            ptr_: <basic_string<i8>>::__Cr_data_const_40dc9(str_),
            length_: <basic_string<i8>>::__Cr_size_const_a6eef(str_) as i32,
        }
    }

    /// *
    /// Constructs from a const char * pointer and a specified length.
    /// @param offset a const char * pointer (need not be terminated)
    /// @param len the length of the string; must be non-negative
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn new_i8_ptr(offset: *const i8, len: i32) -> Self { Self { ptr_: offset, length_: len } }

    /// *
    /// Returns whether the string is empty.
    /// @return true if the string is empty
    /// @stable ICU 4.2
    #[inline]
    pub unsafe fn empty(self) -> i8 { (self.length_ == 0) as i8 }
}

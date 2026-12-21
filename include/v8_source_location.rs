// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-source-location.h

use crate::lib::source_location::source_location;
use rt::{Place as _, Ptr, Text as _};

/// Encapsulates source location information. Mimics C++20's
/// `std::source_location`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocation {
    pub loc: source_location,
}

impl SourceLocation {
    /// Constructs source location information corresponding to the location of the
    /// call site.
    #[inline]
    pub unsafe fn current(loc: source_location) -> Self { Self::with_loc(loc) }

    #[inline]
    pub unsafe fn current_if_debug() -> Self { Self::new() }

    /// Constructs unspecified source location information.
    #[inline]
    pub unsafe fn new() -> Self { Self { loc: source_location::new() } }

    /// Returns the name of the function associated with the position represented
    /// by this object, if any.
    ///
    /// \returns the function name as cstring.
    #[inline]
    pub unsafe fn function(self) -> Ptr<i8> { self.loc.function_name() }

    /// Returns the name of the current source file represented by this object.
    ///
    /// \returns the file name as cstring.
    #[inline]
    pub unsafe fn file_name(self) -> Ptr<i8> { self.loc.file_name() }

    /// Returns the line number represented by this object.
    ///
    /// \returns the line number.
    #[inline]
    pub unsafe fn line(self) -> usize { self.loc.line() as usize }

    /// Checks whether this object is initialized.
    ///
    /// \returns true if this object is initialized, false otherwise.
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.loc.line() != 0 }

    #[inline]
    pub unsafe fn with_loc(loc: source_location) -> Self { Self { loc } }
}

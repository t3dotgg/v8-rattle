// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: source_location.h
// -----------------------------------------------------------------------------
//
// absl::SourceLocation provides source-code location info for C++17 and later.
//
// Critically, it is a **view type** (like std::string_view). Unlike
// std::source_location, it is not permanently valid and must not outlive its
// source. Using an invalid location is an error and may result in warnings
// or crashes.
//
// Additionally, it does not guarantee the retention of all caller information
// (e.g. column or function name) and may e.g. return unspecified values for
// performance reasons.
//
// To define a function that has access to the source location of the
// callsite, define it with a parameter of type `absl::SourceLocation`. The
// caller can then invoke the function, passing
// `absl::SourceLocation::current()` as the argument.
//
// If at all possible, make the `absl::SourceLocation` parameter be the
// function's last parameter. That way, when `std::source_location` is
// available, you will be able to switch to it, and give the parameter a default
// argument of `std::source_location::current()`. Users will then be able to
// omit that argument, and the default will automatically capture the location
// of the callsite.
//
// From third_party/abseil-cpp/absl/types/source_location.h

/// C++17-compatible class representing a specific location in the source code of
/// a program. Similar to std::source_location, but with a few key differences
/// explained above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocation {
    /// "unused" members are present to minimize future changes in the size of this
    /// type.
    pub line_: u32,
    pub unused_column_: u32,
    pub file_name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocation_PrivateTag {
    pub _empty: u8,
}

impl SourceLocation {
    /// Avoid this constructor; it populates the object with dummy values.
    #[inline]
    pub unsafe fn new() -> Self { Self { line_: 0, unused_column_: 0, file_name_: rt::EMPTY.as_ptr() } }

    /// SourceLocation::current
    ///
    /// Creates a `SourceLocation` based on the current source location. Currently,
    /// it only captures file and line information for efficiency purposes, but
    /// that is subject to change. APIs that accept a `SourceLocation` as a default
    /// parameter can use this to capture their caller's locations.
    ///
    /// Example:
    ///
    ///   void TracedAdd(int i, SourceLocation loc = SourceLocation::current()) {
    ///     std::cout << loc.file_name() << ":" << loc.line() << " added " << i;
    ///     ...
    ///   }
    ///
    ///   void UserCode() {
    ///     TracedAdd(1);
    ///     TracedAdd(2);
    ///   }
    #[inline]
    pub unsafe fn current(p1: SourceLocation_PrivateTag, line: u32, file_name: *const i8) -> Self {
        Self::new_u32(line, file_name)
    }

    /// The line number of the captured source location, or an unspecified value
    /// if this information is not available.
    #[inline]
    pub unsafe fn line(self) -> u32 { self.line_ }

    /// The file name of the captured source location, or an unspecified string
    /// if this information is not available. Guaranteed to never be NULL.
    #[inline]
    pub unsafe fn file_name(self) -> *const i8 { self.file_name_ }

    /// `file_name` must outlive all copies of the `absl::SourceLocation` object,
    /// so in practice it should be a string literal.
    #[inline]
    pub unsafe fn new_u32(line: u32, file_name: *const i8) -> Self {
        Self { line_: line, unused_column_: 0, file_name_: file_name }
    }
}

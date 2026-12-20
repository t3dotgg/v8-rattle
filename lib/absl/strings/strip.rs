//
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
// File: strip.h
// -----------------------------------------------------------------------------
//
// This file contains various functions for stripping substrings from a string.
//
// From third_party/abseil-cpp/absl/strings/strip.h

use crate::lib::absl::strings::match_::{ends_with, starts_with};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

/// consume_prefix()
///
/// Strips the `expected` prefix, if found, from the start of `str`.
/// If the operation succeeded, `true` is returned.  If not, `false`
/// is returned and `str` is not modified.
///
/// Example:
///
///   absl::string_view input("abc");
///   EXPECT_TRUE(absl::consume_prefix(&input, "a"));
///   EXPECT_EQ(input, "bc");
#[inline]
pub unsafe fn consume_prefix(
    str_: *mut basic_string_view<i8, CharTraitsI8>,
    expected: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    if !starts_with(*str_, expected) {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(str_, expected.size());
    true
}

/// consume_suffix()
///
/// Strips the `expected` suffix, if found, from the end of `str`.
/// If the operation succeeded, `true` is returned.  If not, `false`
/// is returned and `str` is not modified.
///
/// Example:
///
///   absl::string_view input("abcdef");
///   EXPECT_TRUE(absl::consume_suffix(&input, "def"));
///   EXPECT_EQ(input, "abc");
#[inline]
pub unsafe fn consume_suffix(
    str_: *mut basic_string_view<i8, CharTraitsI8>,
    expected: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    if !ends_with(*str_, expected) {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_suffix(str_, expected.size());
    true
}

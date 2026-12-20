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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::match_::{EndsWith, StartsWith};

/// ConsumePrefix()
///
/// Strips the `expected` prefix, if found, from the start of `str`.
/// If the operation succeeded, `true` is returned.  If not, `false`
/// is returned and `str` is not modified.
///
/// Example:
///
///   absl::string_view input("abc");
///   EXPECT_TRUE(absl::ConsumePrefix(&input, "a"));
///   EXPECT_EQ(input, "bc");
#[inline]
pub unsafe fn ConsumePrefix(
    str_: *mut basic_string_view<i8, char_traits_i8>,
    expected: basic_string_view<i8, char_traits_i8>,
) -> bool {
    if !StartsWith(*str_, expected) {
        return false;
    }
    basic_string_view::<i8, char_traits_i8>::remove_prefix(str_, expected.size());
    true
}

/// ConsumeSuffix()
///
/// Strips the `expected` suffix, if found, from the end of `str`.
/// If the operation succeeded, `true` is returned.  If not, `false`
/// is returned and `str` is not modified.
///
/// Example:
///
///   absl::string_view input("abcdef");
///   EXPECT_TRUE(absl::ConsumeSuffix(&input, "def"));
///   EXPECT_EQ(input, "abc");
#[inline]
pub unsafe fn ConsumeSuffix(
    str_: *mut basic_string_view<i8, char_traits_i8>,
    expected: basic_string_view<i8, char_traits_i8>,
) -> bool {
    if !EndsWith(*str_, expected) {
        return false;
    }
    basic_string_view::<i8, char_traits_i8>::remove_suffix(str_, expected.size());
    true
}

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
// File: match.h
// -----------------------------------------------------------------------------
//
// This file contains simple utilities for performing string matching checks.
// All of these function parameters are specified as `absl::string_view`,
// meaning that these functions can accept `std::string`, `absl::string_view` or
// NUL-terminated C-style strings.
//
// Examples:
//   std::string s = "foo";
//   absl::string_view sv = "f";
//   assert(absl::StrContains(s, sv));
//
// Note: The order of parameters in these functions is designed to mimic the
// order an equivalent member function would exhibit;
// e.g. `s.Contains(x)` ==> `absl::StrContains(s, x).
//
// From third_party/abseil-cpp/absl/strings/match.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};

/// str_contains()
///
/// Returns whether a given string `haystack` contains the substring `needle`.
#[inline]
pub unsafe fn str_contains(
    haystack: basic_string_view<i8, CharTraitsI8>,
    needle: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    haystack.find(needle, 0) != usize::MAX
}

#[inline]
pub unsafe fn str_contains_i8(haystack: basic_string_view<i8, CharTraitsI8>, needle: i8) -> bool {
    haystack.find_i8(needle, 0) != usize::MAX
}

/// starts_with()
///
/// Returns whether a given string `text` begins with `prefix`.
#[inline]
pub unsafe fn starts_with(
    text: basic_string_view<i8, CharTraitsI8>,
    prefix: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    if prefix.empty() {
        return true;
    }
    if text.size() < prefix.size() {
        return false;
    }
    let possible_match = text.substr_i8(0, prefix.size());
    eq(possible_match, prefix)
}

/// ends_with()
///
/// Returns whether a given string `text` ends with `suffix`.
#[inline]
pub unsafe fn ends_with(
    text: basic_string_view<i8, CharTraitsI8>,
    suffix: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    if suffix.empty() {
        return true;
    }
    if text.size() < suffix.size() {
        return false;
    }
    let possible_match = text.substr_i8(text.size().wrapping_sub(suffix.size()), suffix.size());
    eq(possible_match, suffix)
}

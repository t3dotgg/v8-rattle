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

use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};

// StrContains()
//
// Returns whether a given string `haystack` contains the substring `needle`.
#[inline]
pub unsafe fn StrContains_string_view(haystack: string_view, needle: string_view) -> bool {
    haystack.find_string_view(needle, 0) != usize::MAX
}

#[inline]
pub unsafe fn StrContains(haystack: string_view, needle: i8) -> bool { haystack.find(needle, 0) != usize::MAX }

// StartsWith()
//
// Returns whether a given string `text` begins with `prefix`.
#[inline]
pub unsafe fn StartsWith(text: string_view, prefix: string_view) -> bool {
    if prefix.__Cr_empty_const_13357() {
        return true;
    }
    if text.__Cr_size_const_ed89c() < prefix.__Cr_size_const_ed89c() {
        return false;
    }
    let possible_match: string_view = text.__Cr_substr_usize_usize_const_620df(0, prefix.__Cr_size_const_ed89c());
    op_eq_i8_char_traits_i8_1(possible_match, prefix)
}

// EndsWith()
//
// Returns whether a given string `text` ends with `suffix`.
#[inline]
pub unsafe fn EndsWith(text: string_view, suffix: string_view) -> bool {
    if suffix.__Cr_empty_const_13357() {
        return true;
    }
    if text.__Cr_size_const_ed89c() < suffix.__Cr_size_const_ed89c() {
        return false;
    }
    let possible_match: string_view = text.__Cr_substr_usize_usize_const_620df(
        text.__Cr_size_const_ed89c().wrapping_sub(suffix.__Cr_size_const_ed89c()),
        suffix.__Cr_size_const_ed89c(),
    );
    op_eq_i8_char_traits_i8_1(possible_match, suffix)
}

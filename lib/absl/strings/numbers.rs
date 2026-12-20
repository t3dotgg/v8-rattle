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
// File: numbers.h
// -----------------------------------------------------------------------------
//
// This package contains functions for converting strings to numbers. For
// converting numbers to strings, use `StrCat()` or `StrAppend()` in str_cat.h,
// which automatically detect and convert most number values appropriately.
//
// From third_party/abseil-cpp/absl/strings/numbers.h

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::numbers::{safe_strtoi_base_i32, safe_strtoi_base_usize};

pub const FAST_TO_BUFFER_SIZE: i32 = 32;

pub trait SafeStrtoiBase<int_type>: Sized {
    unsafe fn safe_strtoi_base(s: basic_string_view<i8, CharTraitsI8>, out: *mut int_type, base: i32) -> bool;
}

#[cfg(feature = "unittests")]
impl SafeStrtoiBase<i32> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn safe_strtoi_base(s: Self, out: *mut i32, base: i32) -> bool { safe_strtoi_base_i32(s, out, base) }
}

#[cfg(feature = "unittests")]
impl SafeStrtoiBase<usize> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn safe_strtoi_base(s: Self, out: *mut usize, base: i32) -> bool { safe_strtoi_base_usize(s, out, base) }
}

/// simple_atoi()
///
/// Converts the given string (optionally followed or preceded by ASCII
/// whitespace) into an integer value, returning `true` if successful. The string
/// must reflect a base-10 integer whose value falls within the range of the
/// integer type (optionally preceded by a `+` or `-`). If any errors are
/// encountered, this function returns `false`, leaving `out` in an unspecified
/// state.
pub unsafe fn simple_atoi<int_type: Copy>(str_: basic_string_view<i8, CharTraitsI8>, out: *mut int_type) -> bool
where
    basic_string_view<i8, CharTraitsI8>: SafeStrtoiBase<int_type>,
{
    <basic_string_view<i8, CharTraitsI8> as SafeStrtoiBase<int_type>>::safe_strtoi_base(str_, out, 10)
}

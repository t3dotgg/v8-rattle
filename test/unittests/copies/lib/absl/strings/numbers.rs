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

use crate::imports::{
    safe_strto16_base, safe_strto32_base, safe_strto64_base, safe_strto8_base, safe_strtou16_base, safe_strtou32_base,
    safe_strtou64_base, safe_strtou8_base,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

/// Implementation of simple_atoi, generalized to support arbitrary base (used
/// with base different from 10 elsewhere in Abseil implementation).
pub unsafe fn safe_strtoi_base_i32(s: basic_string_view<i8, CharTraitsI8>, out: *mut i32, base: i32) -> bool {
    let mut parsed = false;
    // These conditions are constexpr bools to suppress MSVC warning C4127.
    let is_signed = true;
    let int_type_size = (size_of::<i32>() * 8) as i32;
    if is_signed {
        if int_type_size == 64 {
            let mut val: isize = 0;
            parsed = safe_strto64_base(s, &raw mut val, base);
            *out = val as i32;
        } else if int_type_size == 32 {
            let mut val: i32 = 0;
            parsed = safe_strto32_base(s, &raw mut val, base);
            *out = val;
        } else if int_type_size == 16 {
            let mut val: i16 = 0;
            parsed = safe_strto16_base(s, &raw mut val, base);
            *out = val as i32;
        } else if int_type_size == 8 {
            let mut val: i8 = 0;
            parsed = safe_strto8_base(s, &raw mut val, base);
            *out = val as i32;
        }
    } else if int_type_size == 64 {
        let mut val: usize = 0;
        parsed = safe_strtou64_base(s, &raw mut val, base);
        *out = val as i32;
    } else if int_type_size == 32 {
        let mut val: u32 = 0;
        parsed = safe_strtou32_base(s, &raw mut val, base);
        *out = val as i32;
    } else if int_type_size == 16 {
        let mut val: u16 = 0;
        parsed = safe_strtou16_base(s, &raw mut val, base);
        *out = val as i32;
    } else if int_type_size == 8 {
        let mut val: u8 = 0;
        parsed = safe_strtou8_base(s, &raw mut val, base);
        *out = val as i32;
    }
    parsed
}

pub unsafe fn safe_strtoi_base_usize(s: basic_string_view<i8, CharTraitsI8>, out: *mut usize, base: i32) -> bool {
    let mut parsed = false;
    // These conditions are constexpr bools to suppress MSVC warning C4127.
    let is_signed = false;
    let int_type_size = (size_of::<usize>() * 8) as i32;
    if is_signed {
        if int_type_size == 64 {
            let mut val: isize = 0;
            parsed = safe_strto64_base(s, &raw mut val, base);
            *out = val as usize;
        } else if int_type_size == 32 {
            let mut val: i32 = 0;
            parsed = safe_strto32_base(s, &raw mut val, base);
            *out = val as usize;
        } else if int_type_size == 16 {
            let mut val: i16 = 0;
            parsed = safe_strto16_base(s, &raw mut val, base);
            *out = val as usize;
        } else if int_type_size == 8 {
            let mut val: i8 = 0;
            parsed = safe_strto8_base(s, &raw mut val, base);
            *out = val as usize;
        }
    } else if int_type_size == 64 {
        let mut val: usize = 0;
        parsed = safe_strtou64_base(s, &raw mut val, base);
        *out = val;
    } else if int_type_size == 32 {
        let mut val: u32 = 0;
        parsed = safe_strtou32_base(s, &raw mut val, base);
        *out = val as usize;
    } else if int_type_size == 16 {
        let mut val: u16 = 0;
        parsed = safe_strtou16_base(s, &raw mut val, base);
        *out = val as usize;
    } else if int_type_size == 8 {
        let mut val: u8 = 0;
        parsed = safe_strtou8_base(s, &raw mut val, base);
        *out = val as usize;
    }
    parsed
}

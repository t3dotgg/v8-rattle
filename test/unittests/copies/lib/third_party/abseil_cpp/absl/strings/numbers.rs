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
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

/// Implementation of SimpleAtoi, generalized to support arbitrary base (used
/// with base different from 10 elsewhere in Abseil implementation).
pub unsafe fn safe_strtoi_base_i32(s: basic_string_view<i8, char_traits_i8>, out: *mut i32, base: i32) -> bool {
    let mut parsed = false;
    // These conditions are constexpr bools to suppress MSVC warning C4127.
    let kIsSigned = true;
    let kIntTypeSize = (size_of::<i32>() * 8) as i32;
    if kIsSigned {
        if kIntTypeSize == 64 {
            let mut val: isize = 0;
            parsed = safe_strto64_base(s, &raw mut val, base);
            *out = val as i32;
        } else if kIntTypeSize == 32 {
            let mut val: i32 = 0;
            parsed = safe_strto32_base(s, &raw mut val, base);
            *out = val;
        } else if kIntTypeSize == 16 {
            let mut val: i16 = 0;
            parsed = safe_strto16_base(s, &raw mut val, base);
            *out = val as i32;
        } else if kIntTypeSize == 8 {
            let mut val: i8 = 0;
            parsed = safe_strto8_base(s, &raw mut val, base);
            *out = val as i32;
        }
    } else if kIntTypeSize == 64 {
        let mut val: usize = 0;
        parsed = safe_strtou64_base(s, &raw mut val, base);
        *out = val as i32;
    } else if kIntTypeSize == 32 {
        let mut val: u32 = 0;
        parsed = safe_strtou32_base(s, &raw mut val, base);
        *out = val as i32;
    } else if kIntTypeSize == 16 {
        let mut val: u16 = 0;
        parsed = safe_strtou16_base(s, &raw mut val, base);
        *out = val as i32;
    } else if kIntTypeSize == 8 {
        let mut val: u8 = 0;
        parsed = safe_strtou8_base(s, &raw mut val, base);
        *out = val as i32;
    }
    parsed
}

pub unsafe fn safe_strtoi_base_usize(s: basic_string_view<i8, char_traits_i8>, out: *mut usize, base: i32) -> bool {
    let mut parsed = false;
    // These conditions are constexpr bools to suppress MSVC warning C4127.
    let kIsSigned = false;
    let kIntTypeSize = (size_of::<usize>() * 8) as i32;
    if kIsSigned {
        if kIntTypeSize == 64 {
            let mut val: isize = 0;
            parsed = safe_strto64_base(s, &raw mut val, base);
            *out = val as usize;
        } else if kIntTypeSize == 32 {
            let mut val: i32 = 0;
            parsed = safe_strto32_base(s, &raw mut val, base);
            *out = val as usize;
        } else if kIntTypeSize == 16 {
            let mut val: i16 = 0;
            parsed = safe_strto16_base(s, &raw mut val, base);
            *out = val as usize;
        } else if kIntTypeSize == 8 {
            let mut val: i8 = 0;
            parsed = safe_strto8_base(s, &raw mut val, base);
            *out = val as usize;
        }
    } else if kIntTypeSize == 64 {
        let mut val: usize = 0;
        parsed = safe_strtou64_base(s, &raw mut val, base);
        *out = val;
    } else if kIntTypeSize == 32 {
        let mut val: u32 = 0;
        parsed = safe_strtou32_base(s, &raw mut val, base);
        *out = val as usize;
    } else if kIntTypeSize == 16 {
        let mut val: u16 = 0;
        parsed = safe_strtou16_base(s, &raw mut val, base);
        *out = val as usize;
    } else if kIntTypeSize == 8 {
        let mut val: u8 = 0;
        parsed = safe_strtou8_base(s, &raw mut val, base);
        *out = val as usize;
    }
    parsed
}

/// SimpleAtoi()
///
/// Converts the given string (optionally followed or preceded by ASCII
/// whitespace) into an integer value, returning `true` if successful. The string
/// must reflect a base-10 integer whose value falls within the range of the
/// integer type (optionally preceded by a `+` or `-`). If any errors are
/// encountered, this function returns `false`, leaving `out` in an unspecified
/// state.
pub unsafe fn SimpleAtoi_i32(str_: basic_string_view<i8, char_traits_i8>, out: *mut i32) -> bool {
    safe_strtoi_base_i32(str_, out, 10)
}

pub unsafe fn SimpleAtoi_usize(str_: basic_string_view<i8, char_traits_i8>, out: *mut usize) -> bool {
    safe_strtoi_base_usize(str_, out, 10)
}

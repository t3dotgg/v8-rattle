// Copyright 2024 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/special_values.h

use crate::imports::nan;
use crate::lib::array::array_i32_4;
use crate::test_::unittests::copies::lib::array::{array_f64_8, array_u16_4, array_u32_4};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValues_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValues_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValues_u16 {
    pub _empty: u8,
}

impl SpecialValues_i32 {
    #[inline]
    pub unsafe fn Get() -> array_i32_4 {
        // NB: std::to_array() is not available until C++20.
        array_i32_4 { __elems_: [0, 1, !0, i32::MAX] }
    }
}

impl SpecialValues_u32 {
    #[inline]
    pub unsafe fn Get() -> array_u32_4 {
        // NB: std::to_array() is not available until C++20.
        array_u32_4 { __elems_: [0, 1, !0, u32::MAX >> 1] }
    }
}

impl SpecialValues_u16 {
    #[inline]
    pub unsafe fn Get() -> array_u16_4 {
        // NB: std::to_array() is not available until C++20.
        array_u16_4 { __elems_: [0, 1, !0, (u16::MAX as i32 >> 1) as u16] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValues_f64 {
    pub _empty: u8,
}

impl SpecialValues_f64 {
    #[inline]
    pub unsafe fn Get() -> array_f64_8 {
        array_f64_8 {
            __elems_: [0.0, -0.0, 1.0, -1.0, f64::MAX, f64::INFINITY, -f64::INFINITY, nan(rt::EMPTY.as_ptr())],
        }
    }
}

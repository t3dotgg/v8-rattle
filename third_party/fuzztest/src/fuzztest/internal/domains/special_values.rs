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
use crate::lib::array::array;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValues<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl SpecialValues<i32> {
    #[inline]
    pub unsafe fn get() -> array<i32, 4> {
        // NB: std::to_array() is not available until C++20.
        // For some types, ~T{} is promoted to int. Convert back to T.
        array::<i32, 4> { __elems: [0, 1, !0, i32::MAX] }
    }
}

impl SpecialValues<u32> {
    #[inline]
    pub unsafe fn get() -> array<u32, 4> {
        // NB: std::to_array() is not available until C++20.
        // For some types, ~T{} is promoted to int. Convert back to T.
        array::<u32, 4> { __elems: [0, 1, !0, u32::MAX >> 1] }
    }
}

impl SpecialValues<u16> {
    #[inline]
    pub unsafe fn get() -> array<u16, 4> {
        // NB: std::to_array() is not available until C++20.
        // For some types, ~T{} is promoted to int. Convert back to T.
        array::<u16, 4> { __elems: [0, 1, !0, (u16::MAX as i32 >> 1) as u16] }
    }
}

pub trait Get<T>: Sized {
    unsafe fn get() -> array<T, 4>;
}

impl Get<i32> for SpecialValues<i32> {
    #[inline(always)]
    unsafe fn get() -> array<i32, 4> { SpecialValues::<i32>::get() }
}

impl Get<u32> for SpecialValues<u32> {
    #[inline(always)]
    unsafe fn get() -> array<u32, 4> { SpecialValues::<u32>::get() }
}

impl Get<u16> for SpecialValues<u16> {
    #[inline(always)]
    unsafe fn get() -> array<u16, 4> { SpecialValues::<u16>::get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecialValuesF64 {
    pub _empty: u8,
}

impl SpecialValuesF64 {
    #[inline]
    pub unsafe fn get() -> array<f64, 8> {
        // std::nan is double. Cast to T explicitly.
        array::<f64, 8> {
            __elems: [0.0, -0.0, 1.0, -1.0, f64::MAX, f64::INFINITY, -f64::INFINITY, nan(rt::EMPTY.as_ptr())],
        }
    }
}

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
// From third_party/abseil-cpp/absl/numeric/int128_have_intrinsic.inc

use crate::lib::absl::numeric::int128::{Int128, bit_cast_to_signed};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::New;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// int128_low64()
///
/// Returns the lower 64-bit value of a `int128` value.
#[inline]
pub unsafe fn int128_low64(v: Int128) -> usize { v.v as usize & !0 }

/// int128_high64()
///
/// Returns the higher 64-bit value of a `int128` value.
#[inline]
pub unsafe fn int128_high64(v: Int128) -> isize {
    // Initially cast to unsigned to prevent a right shift on a negative value.
    bit_cast_to_signed((v.v as u128 >> 64) as usize)
}

impl Int128 {
    /// Constructors from arithmetic types
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(v: i32) -> Self { Self { v: v as i128 } }
}

rt::forward!(Int128 as New<i32>: new(v: i32) -> Self = Self::new);

impl Int128 {
    /// NOLINT(runtime/int)
    #[inline]
    pub unsafe fn from_isize(v: isize) -> Self { Self { v: v as i128 } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_i128(v: i128) -> Self { Self { v } }

    #[inline]
    pub unsafe fn to_i128(self) -> i128 { self.v }
}

// Arithmetic operators.

#[inline]
pub unsafe fn add(lhs: Int128, rhs: Int128) -> Int128 { Int128::from_i128(lhs.to_i128().wrapping_add(rhs.to_i128())) }

#[inline]
pub unsafe fn mul(lhs: Int128, rhs: Int128) -> Int128 { Int128::from_i128(lhs.to_i128().wrapping_mul(rhs.to_i128())) }

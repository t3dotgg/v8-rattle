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

use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{BitCastToSigned, int128};

/// Int128Low64()
///
/// Returns the lower 64-bit value of a `int128` value.
#[inline]
pub unsafe fn Int128Low64(v: int128) -> usize { v.v_ as usize & !0 }

/// Int128High64()
///
/// Returns the higher 64-bit value of a `int128` value.
#[inline]
pub unsafe fn Int128High64(v: int128) -> isize {
    // Initially cast to unsigned to prevent a right shift on a negative value.
    BitCastToSigned((v.v_ as u128 >> 64) as usize)
}

impl int128 {
    /// Constructors from arithmetic types
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(v: i32) -> Self { Self { v_: v as i128 } }

    /// NOLINT(runtime/int)
    #[inline]
    pub unsafe fn new_isize(v: isize) -> Self { Self { v_: v as i128 } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_i128(v: i128) -> Self { Self { v_: v } }

    #[inline]
    pub unsafe fn to_i128(self) -> i128 { self.v_ }
}

// Arithmetic operators.

#[inline]
pub unsafe fn op_add(lhs: int128, rhs: int128) -> int128 { int128::new_i128(lhs.to_i128().wrapping_add(rhs.to_i128())) }

#[inline]
pub unsafe fn op_mul(lhs: int128, rhs: int128) -> int128 { int128::new_i128(lhs.to_i128().wrapping_mul(rhs.to_i128())) }

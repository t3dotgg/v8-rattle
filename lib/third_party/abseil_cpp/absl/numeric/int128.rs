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
// File: int128.h
// -----------------------------------------------------------------------------
//
// This header file defines 128-bit integer types, `uint128` and `int128`.
//
// TODO(absl-team): This module is inconsistent as many inline `uint128` methods
// are defined in this file, while many inline `int128` methods are defined in
// the `int128_*_intrinsic.inc` files.
//
// From third_party/abseil-cpp/absl/numeric/int128.h

#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::numeric::int128_have_intrinsic::{Int128High64, Int128Low64};

/// uint128
///
/// An unsigned 128-bit integer type. The API is meant to mimic an intrinsic type
/// as closely as is practical, including exhibiting undefined behavior in
/// analogous cases (e.g. division by zero). This type is intended to be a
/// drop-in replacement once C++ supports an intrinsic `uint128_t` type; when
/// that occurs, existing well-behaved uses of `uint128` will continue to work
/// using that new type.
///
/// Note: code written with this type will continue to compile once `uint128_t`
/// is introduced, provided the replacement helper functions
/// `Uint128(Low|High)64()` and `MakeUint128()` are made.
///
/// A `uint128` supports the following:
///
///   * Implicit construction from integral types
///   * Explicit conversion to integral types
///
/// Additionally, if your compiler supports `__int128`, `uint128` is
/// interoperable with that type. (Abseil checks for this compatibility through
/// the `ABSL_HAVE_INTRINSIC_INT128` macro.)
///
/// However, a `uint128` differs from intrinsic integral types in the following
/// ways:
///
///   * Errors on implicit conversions that do not preserve value (such as
///     loss of precision when converting to float values).
///   * Requires explicit construction from and conversion to floating point
///     types.
///   * Conversion to integral types requires an explicit static_cast() to
///     mimic use of the `-Wnarrowing` compiler flag.
///   * The alignment requirement of `uint128` may differ from that of an
///     intrinsic 128-bit integer type depending on platform and build
///     configuration.
///
/// Example:
///
///     float y = absl::Uint128Max();  // Error. uint128 cannot be implicitly
///                                    // converted to float.
///
///     absl::uint128 v;
///     uint64_t i = v;                         // Error
///     uint64_t i = static_cast<uint64_t>(v);  // OK
///
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct uint128 {
    // TODO(strel) Update implementation to use __int128 once all users of
    // uint128 are fixed to not depend on alignof(uint128) == 8. Also add
    // alignas(16) to class definition to keep alignment consistent across
    // platforms.
    pub lo_: usize,
    pub hi_: usize,
}

// int128
//
// A signed 128-bit integer type. The API is meant to mimic an intrinsic
// integral type as closely as is practical, including exhibiting undefined
// behavior in analogous cases (e.g. division by zero).
//
// An `int128` supports the following:
//
//   * Implicit construction from integral types
//   * Explicit conversion to integral types
//
// However, an `int128` differs from intrinsic integral types in the following
// ways:
//
//   * It is not implicitly convertible to other integral types.
//   * Requires explicit construction from and conversion to floating point
//     types.

/// Additionally, if your compiler supports `__int128`, `int128` is
/// interoperable with that type. (Abseil checks for this compatibility through
/// the `ABSL_HAVE_INTRINSIC_INT128` macro.)
///
/// The design goal for `int128` is that it will be compatible with a future
/// `int128_t`, if that type becomes a part of the standard.
///
/// Example:
///
///     float y = absl::int128(17);  // Error. int128 cannot be implicitly
///                                  // converted to float.
///
///     absl::int128 v;
///     int64_t i = v;                        // Error
///     int64_t i = static_cast<int64_t>(v);  // OK
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct int128 {
    pub v_: i128,
}

/// MakeUInt128()
///
/// Constructs a `uint128` numeric value from two 64-bit unsigned integers.
/// Note that this factory function is the only way to construct a `uint128`
/// from integer values greater than 2^64.
///
/// Example:
///
///   absl::uint128 big = absl::MakeUint128(1, 0);
#[inline]
pub unsafe fn MakeUint128(high: usize, low: usize) -> uint128 { uint128::new_usize_usize(high, low) }

impl uint128 {
    #[inline]
    pub unsafe fn op_shr_assign(this: *mut Self, amount: i32) -> *mut Self {
        *this = op_shr(*this, amount);
        this
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = op_sub(*this, other);
        this
    }

    #[inline]
    pub unsafe fn op_mul_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = op_mul(*this, other);
        this
    }
}

/// Uint128Low64()
///
/// Returns the lower 64-bit value of a `uint128` value.
#[inline]
pub unsafe fn Uint128Low64(v: uint128) -> usize { v.lo_ }

/// Uint128High64()
///
/// Returns the higher 64-bit value of a `uint128` value.
#[inline]
pub unsafe fn Uint128High64(v: uint128) -> usize { v.hi_ }

impl uint128 {
    // Constructors from integer types.

    #[inline]
    pub unsafe fn new_usize_usize(high: usize, low: usize) -> Self { Self { lo_: low, hi_: high } }

    /// Constructors from arithmetic types
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(v: i32) -> Self { Self { lo_: v as usize, hi_: if v < 0 { usize::MAX } else { 0 } } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_u32(v: u32) -> Self { Self { lo_: v as usize, hi_: 0 } }

    /// NOLINT(runtime/int)
    /// NOLINTNEXTLINE(runtime/int)
    #[inline]
    pub unsafe fn new_usize(v: usize) -> Self { Self { lo_: v, hi_: 0 } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new_u128(v: u128) -> Self { Self { lo_: v as usize & !0, hi_: (v >> 64) as usize } }

    /// NOLINT(runtime/explicit)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_int128(v: int128) -> Self { Self { lo_: Int128Low64(v), hi_: Int128High64(v) as usize } }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.lo_ as i32 }

    /// NOLINTNEXTLINE(runtime/int)
    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        // NOLINT(runtime/int)
        // NOLINT(runtime/int)
        self.lo_
    }

    #[inline]
    pub unsafe fn to_u128(self) -> u128 { ((self.hi_ as u128) << 64).wrapping_add(self.lo_ as u128) }
}

// Comparison operators.

#[inline]
pub unsafe fn op_eq(lhs: uint128, rhs: uint128) -> bool { lhs.to_u128() == rhs.to_u128() }

// Arithmetic operators.

// Arithmetic operators.

#[inline]
pub unsafe fn op_shl(lhs: uint128, amount: i32) -> uint128 {
    uint128::new_u128(lhs.to_u128().wrapping_shl(amount as u32))
}

#[inline]
pub unsafe fn op_shr(lhs: uint128, amount: i32) -> uint128 {
    uint128::new_u128(lhs.to_u128().wrapping_shr(amount as u32))
}

#[inline]
pub unsafe fn op_add(lhs: uint128, rhs: uint128) -> uint128 {
    uint128::new_u128(lhs.to_u128().wrapping_add(rhs.to_u128()))
}

#[inline]
pub unsafe fn op_sub(lhs: uint128, rhs: uint128) -> uint128 {
    uint128::new_u128(lhs.to_u128().wrapping_sub(rhs.to_u128()))
}

#[inline]
pub unsafe fn op_mul(lhs: uint128, rhs: uint128) -> uint128 {
    // TODO(strel) Remove once alignment issues are resolved and unsigned __int128
    // can be used for uint128 storage.
    uint128::new_u128(lhs.to_u128().wrapping_mul(rhs.to_u128()))
}

impl int128 {
    // Trivial copy constructor, assignment operator and destructor.

    /// Arithmetic operators
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = crate::lib::third_party::abseil_cpp::absl::numeric::int128_have_intrinsic::op_add(*this, other);
        this
    }
}

/// Casts from unsigned to signed while preserving the underlying binary
/// representation.
#[inline]
pub unsafe fn BitCastToSigned(v: usize) -> isize {
    // Casting an unsigned integer to a signed integer of the same
    // width is implementation defined behavior if the source value would not fit
    // in the destination type. We step around it with a roundtrip bitwise not
    // operation to make sure this function remains constexpr. Clang, GCC, and
    // MSVC optimize this to a no-op on x86-64.
    if (v & (1 << 63)) != 0 { !(!v as isize) } else { v as isize }
}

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
use crate::lib::absl::numeric::int128_have_intrinsic;
#[cfg(feature = "v8")]
use crate::lib::absl::numeric::int128_have_intrinsic::{int128_high64, int128_low64};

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
/// `Uint128(Low|High)64()` and `make_uint128()` are made.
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
    pub lo: usize,
    pub hi: usize,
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
    pub v: i128,
}

/// MakeUInt128()
///
/// Constructs a `uint128` numeric value from two 64-bit unsigned integers.
/// Note that this factory function is the only way to construct a `uint128`
/// from integer values greater than 2^64.
///
/// Example:
///
///   absl::uint128 big = absl::make_uint128(1, 0);
#[inline]
pub unsafe fn make_uint128(high: usize, low: usize) -> uint128 { uint128::with_high(high, low) }

impl uint128 {
    #[inline]
    pub unsafe fn shr_assign(this: *mut Self, amount: i32) -> *mut Self {
        *this = shr(*this, amount);
        this
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = sub(*this, other);
        this
    }

    #[inline]
    pub unsafe fn mul_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = mul(*this, other);
        this
    }
}

/// uint128_low64()
///
/// Returns the lower 64-bit value of a `uint128` value.
#[inline]
pub unsafe fn uint128_low64(v: uint128) -> usize { v.lo }

/// uint128_high64()
///
/// Returns the higher 64-bit value of a `uint128` value.
#[inline]
pub unsafe fn uint128_high64(v: uint128) -> usize { v.hi }

impl uint128 {
    // Constructors from integer types.

    #[inline]
    pub unsafe fn with_high(high: usize, low: usize) -> Self { Self { lo: low, hi: high } }

    /// Constructors from arithmetic types
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(v: i32) -> Self { Self { lo: v as usize, hi: if v < 0 { usize::MAX } else { 0 } } }
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> Self;
}

impl uint128 {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_u32(v: u32) -> Self { Self { lo: v as usize, hi: 0 } }
}

impl New<u32> for uint128 {
    #[inline(always)]
    unsafe fn new(v: u32) -> Self { uint128::from_u32(v) }
}

impl uint128 {
    /// NOLINT(runtime/int)
    /// NOLINTNEXTLINE(runtime/int)
    #[inline]
    pub unsafe fn from_usize(v: usize) -> Self { Self { lo: v, hi: 0 } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_u128(v: u128) -> Self { Self { lo: v as usize & !0, hi: (v >> 64) as usize } }

    /// NOLINT(runtime/explicit)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_int128(v: int128) -> Self { Self { lo: int128_low64(v), hi: int128_high64(v) as usize } }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.lo as i32 }

    /// NOLINTNEXTLINE(runtime/int)
    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        // NOLINT(runtime/int)
        // NOLINT(runtime/int)
        self.lo
    }

    #[inline]
    pub unsafe fn to_u128(self) -> u128 { ((self.hi as u128) << 64).wrapping_add(self.lo as u128) }
}

// Comparison operators.

#[inline]
pub unsafe fn eq(lhs: uint128, rhs: uint128) -> bool { lhs.to_u128() == rhs.to_u128() }

// Arithmetic operators.

// Arithmetic operators.

#[inline]
pub unsafe fn shl(lhs: uint128, amount: i32) -> uint128 {
    uint128::from_u128(lhs.to_u128().wrapping_shl(amount as u32))
}

#[inline]
pub unsafe fn shr(lhs: uint128, amount: i32) -> uint128 {
    uint128::from_u128(lhs.to_u128().wrapping_shr(amount as u32))
}

#[inline]
pub unsafe fn add(lhs: uint128, rhs: uint128) -> uint128 {
    uint128::from_u128(lhs.to_u128().wrapping_add(rhs.to_u128()))
}

#[inline]
pub unsafe fn sub(lhs: uint128, rhs: uint128) -> uint128 {
    uint128::from_u128(lhs.to_u128().wrapping_sub(rhs.to_u128()))
}

#[inline]
pub unsafe fn mul(lhs: uint128, rhs: uint128) -> uint128 {
    // TODO(strel) Remove once alignment issues are resolved and unsigned __int128
    // can be used for uint128 storage.
    uint128::from_u128(lhs.to_u128().wrapping_mul(rhs.to_u128()))
}

impl int128 {
    // Trivial copy constructor, assignment operator and destructor.

    /// Arithmetic operators
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: Self) -> *mut Self {
        *this = int128_have_intrinsic::add(*this, other);
        this
    }
}

/// Casts from unsigned to signed while preserving the underlying binary
/// representation.
#[inline]
pub unsafe fn bit_cast_to_signed(v: usize) -> isize {
    // Casting an unsigned integer to a signed integer of the same
    // width is implementation defined behavior if the source value would not fit
    // in the destination type. We step around it with a roundtrip bitwise not
    // operation to make sure this function remains constexpr. Clang, GCC, and
    // MSVC optimize this to a no-op on x86-64.
    if (v & (1 << 63)) != 0 { !(!v as isize) } else { v as isize }
}

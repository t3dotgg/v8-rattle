// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/diy-fp.h

use crate::lib::absl::numeric::int128;
use crate::lib::absl::numeric::int128::{Uint128, uint128_high64, uint128_low64};

/// This "Do It Yourself Floating Point" class implements a floating-point number
/// with a uint64 significand and an int exponent. Normalized DiyFp numbers will
/// have the most significant bit of the significand set.
/// Multiplication and Subtraction do not normalize their results.
/// DiyFp are not designed to contain special doubles (NaN and Infinity).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFp {
    pub f: usize,
    pub e: i32,
}

impl DiyFp {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).f = (*other).f;
        (*this).e = (*other).e;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).f = (*other).f;
        (*this).e = (*other).e;
        this
    }

    pub const SIGNIFICAND_SIZE: i32 = 64;

    #[inline]
    pub unsafe fn new() -> Self { Self { f: 0, e: 0 } }

    #[inline]
    pub unsafe fn with_usize(f: usize, e: i32) -> Self { Self { f, e } }

    /// this = this - other.
    /// The exponents of both numbers must be the same and the significand of this
    /// must be bigger than the significand of other.
    /// The result will not be normalized.
    #[inline]
    pub unsafe fn subtract(this: *mut Self, other: Self) {
        rt::dcheck!((*this).e == other.e);
        rt::dcheck!((*this).f >= other.f);
        (*this).f = (*this).f.wrapping_sub(other.f);
    }

    /// Returns a - b.
    /// The exponents of both numbers must be the same and this must be bigger
    /// than other. The result will not be normalized.
    #[inline]
    pub unsafe fn minus(a: Self, b: Self) -> Self {
        let mut result = a;
        Self::subtract(&raw mut result, b);
        result
    }

    #[inline]
    pub unsafe fn multiply(this: *mut Self, other: Self) { Self::assign_move(this, &mut Self::times(*this, other)); }

    /// returns a * b;
    #[inline]
    pub unsafe fn times(a: Self, b: Self) -> Self {
        let mul = int128::mul(Uint128::from_usize(a.f), Uint128::from_usize(b.f));
        let hi = uint128_high64(mul);
        let lo = uint128_low64(mul);
        Self::with_usize(hi.wrapping_add(lo >> 63), a.e.wrapping_add(b.e).wrapping_add(64))
    }

    #[inline]
    pub unsafe fn normalize(this: *mut Self) {
        rt::dcheck!((*this).f != 0);
        let mut f = (*this).f;
        let mut e = (*this).e;
        // This method is mainly called for normalizing boundaries. In general
        // boundaries need to be shifted by 10 bits. We thus optimize for this case.
        let _10_ms_bits: usize = 0x3FF << 54;
        while (f & _10_ms_bits) == 0 {
            f <<= 10;
            e = e.wrapping_sub(10);
        }
        while (f & Self::UINT64_MSB) == 0 {
            f <<= 1;
            e = e.wrapping_sub(1);
        }
        (*this).f = f;
        (*this).e = e;
    }

    #[inline]
    pub unsafe fn normalize_with_diy_fp(a: Self) -> Self {
        let mut result = a;
        Self::normalize(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn f(self) -> usize { self.f }

    #[inline]
    pub unsafe fn e(self) -> i32 { self.e }

    #[inline]
    pub unsafe fn set_f(this: *mut Self, new_value: usize) { (*this).f = new_value; }

    #[inline]
    pub unsafe fn set_e(this: *mut Self, new_value: i32) { (*this).e = new_value; }

    pub const UINT64_MSB: usize = 1 << 63;
}

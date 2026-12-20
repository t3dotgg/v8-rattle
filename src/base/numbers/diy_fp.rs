// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/diy-fp.h

use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{Uint128High64, Uint128Low64, op_mul, uint128};

/// This "Do It Yourself Floating Point" class implements a floating-point number
/// with a uint64 significand and an int exponent. Normalized DiyFp numbers will
/// have the most significant bit of the significand set.
/// Multiplication and Subtraction do not normalize their results.
/// DiyFp are not designed to contain special doubles (NaN and Infinity).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiyFp {
    pub f_: usize,
    pub e_: i32,
}

impl DiyFp {
    #[inline]
    pub unsafe fn base_op_assign_DiyFp_ref_0308a(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).f_ = (*p1).f_;
        (*this).e_ = (*p1).e_;
        this
    }

    #[inline]
    pub unsafe fn base_op_assign_DiyFp_ref_94da7(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).f_ = (*p1).f_;
        (*this).e_ = (*p1).e_;
        this
    }

    pub const kSignificandSize: i32 = 64;

    #[inline]
    pub unsafe fn new() -> Self { Self { f_: 0, e_: 0 } }

    #[inline]
    pub unsafe fn new_usize(f: usize, e: i32) -> Self { Self { f_: f, e_: e } }

    /// this = this - other.
    /// The exponents of both numbers must be the same and the significand of this
    /// must be bigger than the significand of other.
    /// The result will not be normalized.
    #[inline]
    pub unsafe fn Subtract(this: *mut Self, other: Self) { (*this).f_ = (*this).f_.wrapping_sub(other.f_); }

    /// Returns a - b.
    /// The exponents of both numbers must be the same and this must be bigger
    /// than other. The result will not be normalized.
    #[inline]
    pub unsafe fn Minus(a: Self, b: Self) -> Self {
        let mut result = a;
        Self::Subtract(&raw mut result, b);
        result
    }

    #[inline]
    pub unsafe fn Multiply(this: *mut Self, other: Self) {
        Self::base_op_assign_DiyFp_ref_94da7(this, &mut Self::Times(*this, other));
    }

    /// returns a * b;
    #[inline]
    pub unsafe fn Times(a: Self, b: Self) -> Self {
        let mul = op_mul(uint128::new_usize(a.f_), uint128::new_usize(b.f_));
        let hi = Uint128High64(mul);
        let lo = Uint128Low64(mul);
        Self::new_usize(hi.wrapping_add(lo >> 63), a.e_.wrapping_add(b.e_).wrapping_add(64))
    }

    #[inline]
    pub unsafe fn Normalize(this: *mut Self) {
        let mut f = (*this).f_;
        let mut e = (*this).e_;
        // This method is mainly called for normalizing boundaries. In general
        // boundaries need to be shifted by 10 bits. We thus optimize for this case.
        let k10MSBits: usize = 0x3FF << 54;
        while (f & k10MSBits) == 0 {
            f <<= 10;
            e = e.wrapping_sub(10);
        }
        while (f & Self::kUint64MSB) == 0 {
            f <<= 1;
            e = e.wrapping_sub(1);
        }
        (*this).f_ = f;
        (*this).e_ = e;
    }

    #[inline]
    pub unsafe fn Normalize_DiyFp_ref(a: Self) -> Self {
        let mut result = a;
        Self::Normalize(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn f(self) -> usize { self.f_ }

    #[inline]
    pub unsafe fn e(self) -> i32 { self.e_ }

    #[inline]
    pub unsafe fn set_f(this: *mut Self, new_value: usize) { (*this).f_ = new_value; }

    #[inline]
    pub unsafe fn set_e(this: *mut Self, new_value: i32) { (*this).e_ = new_value; }

    pub const kUint64MSB: usize = 1 << 63;
}

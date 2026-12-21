//===-- Utilities for double-double data type. ------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/double_double.h

use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Dekker's FastTwoSum:
///   r_hi + r_lo ~ a + b
/// In precision `p`, it's exact if `lsb(a) >= ulp(b)` and one of the following
/// conditions satisfies:
///   (i)   rounding mode = RN
///   (ii)  e_a - e_b <= p
///   (iii) rounding mode = RD and b >= 0
///   (iv)  rounding mode = RU and b <= 0
///   (v)   rounding mode = RZ and ab >= 0
/// Otherwise, the errors err = (a + b) - (r_hi + r_lo) is bounded by:
///   |err| <= 2^(-2p + 1) * ufp(a + b) <= 2^(-2p + 1) * ufp(r_hi)
/// when `lsb(a) >= ulp(b)`.
/// In particular,
///   |err| <=  2^-47 * ufp(r_hi) for single precision,
///         <= 2^-105 * ufp(r_hi) for double precision.
/// If the condition `lsb(a) >= ulp(b)` does NOT satisfy, then:
///   |err| < 3 * 2^(-p) * |r_hi|.
/// Reference:
///   Jeannerod, C.-P. and Zimmermann, P., "FastTwoSum revisited", ARITH 2025,
///     <https://www.arith2025.org/proceedings/215900a141.pdf>.
#[inline]
pub unsafe fn exact_add_no_fast2_sum(a: f64, b: f64) -> NumberPair {
    let mut r = NumberPair::new();
    r.hi = a + b;
    let t1 = r.hi - a;
    let t2 = r.hi - t1;
    let t3 = b - t1;
    let t4 = a - t2;
    r.lo = t3 + t4;
    r
}

#[inline]
pub unsafe fn exact_add_fast2_sum(a: f64, b: f64) -> NumberPair {
    let mut r = NumberPair::new();
    r.hi = a + b;
    let t = r.hi - a;
    r.lo = b - t;
    r
}

#[inline]
pub unsafe fn exact_sub(a: f64, b: f64) -> NumberPair {
    let mut r = NumberPair::new();
    r.hi = a - b;
    let t = a - r.hi;
    r.lo = t - b;
    r
}

/// Following the above analysis of FastTwoSum,
/// If `lsb(a.hi) >= ulp(b.hi)`, then the errors:
///   err = (a.hi + a.lo + b.hi + b.lo) - (r.hi - r.lo) is bounded by:
///   |err| < 2^(-2p) * ufp(r.hi) + 2^(-p + 2) * ufp(a.lo + b.lo).
#[inline]
pub unsafe fn add(a: NumberPair, b: NumberPair) -> NumberPair {
    let r = exact_add_fast2_sum(a.hi, b.hi);
    let lo = a.lo + b.lo;
    let r_lo = r.lo + lo;
    exact_add_fast2_sum(r.hi, r_lo)
}

/// Note: When FMA instruction is not available, the `exact_mult` function is
/// only correct for round-to-nearest mode.  See:
///   Zimmermann, P., "Note on the Veltkamp/Dekker Algorithms with Directed
///   Roundings," https://inria.hal.science/hal-04480440.
/// Using Theorem 1 in the paper above, without FMA instruction, if we restrict
/// the generated constants to precision <= 51, and splitting it by 2^28 + 1,
/// then a * b = r.hi + r.lo is exact for all rounding modes.
#[inline]
pub unsafe fn exact_mult(a: f64, b: f64) -> NumberPair {
    let mut r = NumberPair::new();
    r.hi = a * b;
    r.lo = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(a, b, -r.hi);
    r
}

#[inline]
pub unsafe fn quick_mult(a: f64, b: NumberPair) -> NumberPair {
    let mut r = exact_mult(a, b.hi);
    r.lo = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(a, b.lo, r.lo);
    r
}

#[inline]
pub unsafe fn quick_mult_number_pair(a: NumberPair, b: NumberPair) -> NumberPair {
    let mut r = exact_mult(a.hi, b.hi);
    let t1 = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(a.hi, b.lo, r.lo);
    let t2 = crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(a.lo, b.hi, t1);
    r.lo = t2;
    r
}

/// Assuming |c| >= |a * b|.
#[inline]
pub unsafe fn multiply_add(a: NumberPair, b: NumberPair, c: NumberPair) -> NumberPair {
    add(c, quick_mult_number_pair(a, b))
}

/// Accurate double-double division, following Karp-Markstein's trick for
/// division, implemented in the CORE-MATH project at:
/// https://gitlab.inria.fr/core-math/core-math/-/blob/master/src/binary64/tan/tan.c#L1855
///
/// Error bounds:
/// Let a = ah + al, b = bh + bl.
/// Let r = rh + rl be the approximation of (ah + al) / (bh + bl).
/// Then:
///   (ah + al) / (bh + bl) - rh =
/// = ((ah - bh * rh) + (al - bl * rh)) / (bh + bl)
/// = (1 + O(bl/bh)) * ((ah - bh * rh) + (al - bl * rh)) / bh
/// Let q = round(1/bh), then the above expressions are approximately:
/// = (1 + O(bl / bh)) * (1 + O(2^-52)) * q * ((ah - bh * rh) + (al - bl * rh))
/// So we can compute:
///   rl = q * (ah - bh * rh) + q * (al - bl * rh)
/// as accurate as possible, then the error is bounded by:
///   |(ah + al) / (bh + bl) - (rh + rl)| < O(bl/bh) * (2^-52 + al/ah + bl/bh)
#[inline]
pub unsafe fn div(a: NumberPair, b: NumberPair) -> NumberPair {
    let mut r = NumberPair::new();
    let q: f64 = 1.0 / b.hi;
    r.hi = a.hi * q;
    let e_hi =
        crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(b.hi, -r.hi, a.hi);
    let e_lo =
        crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(b.lo, -r.hi, a.lo);
    r.lo = q * (e_hi + e_lo);
    r
}

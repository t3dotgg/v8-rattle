//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Common header for PolyEval implementations.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/PolyEval.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::multiply_add_NumberPair_f64;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::{DyadicFloat, multiply_add_128};
use crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair_f64;

// Evaluate polynomial using Horner's Scheme:
// With polyeval(x, a_0, a_1, ..., a_n) = a_n * x^n + ... + a_1 * x + a_0, we
// evaluated it as:  a_0 + x * (a_1 + x * ( ... (a_(n-1) + x * a_n) ... ) ) ).
// We will use FMA instructions if available.
// Example: to evaluate x^3 + 2*x^2 + 3*x + 4, call
//   polyeval( x, 4.0, 3.0, 2.0, 1.0 )

#[inline]
pub unsafe fn polyeval_NumberPair_f64(p1: *const NumberPair_f64, a0: NumberPair_f64) -> NumberPair_f64 { a0 }

#[inline]
pub unsafe fn polyeval_DyadicFloat_128(
    p1: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    *a0
}

#[inline]
pub unsafe fn polyeval_f64(p1: f64, a0: f64) -> f64 { a0 }

#[inline]
pub unsafe fn polyeval_NumberPair_f64_ede5(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
    a_4: NumberPair_f64,
    a_5: NumberPair_f64,
    a_6: NumberPair_f64,
    a_7: NumberPair_f64,
    a_8: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64_867d(x, a, a_4, a_5, a_6, a_7, a_8), a0)
}

#[inline]
pub unsafe fn polyeval_NumberPair_f64_867d(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
    a_4: NumberPair_f64,
    a_5: NumberPair_f64,
    a_6: NumberPair_f64,
    a_7: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64_4042(x, a, a_4, a_5, a_6, a_7), a0)
}

#[inline]
pub unsafe fn polyeval_NumberPair_f64_4042(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
    a_4: NumberPair_f64,
    a_5: NumberPair_f64,
    a_6: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64_02e2(x, a, a_4, a_5, a_6), a0)
}

#[inline]
pub unsafe fn polyeval_NumberPair_f64_02e2(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
    a_4: NumberPair_f64,
    a_5: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64_a6c6(x, a, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_NumberPair_f64_a6c6(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
    a_4: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64_NumberPair_f64(x, a, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_NumberPair_f64_NumberPair_f64(
    x: *const NumberPair_f64,
    a0: NumberPair_f64,
    a: NumberPair_f64,
) -> NumberPair_f64 {
    multiply_add_NumberPair_f64(*x, polyeval_NumberPair_f64(x, a), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_dd27(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
    a_13: *const DyadicFloat<128, 2>,
    a_14: *const DyadicFloat<128, 2>,
    a_15: *const DyadicFloat<128, 2>,
    a_16: *const DyadicFloat<128, 2>,
    a_17: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(
        x,
        &polyeval_DyadicFloat_128_bba6(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15, a_16, a_17,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_bba6(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
    a_13: *const DyadicFloat<128, 2>,
    a_14: *const DyadicFloat<128, 2>,
    a_15: *const DyadicFloat<128, 2>,
    a_16: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(
        x,
        &polyeval_DyadicFloat_128_c244(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15, a_16),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_c244(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
    a_13: *const DyadicFloat<128, 2>,
    a_14: *const DyadicFloat<128, 2>,
    a_15: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(
        x,
        &polyeval_DyadicFloat_128_16c9(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_16c9(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
    a_13: *const DyadicFloat<128, 2>,
    a_14: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(
        x,
        &polyeval_DyadicFloat_128_0507(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_0507(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
    a_13: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_d9d5(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_d9d5(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
    a_12: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_1890(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_1890(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
    a_11: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_fa63(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_fa63(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
    a_10: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_9348(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_9348(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
    a_9: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_a87a(x, a, a_4, a_5, a_6, a_7, a_8, a_9), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_a87a(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_5cb4(x, a, a_4, a_5, a_6, a_7, a_8), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_5cb4(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_ee8a(x, a, a_4, a_5, a_6, a_7), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_ee8a(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_6f2d(x, a, a_4, a_5, a_6), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_6f2d(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_4a69(x, a, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_4a69(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128_DyadicFloat_128(x, a, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_DyadicFloat_128_DyadicFloat_128(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    multiply_add_128(x, &polyeval_DyadicFloat_128(x, a), a0)
}

#[inline]
pub unsafe fn polyeval_f64_f64_f64_f64(x: f64, a0: f64, a: f64, a_4: f64, a_5: f64) -> f64 {
    multiply_add(x, polyeval_f64_f64_f64(x, a, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_f64_f64_f64(x: f64, a0: f64, a: f64, a_4: f64) -> f64 {
    multiply_add(x, polyeval_f64_f64(x, a, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_f64_f64(x: f64, a0: f64, a: f64) -> f64 { multiply_add(x, polyeval_f64(x, a), a0) }

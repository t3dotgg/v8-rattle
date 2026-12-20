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
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::double_double::multiply_add;
use crate::third_party::llvm_libc::src::src::__support::FPUtil::dyadic_float::DyadicFloat;
use crate::third_party::llvm_libc::src::src::__support::number_pair::NumberPair;

// Evaluate polynomial using Horner's Scheme:
// With polyeval(x, a_0, a_1, ..., a_n) = a_n * x^n + ... + a_1 * x + a_0, we
// evaluated it as:  a_0 + x * (a_1 + x * ( ... (a_(n-1) + x * a_n) ... ) ) ).
// We will use FMA instructions if available.
// Example: to evaluate x^3 + 2*x^2 + 3*x + 4, call
//   polyeval( x, 4.0, 3.0, 2.0, 1.0 )

#[inline]
pub unsafe fn polyeval_f64(p1: *const NumberPair, a0: NumberPair) -> NumberPair { a0 }

#[inline]
pub unsafe fn polyeval_dyadic_float(
    p1: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    *a0
}

#[inline]
pub unsafe fn polyeval_f64_2(p1: f64, a0: f64) -> f64 { a0 }

#[inline]
pub unsafe fn polyeval_with_a_f64_f64_f64(
    x: *const NumberPair,
    a0: NumberPair,
    a: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
    a_6: NumberPair,
    a_7: NumberPair,
    a_8: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_a_f64_f64_f64_2(x, a, a_4, a_5, a_6, a_7, a_8), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_f64_f64_f64_2(
    x: *const NumberPair,
    a0: NumberPair,
    a: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
    a_6: NumberPair,
    a_7: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_a_f64_f64_f64_3(x, a, a_4, a_5, a_6, a_7), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_f64_f64_f64_3(
    x: *const NumberPair,
    a0: NumberPair,
    a: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
    a_6: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_a_f64_f64(x, a, a_4, a_5, a_6), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_f64_f64(
    x: *const NumberPair,
    a0: NumberPair,
    a: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_a_f64_2(x, a, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_f64_2(
    x: *const NumberPair,
    a0: NumberPair,
    a: NumberPair,
    a_4: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_a_f64(x, a, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_f64(x: *const NumberPair, a0: NumberPair, a: NumberPair) -> NumberPair {
    multiply_add(*x, polyeval_f64(x, a), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_2(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15, a_16, a_17,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_2(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_3(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15, a_16,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_3(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_4(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_4(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_5(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_5(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_6(
            x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13,
        ),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_6(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_7(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_7(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_8(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_8(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_9(x, a, a_4, a_5, a_6, a_7, a_8, a_9, a_10),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_9(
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
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_10(x, a, a_4, a_5, a_6, a_7, a_8, a_9),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_10(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
    a_8: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_11(x, a, a_4, a_5, a_6, a_7, a_8),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_11(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
    a_7: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        &polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_12(x, a, a_4, a_5, a_6, a_7),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float_dyadic_float_12(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
    a_6: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, &polyeval_with_a_dyadic_float_dyadic_float(x, a, a_4, a_5, a_6), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_dyadic_float(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
    a_5: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, &polyeval_with_a_dyadic_float_2(x, a, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float_2(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
    a_4: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, &polyeval_with_a_dyadic_float(x, a, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_with_a_dyadic_float(
    x: *const DyadicFloat<128, 2>,
    a0: *const DyadicFloat<128, 2>,
    a: *const DyadicFloat<128, 2>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, &polyeval_dyadic_float(x, a), a0)
}

#[inline]
pub unsafe fn polyeval_f64_with_a_f64_f64(x: f64, a0: f64, a: f64, a_4: f64, a_5: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
        x,
        polyeval_f64_with_a_f64(x, a, a_4, a_5),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_f64_with_a_f64(x: f64, a0: f64, a: f64, a_4: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
        x,
        polyeval_f64_with_a(x, a, a_4),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_f64_with_a(x: f64, a0: f64, a: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(x, polyeval_f64_2(x, a), a0)
}

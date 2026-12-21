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
use rt::{Place as _, Ptr, Text as _};

// Evaluate polynomial using Horner's Scheme:
// With polyeval(x, a_0, a_1, ..., a_n) = a_n * x^n + ... + a_1 * x + a_0, we
// evaluated it as:  a_0 + x * (a_1 + x * ( ... (a_(n-1) + x * a_n) ... ) ) ).
// We will use FMA instructions if available.
// Example: to evaluate x^3 + 2*x^2 + 3*x + 4, call
//   polyeval( x, 4.0, 3.0, 2.0, 1.0 )

#[inline]
pub unsafe fn polyeval_f64(p1: Ptr<NumberPair>, a0: NumberPair) -> NumberPair { a0 }

#[inline]
pub unsafe fn polyeval_dyadic_float(p1: Ptr<DyadicFloat<128, 2>>, a0: Ptr<DyadicFloat<128, 2>>) -> DyadicFloat<128, 2> {
    *a0
}

#[inline]
pub unsafe fn polyeval_f64_2(p1: f64, a0: f64) -> f64 { a0 }

#[inline]
pub unsafe fn polyeval_with_value_with_6_args_2(
    x: Ptr<NumberPair>,
    a0: NumberPair,
    a: NumberPair,
    a_2: NumberPair,
    a_3: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
    a_6: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_value_with_5_args_2(x, a, a_2, a_3, a_4, a_5, a_6), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_5_args_2(
    x: Ptr<NumberPair>,
    a0: NumberPair,
    a: NumberPair,
    a_2: NumberPair,
    a_3: NumberPair,
    a_4: NumberPair,
    a_5: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_value_with_4_args_2(x, a, a_2, a_3, a_4, a_5), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_4_args_2(
    x: Ptr<NumberPair>,
    a0: NumberPair,
    a: NumberPair,
    a_2: NumberPair,
    a_3: NumberPair,
    a_4: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_value_with_3_args_2(x, a, a_2, a_3, a_4), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_3_args_2(
    x: Ptr<NumberPair>,
    a0: NumberPair,
    a: NumberPair,
    a_2: NumberPair,
    a_3: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_value_with_2_args_2(x, a, a_2, a_3), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_2_args_2(
    x: Ptr<NumberPair>,
    a0: NumberPair,
    a: NumberPair,
    a_2: NumberPair,
) -> NumberPair {
    multiply_add(*x, polyeval_with_value_with_arg_2(x, a, a_2), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_arg_2(x: Ptr<NumberPair>, a0: NumberPair, a: NumberPair) -> NumberPair {
    multiply_add(*x, polyeval_f64(x, a), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_15_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
    a_11: Ptr<DyadicFloat<128, 2>>,
    a_12: Ptr<DyadicFloat<128, 2>>,
    a_13: Ptr<DyadicFloat<128, 2>>,
    a_14: Ptr<DyadicFloat<128, 2>>,
    a_15: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_14_args(
            x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14, a_15,
        )),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_14_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
    a_11: Ptr<DyadicFloat<128, 2>>,
    a_12: Ptr<DyadicFloat<128, 2>>,
    a_13: Ptr<DyadicFloat<128, 2>>,
    a_14: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_13_args(
            x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13, a_14,
        )),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_13_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
    a_11: Ptr<DyadicFloat<128, 2>>,
    a_12: Ptr<DyadicFloat<128, 2>>,
    a_13: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_12_args(
            x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12, a_13,
        )),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_12_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
    a_11: Ptr<DyadicFloat<128, 2>>,
    a_12: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_11_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11, a_12)),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_11_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
    a_11: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_10_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10, a_11)),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_10_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
    a_10: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_9_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9, a_10)),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_9_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
    a_9: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_8_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8, a_9)),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_8_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
    a_8: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(
        x,
        Ptr::to(&mut polyeval_with_value_with_7_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7, a_8)),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_with_value_with_7_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
    a_7: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_6_args(x, a, a_2, a_3, a_4, a_5, a_6, a_7)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_6_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
    a_6: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_5_args(x, a, a_2, a_3, a_4, a_5, a_6)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_5_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
    a_5: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_4_args(x, a, a_2, a_3, a_4, a_5)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_4_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
    a_4: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_3_args(x, a, a_2, a_3, a_4)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_3_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
    a_3: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_2_args(x, a, a_2, a_3)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_2_args(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
    a_2: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_with_value_with_arg(x, a, a_2)), a0)
}

#[inline]
pub unsafe fn polyeval_with_value_with_arg(
    x: Ptr<DyadicFloat<128, 2>>,
    a0: Ptr<DyadicFloat<128, 2>>,
    a: Ptr<DyadicFloat<128, 2>>,
) -> DyadicFloat<128, 2> {
    dyadic_float::multiply_add(x, Ptr::to(&mut polyeval_dyadic_float(x, a)), a0)
}

#[inline]
pub unsafe fn polyeval_f64_with_f64_with_3_args(x: f64, a0: f64, a: f64, a_2: f64, a_3: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
        x,
        polyeval_f64_with_f64_with_2_args(x, a, a_2, a_3),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_f64_with_f64_with_2_args(x: f64, a0: f64, a: f64, a_2: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(
        x,
        polyeval_f64_with_f64_with_arg(x, a, a_2),
        a0,
    )
}

#[inline]
pub unsafe fn polyeval_f64_with_f64_with_arg(x: f64, a0: f64, a: f64) -> f64 {
    crate::third_party::llvm_libc::src::src::__support::FPUtil::multiply_add::multiply_add(x, polyeval_f64_2(x, a), a0)
}

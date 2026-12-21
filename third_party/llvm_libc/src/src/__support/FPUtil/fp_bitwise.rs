//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
///
/// \file
/// Bitwise operations on floating-point numbers.
///
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/fp_bitwise.h
use crate::third_party::llvm_libc::src::src::__support::FPUtil::FPBits::FPLayoutIEEE754Binary64;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Bitwise AND of two floating-point values (a & b), performed directly in
/// FP/SIMD registers when SSE2 or AArch64 NEON is available to avoid GPR
/// round-trips.
#[inline(always)]
pub unsafe fn fp_and(a: f64, b: f64) -> f64 {
    rt::x86::_mm_cvtsd_f64(rt::x86::_mm_and_pd(rt::x86::_mm_set_sd(a), rt::x86::_mm_set_sd(b)))
}

/// Bitwise XOR of two floating-point values (a ^ b), performed directly in
/// FP/SIMD registers when SSE2 or AArch64 NEON is available to avoid GPR
/// round-trips.
#[inline(always)]
pub unsafe fn fp_xor(a: f64, b: f64) -> f64 {
    rt::x86::_mm_cvtsd_f64(rt::x86::_mm_xor_pd(rt::x86::_mm_set_sd(a), rt::x86::_mm_set_sd(b)))
}

/// Directly add an integer `hi` to the exponent field of a floating-point value
/// `r`. It is equivalent to scaling `r` by 2^hi when both `r` and the resulting
/// bits are normal.
/// The default implementation bit-casts `r` to its unsigned storage type, shifts
/// `hi` to the exponent field, adds the shifted `hi` to `r`'s bits, and
/// bit-casts the result back to `T`.
/// When SSE2 or AArch64 NEON is available, `float` and `double` use SIMD
/// intrinsics to keep `r` in the FP/SIMD register and perform the shift and
/// integer addition directly in the FP/SIMD registers, avoiding a GPR
/// round-trip.
#[inline(always)]
pub unsafe fn scale_exp2(r: f64, hi: i32) -> f64 {
    let v_exp: rt::x86::__m128i =
        rt::x86::_mm_slli_epi64(rt::x86::_mm_cvtsi32_si128(hi), FPLayoutIEEE754Binary64::FRACTION_LEN);
    let v_r: rt::x86::__m128i = rt::x86::_mm_castpd_si128(rt::x86::_mm_set_sd(r));
    rt::x86::_mm_cvtsd_f64(rt::x86::_mm_castsi128_pd(rt::x86::_mm_add_epi64(v_exp, v_r)))
}

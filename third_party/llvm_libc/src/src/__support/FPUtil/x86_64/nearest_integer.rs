//===--- Round floating point to nearest integer on x86-64 ------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/x86_64/nearest_integer.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn nearest_integer(x: f64) -> f64 {
    let xmm: rt::x86::__m128d = rt::x86::_mm_set_sd(x); // NOLINT
    let ymm: rt::x86::__m128d = rt::x86::_mm_round_sd::<8>(xmm, xmm); // NOLINT
    rt::x86::_mm_cvtsd_f64(ymm)
}

//===-- Utilities for pairs of numbers. -------------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/number_pair.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberPair_f64 {
    pub lo: f64,
    pub hi: f64,
}

impl NumberPair_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { lo: 0.0, hi: 0.0 } }
}

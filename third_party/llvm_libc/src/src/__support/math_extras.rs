//===-- Mimics llvm/Support/MathExtras.h ------------------------*- C++ -*-===//
// Provides useful math functions.
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/math_extras.h

use rt::{Place as _, Ptr, Text as _};

/// Returns the result of 'a + b' taking into account 'carry_in'.
/// The carry out is stored in 'carry_out' it not 'nullptr', dropped otherwise.
/// We keep the pass by pointer interface for consistency with the intrinsic.
#[inline]
pub unsafe fn add_with_carry(a: usize, b: usize, carry_in: usize, carry_out: Ptr<usize>) -> usize {
    rt::addc(a, b, carry_in, carry_out)
}

pub unsafe fn add_with_carry_plain(p0: usize, p1: usize, p2: usize, p3: *mut usize) -> usize {
    add_with_carry(p0, p1, p2, Ptr::new(p3))
}

/// Returns the result of 'a - b' taking into account 'carry_in'.
/// The carry out is stored in 'carry_out' it not 'nullptr', dropped otherwise.
/// We keep the pass by pointer interface for consistency with the intrinsic.
#[inline]
pub unsafe fn sub_with_borrow(a: usize, b: usize, carry_in: usize, carry_out: Ptr<usize>) -> usize {
    rt::subc(a, b, carry_in, carry_out)
}

pub unsafe fn sub_with_borrow_plain(p0: usize, p1: usize, p2: usize, p3: *mut usize) -> usize {
    sub_with_borrow(p0, p1, p2, Ptr::new(p3))
}

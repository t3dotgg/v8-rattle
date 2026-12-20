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

/// Returns the result of 'a + b' taking into account 'carry_in'.
/// The carry out is stored in 'carry_out' it not 'nullptr', dropped otherwise.
/// We keep the pass by pointer interface for consistency with the intrinsic.
#[inline]
pub unsafe fn add_with_carry_usize(a: usize, b: usize, carry_in: usize, carry_out: *mut usize) -> usize {
    rt::addc(a, b, carry_in, carry_out)
}

/// Returns the result of 'a - b' taking into account 'carry_in'.
/// The carry out is stored in 'carry_out' it not 'nullptr', dropped otherwise.
/// We keep the pass by pointer interface for consistency with the intrinsic.
#[inline]
pub unsafe fn sub_with_borrow_usize(a: usize, b: usize, carry_in: usize, carry_out: *mut usize) -> usize {
    rt::subc(a, b, carry_in, carry_out)
}

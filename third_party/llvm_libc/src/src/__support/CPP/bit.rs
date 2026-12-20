//===-- Implementation of the C++20 bit header  -----------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
// This is inspired by LLVM ADT/bit.h header.
// Some functions are missing, we can add them as needed.
//
// From third_party/llvm-libc/src/src/__support/CPP/bit.h

/// This implementation of bit_cast requires trivially-constructible To, to avoid
/// UB in the implementation.
#[inline]
pub unsafe fn bit_cast<From: Copy, To: Copy>(from: *const From) -> To { rt::bit_cast(*from) }

#[inline]
pub unsafe fn has_single_bit_u32(value: u32) -> bool { value != 0 && (value & value.wrapping_sub(1)) == 0 }

// Count number of 0's from the least significant bit to the most
//   stopping at the first 1.
//
// Only unsigned integral types are allowed.
//
// Returns cpp::numeric_limits<T>::digits on an input of 0.
// clang-19+, gcc-14+

#[inline]
pub unsafe fn countr_zero_usize(value: usize) -> i32 { value.trailing_zeros() as i32 }

// Count number of 0's from the most significant bit to the least
//   stopping at the first 1.
//
// Only unsigned integral types are allowed.
//
// Returns cpp::numeric_limits<T>::digits on an input of 0.
// clang-19+, gcc-14+

#[inline]
pub unsafe fn countl_zero_usize(value: usize) -> i32 { value.leading_zeros() as i32 }

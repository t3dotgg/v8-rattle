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

use crate::third_party::llvm_libc::src::src::__support::CPP::array::array_usize_2;

// This implementation of bit_cast requires trivially-constructible To, to avoid
// UB in the implementation.
#[inline]
pub unsafe fn bit_cast_array_usize_2_u128(from: *const u128) -> array_usize_2 { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_f64_isize(from: *const isize) -> f64 { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_f64_usize(from: *const usize) -> f64 { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_isize_f64(from: *const f64) -> isize { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_u128_array_usize_2(from: *const array_usize_2) -> u128 { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_u32_f32(from: *const f32) -> u32 { rt::bit_cast(*from) }

#[inline]
pub unsafe fn bit_cast_usize_f64(from: *const f64) -> usize { rt::bit_cast(*from) }

#[inline]
pub unsafe fn has_single_bit_u32(value: u32) -> bool { value != 0 && (value & value.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn countr_zero_usize(value: usize) -> i32 { value.trailing_zeros() as i32 }

#[inline]
pub unsafe fn countl_zero_usize(value: usize) -> i32 { value.leading_zeros() as i32 }

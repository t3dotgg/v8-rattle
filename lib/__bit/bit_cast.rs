// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_cast.h

#[inline]
pub unsafe fn bit_cast_f64_usize(__from: *const usize) -> f64 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_i32_u32(__from: *const u32) -> i32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_isize_usize(__from: *const usize) -> isize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u32_i32(__from: *const i32) -> u32 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_usize_f64(__from: *const f64) -> usize { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_usize_isize(__from: *const isize) -> usize { rt::bit_cast(*__from) }

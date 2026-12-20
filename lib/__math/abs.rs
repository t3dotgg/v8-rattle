//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/abs.h

#[inline]
pub unsafe fn fabs(__x: f32) -> f32 { rt::math::fabsf(__x) }

#[inline]
pub unsafe fn abs(__x: f32) -> f32 { rt::math::fabsf(__x) }

#[inline]
pub unsafe fn abs_f64(__x: f64) -> f64 { rt::math::fabs(__x) }

#[inline]
pub unsafe fn abs_i32(__x: isize) -> isize { __x.wrapping_abs() }

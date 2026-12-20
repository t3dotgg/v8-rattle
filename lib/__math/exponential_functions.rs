//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/exponential_functions.h

#[cfg(feature = "unittests")]
use crate::imports::expf;

// exp

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn exp(__x: f32) -> f32 { expf(__x) }

pub unsafe fn pow_i32(__x: f64, __y: f64) -> f64 { rt::math::pow(__x, __y) }

#[inline]
pub unsafe fn pow(__x: rt::f80, __y: rt::f80) -> rt::f80 { rt::f80_pow(__x, __y) }

#[inline]
pub unsafe fn pow_i32_i32_0(__x: i32, __y: i32) -> f64 { pow_i32(__x as f64, __y as f64) }

#[inline]
pub unsafe fn pow_rtf80_i32_0(__x: rt::f80, __y: i32) -> rt::f80 { pow(__x, rt::f80_from_i64(__y as i64)) }

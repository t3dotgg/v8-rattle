//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/abs.h, third_party/libc++/src/include/__math/copysign.h, third_party/libc++/src/include/__math/exponential_functions.h, third_party/libc++/src/include/__math/logarithms.h, third_party/libc++/src/include/__math/traits.h

use crate::imports;
use crate::lib::math;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn abs(__x: isize) -> isize { __x.wrapping_abs() }

#[inline]
pub unsafe fn copysign(__x: f64, __y: f32) -> f64 { rt::math::copysign(__x, __y as f64) }

pub unsafe fn pow(__x: f64, __y: f64) -> f64 { rt::math::pow(__x, __y) }

#[inline]
pub unsafe fn pow_value_i32(__x: i32, __y: i32) -> f64 { pow(__x as f64, __y as f64) }

#[inline]
pub unsafe fn pow_value_rtf80(__x: rt::f80, __y: i32) -> rt::f80 { math::pow(__x, rt::f80_from_i64(__y as i64)) }

#[inline]
pub unsafe fn log10(__x: i32) -> f64 { imports::log10(__x as f64) }

// signbit

/// The universal C runtime (UCRT) in the WinSDK provides floating point overloads
/// for std::signbit(). By defining our overloads as templates, we can work around
/// this issue as templates are less preferred than non-template functions.
#[inline]
pub unsafe fn signbit(__x: f32) -> bool { rt::math::signbit(__x) }

#[inline]
pub unsafe fn signbit_f64(__x: f64) -> bool { rt::math::signbit(__x) }

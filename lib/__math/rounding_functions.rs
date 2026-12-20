//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/rounding_functions.h

#[cfg(feature = "v8")]
use crate::imports::nextafterf;

#[inline]
pub unsafe fn __math_ceil_f32_15235(__x: f32) -> f32 { rt::math::ceilf(__x) }

#[inline]
pub unsafe fn __math_ceil_f32_c1fa4(__x: f32) -> f32 { rt::math::ceilf(__x) }

#[inline]
pub unsafe fn floor(__x: f32) -> f32 { rt::math::floorf(__x) }

#[inline]
pub unsafe fn nearbyint(__x: f32) -> f32 { rt::math::nearbyintf(__x) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn nextafter(__x: f32, __y: f32) -> f32 { nextafterf(__x, __y) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn nexttoward(__x: f32, __y: rt::f80) -> f32 { nexttowardf(__x, __y) }

#[cfg(feature = "unittests")]
pub unsafe fn nexttowardf(p0: f32, p1: rt::f80) -> f32 {
    rt::gap("never defined: nexttowardf, third_party/libc++/src/include/__math/rounding_functions.h:170")
}

#[inline]
pub unsafe fn trunc(__x: f32) -> f32 { rt::math::trunc(__x as f64) as f32 }

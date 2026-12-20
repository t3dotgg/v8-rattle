//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/abs.h, third_party/libc++/src/include/__math/exponential_functions.h, third_party/libc++/src/include/__math/fma.h, third_party/libc++/src/include/__math/logarithms.h, third_party/libc++/src/include/__math/modulo.h, third_party/libc++/src/include/__math/roots.h, third_party/libc++/src/include/__math/rounding_functions.h, third_party/libc++/src/include/__math/traits.h, third_party/libc++/src/include/math.h

#[cfg(feature = "unittests")]
use crate::imports::{expf, log1pf, logf, nexttowardf};
#[cfg(feature = "v8")]
use crate::imports::nextafterf;

#[inline]
pub unsafe fn fabs(__x: f32) -> f32 { rt::math::fabsf(__x) }

#[inline]
pub unsafe fn abs(__x: f32) -> f32 { rt::math::fabsf(__x) }

#[inline]
pub unsafe fn abs_f64(__x: f64) -> f64 { rt::math::fabs(__x) }

// exp

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn exp(__x: f32) -> f32 { expf(__x) }

#[inline]
pub unsafe fn pow(__x: rt::f80, __y: rt::f80) -> rt::f80 { rt::f80_pow(__x, __y) }

#[inline]
pub unsafe fn fma(__x: f32, __y: f32, __z: f32) -> f32 { rt::math::fmaf(__x, __y, __z) }

// log

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn log(__x: f32) -> f32 { logf(__x) }

// log1p

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn log1p(__x: f32) -> f32 { log1pf(__x) }

// modf

#[inline]
pub unsafe fn modf(__x: f32, __y: *mut f32) -> f32 { rt::math::modff(__x, __y) }

// sqrt

#[inline]
pub unsafe fn sqrt(__x: f32) -> f32 { rt::math::sqrtf(__x) }

#[inline]
pub unsafe fn ceil(__x: f32) -> f32 { rt::math::ceilf(__x) }

#[inline]
pub unsafe fn ceil_2(__x: f32) -> f32 { rt::math::ceilf(__x) }

#[inline]
pub unsafe fn floor(__x: f32) -> f32 { rt::math::floorf(__x) }

#[inline]
pub unsafe fn nearbyint(__x: f32) -> f32 { rt::math::nearbyintf(__x) }

// nextafter

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn nextafter(__x: f32, __y: f32) -> f32 { nextafterf(__x, __y) }

// nexttoward

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn nexttoward(__x: f32, __y: rt::f80) -> f32 { nexttowardf(__x, rt::same_bytes(__y)) }

#[inline]
pub unsafe fn trunc(__x: f32) -> f32 { rt::math::trunc(__x as f64) as f32 }

pub trait Isfinite: Sized {
    unsafe fn isfinite(__x: Self) -> bool;
}

#[inline]
pub unsafe fn isfinite(__x: f32) -> bool { rt::math::isfinite(__x) }

impl Isfinite for f32 {
    #[inline(always)]
    unsafe fn isfinite(__x: Self) -> bool { isfinite(__x) }
}

#[inline]
pub unsafe fn isfinite_f64(__x: f64) -> bool { rt::math::isfinite(__x) }

impl Isfinite for f64 {
    #[inline(always)]
    unsafe fn isfinite(__x: Self) -> bool { isfinite_f64(__x) }
}

#[inline]
pub unsafe fn isfinite_rtf80(__x: rt::f80) -> bool { rt::math::isfinite(__x) }

impl Isfinite for rt::f80 {
    #[inline(always)]
    unsafe fn isfinite(__x: Self) -> bool { isfinite_rtf80(__x) }
}

#[inline]
pub unsafe fn isinf(__x: f32) -> bool { rt::math::isinf(__x) }

#[inline]
pub unsafe fn isinf_f64(__x: f64) -> bool { rt::math::isinf(__x) }

pub trait Isnan: Sized {
    unsafe fn isnan(__x: Self) -> bool;
}

#[inline]
pub unsafe fn isnan(__x: f32) -> bool { rt::math::isnan(__x) }

impl Isnan for f32 {
    #[inline(always)]
    unsafe fn isnan(__x: Self) -> bool { isnan(__x) }
}

#[inline]
pub unsafe fn isnan_f64(__x: f64) -> bool { rt::math::isnan(__x) }

impl Isnan for f64 {
    #[inline(always)]
    unsafe fn isnan(__x: Self) -> bool { isnan_f64(__x) }
}

#[inline]
pub unsafe fn isnan_rtf80(__x: rt::f80) -> bool { rt::math::isnan(__x) }

#[inline]
pub unsafe fn isnormal(__x: f32) -> bool { rt::math::isnormal(__x) }

#[inline]
pub unsafe fn isnormal_f64(__x: f64) -> bool { rt::math::isnormal(__x) }

#[inline]
pub unsafe fn fpclassify(__x: f64) -> i32 { rt::math::fpclassify(0i32, 1i32, 4i32, 3i32, 2i32, __x) }

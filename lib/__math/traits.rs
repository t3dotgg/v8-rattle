//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/traits.h

#[inline]
pub unsafe fn isfinite(__x: f32) -> bool { rt::math::isfinite(__x) }

#[inline]
pub unsafe fn isfinite_f64(__x: f64) -> bool { rt::math::isfinite(__x) }

#[inline]
pub unsafe fn isfinite_rtf80(__x: rt::f80) -> bool { rt::math::isfinite(__x) }

#[inline]
pub unsafe fn isinf(__x: f32) -> bool { rt::math::isinf(__x) }

#[inline]
pub unsafe fn isinf_f64(__x: f64) -> bool { rt::math::isinf(__x) }

#[inline]
pub unsafe fn isnan(__x: f32) -> bool { rt::math::isnan(__x) }

#[inline]
pub unsafe fn isnan_f64(__x: f64) -> bool { rt::math::isnan(__x) }

#[inline]
pub unsafe fn isnan_rtf80(__x: rt::f80) -> bool { rt::math::isnan(__x) }

#[inline]
pub unsafe fn isnormal(__x: f32) -> bool { rt::math::isnormal(__x) }

#[inline]
pub unsafe fn isnormal_f64(__x: f64) -> bool { rt::math::isnormal(__x) }

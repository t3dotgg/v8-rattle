//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/traits.h

// signbit

/// The universal C runtime (UCRT) in the WinSDK provides floating point overloads
/// for std::signbit(). By defining our overloads as templates, we can work around
/// this issue as templates are less preferred than non-template functions.
#[inline]
pub unsafe fn signbit_void(__x: f32) -> bool { rt::math::signbit(__x) }

#[inline]
pub unsafe fn signbit_void_f64(__x: f64) -> bool { rt::math::signbit(__x) }

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/copysign.h

#[inline]
pub unsafe fn copysign_f64_f32_0(__x: f64, __y: f32) -> f64 { rt::math::copysign(__x, __y as f64) }

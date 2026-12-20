//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/fma.h

#[inline]
pub unsafe fn fma(__x: f32, __y: f32, __z: f32) -> f32 { rt::math::fmaf(__x, __y, __z) }

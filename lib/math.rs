// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/math.h

#[inline]
pub unsafe fn fpclassify(__x: f64) -> i32 { rt::math::fpclassify(0i32, 1i32, 4i32, 3i32, 2i32, __x) }

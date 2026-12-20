//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/blsr.h

#[inline]
pub unsafe fn __libcpp_blsr(__x: usize) -> usize { __x ^ (__x & __x.wrapping_neg()) }

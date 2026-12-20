//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/invert_if.h

#[inline]
pub unsafe fn __invert_if_0_usize(__v: usize) -> usize { __v }

#[inline]
pub unsafe fn __invert_if_1_usize(__v: usize) -> usize { !__v }

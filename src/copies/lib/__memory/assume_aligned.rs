// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/assume_aligned.h

#[inline]
pub unsafe fn assume_aligned_4096_void(__ptr: *mut rt::c_void) -> *mut rt::c_void { std::convert::identity(__ptr) }

#[inline]
pub unsafe fn assume_aligned_4294967296_void(__ptr: *mut rt::c_void) -> *mut rt::c_void {
    std::convert::identity(__ptr)
}

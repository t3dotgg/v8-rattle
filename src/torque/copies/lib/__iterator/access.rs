// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

#[inline]
pub unsafe fn begin_const_i8_ptr_23(__array: *const [*const i8; 23]) -> *const *const i8 { __array as *const *const i8 }

#[inline]
pub unsafe fn begin_const_i8_ptr_7(__array: *const [*const i8; 7]) -> *const *const i8 { __array as *const *const i8 }

#[inline]
pub unsafe fn end_const_i8_ptr_23(__array: *const [*const i8; 23]) -> *const *const i8 {
    (__array as *const *const i8).add(23)
}

#[inline]
pub unsafe fn end_const_i8_ptr_7(__array: *const [*const i8; 7]) -> *const *const i8 {
    (__array as *const *const i8).add(7)
}

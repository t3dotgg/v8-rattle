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

use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;

#[inline]
pub unsafe fn begin_const_f64_9(__array: *const [f64; 9]) -> *const f64 { __array as *const f64 }

#[inline]
pub unsafe fn begin_const_UngeneratedKind_4(__array: *const [UngeneratedKind; 4]) -> *const UngeneratedKind {
    __array as *const UngeneratedKind
}

#[inline]
pub unsafe fn end_const_f64_9(__array: *const [f64; 9]) -> *const f64 { (__array as *const f64).add(9) }

#[inline]
pub unsafe fn end_const_UngeneratedKind_4(__array: *const [UngeneratedKind; 4]) -> *const UngeneratedKind {
    (__array as *const UngeneratedKind).add(4)
}

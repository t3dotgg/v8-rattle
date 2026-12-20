// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::experimental::redline::core_::builder::JsType;
use crate::experimental::redline::generators::members::CommonMethod;

#[inline]
pub unsafe fn size_i32_7(p1: *const [i32; 7]) -> usize { 7 }

#[inline]
pub unsafe fn size_CommonMethod_6(p1: *const [CommonMethod; 6]) -> usize { 6 }

#[inline]
pub unsafe fn size_JsType_10(p1: *const [JsType; 10]) -> usize { 10 }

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

use crate::src::base::vector::Vector_u8;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr};
use crate::src::copies::lib::span::{span_const_u8, span_u8};

#[inline]
pub unsafe fn begin_span_const_u8(__c: span_const_u8) -> __wrap_iter_const_u8_ptr { __c.begin() }

#[inline]
pub unsafe fn begin_span_u8(__c: span_u8) -> __wrap_iter_u8_ptr { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_u8(__c: Vector_u8) -> *mut u8 { __c.begin() }

#[inline]
pub unsafe fn end_span_const_u8(__c: span_const_u8) -> __wrap_iter_const_u8_ptr { __c.end() }

#[inline]
pub unsafe fn end_span_u8(__c: span_u8) -> __wrap_iter_u8_ptr { __c.end() }

#[inline]
pub unsafe fn end_Vector_u8(__c: Vector_u8) -> *mut u8 { __c.end() }

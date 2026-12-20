// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

#[inline]
pub unsafe fn data_ZoneBuffer(__c: *mut ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__c) }

#[inline]
pub unsafe fn data_vector_u8(__c: *const vector_u8) -> *const u8 { vector_u8::data_const(__c) }

#[inline]
pub unsafe fn data_u8_28(__array: *mut [u8; 28]) -> *mut u8 { __array as *mut u8 }

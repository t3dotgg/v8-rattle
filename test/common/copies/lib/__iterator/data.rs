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

use crate::src::wasm::wasm_module_builder::ZoneBuffer;

#[inline]
pub unsafe fn data_ZoneBuffer(__c: *mut ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__c) }

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ios/fpos.h

use crate::lib::__ios::fpos::streampos;

#[inline]
pub unsafe fn op_ne___mbstate_t(__x: streampos, __y: streampos) -> bool { __x.to_i64() != __y.to_i64() }

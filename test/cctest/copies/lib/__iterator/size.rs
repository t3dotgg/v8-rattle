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

use crate::lib::__vector::vector::vector_string;

#[inline]
pub unsafe fn size_vector_string(__c: *const vector_string) -> usize { vector_string::__Cr_size_const_b1cb9(__c) }

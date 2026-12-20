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

use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;

#[inline]
pub unsafe fn size(__c: *const vector<string, allocator<string>>) -> usize {
    vector::<string, allocator<string>>::size_string(__c)
}

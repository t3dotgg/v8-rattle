// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/ios

use crate::lib::ios::{basic_ios, ios_base};

impl basic_ios {
    #[inline]
    pub unsafe fn rdstate(this: *const Self) -> u32 { ios_base::rdstate(this as *const ios_base) }
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::src::roots::roots::RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_RootIndex {
    pub _empty: u8,
}

impl equal_to_RootIndex {
    #[inline]
    pub unsafe fn call(self, __x: RootIndex, __y: RootIndex) -> bool { __x == __y }
}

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

impl streampos {
    #[inline]
    pub unsafe fn __Cr_to_i64_const_f5533(self) -> i64 { self.__off_ }
}

#[inline]
pub unsafe fn op_ne___mbstate_t(__x: streampos, __y: streampos) -> bool {
    __x.__Cr_to_i64_const_f5533() != __y.__Cr_to_i64_const_f5533()
}

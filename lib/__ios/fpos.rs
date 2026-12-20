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

use crate::lib::x86_64_linux_gnu::bits::types::__mbstate_t::__mbstate_t;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streampos {
    pub __st_: __mbstate_t,
    pub __off_: i64,
}

impl streampos {
    #[inline]
    pub unsafe fn new(__off: i64) -> Self { Self { __st_: rt::zeroed!(__mbstate_t), __off_: __off } }

    #[inline]
    pub unsafe fn to_i64(self) -> i64 { self.__off_ }
}

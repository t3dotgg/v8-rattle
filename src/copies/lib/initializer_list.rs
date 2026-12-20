// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::lib::initializer_list::initializer_list;
use crate::src::objects::js_duration_format::JSDurationFormat_FieldStyle;

impl initializer_list<i32> {
    #[inline]
    pub unsafe fn data(self) -> *const JSDurationFormat_FieldStyle { self.__begin_ }
}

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
use crate::src::objects::js_duration_format::FieldStyle;
use rt::{Place as _, Ptr, Text as _};

impl initializer_list<FieldStyle> {
    #[inline]
    pub unsafe fn data(self) -> Ptr<FieldStyle> { self.__begin }
}

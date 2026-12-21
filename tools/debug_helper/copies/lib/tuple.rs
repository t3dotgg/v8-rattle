// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::tuple::__tuple_leaf;
use rt::{Place as _, Ptr, Text as _};

impl __tuple_leaf<0, usize> {
    #[inline]
    pub unsafe fn new_usize() -> Self { Self { __value: 0 } }
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit_reference

use crate::lib::bit_reference::__bit_reference;
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

impl __bit_reference<VectorBool> {
    #[inline]
    pub unsafe fn assign_vector(&self, __x: Self) -> Ptr<Self> { self.assign(__x.to_bool()) }
}

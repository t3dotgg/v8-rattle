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
use crate::src::copies::lib::vector::VectorBoolAllocator;

impl __bit_reference<VectorBoolAllocator> {
    #[inline]
    pub unsafe fn assign_vector(this: *mut Self, __x: Self) -> *mut Self { Self::assign(this, __x.to_bool()) }
}

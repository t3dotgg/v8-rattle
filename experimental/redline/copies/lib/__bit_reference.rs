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

use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__vector::vector_bool::vector_bool;

impl __bit_reference<vector_bool> {
    #[inline]
    pub unsafe fn op_assign___bit_reference_vector_bool_1_ref(this: *mut Self, __x: Self) -> *mut Self {
        Self::op_assign(this, __x.to_bool())
    }
}

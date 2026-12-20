// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::tuple::tuple_Global_Promise_67ea;

impl __wrap_iter<*mut tuple_Global_Promise_67ea> {
    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::__Cr_op_dec_62b7f(this);
        tmp
    }
}

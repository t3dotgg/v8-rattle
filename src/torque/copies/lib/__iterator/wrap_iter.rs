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
use crate::lib::string::basic_string;

impl __wrap_iter<*mut basic_string<i8>> {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::__Cr_op_add_assign_isize_e160d(this, __n.wrapping_neg());
        this
    }
}

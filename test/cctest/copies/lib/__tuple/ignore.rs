//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tuple/ignore.h

use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_maybe::Maybe_PropertyAttribute;
use crate::lib::__tuple::ignore::__ignore_type;

impl __ignore_type {
    #[inline]
    pub unsafe fn op_assign_Local_Value(this: *const Self, p1: *const Local_Value) -> *const Self { this }

    #[inline]
    pub unsafe fn op_assign_Maybe_PropertyAttribute(
        this: *const Self,
        p1: *const Maybe_PropertyAttribute,
    ) -> *const Self {
        this
    }
}

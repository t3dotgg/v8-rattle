//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tuple/ignore.h

use crate::lib::__tuple::ignore::__ignore_type;
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;

impl __ignore_type {
    #[inline]
    pub unsafe fn op_assign_MaybeDirectHandle_Object(
        this: *const Self,
        p1: *const MaybeDirectHandle_Object,
    ) -> *const Self {
        this
    }
}

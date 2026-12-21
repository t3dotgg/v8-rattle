//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base};
use rt::{Place as _, Ptr, Text as _};

impl __atomic_base<i32> {
    #[inline]
    pub unsafe fn post_dec(&self, p1: i32) -> i32 { self.fetch_sub(1, MEMORY_ORDER_SEQ_CST) }
}

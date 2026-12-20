//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_SEQ_CST};

impl AtomicBaseTrue<i32> {
    #[inline]
    pub unsafe fn post_dec(this: *mut Self, p1: i32) -> i32 { Self::fetch_sub(this, 1, MEMORY_ORDER_SEQ_CST) }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;

impl __Cr___atomic_base_b8bb1<i32> {
    #[inline]
    pub unsafe fn __Cr_op_post_dec_i32_76d7e(this: *mut Self, p1: i32) -> i32 {
        Self::fetch_sub(this, 1, memory_order_seq_cst)
    }
}

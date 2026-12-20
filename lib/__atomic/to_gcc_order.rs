//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/to_gcc_order.h

use crate::lib::__atomic::memory_order::{
    memory_order, memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
    memory_order_seq_cst,
};

#[inline]
pub unsafe fn __to_gcc_order(__order: memory_order) -> i32 {
    // Avoid switch statement to make this a constexpr.
    if __order == memory_order_relaxed {
        0
    } else if __order == memory_order_acquire {
        2
    } else if __order == memory_order_release {
        3
    } else if __order == memory_order_seq_cst {
        5
    } else if __order == memory_order_acq_rel {
        4
    } else {
        1
    }
}

#[inline]
pub unsafe fn __to_gcc_failure_order(__order: memory_order) -> i32 {
    // Avoid switch statement to make this a constexpr.
    if __order == memory_order_relaxed {
        0
    } else if __order == memory_order_acquire {
        2
    } else if __order == memory_order_release {
        0
    } else if __order == memory_order_seq_cst {
        5
    } else if __order == memory_order_acq_rel {
        2
    } else {
        1
    }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/swap.h

use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn swap_usize_allocator_usize(__x: *mut vector_usize, __y: *mut vector_usize) {
    vector_usize::swap(__x, __y);
}

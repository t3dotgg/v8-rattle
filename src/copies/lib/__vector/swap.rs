//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/swap.h

use crate::src::copies::lib::__vector::vector::vector_DelayedEntry;

#[inline]
pub unsafe fn swap_DelayedEntry_2ce7(__x: *mut vector_DelayedEntry, __y: *mut vector_DelayedEntry) {
    vector_DelayedEntry::swap(__x, __y);
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/swap.h

use crate::test_::shared::copies::lib::__vector::vector::vector_HeapEntry_ptr;

#[inline]
pub unsafe fn swap_HeapEntry_ptr_ec2d(__x: *mut vector_HeapEntry_ptr, __y: *mut vector_HeapEntry_ptr) {
    vector_HeapEntry_ptr::swap(__x, __y);
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/swap.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;

#[inline]
pub unsafe fn swap<_Tp: Copy>(
    __x: *mut __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
    __y: *mut __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
) {
    __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::swap(__x, __y);
}

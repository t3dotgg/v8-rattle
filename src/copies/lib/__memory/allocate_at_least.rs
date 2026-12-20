//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::lib::__memory::allocate_at_least::__allocation_result;
use crate::src::heap::heap::StrongRootAllocator_usize;

#[inline]
pub unsafe fn __allocate_at_least_e402(
    __alloc: *mut StrongRootAllocator_usize,
    __n: usize,
) -> __allocation_result<*mut usize> {
    __allocation_result::<*mut usize>::new(StrongRootAllocator_usize::allocate(__alloc, __n), __n)
}

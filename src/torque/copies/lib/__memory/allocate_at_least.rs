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
use crate::lib::__memory::allocator::allocator;

#[inline]
pub unsafe fn __allocate_at_least_baa3(__alloc: *mut allocator<u8>, __n: usize) -> __allocation_result<*mut u8> {
    __allocation_result::<*mut u8>::new(allocator::<u8>::__Cr_allocate_usize_a82e9(__alloc, __n), __n)
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::shared::copies::lib::__memory::allocator::allocator_Chunk;
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Chunk;

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_4e56(
    __alloc: *mut allocator_Chunk,
    mut __first: *mut Collector_i8_Chunk,
    __last: *mut Collector_i8_Chunk,
) {
    while __first != __last {
        allocator_traits_allocator_Chunk::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

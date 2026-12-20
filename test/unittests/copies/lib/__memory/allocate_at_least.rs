//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__memory::allocate_at_least::__allocation_result;
use crate::lib::__memory::allocator::allocator;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;

#[inline]
pub unsafe fn __allocate_at_least_5384(
    __alloc: *mut StrongRootAllocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
    __n: usize,
) -> __allocation_result<*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped> {
    __allocation_result::<*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>::new(
        allocator::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>::__Cr_allocate_usize_4c8a3(
            __alloc as *mut allocator<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>,
            __n,
        ),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ZoneIntAllocator_cccf(
    __alloc: *mut ZoneAllocator<i32>,
    __n: usize,
) -> __allocation_result<*mut i32> {
    __allocation_result::<*mut i32>::new(ZoneAllocator::<i32>::internal_allocate_usize_bbc71(__alloc, __n), __n)
}

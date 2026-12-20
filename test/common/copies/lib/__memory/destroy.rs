//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__filesystem::path::path;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_allocator_path_path_ptr_path_ptr(
    __alloc: *mut allocator<path>,
    mut __first: *mut path,
    __last: *mut path,
) {
    while __first != __last {
        allocator_traits::<allocator<path>>::destroy_path_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_59b4(
    __alloc: *mut allocator<TestPartResult>,
    mut __first: *mut TestPartResult,
    __last: *mut TestPartResult,
) {
    while __first != __last {
        allocator_traits::<allocator<TestPartResult>>::destroy_TestPartResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_060a(
    __alloc: *mut allocator<TestProperty>,
    mut __first: *mut TestProperty,
    __last: *mut TestProperty,
) {
    while __first != __last {
        allocator_traits::<allocator<TestProperty>>::destroy_TestProperty_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b0d3(
    __alloc: *mut allocator<TraceInfo>,
    mut __first: *mut TraceInfo,
    __last: *mut TraceInfo,
) {
    while __first != __last {
        allocator_traits::<allocator<TraceInfo>>::destroy_TraceInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

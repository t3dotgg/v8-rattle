//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_b468(
    __alloc: *mut allocator<OS_SharedLibraryAddress>,
    mut __first: *mut OS_SharedLibraryAddress,
    __last: *mut OS_SharedLibraryAddress,
) {
    while __first != __last {
        allocator_traits::<allocator<OS_SharedLibraryAddress>>::destroy_SharedLibraryAddress_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

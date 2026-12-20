//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::tools::debug_helper::copies::lib::__memory::allocator::allocator_TypedObject;
use crate::tools::debug_helper::copies::lib::__memory::allocator_traits::allocator_traits_allocator_TypedObject;
use crate::tools::debug_helper::get_object_properties::TypedObject;

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_6f92(
    __alloc: *mut allocator_TypedObject,
    mut __first: *mut TypedObject,
    __last: *mut TypedObject,
) {
    while __first != __last {
        allocator_traits_allocator_TypedObject::destroy_TypedObject_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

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
use crate::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_b942(
    __alloc: *mut allocator<TryExecuteBundle_ExecutionItem>,
    mut __first: *mut TryExecuteBundle_ExecutionItem,
    __last: *mut TryExecuteBundle_ExecutionItem,
) {
    while __first != __last {
        allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::destroy_ExecutionItem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2d1c(
    __alloc: *mut allocator<pair_Global_String__Global_Module>,
    mut __first: *mut pair_Global_String__Global_Module,
    __last: *mut pair_Global_String__Global_Module,
) {
    while __first != __last {
        allocator_traits::<allocator<pair_Global_String__Global_Module>>::destroy_f15a(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7e2d(
    __alloc: *mut allocator<tuple_Global_Promise_67ea>,
    mut __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
) {
    while __first != __last {
        allocator_traits::<allocator<tuple_Global_Promise_67ea>>::destroy_02e5(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d1cb(
    __alloc: *mut allocator<BundlePart>,
    mut __first: *mut BundlePart,
    __last: *mut BundlePart,
) {
    while __first != __last {
        allocator_traits::<allocator<BundlePart>>::destroy_BundlePart_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Realm_e938(
    __alloc: *mut allocator<Realm>,
    mut __first: *mut Realm,
    __last: *mut Realm,
) {
    while __first != __last {
        allocator_traits::<allocator<Realm>>::destroy_Realm_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_80aa, allocator_BundlePart, allocator_ExecutionItem, allocator_Global_SharedArrayBuffer,
    allocator_Global_WasmModuleObject, allocator_Realm, allocator_bd96,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_5125, allocator_traits_706b, allocator_traits_9496, allocator_traits_allocator_BundlePart,
    allocator_traits_allocator_ExecutionItem, allocator_traits_allocator_Realm, allocator_traits_be4d,
};
use crate::src::d8::copies::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_b942(
    __alloc: *mut allocator_ExecutionItem,
    mut __first: *mut TryExecuteBundle_ExecutionItem,
    __last: *mut TryExecuteBundle_ExecutionItem,
) {
    while __first != __last {
        allocator_traits_allocator_ExecutionItem::destroy_ExecutionItem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2d1c(
    __alloc: *mut allocator_bd96,
    mut __first: *mut pair_Global_String__Global_Module,
    __last: *mut pair_Global_String__Global_Module,
) {
    while __first != __last {
        allocator_traits_9496::destroy_f15a(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_7e2d(
    __alloc: *mut allocator_80aa,
    mut __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
) {
    while __first != __last {
        allocator_traits_706b::destroy_02e5(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d1cb(
    __alloc: *mut allocator_BundlePart,
    mut __first: *mut BundlePart,
    __last: *mut BundlePart,
) {
    while __first != __last {
        allocator_traits_allocator_BundlePart::destroy_BundlePart_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_22bb(
    __alloc: *mut allocator_Global_SharedArrayBuffer,
    mut __first: *mut Global_SharedArrayBuffer,
    __last: *mut Global_SharedArrayBuffer,
) {
    while __first != __last {
        allocator_traits_5125::destroy_Global_SharedArrayBuffer_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f8b8(
    __alloc: *mut allocator_Global_WasmModuleObject,
    mut __first: *mut Global_WasmModuleObject,
    __last: *mut Global_WasmModuleObject,
) {
    while __first != __last {
        allocator_traits_be4d::destroy_Global_WasmModuleObject_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Realm_e938(
    __alloc: *mut allocator_Realm,
    mut __first: *mut Realm,
    __last: *mut Realm,
) {
    while __first != __last {
        allocator_traits_allocator_Realm::destroy_Realm_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

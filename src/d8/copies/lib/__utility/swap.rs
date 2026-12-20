//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__functional::operations::equal_to_shared_ptr_Worker;
use crate::src::d8::copies::lib::__hash_table::__hash_node_base_5a7b;
use crate::src::d8::copies::lib::__memory::shared_ptr::{hash_shared_ptr_Worker, shared_ptr_AsyncHooksWrap};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Counter, Realm, TryExecuteBundle_ExecutionItem, Worker};
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;

#[inline]
pub unsafe fn swap_ExecutionItem_ptr(
    __x: *mut *mut TryExecuteBundle_ExecutionItem,
    __y: *mut *mut TryExecuteBundle_ExecutionItem,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6c89(__x: *mut *mut __hash_node_base_5a7b, __y: *mut *mut __hash_node_base_5a7b) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2018(__x: *mut *mut __map_iterator_fbf0, __y: *mut *mut __map_iterator_fbf0) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_equal_to_shared_ptr_Worker(
    __x: *mut equal_to_shared_ptr_Worker,
    __y: *mut equal_to_shared_ptr_Worker,
) {
    let t = *__x;
    equal_to_shared_ptr_Worker::op_assign(__x, *__y);
    equal_to_shared_ptr_Worker::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_hash_shared_ptr_Worker(__x: *mut hash_shared_ptr_Worker, __y: *mut hash_shared_ptr_Worker) {}

#[inline]
pub unsafe fn swap_7b87(
    __x: *mut *mut pair_Global_String__Global_Module,
    __y: *mut *mut pair_Global_String__Global_Module,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_shared_ptr_AsyncHooksWrap_ptr(
    __x: *mut *mut shared_ptr_AsyncHooksWrap,
    __y: *mut *mut shared_ptr_AsyncHooksWrap,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4a88(__x: *mut *mut tuple_Global_Promise_67ea, __y: *mut *mut tuple_Global_Promise_67ea) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_SerializationData_ptr(
    __x: *mut *mut unique_ptr_SerializationData,
    __y: *mut *mut unique_ptr_SerializationData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AsyncContext_ptr_ptr(__x: *mut *mut *mut AsyncContext, __y: *mut *mut *mut AsyncContext) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BundlePart_ptr(__x: *mut *mut BundlePart, __y: *mut *mut BundlePart) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Counter_ptr(__x: *mut *mut Counter, __y: *mut *mut Counter) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DelayedTaskRunner_ptr(
    __x: *mut *mut DelayedTasksPlatform_DelayedTaskRunner,
    __y: *mut *mut DelayedTasksPlatform_DelayedTaskRunner,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_SharedArrayBuffer_ptr(
    __x: *mut *mut Global_SharedArrayBuffer,
    __y: *mut *mut Global_SharedArrayBuffer,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_WasmModuleObject_ptr(
    __x: *mut *mut Global_WasmModuleObject,
    __y: *mut *mut Global_WasmModuleObject,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Realm_ptr(__x: *mut *mut Realm, __y: *mut *mut Realm) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Worker_ptr(__x: *mut *mut Worker, __y: *mut *mut Worker) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

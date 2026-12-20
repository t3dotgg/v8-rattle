//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_31fa, allocator_80aa, allocator_AsyncContext_ptr, allocator_BundlePart, allocator_ExecutionItem,
    allocator_Global_SharedArrayBuffer, allocator_Global_WasmModuleObject, allocator_Realm, allocator_bd96,
    allocator_pair_string_Counter_ptr, allocator_shared_ptr_AsyncHooksWrap, allocator_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExecutionItem_ptr {
    pub ptr: *mut TryExecuteBundle_ExecutionItem,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2400 {
    pub ptr: *mut __map_iterator_fbf0,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_Counter_ptr_ptr {
    pub ptr: *mut pair_string_Counter_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2812 {
    pub ptr: *mut pair_Global_String__Global_Module,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_shared_ptr_AsyncHooksWrap_ptr {
    pub ptr: *mut shared_ptr_AsyncHooksWrap,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9cff {
    pub ptr: *mut tuple_Global_Promise_67ea,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_SerializationData_ptr {
    pub ptr: *mut unique_ptr_SerializationData,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AsyncContext_ptr_ptr {
    pub ptr: *mut *mut AsyncContext,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BundlePart_ptr {
    pub ptr: *mut BundlePart,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_SharedArrayBuffer_ptr {
    pub ptr: *mut Global_SharedArrayBuffer,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_WasmModuleObject_ptr {
    pub ptr: *mut Global_WasmModuleObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Realm_ptr {
    pub ptr: *mut Realm,
    pub count: usize,
}

impl __allocation_result_ExecutionItem_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TryExecuteBundle_ExecutionItem, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_2400 {
    #[inline]
    pub unsafe fn new(__ptr: *mut __map_iterator_fbf0, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_string_Counter_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_Counter_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_2812 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_Global_String__Global_Module, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_shared_ptr_AsyncHooksWrap_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut shared_ptr_AsyncHooksWrap, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9cff {
    #[inline]
    pub unsafe fn new(__ptr: *mut tuple_Global_Promise_67ea, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_SerializationData_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SerializationData, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_AsyncContext_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut AsyncContext, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BundlePart_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BundlePart, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_SharedArrayBuffer_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_SharedArrayBuffer, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Global_WasmModuleObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_WasmModuleObject, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Realm_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Realm, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_e5c9(
    __alloc: *mut allocator_ExecutionItem,
    __n: usize,
) -> __allocation_result_ExecutionItem_ptr {
    __allocation_result_ExecutionItem_ptr::new(allocator_ExecutionItem::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5c1a(__alloc: *mut allocator_31fa, __n: usize) -> __allocation_result_2400 {
    __allocation_result_2400::new(allocator_31fa::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5428(
    __alloc: *mut allocator_pair_string_Counter_ptr,
    __n: usize,
) -> __allocation_result_pair_string_Counter_ptr_ptr {
    __allocation_result_pair_string_Counter_ptr_ptr::new(allocator_pair_string_Counter_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_35a4(__alloc: *mut allocator_bd96, __n: usize) -> __allocation_result_2812 {
    __allocation_result_2812::new(allocator_bd96::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_79cd(
    __alloc: *mut allocator_shared_ptr_AsyncHooksWrap,
    __n: usize,
) -> __allocation_result_shared_ptr_AsyncHooksWrap_ptr {
    __allocation_result_shared_ptr_AsyncHooksWrap_ptr::new(
        allocator_shared_ptr_AsyncHooksWrap::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_de76(__alloc: *mut allocator_80aa, __n: usize) -> __allocation_result_9cff {
    __allocation_result_9cff::new(allocator_80aa::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f010(
    __alloc: *mut allocator_unique_ptr_SerializationData,
    __n: usize,
) -> __allocation_result_unique_ptr_SerializationData_ptr {
    __allocation_result_unique_ptr_SerializationData_ptr::new(
        allocator_unique_ptr_SerializationData::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_a99a(
    __alloc: *mut allocator_AsyncContext_ptr,
    __n: usize,
) -> __allocation_result_AsyncContext_ptr_ptr {
    __allocation_result_AsyncContext_ptr_ptr::new(allocator_AsyncContext_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5cc5(
    __alloc: *mut allocator_BundlePart,
    __n: usize,
) -> __allocation_result_BundlePart_ptr {
    __allocation_result_BundlePart_ptr::new(allocator_BundlePart::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_75de(
    __alloc: *mut allocator_Global_SharedArrayBuffer,
    __n: usize,
) -> __allocation_result_Global_SharedArrayBuffer_ptr {
    __allocation_result_Global_SharedArrayBuffer_ptr::new(
        allocator_Global_SharedArrayBuffer::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_cbe9(
    __alloc: *mut allocator_Global_WasmModuleObject,
    __n: usize,
) -> __allocation_result_Global_WasmModuleObject_ptr {
    __allocation_result_Global_WasmModuleObject_ptr::new(allocator_Global_WasmModuleObject::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Realm_629c(
    __alloc: *mut allocator_Realm,
    __n: usize,
) -> __allocation_result_Realm_ptr {
    __allocation_result_Realm_ptr::new(allocator_Realm::allocate(__alloc, __n), __n)
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::swap::swap_usize;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__algorithm::move_::move__82ad;
use crate::src::d8::copies::lib::__algorithm::move_backward::move_backward_90b7;
use crate::src::d8::copies::lib::__iterator::distance::distance_c5b8;
use crate::src::d8::copies::lib::__iterator::move_iterator::move_iterator_AsyncContext_ptr_ptr;
use crate::src::d8::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_35a4, __allocate_at_least_5c1a, __allocate_at_least_5cc5, __allocate_at_least_75de,
    __allocate_at_least_79cd, __allocate_at_least_a99a, __allocate_at_least_allocator_Realm_629c,
    __allocate_at_least_cbe9, __allocate_at_least_de76, __allocate_at_least_e5c9, __allocate_at_least_f010,
};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_31fa, allocator_80aa, allocator_AsyncContext_ptr, allocator_BundlePart, allocator_ExecutionItem,
    allocator_Global_SharedArrayBuffer, allocator_Global_WasmModuleObject, allocator_Realm, allocator_bd96,
    allocator_shared_ptr_AsyncHooksWrap, allocator_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_1eb9, allocator_traits_5125, allocator_traits_706b, allocator_traits_7474, allocator_traits_81c8,
    allocator_traits_9496, allocator_traits_allocator_AsyncContext_ptr, allocator_traits_allocator_BundlePart,
    allocator_traits_allocator_ExecutionItem, allocator_traits_allocator_Realm, allocator_traits_be4d,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_2844, __to_address_49cd, __to_address_AsyncContext_ptr, __to_address_BundlePart,
    __to_address_ExecutionItem, __to_address_Global_SharedArrayBuffer, __to_address_Global_WasmModuleObject,
    __to_address_Realm, __to_address_d4de, __to_address_shared_ptr_AsyncHooksWrap,
    __to_address_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_211a, __uninitialized_allocator_relocate_2202,
    __uninitialized_allocator_relocate_3945, __uninitialized_allocator_relocate_5264,
    __uninitialized_allocator_relocate_712f, __uninitialized_allocator_relocate_7cd9,
    __uninitialized_allocator_relocate_82ae, __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr,
    __uninitialized_allocator_relocate_d7f3, __uninitialized_allocator_relocate_e5b3,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__type_traits::is_trivially_destructible::is_trivially_destructible_AsyncContext_ptr;
use crate::src::d8::copies::lib::__utility::pair::pair_Global_String__Global_Module;
use crate::src::d8::copies::lib::__utility::swap::{
    swap_2018, swap_4a88, swap_7b87, swap_AsyncContext_ptr_ptr, swap_BundlePart_ptr, swap_ExecutionItem_ptr,
    swap_Global_SharedArrayBuffer_ptr, swap_Global_WasmModuleObject_ptr, swap_Realm_ptr,
    swap_shared_ptr_AsyncHooksWrap_ptr, swap_unique_ptr_SerializationData_ptr,
};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout_69b3 {
    pub __front_cap_: *mut *mut AsyncContext,
    pub __begin_: *mut *mut AsyncContext,
    pub __end_: *mut *mut AsyncContext,
    pub __back_cap_: *mut *mut AsyncContext,
}

impl __split_buffer_pointer_layout_69b3 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut AsyncContext>(),
            __begin_: std::ptr::null_mut::<*mut AsyncContext>(),
            __end_: std::ptr::null_mut::<*mut AsyncContext>(),
            __back_cap_: std::ptr::null_mut::<*mut AsyncContext>(),
        }
    }

    #[inline]
    pub unsafe fn new_allocator_AsyncContext_ptr_ref(__alloc: allocator_AsyncContext_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut AsyncContext>(),
            __begin_: std::ptr::null_mut::<*mut AsyncContext>(),
            __end_: std::ptr::null_mut::<*mut AsyncContext>(),
            __back_cap_: std::ptr::null_mut::<*mut AsyncContext>(),
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut AsyncContext { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut AsyncContext { (*this).__begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut AsyncContext { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut AsyncContext { (*this).__end_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_AsyncContext_ptr {
        this as *mut allocator_AsyncContext_ptr
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut AsyncContext) {
        (*this).__front_cap_ = __new_first;
    }

    #[inline]
    pub unsafe fn __set_valid_range_AsyncContext_ptr_ptr(
        this: *mut Self,
        __new_begin: *mut *mut AsyncContext,
        __new_end: *mut *mut AsyncContext,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut AsyncContext, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut AsyncContext) { (*this).__end_ = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut AsyncContext { (*this).__end_.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_AsyncContext_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_AsyncContext_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_AsyncContext_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_AsyncContext_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5f7f {
    pub __front_cap_: *mut TryExecuteBundle_ExecutionItem,
    pub __begin_: *mut TryExecuteBundle_ExecutionItem,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_88ca {
    pub __front_cap_: *mut __map_iterator_fbf0,
    pub __begin_: *mut __map_iterator_fbf0,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_89b6 {
    pub __front_cap_: *mut pair_Global_String__Global_Module,
    pub __begin_: *mut pair_Global_String__Global_Module,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_86a2 {
    pub __front_cap_: *mut shared_ptr_AsyncHooksWrap,
    pub __begin_: *mut shared_ptr_AsyncHooksWrap,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7a5a {
    pub __front_cap_: *mut tuple_Global_Promise_67ea,
    pub __begin_: *mut tuple_Global_Promise_67ea,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_03ac {
    pub __front_cap_: *mut unique_ptr_SerializationData,
    pub __begin_: *mut unique_ptr_SerializationData,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a3cf {
    pub __front_cap_: *mut BundlePart,
    pub __begin_: *mut BundlePart,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4337 {
    pub __front_cap_: *mut Global_SharedArrayBuffer,
    pub __begin_: *mut Global_SharedArrayBuffer,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6982 {
    pub __front_cap_: *mut Global_WasmModuleObject,
    pub __begin_: *mut Global_WasmModuleObject,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d764 {
    pub __front_cap_: *mut Realm,
    pub __begin_: *mut Realm,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ExecutionItem) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TryExecuteBundle_ExecutionItem>(),
            __begin_: std::ptr::null_mut::<TryExecuteBundle_ExecutionItem>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn new(__alloc: allocator_31fa) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<__map_iterator_fbf0>(),
            __begin_: std::ptr::null_mut::<__map_iterator_fbf0>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_bd96) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_Global_String__Global_Module>(),
            __begin_: std::ptr::null_mut::<pair_Global_String__Global_Module>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_shared_ptr_AsyncHooksWrap) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<shared_ptr_AsyncHooksWrap>(),
            __begin_: std::ptr::null_mut::<shared_ptr_AsyncHooksWrap>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_80aa) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<tuple_Global_Promise_67ea>(),
            __begin_: std::ptr::null_mut::<tuple_Global_Promise_67ea>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_SerializationData) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_SerializationData>(),
            __begin_: std::ptr::null_mut::<unique_ptr_SerializationData>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BundlePart) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BundlePart>(),
            __begin_: std::ptr::null_mut::<BundlePart>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Global_SharedArrayBuffer) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Global_SharedArrayBuffer>(),
            __begin_: std::ptr::null_mut::<Global_SharedArrayBuffer>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Global_WasmModuleObject) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Global_WasmModuleObject>(),
            __begin_: std::ptr::null_mut::<Global_WasmModuleObject>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Realm) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Realm>(),
            __begin_: std::ptr::null_mut::<Realm>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut __map_iterator_fbf0 { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_Global_String__Global_Module { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut tuple_Global_Promise_67ea { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_SerializationData { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BundlePart { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Global_SharedArrayBuffer { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Global_WasmModuleObject { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Realm { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem { (*this).__begin_ }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut __map_iterator_fbf0 { (*this).__begin_ }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_Global_String__Global_Module { (*this).__begin_ }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap { (*this).__begin_ }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut tuple_Global_Promise_67ea { (*this).__begin_ }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_SerializationData { (*this).__begin_ }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BundlePart { (*this).__begin_ }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Global_SharedArrayBuffer { (*this).__begin_ }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Global_WasmModuleObject { (*this).__begin_ }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Realm { (*this).__begin_ }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TryExecuteBundle_ExecutionItem { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut __map_iterator_fbf0 { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_Global_String__Global_Module {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut shared_ptr_AsyncHooksWrap { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut tuple_Global_Promise_67ea { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_SerializationData { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BundlePart { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Global_SharedArrayBuffer { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Global_WasmModuleObject { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Realm { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ExecutionItem {
        this as *mut allocator_ExecutionItem
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_31fa { this as *mut allocator_31fa }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_bd96 { this as *mut allocator_bd96 }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_shared_ptr_AsyncHooksWrap {
        this as *mut allocator_shared_ptr_AsyncHooksWrap
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_80aa { this as *mut allocator_80aa }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_SerializationData {
        this as *mut allocator_unique_ptr_SerializationData
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BundlePart { this as *mut allocator_BundlePart }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Global_SharedArrayBuffer {
        this as *mut allocator_Global_SharedArrayBuffer
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Global_WasmModuleObject {
        this as *mut allocator_Global_WasmModuleObject
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Realm { this as *mut allocator_Realm }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TryExecuteBundle_ExecutionItem) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut __map_iterator_fbf0) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_Global_String__Global_Module) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut shared_ptr_AsyncHooksWrap) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut tuple_Global_Promise_67ea) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_SerializationData) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BundlePart) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Global_SharedArrayBuffer) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Global_WasmModuleObject) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Realm) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut TryExecuteBundle_ExecutionItem,
        __new_end: *mut TryExecuteBundle_ExecutionItem,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut __map_iterator_fbf0,
        __new_end: *mut __map_iterator_fbf0,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_Global_String__Global_Module,
        __new_end: *mut pair_Global_String__Global_Module,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut shared_ptr_AsyncHooksWrap,
        __new_end: *mut shared_ptr_AsyncHooksWrap,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut tuple_Global_Promise_67ea,
        __new_end: *mut tuple_Global_Promise_67ea,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_SerializationData,
        __new_end: *mut unique_ptr_SerializationData,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut BundlePart, __new_end: *mut BundlePart) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Global_SharedArrayBuffer,
        __new_end: *mut Global_SharedArrayBuffer,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Global_WasmModuleObject,
        __new_end: *mut Global_WasmModuleObject,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Realm, __new_end: *mut Realm) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TryExecuteBundle_ExecutionItem) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut __map_iterator_fbf0) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_Global_String__Global_Module) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut shared_ptr_AsyncHooksWrap) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut tuple_Global_Promise_67ea) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_SerializationData) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BundlePart) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Global_SharedArrayBuffer) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Global_WasmModuleObject) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Realm) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TryExecuteBundle_ExecutionItem,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ExecutionItem_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut __map_iterator_fbf0,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_2018(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_Global_String__Global_Module,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_7b87(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut shared_ptr_AsyncHooksWrap,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_shared_ptr_AsyncHooksWrap_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut tuple_Global_Promise_67ea,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_4a88(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_SerializationData,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_SerializationData_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BundlePart,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BundlePart_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Global_SharedArrayBuffer,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Global_SharedArrayBuffer_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Global_WasmModuleObject,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Global_WasmModuleObject_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Realm,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Realm_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5f7f {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TryExecuteBundle_ExecutionItem,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TryExecuteBundle_ExecutionItem = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TryExecuteBundle_ExecutionItem = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5264(
            this as *mut allocator_ExecutionItem,
            __to_address_ExecutionItem(*__first),
            __to_address_ExecutionItem(last),
            __to_address_ExecutionItem(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_88ca {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut __map_iterator_fbf0,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut __map_iterator_fbf0 = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut __map_iterator_fbf0 = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e5b3(
            this as *mut allocator_31fa,
            __to_address_2844(*__first),
            __to_address_2844(last),
            __to_address_2844(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_89b6 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_Global_String__Global_Module,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_Global_String__Global_Module = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_Global_String__Global_Module = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7cd9(
            this as *mut allocator_bd96,
            __to_address_d4de(*__first),
            __to_address_d4de(last),
            __to_address_d4de(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_86a2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut shared_ptr_AsyncHooksWrap,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut shared_ptr_AsyncHooksWrap = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut shared_ptr_AsyncHooksWrap = (*__first).add(*__n);
        __uninitialized_allocator_relocate_82ae(
            this as *mut allocator_shared_ptr_AsyncHooksWrap,
            __to_address_shared_ptr_AsyncHooksWrap(*__first),
            __to_address_shared_ptr_AsyncHooksWrap(last),
            __to_address_shared_ptr_AsyncHooksWrap(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7a5a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut tuple_Global_Promise_67ea,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut tuple_Global_Promise_67ea = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut tuple_Global_Promise_67ea = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3945(
            this as *mut allocator_80aa,
            __to_address_49cd(*__first),
            __to_address_49cd(last),
            __to_address_49cd(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_03ac {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_SerializationData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_SerializationData = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_SerializationData = (*__first).add(*__n);
        __uninitialized_allocator_relocate_712f(
            this as *mut allocator_unique_ptr_SerializationData,
            __to_address_unique_ptr_SerializationData(*__first),
            __to_address_unique_ptr_SerializationData(last),
            __to_address_unique_ptr_SerializationData(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a3cf {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut BundlePart, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut BundlePart = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BundlePart = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d7f3(
            this as *mut allocator_BundlePart,
            __to_address_BundlePart(*__first),
            __to_address_BundlePart(last),
            __to_address_BundlePart(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4337 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Global_SharedArrayBuffer,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Global_SharedArrayBuffer = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Global_SharedArrayBuffer = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2202(
            this as *mut allocator_Global_SharedArrayBuffer,
            __to_address_Global_SharedArrayBuffer(*__first),
            __to_address_Global_SharedArrayBuffer(last),
            __to_address_Global_SharedArrayBuffer(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6982 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Global_WasmModuleObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Global_WasmModuleObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Global_WasmModuleObject = (*__first).add(*__n);
        __uninitialized_allocator_relocate_211a(
            this as *mut allocator_Global_WasmModuleObject,
            __to_address_Global_WasmModuleObject(*__first),
            __to_address_Global_WasmModuleObject(last),
            __to_address_Global_WasmModuleObject(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d764 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Realm, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Realm = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Realm = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr(
            this as *mut allocator_Realm,
            __to_address_Realm(*__first),
            __to_address_Realm(last),
            __to_address_Realm(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ExecutionItem_a971 {
    pub base: __split_buffer_size_layout_5f7f,
}

impl rt::Destroy for __split_buffer_ExecutionItem_a971 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ExecutionItem_a971) { __split_buffer_ExecutionItem_a971::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9a72 {
    pub base: __split_buffer_size_layout_88ca,
}

impl rt::Destroy for __split_buffer_9a72 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9a72) { __split_buffer_9a72::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_73f6 {
    pub base: __split_buffer_size_layout_89b6,
}

impl rt::Destroy for __split_buffer_73f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_73f6) { __split_buffer_73f6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_bb6f {
    pub base: __split_buffer_size_layout_86a2,
}

impl rt::Destroy for __split_buffer_bb6f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_bb6f) { __split_buffer_bb6f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_8eb6 {
    pub base: __split_buffer_size_layout_7a5a,
}

impl rt::Destroy for __split_buffer_8eb6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8eb6) { __split_buffer_8eb6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9396 {
    pub base: __split_buffer_size_layout_03ac,
}

impl rt::Destroy for __split_buffer_9396 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9396) { __split_buffer_9396::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_AsyncContext_ptr_ba26 {
    pub base: __split_buffer_pointer_layout_69b3,
}

impl rt::Destroy for __split_buffer_AsyncContext_ptr_ba26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AsyncContext_ptr_ba26) {
        __split_buffer_AsyncContext_ptr_ba26::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BundlePart_8f49 {
    pub base: __split_buffer_size_layout_a3cf,
}

impl rt::Destroy for __split_buffer_BundlePart_8f49 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BundlePart_8f49) { __split_buffer_BundlePart_8f49::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b4b0 {
    pub base: __split_buffer_size_layout_4337,
}

impl rt::Destroy for __split_buffer_b4b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b4b0) { __split_buffer_b4b0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_28b4 {
    pub base: __split_buffer_size_layout_6982,
}

impl rt::Destroy for __split_buffer_28b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_28b4) { __split_buffer_28b4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Realm_9483 {
    pub base: __split_buffer_size_layout_d764,
}

impl rt::Destroy for __split_buffer_Realm_9483 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Realm_9483) { __split_buffer_Realm_9483::dtor(this) }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_69b3::new() } }
}

impl __split_buffer_ExecutionItem_a971 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5f7f::begin(this as *mut __split_buffer_size_layout_5f7f),
        );
    }
}

impl __split_buffer_9a72 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_88ca::begin(this as *mut __split_buffer_size_layout_88ca),
        );
    }
}

impl __split_buffer_73f6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_89b6::begin(this as *mut __split_buffer_size_layout_89b6),
        );
    }
}

impl __split_buffer_bb6f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_86a2::begin(this as *mut __split_buffer_size_layout_86a2),
        );
    }
}

impl __split_buffer_8eb6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7a5a::begin(this as *mut __split_buffer_size_layout_7a5a),
        );
    }
}

impl __split_buffer_9396 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_03ac::begin(this as *mut __split_buffer_size_layout_03ac),
        );
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3),
        );
    }
}

impl __split_buffer_BundlePart_8f49 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a3cf::begin(this as *mut __split_buffer_size_layout_a3cf),
        );
    }
}

impl __split_buffer_b4b0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4337::begin(this as *mut __split_buffer_size_layout_4337),
        );
    }
}

impl __split_buffer_28b4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6982::begin(this as *mut __split_buffer_size_layout_6982),
        );
    }
}

impl __split_buffer_Realm_9483 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d764::begin(this as *mut __split_buffer_size_layout_d764),
        );
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut AsyncContext {
        __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3)
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3).add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3).sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut AsyncContext) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_AsyncContext_ptr)
                as *mut is_trivially_destructible_AsyncContext_ptr as *mut true_type),
        );
    }
}

impl __split_buffer_ExecutionItem_a971 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TryExecuteBundle_ExecutionItem) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9a72 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut __map_iterator_fbf0) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_73f6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_Global_String__Global_Module) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_bb6f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut shared_ptr_AsyncHooksWrap) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_8eb6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut tuple_Global_Promise_67ea) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9396 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_SerializationData) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut AsyncContext) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BundlePart_8f49 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BundlePart) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b4b0 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Global_SharedArrayBuffer) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_28b4 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Global_WasmModuleObject) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Realm_9483 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Realm) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout_69b3::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout_69b3,
            &raw mut (*__other).base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction {
    pub __pos_: *mut *mut AsyncContext,
    pub __end_: *mut *mut AsyncContext,
    pub __parent_: *mut __split_buffer_AsyncContext_ptr_ba26,
}

impl rt::Destroy for __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction) {
        __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_AsyncContext_ptr_ba26,
        __p: *mut *mut AsyncContext,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_69b3::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_69b3,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn __construct_at_end_960c(
        this: *mut Self,
        __first: move_iterator_AsyncContext_ptr_ptr,
        __last: move_iterator_AsyncContext_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_df47(this, __first, distance_c5b8(__first, __last) as usize);
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_df47(
        this: *mut Self,
        mut __first: move_iterator_AsyncContext_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_AsyncContext_ptr_ba26__ConstructTransaction::new(
            this,
            __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_AsyncContext_ptr::construct_AsyncContext_ptr_db0c(
                *__split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
                __to_address_AsyncContext_ptr(tx.__pos_),
                *move_iterator_AsyncContext_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_AsyncContext_ptr_ptr::op_inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(this: *mut Self, __new_begin: *mut *mut AsyncContext, p2: true_type) {
        __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_69b3,
            __new_begin,
            __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3),
        );
    }
}

impl __split_buffer_ExecutionItem_a971 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut TryExecuteBundle_ExecutionItem,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_5f7f::end(this as *mut __split_buffer_size_layout_5f7f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ExecutionItem::destroy_ExecutionItem_0(
                *__split_buffer_size_layout_5f7f::__get_allocator(this as *mut __split_buffer_size_layout_5f7f),
                __to_address_ExecutionItem(end),
            );
        }
        __split_buffer_size_layout_5f7f::__set_sentinel(this as *mut __split_buffer_size_layout_5f7f, end);
    }
}

impl __split_buffer_9a72 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut __map_iterator_fbf0, p2: false_type) {
        let mut end = __split_buffer_size_layout_88ca::end(this as *mut __split_buffer_size_layout_88ca);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_88ca::__set_sentinel(this as *mut __split_buffer_size_layout_88ca, end);
    }
}

impl __split_buffer_73f6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_Global_String__Global_Module,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_89b6::end(this as *mut __split_buffer_size_layout_89b6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_9496::destroy_f15a(
                *__split_buffer_size_layout_89b6::__get_allocator(this as *mut __split_buffer_size_layout_89b6),
                __to_address_d4de(end),
            );
        }
        __split_buffer_size_layout_89b6::__set_sentinel(this as *mut __split_buffer_size_layout_89b6, end);
    }
}

impl __split_buffer_bb6f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut shared_ptr_AsyncHooksWrap,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_86a2::end(this as *mut __split_buffer_size_layout_86a2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_7474::destroy_shared_ptr_AsyncHooksWrap_0(
                *__split_buffer_size_layout_86a2::__get_allocator(this as *mut __split_buffer_size_layout_86a2),
                __to_address_shared_ptr_AsyncHooksWrap(end),
            );
        }
        __split_buffer_size_layout_86a2::__set_sentinel(this as *mut __split_buffer_size_layout_86a2, end);
    }
}

impl __split_buffer_8eb6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut tuple_Global_Promise_67ea,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_7a5a::end(this as *mut __split_buffer_size_layout_7a5a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_706b::destroy_02e5(
                *__split_buffer_size_layout_7a5a::__get_allocator(this as *mut __split_buffer_size_layout_7a5a),
                __to_address_49cd(end),
            );
        }
        __split_buffer_size_layout_7a5a::__set_sentinel(this as *mut __split_buffer_size_layout_7a5a, end);
    }
}

impl __split_buffer_9396 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_SerializationData,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_03ac::end(this as *mut __split_buffer_size_layout_03ac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_81c8::destroy_unique_ptr_SerializationData_0(
                *__split_buffer_size_layout_03ac::__get_allocator(this as *mut __split_buffer_size_layout_03ac),
                __to_address_unique_ptr_SerializationData(end),
            );
        }
        __split_buffer_size_layout_03ac::__set_sentinel(this as *mut __split_buffer_size_layout_03ac, end);
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut AsyncContext, p2: false_type) {
        let mut end = __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_69b3::__set_sentinel(this as *mut __split_buffer_pointer_layout_69b3, end);
    }
}

impl __split_buffer_BundlePart_8f49 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BundlePart, p2: false_type) {
        let mut end = __split_buffer_size_layout_a3cf::end(this as *mut __split_buffer_size_layout_a3cf);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BundlePart::destroy_BundlePart_0(
                *__split_buffer_size_layout_a3cf::__get_allocator(this as *mut __split_buffer_size_layout_a3cf),
                __to_address_BundlePart(end),
            );
        }
        __split_buffer_size_layout_a3cf::__set_sentinel(this as *mut __split_buffer_size_layout_a3cf, end);
    }
}

impl __split_buffer_b4b0 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut Global_SharedArrayBuffer,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_4337::end(this as *mut __split_buffer_size_layout_4337);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_5125::destroy_Global_SharedArrayBuffer_0(
                *__split_buffer_size_layout_4337::__get_allocator(this as *mut __split_buffer_size_layout_4337),
                __to_address_Global_SharedArrayBuffer(end),
            );
        }
        __split_buffer_size_layout_4337::__set_sentinel(this as *mut __split_buffer_size_layout_4337, end);
    }
}

impl __split_buffer_28b4 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut Global_WasmModuleObject,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_6982::end(this as *mut __split_buffer_size_layout_6982);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_be4d::destroy_Global_WasmModuleObject_0(
                *__split_buffer_size_layout_6982::__get_allocator(this as *mut __split_buffer_size_layout_6982),
                __to_address_Global_WasmModuleObject(end),
            );
        }
        __split_buffer_size_layout_6982::__set_sentinel(this as *mut __split_buffer_size_layout_6982, end);
    }
}

impl __split_buffer_Realm_9483 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Realm, p2: false_type) {
        let mut end = __split_buffer_size_layout_d764::end(this as *mut __split_buffer_size_layout_d764);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Realm::destroy_Realm_0(
                *__split_buffer_size_layout_d764::__get_allocator(this as *mut __split_buffer_size_layout_d764),
                __to_address_Realm(end),
            );
        }
        __split_buffer_size_layout_d764::__set_sentinel(this as *mut __split_buffer_size_layout_d764, end);
    }
}

impl __split_buffer_ExecutionItem_a971 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ExecutionItem) {
        *(this as *mut __split_buffer_size_layout_5f7f) = __split_buffer_size_layout_5f7f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e5c9(
                __split_buffer_size_layout_5f7f::__get_allocator(this as *mut __split_buffer_size_layout_5f7f),
                __cap,
            );
            __split_buffer_size_layout_5f7f::__set_data(this as *mut __split_buffer_size_layout_5f7f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TryExecuteBundle_ExecutionItem =
            __split_buffer_size_layout_5f7f::__front_cap(this as *mut __split_buffer_size_layout_5f7f).add(__start);
        __split_buffer_size_layout_5f7f::__set_valid_range(this as *mut __split_buffer_size_layout_5f7f, begin, begin);
        __split_buffer_size_layout_5f7f::__set_capacity(this as *mut __split_buffer_size_layout_5f7f, __cap);
    }
}

impl __split_buffer_9a72 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_31fa) {
        *(this as *mut __split_buffer_size_layout_88ca) = __split_buffer_size_layout_88ca::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5c1a(
                __split_buffer_size_layout_88ca::__get_allocator(this as *mut __split_buffer_size_layout_88ca),
                __cap,
            );
            __split_buffer_size_layout_88ca::__set_data(this as *mut __split_buffer_size_layout_88ca, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut __map_iterator_fbf0 =
            __split_buffer_size_layout_88ca::__front_cap(this as *mut __split_buffer_size_layout_88ca).add(__start);
        __split_buffer_size_layout_88ca::__set_valid_range(this as *mut __split_buffer_size_layout_88ca, begin, begin);
        __split_buffer_size_layout_88ca::__set_capacity(this as *mut __split_buffer_size_layout_88ca, __cap);
    }
}

impl __split_buffer_73f6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_bd96) {
        *(this as *mut __split_buffer_size_layout_89b6) = __split_buffer_size_layout_89b6::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_35a4(
                __split_buffer_size_layout_89b6::__get_allocator(this as *mut __split_buffer_size_layout_89b6),
                __cap,
            );
            __split_buffer_size_layout_89b6::__set_data(this as *mut __split_buffer_size_layout_89b6, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_Global_String__Global_Module =
            __split_buffer_size_layout_89b6::__front_cap(this as *mut __split_buffer_size_layout_89b6).add(__start);
        __split_buffer_size_layout_89b6::__set_valid_range(this as *mut __split_buffer_size_layout_89b6, begin, begin);
        __split_buffer_size_layout_89b6::__set_capacity(this as *mut __split_buffer_size_layout_89b6, __cap);
    }
}

impl __split_buffer_bb6f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_shared_ptr_AsyncHooksWrap) {
        *(this as *mut __split_buffer_size_layout_86a2) = __split_buffer_size_layout_86a2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_79cd(
                __split_buffer_size_layout_86a2::__get_allocator(this as *mut __split_buffer_size_layout_86a2),
                __cap,
            );
            __split_buffer_size_layout_86a2::__set_data(this as *mut __split_buffer_size_layout_86a2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut shared_ptr_AsyncHooksWrap =
            __split_buffer_size_layout_86a2::__front_cap(this as *mut __split_buffer_size_layout_86a2).add(__start);
        __split_buffer_size_layout_86a2::__set_valid_range(this as *mut __split_buffer_size_layout_86a2, begin, begin);
        __split_buffer_size_layout_86a2::__set_capacity(this as *mut __split_buffer_size_layout_86a2, __cap);
    }
}

impl __split_buffer_8eb6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_80aa) {
        *(this as *mut __split_buffer_size_layout_7a5a) = __split_buffer_size_layout_7a5a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_de76(
                __split_buffer_size_layout_7a5a::__get_allocator(this as *mut __split_buffer_size_layout_7a5a),
                __cap,
            );
            __split_buffer_size_layout_7a5a::__set_data(this as *mut __split_buffer_size_layout_7a5a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut tuple_Global_Promise_67ea =
            __split_buffer_size_layout_7a5a::__front_cap(this as *mut __split_buffer_size_layout_7a5a).add(__start);
        __split_buffer_size_layout_7a5a::__set_valid_range(this as *mut __split_buffer_size_layout_7a5a, begin, begin);
        __split_buffer_size_layout_7a5a::__set_capacity(this as *mut __split_buffer_size_layout_7a5a, __cap);
    }
}

impl __split_buffer_9396 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_SerializationData) {
        *(this as *mut __split_buffer_size_layout_03ac) = __split_buffer_size_layout_03ac::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f010(
                __split_buffer_size_layout_03ac::__get_allocator(this as *mut __split_buffer_size_layout_03ac),
                __cap,
            );
            __split_buffer_size_layout_03ac::__set_data(this as *mut __split_buffer_size_layout_03ac, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_SerializationData =
            __split_buffer_size_layout_03ac::__front_cap(this as *mut __split_buffer_size_layout_03ac).add(__start);
        __split_buffer_size_layout_03ac::__set_valid_range(this as *mut __split_buffer_size_layout_03ac, begin, begin);
        __split_buffer_size_layout_03ac::__set_capacity(this as *mut __split_buffer_size_layout_03ac, __cap);
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_AsyncContext_ptr) {
        *(this as *mut __split_buffer_pointer_layout_69b3) =
            __split_buffer_pointer_layout_69b3::new_allocator_AsyncContext_ptr_ref(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a99a(
                __split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
                __cap,
            );
            __split_buffer_pointer_layout_69b3::__set_data(
                this as *mut __split_buffer_pointer_layout_69b3,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut AsyncContext =
            __split_buffer_pointer_layout_69b3::__front_cap(this as *mut __split_buffer_pointer_layout_69b3)
                .add(__start);
        __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_69b3,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_69b3::__set_capacity(this as *mut __split_buffer_pointer_layout_69b3, __cap);
    }
}

impl __split_buffer_BundlePart_8f49 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BundlePart) {
        *(this as *mut __split_buffer_size_layout_a3cf) = __split_buffer_size_layout_a3cf::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5cc5(
                __split_buffer_size_layout_a3cf::__get_allocator(this as *mut __split_buffer_size_layout_a3cf),
                __cap,
            );
            __split_buffer_size_layout_a3cf::__set_data(this as *mut __split_buffer_size_layout_a3cf, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BundlePart =
            __split_buffer_size_layout_a3cf::__front_cap(this as *mut __split_buffer_size_layout_a3cf).add(__start);
        __split_buffer_size_layout_a3cf::__set_valid_range(this as *mut __split_buffer_size_layout_a3cf, begin, begin);
        __split_buffer_size_layout_a3cf::__set_capacity(this as *mut __split_buffer_size_layout_a3cf, __cap);
    }
}

impl __split_buffer_b4b0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Global_SharedArrayBuffer) {
        *(this as *mut __split_buffer_size_layout_4337) = __split_buffer_size_layout_4337::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_75de(
                __split_buffer_size_layout_4337::__get_allocator(this as *mut __split_buffer_size_layout_4337),
                __cap,
            );
            __split_buffer_size_layout_4337::__set_data(this as *mut __split_buffer_size_layout_4337, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Global_SharedArrayBuffer =
            __split_buffer_size_layout_4337::__front_cap(this as *mut __split_buffer_size_layout_4337).add(__start);
        __split_buffer_size_layout_4337::__set_valid_range(this as *mut __split_buffer_size_layout_4337, begin, begin);
        __split_buffer_size_layout_4337::__set_capacity(this as *mut __split_buffer_size_layout_4337, __cap);
    }
}

impl __split_buffer_28b4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Global_WasmModuleObject) {
        *(this as *mut __split_buffer_size_layout_6982) = __split_buffer_size_layout_6982::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_cbe9(
                __split_buffer_size_layout_6982::__get_allocator(this as *mut __split_buffer_size_layout_6982),
                __cap,
            );
            __split_buffer_size_layout_6982::__set_data(this as *mut __split_buffer_size_layout_6982, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Global_WasmModuleObject =
            __split_buffer_size_layout_6982::__front_cap(this as *mut __split_buffer_size_layout_6982).add(__start);
        __split_buffer_size_layout_6982::__set_valid_range(this as *mut __split_buffer_size_layout_6982, begin, begin);
        __split_buffer_size_layout_6982::__set_capacity(this as *mut __split_buffer_size_layout_6982, __cap);
    }
}

impl __split_buffer_Realm_9483 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Realm) {
        *(this as *mut __split_buffer_size_layout_d764) = __split_buffer_size_layout_d764::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Realm_629c(
                __split_buffer_size_layout_d764::__get_allocator(this as *mut __split_buffer_size_layout_d764),
                __cap,
            );
            __split_buffer_size_layout_d764::__set_data(this as *mut __split_buffer_size_layout_d764, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Realm =
            __split_buffer_size_layout_d764::__front_cap(this as *mut __split_buffer_size_layout_d764).add(__start);
        __split_buffer_size_layout_d764::__set_valid_range(this as *mut __split_buffer_size_layout_d764, begin, begin);
        __split_buffer_size_layout_d764::__set_capacity(this as *mut __split_buffer_size_layout_d764, __cap);
    }
}

impl __split_buffer_ExecutionItem_a971 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5f7f::__front_cap(this as *mut __split_buffer_size_layout_5f7f).is_null() {
            allocator_traits_allocator_ExecutionItem::deallocate(
                __split_buffer_size_layout_5f7f::__get_allocator(this as *mut __split_buffer_size_layout_5f7f),
                __split_buffer_size_layout_5f7f::__front_cap(this as *mut __split_buffer_size_layout_5f7f),
                __split_buffer_size_layout_5f7f::capacity(this as *const __split_buffer_size_layout_5f7f),
            );
        }
    }
}

impl __split_buffer_9a72 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_88ca::__front_cap(this as *mut __split_buffer_size_layout_88ca).is_null() {
            allocator_traits_1eb9::deallocate(
                __split_buffer_size_layout_88ca::__get_allocator(this as *mut __split_buffer_size_layout_88ca),
                __split_buffer_size_layout_88ca::__front_cap(this as *mut __split_buffer_size_layout_88ca),
                __split_buffer_size_layout_88ca::capacity(this as *const __split_buffer_size_layout_88ca),
            );
        }
    }
}

impl __split_buffer_73f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_89b6::__front_cap(this as *mut __split_buffer_size_layout_89b6).is_null() {
            allocator_traits_9496::deallocate(
                __split_buffer_size_layout_89b6::__get_allocator(this as *mut __split_buffer_size_layout_89b6),
                __split_buffer_size_layout_89b6::__front_cap(this as *mut __split_buffer_size_layout_89b6),
                __split_buffer_size_layout_89b6::capacity(this as *const __split_buffer_size_layout_89b6),
            );
        }
    }
}

impl __split_buffer_bb6f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_86a2::__front_cap(this as *mut __split_buffer_size_layout_86a2).is_null() {
            allocator_traits_7474::deallocate(
                __split_buffer_size_layout_86a2::__get_allocator(this as *mut __split_buffer_size_layout_86a2),
                __split_buffer_size_layout_86a2::__front_cap(this as *mut __split_buffer_size_layout_86a2),
                __split_buffer_size_layout_86a2::capacity(this as *const __split_buffer_size_layout_86a2),
            );
        }
    }
}

impl __split_buffer_8eb6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7a5a::__front_cap(this as *mut __split_buffer_size_layout_7a5a).is_null() {
            allocator_traits_706b::deallocate(
                __split_buffer_size_layout_7a5a::__get_allocator(this as *mut __split_buffer_size_layout_7a5a),
                __split_buffer_size_layout_7a5a::__front_cap(this as *mut __split_buffer_size_layout_7a5a),
                __split_buffer_size_layout_7a5a::capacity(this as *const __split_buffer_size_layout_7a5a),
            );
        }
    }
}

impl __split_buffer_9396 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_03ac::__front_cap(this as *mut __split_buffer_size_layout_03ac).is_null() {
            allocator_traits_81c8::deallocate(
                __split_buffer_size_layout_03ac::__get_allocator(this as *mut __split_buffer_size_layout_03ac),
                __split_buffer_size_layout_03ac::__front_cap(this as *mut __split_buffer_size_layout_03ac),
                __split_buffer_size_layout_03ac::capacity(this as *const __split_buffer_size_layout_03ac),
            );
        }
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout_69b3::__front_cap(this as *mut __split_buffer_pointer_layout_69b3).is_null() {
            allocator_traits_allocator_AsyncContext_ptr::deallocate(
                __split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
                __split_buffer_pointer_layout_69b3::__front_cap(this as *mut __split_buffer_pointer_layout_69b3),
                __split_buffer_pointer_layout_69b3::capacity(this as *const __split_buffer_pointer_layout_69b3),
            );
        }
    }
}

impl __split_buffer_BundlePart_8f49 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a3cf::__front_cap(this as *mut __split_buffer_size_layout_a3cf).is_null() {
            allocator_traits_allocator_BundlePart::deallocate(
                __split_buffer_size_layout_a3cf::__get_allocator(this as *mut __split_buffer_size_layout_a3cf),
                __split_buffer_size_layout_a3cf::__front_cap(this as *mut __split_buffer_size_layout_a3cf),
                __split_buffer_size_layout_a3cf::capacity(this as *const __split_buffer_size_layout_a3cf),
            );
        }
    }
}

impl __split_buffer_b4b0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4337::__front_cap(this as *mut __split_buffer_size_layout_4337).is_null() {
            allocator_traits_5125::deallocate(
                __split_buffer_size_layout_4337::__get_allocator(this as *mut __split_buffer_size_layout_4337),
                __split_buffer_size_layout_4337::__front_cap(this as *mut __split_buffer_size_layout_4337),
                __split_buffer_size_layout_4337::capacity(this as *const __split_buffer_size_layout_4337),
            );
        }
    }
}

impl __split_buffer_28b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6982::__front_cap(this as *mut __split_buffer_size_layout_6982).is_null() {
            allocator_traits_be4d::deallocate(
                __split_buffer_size_layout_6982::__get_allocator(this as *mut __split_buffer_size_layout_6982),
                __split_buffer_size_layout_6982::__front_cap(this as *mut __split_buffer_size_layout_6982),
                __split_buffer_size_layout_6982::capacity(this as *const __split_buffer_size_layout_6982),
            );
        }
    }
}

impl __split_buffer_Realm_9483 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d764::__front_cap(this as *mut __split_buffer_size_layout_d764).is_null() {
            allocator_traits_allocator_Realm::deallocate(
                __split_buffer_size_layout_d764::__get_allocator(this as *mut __split_buffer_size_layout_d764),
                __split_buffer_size_layout_d764::__front_cap(this as *mut __split_buffer_size_layout_d764),
                __split_buffer_size_layout_d764::capacity(this as *const __split_buffer_size_layout_d764),
            );
        }
    }
}

impl __split_buffer_AsyncContext_ptr_ba26 {
    #[inline]
    pub unsafe fn emplace_front_AsyncContext_ptr_ref(this: *mut Self, __args: *mut *mut AsyncContext) {
        if __split_buffer_pointer_layout_69b3::__front_spare(this as *const __split_buffer_pointer_layout_69b3) == 0 {
            let end = __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3);
            if __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut AsyncContext = end.offset(d);
                __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    move_backward_90b7(
                        __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_69b3::capacity(
                        this as *const __split_buffer_pointer_layout_69b3,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_69b3::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_960c(
                    &raw mut t,
                    move_iterator_AsyncContext_ptr_ptr::new(__split_buffer_pointer_layout_69b3::begin(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    )),
                    move_iterator_AsyncContext_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_69b3::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_AsyncContext_ptr::construct_AsyncContext_ptr_c2c7(
            *__split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
            __to_address_AsyncContext_ptr(
                __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_69b3::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_69b3,
            __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3).sub(1),
            __split_buffer_pointer_layout_69b3::size(this as *const __split_buffer_pointer_layout_69b3).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_AsyncContext_ptr(this: *mut Self, __args: *mut *mut AsyncContext) {
        if __split_buffer_pointer_layout_69b3::__front_spare(this as *const __split_buffer_pointer_layout_69b3) == 0 {
            let end = __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3);
            if __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut AsyncContext = end.offset(d);
                __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    move_backward_90b7(
                        __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_69b3::capacity(
                        this as *const __split_buffer_pointer_layout_69b3,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_69b3::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_960c(
                    &raw mut t,
                    move_iterator_AsyncContext_ptr_ptr::new(__split_buffer_pointer_layout_69b3::begin(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    )),
                    move_iterator_AsyncContext_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_69b3::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_AsyncContext_ptr::construct_AsyncContext_ptr_db0c(
            *__split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
            __to_address_AsyncContext_ptr(
                __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_69b3::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_69b3,
            __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3).sub(1),
            __split_buffer_pointer_layout_69b3::size(this as *const __split_buffer_pointer_layout_69b3).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_back_AsyncContext_ptr_ref(this: *mut Self, __args: *mut *mut AsyncContext) {
        let mut end = __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3);
        if __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3) == 0 {
            if __split_buffer_pointer_layout_69b3::__front_spare(this as *const __split_buffer_pointer_layout_69b3) > 0
            {
                let mut d = __split_buffer_pointer_layout_69b3::__front_spare(
                    this as *const __split_buffer_pointer_layout_69b3,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__82ad(
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3),
                    end,
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_69b3::capacity(
                        this as *const __split_buffer_pointer_layout_69b3,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_69b3::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_960c(
                    &raw mut t,
                    move_iterator_AsyncContext_ptr_ptr::new(__split_buffer_pointer_layout_69b3::begin(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    )),
                    move_iterator_AsyncContext_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_69b3::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_AsyncContext_ptr::construct_AsyncContext_ptr_c2c7(
            *__split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
            __to_address_AsyncContext_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_69b3::__set_sentinel(this as *mut __split_buffer_pointer_layout_69b3, end);
    }

    #[inline]
    pub unsafe fn emplace_back_AsyncContext_ptr(this: *mut Self, __args: *mut *mut AsyncContext) {
        let mut end = __split_buffer_pointer_layout_69b3::end(this as *mut __split_buffer_pointer_layout_69b3);
        if __split_buffer_pointer_layout_69b3::__back_spare(this as *const __split_buffer_pointer_layout_69b3) == 0 {
            if __split_buffer_pointer_layout_69b3::__front_spare(this as *const __split_buffer_pointer_layout_69b3) > 0
            {
                let mut d = __split_buffer_pointer_layout_69b3::__front_spare(
                    this as *const __split_buffer_pointer_layout_69b3,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__82ad(
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3),
                    end,
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_69b3::__set_valid_range_AsyncContext_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    __split_buffer_pointer_layout_69b3::begin(this as *mut __split_buffer_pointer_layout_69b3)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_69b3::capacity(
                        this as *const __split_buffer_pointer_layout_69b3,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_69b3::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_960c(
                    &raw mut t,
                    move_iterator_AsyncContext_ptr_ptr::new(__split_buffer_pointer_layout_69b3::begin(
                        this as *mut __split_buffer_pointer_layout_69b3,
                    )),
                    move_iterator_AsyncContext_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_69b3::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_69b3,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_AsyncContext_ptr::construct_AsyncContext_ptr_db0c(
            *__split_buffer_pointer_layout_69b3::__get_allocator(this as *mut __split_buffer_pointer_layout_69b3),
            __to_address_AsyncContext_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_69b3::__set_sentinel(this as *mut __split_buffer_pointer_layout_69b3, end);
    }
}

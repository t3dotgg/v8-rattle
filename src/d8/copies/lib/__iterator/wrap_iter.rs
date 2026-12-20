// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_e6e27;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_ArrayBuffer_ptr;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_Global_ArrayBuffer;
use crate::src::d8::copies::lib::__memory::pointer_traits::__to_address_pair_string_Counter_ptr;
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExecutionItem_ptr {
    pub __i_: *mut TryExecuteBundle_ExecutionItem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7663 {
    pub __i_: *const __Cr_shared_ptr_BackingStore_e6e27,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_e6a0 {
    pub __i_: *const tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_9936 {
    pub __i_: *const unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b26b {
    pub __i_: *mut __map_iterator_fbf0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_Counter_ptr_ptr {
    pub __i_: *mut pair_string_Counter_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_073e {
    pub __i_: *mut pair_Global_String__Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_shared_ptr_AsyncHooksWrap_ptr {
    pub __i_: *mut shared_ptr_AsyncHooksWrap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_6365 {
    pub __i_: *mut tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_SerializationData_ptr {
    pub __i_: *mut unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BundlePart_ptr {
    pub __i_: *mut BundlePart,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_SharedArrayBuffer_ptr {
    pub __i_: *mut Global_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Global_WasmModuleObject_ptr {
    pub __i_: *mut Global_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Realm_ptr {
    pub __i_: *mut Realm,
}

impl __wrap_iter_e6a0 {
    #[inline]
    pub unsafe fn new_0e32(__u: __wrap_iter_6365) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_9936 {
    #[inline]
    pub unsafe fn new_efad(__u: __wrap_iter_unique_ptr_SerializationData_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_073e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_Global_String__Global_Module { self.__i_ }
}

impl __wrap_iter_6365 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut tuple_Global_Promise_67ea { self.__i_ }
}

impl __wrap_iter_pair_string_Counter_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_string_Counter_ptr { __to_address_pair_string_Counter_ptr(self.__i_) }
}

impl __wrap_iter_Global_ArrayBuffer_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Global_ArrayBuffer { __to_address_Global_ArrayBuffer(self.__i_) }
}

impl __wrap_iter_073e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_6365 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_post_dec(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_dec(this);
        tmp
    }
}

impl __wrap_iter_Global_ArrayBuffer_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ExecutionItem_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TryExecuteBundle_ExecutionItem { self.__i_.offset(__n) }
}

impl __wrap_iter_b26b {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut __map_iterator_fbf0 { self.__i_.offset(__n) }
}

impl __wrap_iter_073e {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_Global_String__Global_Module { self.__i_.offset(__n) }
}

impl __wrap_iter_shared_ptr_AsyncHooksWrap_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut shared_ptr_AsyncHooksWrap { self.__i_.offset(__n) }
}

impl __wrap_iter_6365 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut tuple_Global_Promise_67ea { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_SerializationData_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_SerializationData { self.__i_.offset(__n) }
}

impl __wrap_iter_BundlePart_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BundlePart { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_SharedArrayBuffer_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_SharedArrayBuffer { self.__i_.offset(__n) }
}

impl __wrap_iter_Global_WasmModuleObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Global_WasmModuleObject { self.__i_.offset(__n) }
}

impl __wrap_iter_Realm_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Realm { self.__i_.offset(__n) }
}

impl __wrap_iter_ExecutionItem_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TryExecuteBundle_ExecutionItem) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7663 {
    #[inline]
    pub unsafe fn new(__x: *const __Cr_shared_ptr_BackingStore_e6e27) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_e6a0 {
    #[inline]
    pub unsafe fn new(__x: *const tuple_Global_Promise_67ea) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_9936 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_SerializationData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b26b {
    #[inline]
    pub unsafe fn new(__x: *mut __map_iterator_fbf0) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_Counter_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_Counter_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_073e {
    #[inline]
    pub unsafe fn new(__x: *mut pair_Global_String__Global_Module) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_shared_ptr_AsyncHooksWrap_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut shared_ptr_AsyncHooksWrap) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_6365 {
    #[inline]
    pub unsafe fn new(__x: *mut tuple_Global_Promise_67ea) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_SerializationData_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_SerializationData) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BundlePart_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BundlePart) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_SharedArrayBuffer_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_SharedArrayBuffer) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Global_WasmModuleObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Global_WasmModuleObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Realm_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Realm) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_073e, p2: __wrap_iter_073e) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_6365_ref(p1: __wrap_iter_6365, p2: __wrap_iter_6365) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_Global_ArrayBuffer_ptr_ref(
    p1: __wrap_iter_Global_ArrayBuffer_ptr,
    p2: __wrap_iter_Global_ArrayBuffer_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_9fab(__x: __wrap_iter_e6a0, __y: __wrap_iter_6365) -> bool {
    __x.__i_ == __y.__i_ as *const tuple_Global_Promise_67ea
}

#[inline]
pub unsafe fn op_eq_unique_ptr_SerializationData_ptr(
    __x: __wrap_iter_9936,
    __y: __wrap_iter_unique_ptr_SerializationData_ptr,
) -> bool {
    __x.__i_ == __y.__i_ as *const unique_ptr_SerializationData
}

#[inline]
pub unsafe fn op_sub_2028(__x: __wrap_iter_e6a0, __y: __wrap_iter_e6a0) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

#[inline]
pub unsafe fn op_sub_d148(__x: __wrap_iter_9936, __y: __wrap_iter_9936) -> isize { rt::ptr_diff(__x.__i_, __y.__i_) }

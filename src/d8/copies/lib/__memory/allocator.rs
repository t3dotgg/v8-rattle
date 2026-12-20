// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::include::v8_persistent_handle::{Global_SharedArrayBuffer, Global_WasmModuleObject};
use crate::lib::__hash_table::{__hash_node_459f, __hash_node_base_db03};
use crate::lib::__memory::allocator::{allocator_0e5e, allocator_2c4f};
use crate::lib::__memory::allocator_traits::{allocator_traits_30de, allocator_traits_b7ad};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_node_53bb, __hash_node_590e, __hash_node_DynamicImportData_ptr_void_ptr, __hash_node_b4a9,
    __hash_node_base_0b61, __hash_node_base_256c, __hash_node_base_327d, __hash_node_base_5a7b, __hash_node_base_683f,
    __hash_node_base_779f, __hash_node_base_aa4e, __hash_node_e68e, __hash_node_f514,
    __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_0c2f, allocator_traits_0eec, allocator_traits_17b9, allocator_traits_1eb9, allocator_traits_21f0,
    allocator_traits_2b32, allocator_traits_3494, allocator_traits_4199, allocator_traits_50ee, allocator_traits_5125,
    allocator_traits_514f, allocator_traits_60ff, allocator_traits_65e7, allocator_traits_66d2, allocator_traits_6f63,
    allocator_traits_706b, allocator_traits_7474, allocator_traits_81c8, allocator_traits_8a0a, allocator_traits_8b00,
    allocator_traits_8f1a, allocator_traits_8f86, allocator_traits_937a, allocator_traits_9496, allocator_traits_9e19,
    allocator_traits_a626, allocator_traits_allocator_AsyncContext, allocator_traits_allocator_AsyncContext_ptr,
    allocator_traits_allocator_BundlePart, allocator_traits_allocator_ExecutionItem, allocator_traits_allocator_Realm,
    allocator_traits_b3f0, allocator_traits_be4d, allocator_traits_c483, allocator_traits_cfd5, allocator_traits_d6c7,
    allocator_traits_ed38, allocator_traits_f876, allocator_traits_f8da,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_1142, __shared_ptr_emplace_53f5, __shared_ptr_emplace_9352,
    __shared_ptr_emplace_AsyncHooksWrap_2d72, __shared_ptr_emplace_Worker_allocator_Worker, shared_ptr_AsyncHooksWrap,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__new::allocate::{
    __libcpp_allocate_0c1e, __libcpp_allocate_14f2, __libcpp_allocate_16a4, __libcpp_allocate_17d3,
    __libcpp_allocate_20a1, __libcpp_allocate_2af5, __libcpp_allocate_3f60, __libcpp_allocate_4771,
    __libcpp_allocate_479c, __libcpp_allocate_4e77, __libcpp_allocate_546f, __libcpp_allocate_5de2,
    __libcpp_allocate_62e2, __libcpp_allocate_65d6, __libcpp_allocate_6baf, __libcpp_allocate_740d,
    __libcpp_allocate_7ac8, __libcpp_allocate_95bc, __libcpp_allocate_983e, __libcpp_allocate_AsyncContext,
    __libcpp_allocate_AsyncContext_ptr, __libcpp_allocate_BundlePart, __libcpp_allocate_ExecutionItem,
    __libcpp_allocate_Global_SharedArrayBuffer, __libcpp_allocate_Global_WasmModuleObject, __libcpp_allocate_Realm,
    __libcpp_allocate_a1cb, __libcpp_allocate_a227, __libcpp_allocate_aa82, __libcpp_allocate_beab,
    __libcpp_allocate_c1e9, __libcpp_allocate_ce94, __libcpp_allocate_da00, __libcpp_allocate_dda1,
    __libcpp_allocate_dde7, __libcpp_allocate_e689, __libcpp_allocate_e6b5, __libcpp_allocate_fcca,
    __libcpp_allocate_pair_string_Counter_ptr, __libcpp_allocate_shared_ptr_AsyncHooksWrap,
    __libcpp_allocate_unique_ptr_SerializationData, __libcpp_deallocate_015d, __libcpp_deallocate_0a56,
    __libcpp_deallocate_25f8, __libcpp_deallocate_32cd, __libcpp_deallocate_4082, __libcpp_deallocate_4387,
    __libcpp_deallocate_4d3b, __libcpp_deallocate_52fa, __libcpp_deallocate_5730, __libcpp_deallocate_5c62,
    __libcpp_deallocate_5d0f, __libcpp_deallocate_7e75, __libcpp_deallocate_7f69, __libcpp_deallocate_81c9,
    __libcpp_deallocate_83d5, __libcpp_deallocate_8d0d, __libcpp_deallocate_8ddc, __libcpp_deallocate_937d,
    __libcpp_deallocate_AsyncContext, __libcpp_deallocate_AsyncContext_ptr, __libcpp_deallocate_BundlePart,
    __libcpp_deallocate_ExecutionItem, __libcpp_deallocate_Global_SharedArrayBuffer,
    __libcpp_deallocate_Global_WasmModuleObject, __libcpp_deallocate_Realm, __libcpp_deallocate_a6f9,
    __libcpp_deallocate_a80b, __libcpp_deallocate_b916, __libcpp_deallocate_ba5f, __libcpp_deallocate_c10f,
    __libcpp_deallocate_cd69, __libcpp_deallocate_d9aa, __libcpp_deallocate_daf0, __libcpp_deallocate_dc88,
    __libcpp_deallocate_e7d2, __libcpp_deallocate_ec64, __libcpp_deallocate_faf7, __libcpp_deallocate_fffd,
    __libcpp_deallocate_pair_string_Counter_ptr, __libcpp_deallocate_shared_ptr_AsyncHooksWrap,
    __libcpp_deallocate_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__tree::{
    __tree_node_60e9, __tree_node_6a53, __tree_node_87d6, __tree_node_be16, __tree_node_c5ae, __tree_node_d746,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__utility::pair::{pair_Global_String__Global_Module, pair_string_Counter_ptr};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;
use crate::src::d8::d8::{BundlePart, Realm, TryExecuteBundle_ExecutionItem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExecutionItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dcd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8adb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c5a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dd20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1bf4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3020 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3778 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6839 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4a62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_38e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7451 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5986 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_688b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f918 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_31fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_44cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c19e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_15ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_18a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_985a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ebb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d320 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6ad8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1706 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0548 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ba54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c3ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_Counter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_bd96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_AsyncHooksWrap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_80aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_SerializationData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ModuleEmbedderData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncContext_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncHooksWrap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BundlePart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DelayedTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_SharedArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_WasmModuleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_PAInSandboxAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Realm {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Worker {
    pub _empty: u8,
}

impl allocator_44cb {
    #[inline]
    pub unsafe fn new_ModuleEmbedderData(p1: allocator_ModuleEmbedderData) -> Self { Self { _empty: 0 } }
}

impl allocator_c19e {
    #[inline]
    pub unsafe fn new_AsyncHooksWrap(p1: allocator_AsyncHooksWrap) -> Self { Self { _empty: 0 } }
}

impl allocator_15ed {
    #[inline]
    pub unsafe fn new_DelayedTaskRunner(p1: allocator_DelayedTaskRunner) -> Self { Self { _empty: 0 } }
}

impl allocator_18a9 {
    #[inline]
    pub unsafe fn new_PAInSandboxAllocator(p1: allocator_PAInSandboxAllocator) -> Self { Self { _empty: 0 } }
}

impl allocator_985a {
    #[inline]
    pub unsafe fn new_Worker(p1: allocator_Worker) -> Self { Self { _empty: 0 } }
}

impl allocator_ExecutionItem {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TryExecuteBundle_ExecutionItem {
        if __n > allocator_traits_allocator_ExecutionItem::max_size_allocator_ExecutionItem_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExecutionItem(__n, align_of::<TryExecuteBundle_ExecutionItem>())
    }
}

impl allocator_dcd4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_590e {
        if __n > allocator_traits_8b00::max_size_7979(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_c1e9(__n, align_of::<__hash_node_590e>())
    }
}

impl allocator_0e5e {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_ff700(this: *mut Self, __n: usize) -> *mut __hash_node_459f {
        if __n > allocator_traits_b7ad::max_size_1627(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_479c(__n, align_of::<__hash_node_459f>())
    }
}

impl allocator_8adb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_53bb {
        if __n > allocator_traits_d6c7::max_size_6324(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6baf(__n, align_of::<__hash_node_53bb>())
    }
}

impl allocator_c5a5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b4a9 {
        if __n > allocator_traits_ed38::max_size_5a81(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_740d(__n, align_of::<__hash_node_b4a9>())
    }
}

impl allocator_dd20 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e68e {
        if __n > allocator_traits_0eec::max_size_8af3(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a1cb(__n, align_of::<__hash_node_e68e>())
    }
}

impl allocator_1bf4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_f514 {
        if __n > allocator_traits_66d2::max_size_a858(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_62e2(__n, align_of::<__hash_node_f514>())
    }
}

impl allocator_3020 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
        if __n > allocator_traits_2b32::max_size_81a8(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_beab(__n, align_of::<__hash_node_shared_ptr_Worker_void_ptr>())
    }
}

impl allocator_3778 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
        if __n > allocator_traits_4199::max_size_32d6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5de2(__n, align_of::<__hash_node_DynamicImportData_ptr_void_ptr>())
    }
}

impl allocator_6839 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_779f {
        if __n > allocator_traits_17b9::max_size_b301(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4e77(__n, align_of::<*mut __hash_node_base_779f>())
    }
}

impl allocator_2c4f {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_9200d(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_db03 {
        if __n > allocator_traits_30de::max_size_17f0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_0c1e(__n, align_of::<*mut __hash_node_base_db03>())
    }
}

impl allocator_4a62 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_aa4e {
        if __n > allocator_traits_8f1a::max_size_73da(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ce94(__n, align_of::<*mut __hash_node_base_aa4e>())
    }
}

impl allocator_38e0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_327d {
        if __n > allocator_traits_0c2f::max_size_5689(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7ac8(__n, align_of::<*mut __hash_node_base_327d>())
    }
}

impl allocator_7451 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_683f {
        if __n > allocator_traits_65e7::max_size_4e7c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_20a1(__n, align_of::<*mut __hash_node_base_683f>())
    }
}

impl allocator_5986 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0b61 {
        if __n > allocator_traits_6f63::max_size_1d9e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4771(__n, align_of::<*mut __hash_node_base_0b61>())
    }
}

impl allocator_688b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5a7b {
        if __n > allocator_traits_3494::max_size_51ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dda1(__n, align_of::<*mut __hash_node_base_5a7b>())
    }
}

impl allocator_f918 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_256c {
        if __n > allocator_traits_a626::max_size_4d62(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e6b5(__n, align_of::<*mut __hash_node_base_256c>())
    }
}

impl allocator_31fa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __map_iterator_fbf0 {
        if __n > allocator_traits_1eb9::max_size_369f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_983e(__n, align_of::<__map_iterator_fbf0>())
    }
}

impl allocator_44cb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_53f5 {
        if __n > allocator_traits_937a::max_size_864d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_3f60(__n, align_of::<__shared_ptr_emplace_53f5>())
    }
}

impl allocator_c19e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
        if __n > allocator_traits_514f::max_size_4079(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_65d6(__n, align_of::<__shared_ptr_emplace_AsyncHooksWrap_2d72>())
    }
}

impl allocator_15ed {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_9352 {
        if __n > allocator_traits_f876::max_size_388d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_95bc(__n, align_of::<__shared_ptr_emplace_9352>())
    }
}

impl allocator_18a9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_1142 {
        if __n > allocator_traits_cfd5::max_size_6d3a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_aa82(__n, align_of::<__shared_ptr_emplace_1142>())
    }
}

impl allocator_985a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
        if __n > allocator_traits_21f0::max_size_6c2f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_546f(__n, align_of::<__shared_ptr_emplace_Worker_allocator_Worker>())
    }
}

impl allocator_ebb0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_be16 {
        if __n > allocator_traits_b3f0::max_size_10a7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_da00(__n, align_of::<__tree_node_be16>())
    }
}

impl allocator_d320 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_87d6 {
        if __n > allocator_traits_60ff::max_size_7676(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e689(__n, align_of::<__tree_node_87d6>())
    }
}

impl allocator_6ad8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6a53 {
        if __n > allocator_traits_8f86::max_size_dbcb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fcca(__n, align_of::<__tree_node_6a53>())
    }
}

impl allocator_1706 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d746 {
        if __n > allocator_traits_9e19::max_size_facc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_17d3(__n, align_of::<__tree_node_d746>())
    }
}

impl allocator_0548 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_60e9 {
        if __n > allocator_traits_50ee::max_size_d4d6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_14f2(__n, align_of::<__tree_node_60e9>())
    }
}

impl allocator_ba54 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_c5ae {
        if __n > allocator_traits_8a0a::max_size_e33c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a227(__n, align_of::<__tree_node_c5ae>())
    }
}

impl allocator_c3ac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        if __n > allocator_traits_c483::max_size_188b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dde7(__n, align_of::<__tree_node_shared_ptr_Worker_void_ptr>())
    }
}

impl allocator_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_Counter_ptr {
        if __n > allocator_traits_f8da::max_size_d55a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_string_Counter_ptr(__n, align_of::<pair_string_Counter_ptr>())
    }
}

impl allocator_bd96 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_Global_String__Global_Module {
        if __n > allocator_traits_9496::max_size_88a6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2af5(__n, align_of::<pair_Global_String__Global_Module>())
    }
}

impl allocator_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut shared_ptr_AsyncHooksWrap {
        if __n > allocator_traits_7474::max_size_ce00(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_shared_ptr_AsyncHooksWrap(__n, align_of::<shared_ptr_AsyncHooksWrap>())
    }
}

impl allocator_80aa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut tuple_Global_Promise_67ea {
        if __n > allocator_traits_706b::max_size_6c25(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_16a4(__n, align_of::<tuple_Global_Promise_67ea>())
    }
}

impl allocator_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SerializationData {
        if __n > allocator_traits_81c8::max_size_3492(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_SerializationData(__n, align_of::<unique_ptr_SerializationData>())
    }
}

impl allocator_AsyncContext_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut AsyncContext {
        if __n > allocator_traits_allocator_AsyncContext_ptr::max_size_allocator_AsyncContext_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AsyncContext_ptr(__n, align_of::<*mut AsyncContext>())
    }
}

impl allocator_AsyncContext {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AsyncContext {
        if __n > allocator_traits_allocator_AsyncContext::max_size_allocator_AsyncContext_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AsyncContext(__n, align_of::<AsyncContext>())
    }
}

impl allocator_BundlePart {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BundlePart {
        if __n > allocator_traits_allocator_BundlePart::max_size_allocator_BundlePart_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_BundlePart(__n, align_of::<BundlePart>())
    }
}

impl allocator_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_SharedArrayBuffer {
        if __n > allocator_traits_5125::max_size_98e5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_SharedArrayBuffer(__n, align_of::<Global_SharedArrayBuffer>())
    }
}

impl allocator_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_WasmModuleObject {
        if __n > allocator_traits_be4d::max_size_6535(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_WasmModuleObject(__n, align_of::<Global_WasmModuleObject>())
    }
}

impl allocator_Realm {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Realm {
        if __n > allocator_traits_allocator_Realm::max_size_allocator_Realm_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Realm(__n, align_of::<Realm>())
    }
}

impl allocator_ExecutionItem {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TryExecuteBundle_ExecutionItem, __n: usize) {
        __libcpp_deallocate_ExecutionItem(__p, __n, align_of::<TryExecuteBundle_ExecutionItem>());
    }
}

impl allocator_dcd4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_590e, __n: usize) {
        __libcpp_deallocate_a6f9(__p, __n, align_of::<__hash_node_590e>());
    }
}

impl allocator_0e5e {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_459f_ptr_usize_24cca(
        this: *mut Self,
        __p: *mut __hash_node_459f,
        __n: usize,
    ) {
        __libcpp_deallocate_d9aa(__p, __n, align_of::<__hash_node_459f>());
    }
}

impl allocator_8adb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_53bb, __n: usize) {
        __libcpp_deallocate_faf7(__p, __n, align_of::<__hash_node_53bb>());
    }
}

impl allocator_c5a5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b4a9, __n: usize) {
        __libcpp_deallocate_c10f(__p, __n, align_of::<__hash_node_b4a9>());
    }
}

impl allocator_dd20 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e68e, __n: usize) {
        __libcpp_deallocate_8ddc(__p, __n, align_of::<__hash_node_e68e>());
    }
}

impl allocator_1bf4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_f514, __n: usize) {
        __libcpp_deallocate_e7d2(__p, __n, align_of::<__hash_node_f514>());
    }
}

impl allocator_3020 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_shared_ptr_Worker_void_ptr, __n: usize) {
        __libcpp_deallocate_015d(__p, __n, align_of::<__hash_node_shared_ptr_Worker_void_ptr>());
    }
}

impl allocator_3778 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_DynamicImportData_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_937d(__p, __n, align_of::<__hash_node_DynamicImportData_ptr_void_ptr>());
    }
}

impl allocator_6839 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_779f, __n: usize) {
        __libcpp_deallocate_7e75(__p, __n, align_of::<*mut __hash_node_base_779f>());
    }
}

impl allocator_2c4f {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_db03_ptr_ptr_usize_d8730(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_db03,
        __n: usize,
    ) {
        __libcpp_deallocate_7f69(__p, __n, align_of::<*mut __hash_node_base_db03>());
    }
}

impl allocator_4a62 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_aa4e, __n: usize) {
        __libcpp_deallocate_4082(__p, __n, align_of::<*mut __hash_node_base_aa4e>());
    }
}

impl allocator_38e0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_327d, __n: usize) {
        __libcpp_deallocate_ec64(__p, __n, align_of::<*mut __hash_node_base_327d>());
    }
}

impl allocator_7451 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_683f, __n: usize) {
        __libcpp_deallocate_b916(__p, __n, align_of::<*mut __hash_node_base_683f>());
    }
}

impl allocator_5986 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0b61, __n: usize) {
        __libcpp_deallocate_32cd(__p, __n, align_of::<*mut __hash_node_base_0b61>());
    }
}

impl allocator_688b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_5a7b, __n: usize) {
        __libcpp_deallocate_8d0d(__p, __n, align_of::<*mut __hash_node_base_5a7b>());
    }
}

impl allocator_f918 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_256c, __n: usize) {
        __libcpp_deallocate_5c62(__p, __n, align_of::<*mut __hash_node_base_256c>());
    }
}

impl allocator_31fa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __map_iterator_fbf0, __n: usize) {
        __libcpp_deallocate_4d3b(__p, __n, align_of::<__map_iterator_fbf0>());
    }
}

impl allocator_44cb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_53f5, __n: usize) {
        __libcpp_deallocate_25f8(__p, __n, align_of::<__shared_ptr_emplace_53f5>());
    }
}

impl allocator_c19e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72, __n: usize) {
        __libcpp_deallocate_5730(__p, __n, align_of::<__shared_ptr_emplace_AsyncHooksWrap_2d72>());
    }
}

impl allocator_15ed {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_9352, __n: usize) {
        __libcpp_deallocate_daf0(__p, __n, align_of::<__shared_ptr_emplace_9352>());
    }
}

impl allocator_18a9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_1142, __n: usize) {
        __libcpp_deallocate_81c9(__p, __n, align_of::<__shared_ptr_emplace_1142>());
    }
}

impl allocator_985a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_Worker_allocator_Worker, __n: usize) {
        __libcpp_deallocate_a80b(__p, __n, align_of::<__shared_ptr_emplace_Worker_allocator_Worker>());
    }
}

impl allocator_ebb0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_be16, __n: usize) {
        __libcpp_deallocate_5d0f(__p, __n, align_of::<__tree_node_be16>());
    }
}

impl allocator_d320 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_87d6, __n: usize) {
        __libcpp_deallocate_dc88(__p, __n, align_of::<__tree_node_87d6>());
    }
}

impl allocator_6ad8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6a53, __n: usize) {
        __libcpp_deallocate_fffd(__p, __n, align_of::<__tree_node_6a53>());
    }
}

impl allocator_1706 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d746, __n: usize) {
        __libcpp_deallocate_0a56(__p, __n, align_of::<__tree_node_d746>());
    }
}

impl allocator_0548 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_60e9, __n: usize) {
        __libcpp_deallocate_ba5f(__p, __n, align_of::<__tree_node_60e9>());
    }
}

impl allocator_ba54 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_c5ae, __n: usize) {
        __libcpp_deallocate_52fa(__p, __n, align_of::<__tree_node_c5ae>());
    }
}

impl allocator_c3ac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_shared_ptr_Worker_void_ptr, __n: usize) {
        __libcpp_deallocate_4387(__p, __n, align_of::<__tree_node_shared_ptr_Worker_void_ptr>());
    }
}

impl allocator_pair_string_Counter_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_Counter_ptr, __n: usize) {
        __libcpp_deallocate_pair_string_Counter_ptr(__p, __n, align_of::<pair_string_Counter_ptr>());
    }
}

impl allocator_bd96 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_Global_String__Global_Module, __n: usize) {
        __libcpp_deallocate_83d5(__p, __n, align_of::<pair_Global_String__Global_Module>());
    }
}

impl allocator_shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_AsyncHooksWrap, __n: usize) {
        __libcpp_deallocate_shared_ptr_AsyncHooksWrap(__p, __n, align_of::<shared_ptr_AsyncHooksWrap>());
    }
}

impl allocator_80aa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut tuple_Global_Promise_67ea, __n: usize) {
        __libcpp_deallocate_cd69(__p, __n, align_of::<tuple_Global_Promise_67ea>());
    }
}

impl allocator_unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SerializationData, __n: usize) {
        __libcpp_deallocate_unique_ptr_SerializationData(__p, __n, align_of::<unique_ptr_SerializationData>());
    }
}

impl allocator_AsyncContext_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut AsyncContext, __n: usize) {
        __libcpp_deallocate_AsyncContext_ptr(__p, __n, align_of::<*mut AsyncContext>());
    }
}

impl allocator_AsyncContext {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AsyncContext, __n: usize) {
        __libcpp_deallocate_AsyncContext(__p, __n, align_of::<AsyncContext>());
    }
}

impl allocator_BundlePart {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BundlePart, __n: usize) {
        __libcpp_deallocate_BundlePart(__p, __n, align_of::<BundlePart>());
    }
}

impl allocator_Global_SharedArrayBuffer {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_SharedArrayBuffer, __n: usize) {
        __libcpp_deallocate_Global_SharedArrayBuffer(__p, __n, align_of::<Global_SharedArrayBuffer>());
    }
}

impl allocator_Global_WasmModuleObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_WasmModuleObject, __n: usize) {
        __libcpp_deallocate_Global_WasmModuleObject(__p, __n, align_of::<Global_WasmModuleObject>());
    }
}

impl allocator_Realm {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Realm, __n: usize) {
        __libcpp_deallocate_Realm(__p, __n, align_of::<Realm>());
    }
}

#[inline]
pub unsafe fn op_eq_b63e(p1: allocator_3020, p2: allocator_3020) -> bool { true }

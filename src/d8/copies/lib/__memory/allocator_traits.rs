// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Context, Local_SharedArrayBuffer, Local_WasmModuleObject};
use crate::include::v8_persistent_handle::{
    Global_ArrayBuffer, Global_Context, Global_Module, Global_Promise, Global_SharedArrayBuffer, Global_String_,
    Global_Value, Global_WasmModuleObject,
};
use crate::lib::__hash_table::{__hash_node_459f, __hash_node_base_db03};
use crate::lib::__memory::allocator::{allocator_0e5e, allocator_2c4f};
use crate::lib::__memory::allocator_traits::{allocator_traits_30de, allocator_traits_b7ad};
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_e6e27, shared_ptr_TaskRunner};
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_shared_ptr_BackingStore_65a1d, allocator_Global_ArrayBuffer, allocator_cae8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_3ff8, allocator_traits_6868, allocator_traits_allocator_Global_ArrayBuffer,
};
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_90f9, __construct_at_edc5, __destroy_at_pair_const_string_string,
};
use crate::src::copies::lib::__utility::pair::pair_const_u32_u32;
use crate::src::copies::lib::tuple::{__Cr_tuple_Isolate_ptr_ref_5cd55, __Cr_tuple_u32_ref_e6c8d, tuple_void_ptr_ref};
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
use crate::src::d8::copies::include::v8_persistent_handle::Global_Message;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_node_53bb, __hash_node_590e, __hash_node_DynamicImportData_ptr_void_ptr, __hash_node_b4a9,
    __hash_node_base_0b61, __hash_node_base_256c, __hash_node_base_327d, __hash_node_base_5a7b, __hash_node_base_683f,
    __hash_node_base_779f, __hash_node_base_aa4e, __hash_node_e68e, __hash_node_f514,
    __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_0548, allocator_15ed, allocator_1706, allocator_18a9, allocator_1bf4, allocator_3020, allocator_31fa,
    allocator_3778, allocator_38e0, allocator_44cb, allocator_4a62, allocator_5986, allocator_6839, allocator_688b,
    allocator_6ad8, allocator_7451, allocator_80aa, allocator_8adb, allocator_985a, allocator_AsyncContext,
    allocator_AsyncContext_ptr, allocator_AsyncHooksWrap, allocator_BundlePart, allocator_DelayedTaskRunner,
    allocator_ExecutionItem, allocator_Global_SharedArrayBuffer, allocator_Global_WasmModuleObject,
    allocator_ModuleEmbedderData, allocator_PAInSandboxAllocator, allocator_Realm, allocator_Worker, allocator_ba54,
    allocator_bd96, allocator_c19e, allocator_c3ac, allocator_c5a5, allocator_d320, allocator_dcd4, allocator_dd20,
    allocator_ebb0, allocator_f918, allocator_pair_string_Counter_ptr, allocator_shared_ptr_AsyncHooksWrap,
    allocator_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_0ff1, __construct_at_1ace, __construct_at_1d70, __construct_at_20ad, __construct_at_242a,
    __construct_at_24b7, __construct_at_258b, __construct_at_2d7b, __construct_at_3177, __construct_at_4bbd,
    __construct_at_4de1, __construct_at_4e99, __construct_at_50c9, __construct_at_7112, __construct_at_7aa8,
    __construct_at_7b8e, __construct_at_8df5, __construct_at_9ae0, __construct_at_9c87,
    __construct_at_AsyncContext_fbef, __construct_at_AsyncContext_ptr_34f7, __construct_at_AsyncContext_ptr_ff67,
    __construct_at_AsyncHooksWrap_6f62, __construct_at_BundlePart_4792, __construct_at_ExecutionItem_b022,
    __construct_at_Realm_590a, __construct_at_Realm_5d19, __construct_at_Realm_Realm_Realm_ptr,
    __construct_at_Worker_770c, __construct_at_a142, __construct_at_a23e, __construct_at_a89c, __construct_at_ab16,
    __construct_at_c7fd, __construct_at_cd1e, __construct_at_dd5f, __construct_at_de96, __construct_at_f496,
    __construct_at_f698, __construct_at_f879, __construct_at_fd4d, __destroy_at_08e6, __destroy_at_1985,
    __destroy_at_225a, __destroy_at_3252, __destroy_at_3ad6, __destroy_at_9a88, __destroy_at_AsyncHooksWrap,
    __destroy_at_BundlePart, __destroy_at_DelayedTaskRunner, __destroy_at_ExecutionItem,
    __destroy_at_Global_SharedArrayBuffer, __destroy_at_Global_WasmModuleObject, __destroy_at_ModuleEmbedderData,
    __destroy_at_PAInSandboxAllocator, __destroy_at_Realm, __destroy_at_Worker, __destroy_at_d2d6, __destroy_at_e770,
    __destroy_at_pair_const_Global_Module_string, __destroy_at_pair_const_string_Counter_ptr,
    __destroy_at_pair_const_string_TimeTicks, __destroy_at_pair_const_string_f64, __destroy_at_pair_string_Counter_ptr,
    __destroy_at_shared_ptr_AsyncHooksWrap, __destroy_at_shared_ptr_Worker, __destroy_at_unique_ptr_SerializationData,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_1142, __shared_ptr_emplace_53f5, __shared_ptr_emplace_9352,
    __shared_ptr_emplace_AsyncHooksWrap_2d72, __shared_ptr_emplace_Worker_allocator_Worker, shared_ptr_AsyncHooksWrap,
    shared_ptr_Worker,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__tree::{
    __tree_node_60e9, __tree_node_6a53, __tree_node_87d6, __tree_node_be16, __tree_node_c5ae, __tree_node_d746,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__utility::pair::{
    pair_4c43, pair_54d3, pair_9589, pair_Global_Context_Global_Function, pair_Global_Module_string,
    pair_Global_String__Global_Module, pair_b085, pair_b632, pair_cfc1, pair_const_Global_Module_string,
    pair_const_string_Counter_ptr, pair_const_string_TimeTicks, pair_const_string_f64, pair_const_void_ptr_void_ptr,
    pair_ef31, pair_f574, pair_string_Counter_ptr,
};
use crate::src::d8::copies::lib::map::__map_iterator_fbf0;
use crate::src::d8::copies::lib::tuple::{
    tuple_Global_Promise_67ea, tuple_TaskRunner_ptr_ref, tuple_TimeTicks_ref, tuple_pair_string_ScriptType_ref,
};
use crate::src::d8::d8::{
    BundlePart, DynamicImportData, ModuleEmbedderData, PAInSandboxAllocator, Realm, TryExecuteBundle_ExecutionItem,
    Worker,
};
use crate::src::d8::d8_platforms::{DelayedTasksPlatform, DelayedTasksPlatform_DelayedTaskRunner};
use crate::src::sandbox::sandbox::Sandbox;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ExecutionItem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8b00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d6c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ed38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0eec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_66d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2b32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4199 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_17b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8f1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0c2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_65e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6f63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3494 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a626 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1eb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_937a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_514f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f876 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cfd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_21f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b3f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_60ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8f86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9e19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_50ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8a0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c483 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f8da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9496 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7474 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_706b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_81c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ModuleEmbedderData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AsyncContext_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AsyncContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AsyncHooksWrap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BundlePart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DelayedTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5125 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_be4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PAInSandboxAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Realm {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Worker {
    pub _empty: u8,
}

impl allocator_traits_8b00 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_dcd4, __n: usize) -> *mut __hash_node_590e {
        allocator_dcd4::allocate(__a, __n)
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_0e5e_ref_usize_9a4c5(
        __a: *mut allocator_0e5e,
        __n: usize,
    ) -> *mut __hash_node_459f {
        allocator_0e5e::__Cr_allocate_usize_ff700(__a, __n)
    }
}

impl allocator_traits_d6c7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8adb, __n: usize) -> *mut __hash_node_53bb {
        allocator_8adb::allocate(__a, __n)
    }
}

impl allocator_traits_ed38 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c5a5, __n: usize) -> *mut __hash_node_b4a9 {
        allocator_c5a5::allocate(__a, __n)
    }
}

impl allocator_traits_0eec {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_dd20, __n: usize) -> *mut __hash_node_e68e {
        allocator_dd20::allocate(__a, __n)
    }
}

impl allocator_traits_66d2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1bf4, __n: usize) -> *mut __hash_node_f514 {
        allocator_1bf4::allocate(__a, __n)
    }
}

impl allocator_traits_2b32 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3020, __n: usize) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
        allocator_3020::allocate(__a, __n)
    }
}

impl allocator_traits_4199 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3778, __n: usize) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
        allocator_3778::allocate(__a, __n)
    }
}

impl allocator_traits_17b9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6839, __n: usize) -> *mut *mut __hash_node_base_779f {
        allocator_6839::allocate(__a, __n)
    }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_2c4f_ref_usize_bf284(
        __a: *mut allocator_2c4f,
        __n: usize,
    ) -> *mut *mut __hash_node_base_db03 {
        allocator_2c4f::__Cr_allocate_usize_9200d(__a, __n)
    }
}

impl allocator_traits_8f1a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4a62, __n: usize) -> *mut *mut __hash_node_base_aa4e {
        allocator_4a62::allocate(__a, __n)
    }
}

impl allocator_traits_0c2f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_38e0, __n: usize) -> *mut *mut __hash_node_base_327d {
        allocator_38e0::allocate(__a, __n)
    }
}

impl allocator_traits_65e7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7451, __n: usize) -> *mut *mut __hash_node_base_683f {
        allocator_7451::allocate(__a, __n)
    }
}

impl allocator_traits_6f63 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5986, __n: usize) -> *mut *mut __hash_node_base_0b61 {
        allocator_5986::allocate(__a, __n)
    }
}

impl allocator_traits_3494 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_688b, __n: usize) -> *mut *mut __hash_node_base_5a7b {
        allocator_688b::allocate(__a, __n)
    }
}

impl allocator_traits_a626 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f918, __n: usize) -> *mut *mut __hash_node_base_256c {
        allocator_f918::allocate(__a, __n)
    }
}

impl allocator_traits_937a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_44cb, __n: usize) -> *mut __shared_ptr_emplace_53f5 {
        allocator_44cb::allocate(__a, __n)
    }
}

impl allocator_traits_514f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c19e, __n: usize) -> *mut __shared_ptr_emplace_AsyncHooksWrap_2d72 {
        allocator_c19e::allocate(__a, __n)
    }
}

impl allocator_traits_f876 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_15ed, __n: usize) -> *mut __shared_ptr_emplace_9352 {
        allocator_15ed::allocate(__a, __n)
    }
}

impl allocator_traits_cfd5 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_18a9, __n: usize) -> *mut __shared_ptr_emplace_1142 {
        allocator_18a9::allocate(__a, __n)
    }
}

impl allocator_traits_21f0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_985a, __n: usize) -> *mut __shared_ptr_emplace_Worker_allocator_Worker {
        allocator_985a::allocate(__a, __n)
    }
}

impl allocator_traits_b3f0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ebb0, __n: usize) -> *mut __tree_node_be16 {
        allocator_ebb0::allocate(__a, __n)
    }
}

impl allocator_traits_60ff {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_d320, __n: usize) -> *mut __tree_node_87d6 {
        allocator_d320::allocate(__a, __n)
    }
}

impl allocator_traits_8f86 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6ad8, __n: usize) -> *mut __tree_node_6a53 {
        allocator_6ad8::allocate(__a, __n)
    }
}

impl allocator_traits_9e19 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1706, __n: usize) -> *mut __tree_node_d746 {
        allocator_1706::allocate(__a, __n)
    }
}

impl allocator_traits_50ee {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0548, __n: usize) -> *mut __tree_node_60e9 {
        allocator_0548::allocate(__a, __n)
    }
}

impl allocator_traits_8a0a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ba54, __n: usize) -> *mut __tree_node_c5ae {
        allocator_ba54::allocate(__a, __n)
    }
}

impl allocator_traits_c483 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c3ac, __n: usize) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        allocator_c3ac::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_AsyncContext {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_AsyncContext, __n: usize) -> *mut AsyncContext {
        allocator_AsyncContext::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_ExecutionItem {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ExecutionItem, __p: *mut TryExecuteBundle_ExecutionItem, __n: usize) {
        allocator_ExecutionItem::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8b00 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_dcd4, __p: *mut __hash_node_590e, __n: usize) {
        allocator_dcd4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_0e5e_ref___hash_node_459f_ptr_usize_11959(
        __a: *mut allocator_0e5e,
        __p: *mut __hash_node_459f,
        __n: usize,
    ) {
        allocator_0e5e::__Cr_deallocate___hash_node_459f_ptr_usize_24cca(__a, __p, __n);
    }
}

impl allocator_traits_d6c7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8adb, __p: *mut __hash_node_53bb, __n: usize) {
        allocator_8adb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ed38 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c5a5, __p: *mut __hash_node_b4a9, __n: usize) {
        allocator_c5a5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0eec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_dd20, __p: *mut __hash_node_e68e, __n: usize) {
        allocator_dd20::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_66d2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1bf4, __p: *mut __hash_node_f514, __n: usize) {
        allocator_1bf4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2b32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3020, __p: *mut __hash_node_shared_ptr_Worker_void_ptr, __n: usize) {
        allocator_3020::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4199 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_3778,
        __p: *mut __hash_node_DynamicImportData_ptr_void_ptr,
        __n: usize,
    ) {
        allocator_3778::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_17b9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6839, __p: *mut *mut __hash_node_base_779f, __n: usize) {
        allocator_6839::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_2c4f_ref___hash_node_base_db03_ptr_pt_600ea(
        __a: *mut allocator_2c4f,
        __p: *mut *mut __hash_node_base_db03,
        __n: usize,
    ) {
        allocator_2c4f::__Cr_deallocate___hash_node_base_db03_ptr_ptr_usize_d8730(__a, __p, __n);
    }
}

impl allocator_traits_8f1a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4a62, __p: *mut *mut __hash_node_base_aa4e, __n: usize) {
        allocator_4a62::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0c2f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_38e0, __p: *mut *mut __hash_node_base_327d, __n: usize) {
        allocator_38e0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_65e7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7451, __p: *mut *mut __hash_node_base_683f, __n: usize) {
        allocator_7451::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6f63 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5986, __p: *mut *mut __hash_node_base_0b61, __n: usize) {
        allocator_5986::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3494 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_688b, __p: *mut *mut __hash_node_base_5a7b, __n: usize) {
        allocator_688b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a626 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f918, __p: *mut *mut __hash_node_base_256c, __n: usize) {
        allocator_f918::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1eb9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_31fa, __p: *mut __map_iterator_fbf0, __n: usize) {
        allocator_31fa::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_937a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_44cb, __p: *mut __shared_ptr_emplace_53f5, __n: usize) {
        allocator_44cb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_514f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c19e, __p: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72, __n: usize) {
        allocator_c19e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f876 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_15ed, __p: *mut __shared_ptr_emplace_9352, __n: usize) {
        allocator_15ed::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cfd5 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_18a9, __p: *mut __shared_ptr_emplace_1142, __n: usize) {
        allocator_18a9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_21f0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_985a,
        __p: *mut __shared_ptr_emplace_Worker_allocator_Worker,
        __n: usize,
    ) {
        allocator_985a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b3f0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ebb0, __p: *mut __tree_node_be16, __n: usize) {
        allocator_ebb0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_60ff {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d320, __p: *mut __tree_node_87d6, __n: usize) {
        allocator_d320::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8f86 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6ad8, __p: *mut __tree_node_6a53, __n: usize) {
        allocator_6ad8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9e19 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1706, __p: *mut __tree_node_d746, __n: usize) {
        allocator_1706::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_50ee {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0548, __p: *mut __tree_node_60e9, __n: usize) {
        allocator_0548::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8a0a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ba54, __p: *mut __tree_node_c5ae, __n: usize) {
        allocator_ba54::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c483 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c3ac, __p: *mut __tree_node_shared_ptr_Worker_void_ptr, __n: usize) {
        allocator_c3ac::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f8da {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_string_Counter_ptr,
        __p: *mut pair_string_Counter_ptr,
        __n: usize,
    ) {
        allocator_pair_string_Counter_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9496 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_bd96, __p: *mut pair_Global_String__Global_Module, __n: usize) {
        allocator_bd96::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7474 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_shared_ptr_AsyncHooksWrap,
        __p: *mut shared_ptr_AsyncHooksWrap,
        __n: usize,
    ) {
        allocator_shared_ptr_AsyncHooksWrap::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_706b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_80aa, __p: *mut tuple_Global_Promise_67ea, __n: usize) {
        allocator_80aa::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_81c8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_SerializationData,
        __p: *mut unique_ptr_SerializationData,
        __n: usize,
    ) {
        allocator_unique_ptr_SerializationData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AsyncContext_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AsyncContext_ptr, __p: *mut *mut AsyncContext, __n: usize) {
        allocator_AsyncContext_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AsyncContext {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AsyncContext, __p: *mut AsyncContext, __n: usize) {
        allocator_AsyncContext::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BundlePart {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BundlePart, __p: *mut BundlePart, __n: usize) {
        allocator_BundlePart::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5125 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Global_SharedArrayBuffer,
        __p: *mut Global_SharedArrayBuffer,
        __n: usize,
    ) {
        allocator_Global_SharedArrayBuffer::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_be4d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Global_WasmModuleObject,
        __p: *mut Global_WasmModuleObject,
        __n: usize,
    ) {
        allocator_Global_WasmModuleObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Realm {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Realm, __p: *mut Realm, __n: usize) {
        allocator_Realm::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ExecutionItem {
    #[inline]
    pub unsafe fn construct_ExecutionItem_ExecutionItem_0(
        p1: allocator_ExecutionItem,
        __p: *mut TryExecuteBundle_ExecutionItem,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) {
        __construct_at_ExecutionItem_b022(__p, __args);
    }
}

impl allocator_traits_8b00 {
    #[inline]
    pub unsafe fn construct_e9c0(
        p1: allocator_dcd4,
        __p: *mut pair_const_string_f64,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_1d70(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn construct_8def(
        p1: allocator_0e5e,
        __p: *mut pair_const_string_string,
        __args: *const string,
        __args_4: *const string,
    ) {
        __construct_at_90f9(__p, __args, __args_4);
    }
}

impl allocator_traits_d6c7 {
    #[inline]
    pub unsafe fn construct_579b(
        p1: allocator_8adb,
        __p: *mut pair_const_string_Counter_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_50c9(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_ed38 {
    #[inline]
    pub unsafe fn construct_d56e(
        p1: allocator_c5a5,
        __p: *mut pair_const_Global_Module_string,
        __args: *mut pair_Global_Module_string,
    ) {
        __construct_at_fd4d(__p, __args);
    }
}

impl allocator_traits_0eec {
    #[inline]
    pub unsafe fn construct_1148(
        p1: allocator_dd20,
        __p: *mut pair_b085,
        __args: piecewise_construct_t,
        __args_4: tuple_TaskRunner_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_9c87(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_66d2 {
    #[inline]
    pub unsafe fn construct_1f39(
        p1: allocator_1bf4,
        __p: *mut pair_const_void_ptr_void_ptr,
        __args: piecewise_construct_t,
        __args_4: tuple_void_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_2d7b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_2b32 {
    #[inline]
    pub unsafe fn construct_8dfe(p1: allocator_3020, __p: *mut shared_ptr_Worker, __args: shared_ptr_Worker) {
        __construct_at_0ff1(__p, __args);
    }
}

impl allocator_traits_4199 {
    #[inline]
    pub unsafe fn construct_c802(p1: allocator_3778, __p: *mut *mut DynamicImportData, __args: *mut DynamicImportData) {
        __construct_at_4de1(__p, __args);
    }
}

impl allocator_traits_1eb9 {
    #[inline]
    pub unsafe fn construct_5b3f(p1: allocator_31fa, __p: *mut __map_iterator_fbf0, __args: __map_iterator_fbf0) {
        __construct_at_1ace(__p, __args);
    }
}

impl allocator_traits_b3f0 {
    #[inline]
    pub unsafe fn construct_e395(p1: allocator_ebb0, __p: *mut pair_9589, __args: *mut pair_cfc1) {
        __construct_at_7b8e(__p, __args);
    }
}

impl allocator_traits_60ff {
    #[inline]
    pub unsafe fn construct_cf77(p1: allocator_d320, __p: *mut pair_4c43, __args: *mut pair_b632) {
        __construct_at_24b7(__p, __args);
    }
}

impl allocator_traits_8f86 {
    #[inline]
    pub unsafe fn construct_27e4(
        p1: allocator_6ad8,
        __p: *mut pair_f574,
        __args: piecewise_construct_t,
        __args_4: tuple_pair_string_ScriptType_ref,
        __args_5: tuple,
    ) {
        __construct_at_a23e(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_9e19 {
    #[inline]
    pub unsafe fn construct_2303(
        p1: allocator_1706,
        __p: *mut pair_ef31,
        __args: shared_ptr_Worker,
        __args_4: *mut pair_Global_Context_Global_Function,
    ) {
        __construct_at_242a(__p, __args, __args_4);
    }
}

impl allocator_traits_50ee {
    #[inline]
    pub unsafe fn construct_52ee(
        p1: allocator_0548,
        __p: *mut pair_const_string_TimeTicks,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple_TimeTicks_ref,
    ) {
        __construct_at_4bbd(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_6868 {
    #[inline]
    pub unsafe fn construct_e73c(
        p1: allocator_cae8,
        __p: *mut pair_const_u32_u32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_e6c8d,
        __args_5: tuple,
    ) {
        __construct_at_edc5(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_8a0a {
    #[inline]
    pub unsafe fn construct_fc7d(
        p1: allocator_ba54,
        __p: *mut pair_54d3,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_Isolate_ptr_ref_5cd55,
        __args_5: tuple,
    ) {
        __construct_at_258b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_c483 {
    #[inline]
    pub unsafe fn construct_3df4(p1: allocator_c3ac, __p: *mut shared_ptr_Worker, __args: *mut shared_ptr_Worker) {
        __construct_at_3177(__p, __args);
    }
}

impl allocator_traits_f8da {
    #[inline]
    pub unsafe fn construct_1b25(
        p1: allocator_pair_string_Counter_ptr,
        __p: *mut pair_string_Counter_ptr,
        __args: *mut pair_const_string_Counter_ptr,
    ) {
        __construct_at_8df5(__p, __args);
    }
}

impl allocator_traits_9496 {
    #[inline]
    pub unsafe fn construct_104f(
        p1: allocator_bd96,
        __p: *mut pair_Global_String__Global_Module,
        __args: *mut pair_Global_String__Global_Module,
    ) {
        __construct_at_9ae0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fde1(
        p1: allocator_bd96,
        __p: *mut pair_Global_String__Global_Module,
        __args: *mut Global_String_,
        __args_4: *mut Global_Module,
    ) {
        __construct_at_a142(__p, __args, __args_4);
    }
}

impl allocator_traits_7474 {
    #[inline]
    pub unsafe fn construct_d72f(
        p1: allocator_shared_ptr_AsyncHooksWrap,
        __p: *mut shared_ptr_AsyncHooksWrap,
        __args: *mut shared_ptr_AsyncHooksWrap,
    ) {
        __construct_at_cd1e(__p, __args);
    }
}

impl allocator_traits_3ff8 {
    #[inline]
    pub unsafe fn construct_b5c2(
        p1: __Cr_allocator_shared_ptr_BackingStore_65a1d,
        __p: *mut __Cr_shared_ptr_BackingStore_e6e27,
        __args: __Cr_shared_ptr_BackingStore_e6e27,
    ) {
        __construct_at_ab16(__p, __args);
    }
}

impl allocator_traits_706b {
    #[inline]
    pub unsafe fn construct_3221(
        p1: allocator_80aa,
        __p: *mut tuple_Global_Promise_67ea,
        __args: *mut tuple_Global_Promise_67ea,
    ) {
        __construct_at_7112(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4045(
        p1: allocator_80aa,
        __p: *mut tuple_Global_Promise_67ea,
        __args: *mut Global_Promise,
        __args_4: *mut Global_Message,
        __args_5: *mut Global_Value,
    ) {
        __construct_at_20ad(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_81c8 {
    #[inline]
    pub unsafe fn construct_83a0(
        p1: allocator_unique_ptr_SerializationData,
        __p: *mut unique_ptr_SerializationData,
        __args: *mut unique_ptr_SerializationData,
    ) {
        __construct_at_4e99(__p, __args);
    }
}

impl allocator_traits_allocator_ModuleEmbedderData {
    #[inline]
    pub unsafe fn construct_ModuleEmbedderData_Isolate_ptr_0(
        p1: allocator_ModuleEmbedderData,
        __p: *mut ModuleEmbedderData,
        __args: *mut Isolate,
    ) {
        __construct_at_de96(__p, __args);
    }
}

impl allocator_traits_allocator_AsyncContext_ptr {
    #[inline]
    pub unsafe fn construct_AsyncContext_ptr_c2c7(
        p1: allocator_AsyncContext_ptr,
        __p: *mut *mut AsyncContext,
        __args: *mut AsyncContext,
    ) {
        __construct_at_AsyncContext_ptr_34f7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_AsyncContext_ptr_db0c(
        p1: allocator_AsyncContext_ptr,
        __p: *mut *mut AsyncContext,
        __args: *mut AsyncContext,
    ) {
        __construct_at_AsyncContext_ptr_ff67(__p, __args);
    }
}

impl allocator_traits_allocator_AsyncContext {
    #[inline]
    pub unsafe fn construct_AsyncContext_AsyncContext_ref_0(
        p1: allocator_AsyncContext,
        __p: *mut AsyncContext,
        __args: AsyncContext,
    ) {
        __construct_at_AsyncContext_fbef(__p, __args);
    }
}

impl allocator_traits_allocator_AsyncHooksWrap {
    #[inline]
    pub unsafe fn construct_AsyncHooksWrap_Isolate_ptr_ref_0(
        p1: allocator_AsyncHooksWrap,
        __p: *mut AsyncHooksWrap,
        __args: *mut Isolate,
    ) {
        __construct_at_AsyncHooksWrap_6f62(__p, __args);
    }
}

impl allocator_traits_allocator_BundlePart {
    #[inline]
    pub unsafe fn construct_BundlePart_BundlePart_0(
        p1: allocator_BundlePart,
        __p: *mut BundlePart,
        __args: *mut BundlePart,
    ) {
        __construct_at_BundlePart_4792(__p, __args);
    }
}

impl allocator_traits_allocator_DelayedTaskRunner {
    #[inline]
    pub unsafe fn construct_424a(
        p1: allocator_DelayedTaskRunner,
        __p: *mut DelayedTasksPlatform_DelayedTaskRunner,
        __args: shared_ptr_TaskRunner,
        __args_4: *mut *mut DelayedTasksPlatform,
    ) {
        __construct_at_c7fd(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn construct_97ff(
        p1: allocator_Global_ArrayBuffer,
        __p: *mut Global_ArrayBuffer,
        __args: *mut Isolate,
        __args_4: Local_ArrayBuffer,
    ) {
        __construct_at_f879(__p, __args, __args_4);
    }
}

impl allocator_traits_5125 {
    #[inline]
    pub unsafe fn construct_a8d8(
        p1: allocator_Global_SharedArrayBuffer,
        __p: *mut Global_SharedArrayBuffer,
        __args: *mut Global_SharedArrayBuffer,
    ) {
        __construct_at_7aa8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b692(
        p1: allocator_Global_SharedArrayBuffer,
        __p: *mut Global_SharedArrayBuffer,
        __args: *mut Isolate,
        __args_4: Local_SharedArrayBuffer,
    ) {
        __construct_at_f698(__p, __args, __args_4);
    }
}

impl allocator_traits_be4d {
    #[inline]
    pub unsafe fn construct_5faa(
        p1: allocator_Global_WasmModuleObject,
        __p: *mut Global_WasmModuleObject,
        __args: *mut Global_WasmModuleObject,
    ) {
        __construct_at_a89c(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_26af(
        p1: allocator_Global_WasmModuleObject,
        __p: *mut Global_WasmModuleObject,
        __args: *mut Isolate,
        __args_4: Local_WasmModuleObject,
    ) {
        __construct_at_dd5f(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_PAInSandboxAllocator {
    #[inline]
    pub unsafe fn construct_aca4(
        p1: allocator_PAInSandboxAllocator,
        __p: *mut PAInSandboxAllocator,
        __args: *mut Sandbox,
    ) {
        __construct_at_f496(__p, __args);
    }
}

impl allocator_traits_allocator_Realm {
    #[inline]
    pub unsafe fn construct_Realm_bc8c(
        p1: allocator_Realm,
        __p: *mut Realm,
        __args: *mut Isolate,
        __args_4: *const Global_Context,
    ) {
        __construct_at_Realm_590a(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_Realm_7a42(
        p1: allocator_Realm,
        __p: *mut Realm,
        __args: *mut Isolate,
        __args_4: Local_Context,
    ) {
        __construct_at_Realm_5d19(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_Realm_Realm_0(p1: allocator_Realm, __p: *mut Realm, __args: *mut Realm) {
        __construct_at_Realm_Realm_Realm_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Worker {
    #[inline]
    pub unsafe fn construct_Worker_Isolate_ptr_ref_i8_ptr_0(
        p1: allocator_Worker,
        __p: *mut Worker,
        __args: *mut Isolate,
        __args_4: *mut i8,
    ) {
        __construct_at_Worker_770c(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_ExecutionItem {
    #[inline]
    pub unsafe fn destroy_ExecutionItem_0(p1: allocator_ExecutionItem, __p: *mut TryExecuteBundle_ExecutionItem) {
        __destroy_at_ExecutionItem(__p);
    }
}

impl allocator_traits_8b00 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_f64_0(p1: allocator_dcd4, __p: *mut pair_const_string_f64) {
        __destroy_at_pair_const_string_f64(__p);
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_string_0_allocator_0e5e_ref_pair_const_string_string_ptr_9597a(
        p1: allocator_0e5e,
        __p: *mut pair_const_string_string,
    ) {
        __destroy_at_pair_const_string_string(__p);
    }
}

impl allocator_traits_d6c7 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Counter_ptr_0(p1: allocator_8adb, __p: *mut pair_const_string_Counter_ptr) {
        __destroy_at_pair_const_string_Counter_ptr(__p);
    }
}

impl allocator_traits_ed38 {
    #[inline]
    pub unsafe fn destroy_4047(p1: allocator_c5a5, __p: *mut pair_const_Global_Module_string) {
        __destroy_at_pair_const_Global_Module_string(__p);
    }
}

impl allocator_traits_0eec {
    #[inline]
    pub unsafe fn destroy_fa99(p1: allocator_dd20, __p: *mut pair_b085) { __destroy_at_3252(__p); }
}

impl allocator_traits_2b32 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_Worker_0(p1: allocator_3020, __p: *mut shared_ptr_Worker) {
        __destroy_at_shared_ptr_Worker(__p);
    }
}

impl allocator_traits_b3f0 {
    #[inline]
    pub unsafe fn destroy_3dc6(p1: allocator_ebb0, __p: *mut pair_9589) { __destroy_at_e770(__p); }
}

impl allocator_traits_60ff {
    #[inline]
    pub unsafe fn destroy_f2ce(p1: allocator_d320, __p: *mut pair_4c43) { __destroy_at_08e6(__p); }
}

impl allocator_traits_8f86 {
    #[inline]
    pub unsafe fn destroy_7b94(p1: allocator_6ad8, __p: *mut pair_f574) { __destroy_at_1985(__p); }
}

impl allocator_traits_9e19 {
    #[inline]
    pub unsafe fn destroy_11eb(p1: allocator_1706, __p: *mut pair_ef31) { __destroy_at_3ad6(__p); }
}

impl allocator_traits_50ee {
    #[inline]
    pub unsafe fn destroy_pair_const_string_TimeTicks_0(p1: allocator_0548, __p: *mut pair_const_string_TimeTicks) {
        __destroy_at_pair_const_string_TimeTicks(__p);
    }
}

impl allocator_traits_8a0a {
    #[inline]
    pub unsafe fn destroy_0883(p1: allocator_ba54, __p: *mut pair_54d3) { __destroy_at_9a88(__p); }
}

impl allocator_traits_c483 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_Worker_0(p1: allocator_c3ac, __p: *mut shared_ptr_Worker) {
        __destroy_at_shared_ptr_Worker(__p);
    }
}

impl allocator_traits_f8da {
    #[inline]
    pub unsafe fn destroy_pair_string_Counter_ptr_0(
        p1: allocator_pair_string_Counter_ptr,
        __p: *mut pair_string_Counter_ptr,
    ) {
        __destroy_at_pair_string_Counter_ptr(__p);
    }
}

impl allocator_traits_9496 {
    #[inline]
    pub unsafe fn destroy_f15a(p1: allocator_bd96, __p: *mut pair_Global_String__Global_Module) {
        __destroy_at_d2d6(__p);
    }
}

impl allocator_traits_7474 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_AsyncHooksWrap_0(
        p1: allocator_shared_ptr_AsyncHooksWrap,
        __p: *mut shared_ptr_AsyncHooksWrap,
    ) {
        __destroy_at_shared_ptr_AsyncHooksWrap(__p);
    }
}

impl allocator_traits_706b {
    #[inline]
    pub unsafe fn destroy_02e5(p1: allocator_80aa, __p: *mut tuple_Global_Promise_67ea) { __destroy_at_225a(__p); }
}

impl allocator_traits_81c8 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_SerializationData_0(
        p1: allocator_unique_ptr_SerializationData,
        __p: *mut unique_ptr_SerializationData,
    ) {
        __destroy_at_unique_ptr_SerializationData(__p);
    }
}

impl allocator_traits_allocator_ModuleEmbedderData {
    #[inline]
    pub unsafe fn destroy_ModuleEmbedderData_0(p1: allocator_ModuleEmbedderData, __p: *mut ModuleEmbedderData) {
        __destroy_at_ModuleEmbedderData(__p);
    }
}

impl allocator_traits_allocator_AsyncHooksWrap {
    #[inline]
    pub unsafe fn destroy_AsyncHooksWrap_0(p1: allocator_AsyncHooksWrap, __p: *mut AsyncHooksWrap) {
        __destroy_at_AsyncHooksWrap(__p);
    }
}

impl allocator_traits_allocator_BundlePart {
    #[inline]
    pub unsafe fn destroy_BundlePart_0(p1: allocator_BundlePart, __p: *mut BundlePart) { __destroy_at_BundlePart(__p); }
}

impl allocator_traits_allocator_DelayedTaskRunner {
    #[inline]
    pub unsafe fn destroy_DelayedTaskRunner_0(
        p1: allocator_DelayedTaskRunner,
        __p: *mut DelayedTasksPlatform_DelayedTaskRunner,
    ) {
        __destroy_at_DelayedTaskRunner(__p);
    }
}

impl allocator_traits_5125 {
    #[inline]
    pub unsafe fn destroy_Global_SharedArrayBuffer_0(
        p1: allocator_Global_SharedArrayBuffer,
        __p: *mut Global_SharedArrayBuffer,
    ) {
        __destroy_at_Global_SharedArrayBuffer(__p);
    }
}

impl allocator_traits_be4d {
    #[inline]
    pub unsafe fn destroy_Global_WasmModuleObject_0(
        p1: allocator_Global_WasmModuleObject,
        __p: *mut Global_WasmModuleObject,
    ) {
        __destroy_at_Global_WasmModuleObject(__p);
    }
}

impl allocator_traits_allocator_PAInSandboxAllocator {
    #[inline]
    pub unsafe fn destroy_PAInSandboxAllocator_0(p1: allocator_PAInSandboxAllocator, __p: *mut PAInSandboxAllocator) {
        __destroy_at_PAInSandboxAllocator(__p);
    }
}

impl allocator_traits_allocator_Realm {
    #[inline]
    pub unsafe fn destroy_Realm_0(p1: allocator_Realm, __p: *mut Realm) { __destroy_at_Realm(__p); }
}

impl allocator_traits_allocator_Worker {
    #[inline]
    pub unsafe fn destroy_Worker_0(p1: allocator_Worker, __p: *mut Worker) { __destroy_at_Worker(__p); }
}

impl allocator_traits_allocator_ExecutionItem {
    #[inline]
    pub unsafe fn max_size_allocator_ExecutionItem_0(p1: allocator_ExecutionItem) -> usize {
        usize::MAX / size_of::<TryExecuteBundle_ExecutionItem>()
    }
}

impl allocator_traits_8b00 {
    #[inline]
    pub unsafe fn max_size_7979(p1: allocator_dcd4) -> usize { usize::MAX / size_of::<__hash_node_590e>() }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn max_size_1627(p1: allocator_0e5e) -> usize { usize::MAX / size_of::<__hash_node_459f>() }
}

impl allocator_traits_d6c7 {
    #[inline]
    pub unsafe fn max_size_6324(p1: allocator_8adb) -> usize { usize::MAX / size_of::<__hash_node_53bb>() }
}

impl allocator_traits_ed38 {
    #[inline]
    pub unsafe fn max_size_5a81(p1: allocator_c5a5) -> usize { usize::MAX / size_of::<__hash_node_b4a9>() }
}

impl allocator_traits_0eec {
    #[inline]
    pub unsafe fn max_size_8af3(p1: allocator_dd20) -> usize { usize::MAX / size_of::<__hash_node_e68e>() }
}

impl allocator_traits_66d2 {
    #[inline]
    pub unsafe fn max_size_a858(p1: allocator_1bf4) -> usize { usize::MAX / size_of::<__hash_node_f514>() }
}

impl allocator_traits_2b32 {
    #[inline]
    pub unsafe fn max_size_81a8(p1: allocator_3020) -> usize {
        usize::MAX / size_of::<__hash_node_shared_ptr_Worker_void_ptr>()
    }
}

impl allocator_traits_4199 {
    #[inline]
    pub unsafe fn max_size_32d6(p1: allocator_3778) -> usize {
        usize::MAX / size_of::<__hash_node_DynamicImportData_ptr_void_ptr>()
    }
}

impl allocator_traits_17b9 {
    #[inline]
    pub unsafe fn max_size_b301(p1: allocator_6839) -> usize { usize::MAX / size_of::<*mut __hash_node_base_779f>() }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn max_size_17f0(p1: allocator_2c4f) -> usize { usize::MAX / size_of::<*mut __hash_node_base_db03>() }
}

impl allocator_traits_8f1a {
    #[inline]
    pub unsafe fn max_size_73da(p1: allocator_4a62) -> usize { usize::MAX / size_of::<*mut __hash_node_base_aa4e>() }
}

impl allocator_traits_0c2f {
    #[inline]
    pub unsafe fn max_size_5689(p1: allocator_38e0) -> usize { usize::MAX / size_of::<*mut __hash_node_base_327d>() }
}

impl allocator_traits_65e7 {
    #[inline]
    pub unsafe fn max_size_4e7c(p1: allocator_7451) -> usize { usize::MAX / size_of::<*mut __hash_node_base_683f>() }
}

impl allocator_traits_6f63 {
    #[inline]
    pub unsafe fn max_size_1d9e(p1: allocator_5986) -> usize { usize::MAX / size_of::<*mut __hash_node_base_0b61>() }
}

impl allocator_traits_3494 {
    #[inline]
    pub unsafe fn max_size_51ec(p1: allocator_688b) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5a7b>() }
}

impl allocator_traits_a626 {
    #[inline]
    pub unsafe fn max_size_4d62(p1: allocator_f918) -> usize { usize::MAX / size_of::<*mut __hash_node_base_256c>() }
}

impl allocator_traits_1eb9 {
    #[inline]
    pub unsafe fn max_size_369f(p1: allocator_31fa) -> usize { usize::MAX / size_of::<__map_iterator_fbf0>() }
}

impl allocator_traits_937a {
    #[inline]
    pub unsafe fn max_size_864d(p1: allocator_44cb) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_53f5>() }
}

impl allocator_traits_514f {
    #[inline]
    pub unsafe fn max_size_4079(p1: allocator_c19e) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_AsyncHooksWrap_2d72>()
    }
}

impl allocator_traits_f876 {
    #[inline]
    pub unsafe fn max_size_388d(p1: allocator_15ed) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_9352>() }
}

impl allocator_traits_cfd5 {
    #[inline]
    pub unsafe fn max_size_6d3a(p1: allocator_18a9) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_1142>() }
}

impl allocator_traits_21f0 {
    #[inline]
    pub unsafe fn max_size_6c2f(p1: allocator_985a) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_Worker_allocator_Worker>()
    }
}

impl allocator_traits_b3f0 {
    #[inline]
    pub unsafe fn max_size_10a7(p1: allocator_ebb0) -> usize { usize::MAX / size_of::<__tree_node_be16>() }
}

impl allocator_traits_60ff {
    #[inline]
    pub unsafe fn max_size_7676(p1: allocator_d320) -> usize { usize::MAX / size_of::<__tree_node_87d6>() }
}

impl allocator_traits_8f86 {
    #[inline]
    pub unsafe fn max_size_dbcb(p1: allocator_6ad8) -> usize { usize::MAX / size_of::<__tree_node_6a53>() }
}

impl allocator_traits_9e19 {
    #[inline]
    pub unsafe fn max_size_facc(p1: allocator_1706) -> usize { usize::MAX / size_of::<__tree_node_d746>() }
}

impl allocator_traits_50ee {
    #[inline]
    pub unsafe fn max_size_d4d6(p1: allocator_0548) -> usize { usize::MAX / size_of::<__tree_node_60e9>() }
}

impl allocator_traits_8a0a {
    #[inline]
    pub unsafe fn max_size_e33c(p1: allocator_ba54) -> usize { usize::MAX / size_of::<__tree_node_c5ae>() }
}

impl allocator_traits_c483 {
    #[inline]
    pub unsafe fn max_size_188b(p1: allocator_c3ac) -> usize {
        usize::MAX / size_of::<__tree_node_shared_ptr_Worker_void_ptr>()
    }
}

impl allocator_traits_f8da {
    #[inline]
    pub unsafe fn max_size_d55a(p1: allocator_pair_string_Counter_ptr) -> usize {
        usize::MAX / size_of::<pair_string_Counter_ptr>()
    }
}

impl allocator_traits_9496 {
    #[inline]
    pub unsafe fn max_size_88a6(p1: allocator_bd96) -> usize {
        usize::MAX / size_of::<pair_Global_String__Global_Module>()
    }
}

impl allocator_traits_7474 {
    #[inline]
    pub unsafe fn max_size_ce00(p1: allocator_shared_ptr_AsyncHooksWrap) -> usize {
        usize::MAX / size_of::<shared_ptr_AsyncHooksWrap>()
    }
}

impl allocator_traits_706b {
    #[inline]
    pub unsafe fn max_size_6c25(p1: allocator_80aa) -> usize { usize::MAX / size_of::<tuple_Global_Promise_67ea>() }
}

impl allocator_traits_81c8 {
    #[inline]
    pub unsafe fn max_size_3492(p1: allocator_unique_ptr_SerializationData) -> usize {
        usize::MAX / size_of::<unique_ptr_SerializationData>()
    }
}

impl allocator_traits_allocator_AsyncContext_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_AsyncContext_ptr_0(p1: allocator_AsyncContext_ptr) -> usize {
        usize::MAX / size_of::<*mut AsyncContext>()
    }
}

impl allocator_traits_allocator_AsyncContext {
    #[inline]
    pub unsafe fn max_size_allocator_AsyncContext_0(p1: allocator_AsyncContext) -> usize {
        usize::MAX / size_of::<AsyncContext>()
    }
}

impl allocator_traits_allocator_BundlePart {
    #[inline]
    pub unsafe fn max_size_allocator_BundlePart_0(p1: allocator_BundlePart) -> usize {
        usize::MAX / size_of::<BundlePart>()
    }
}

impl allocator_traits_5125 {
    #[inline]
    pub unsafe fn max_size_98e5(p1: allocator_Global_SharedArrayBuffer) -> usize {
        usize::MAX / size_of::<Global_SharedArrayBuffer>()
    }
}

impl allocator_traits_be4d {
    #[inline]
    pub unsafe fn max_size_6535(p1: allocator_Global_WasmModuleObject) -> usize {
        usize::MAX / size_of::<Global_WasmModuleObject>()
    }
}

impl allocator_traits_allocator_Realm {
    #[inline]
    pub unsafe fn max_size_allocator_Realm_0(p1: allocator_Realm) -> usize { usize::MAX / size_of::<Realm>() }
}

impl allocator_traits_3ff8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_3d9c(
        __a: __Cr_allocator_shared_ptr_BackingStore_65a1d,
    ) -> __Cr_allocator_shared_ptr_BackingStore_65a1d {
        __a
    }
}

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

use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_primitive::String_;
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::{
    allocator, allocator_0548, allocator_1706, allocator_8adb, allocator_c5a5, allocator_dcd4, allocator_dd20,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_CachedData, unique_ptr_SerializationData};
use crate::lib::__tree::{__tree_node_6a53, __tree_node_c5ae};
use crate::lib::__utility::pair::{
    pair, pair_Global_Context_Global_Function, pair_Global_Function_Global_Context, pair_Global_String__Global_Module,
    pair_b085, pair_const_Global_Module_string, pair_const_string_Counter_ptr, pair_const_string_TimeTicks,
    pair_const_string_f64, pair_const_string_i32, pair_ef31,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_Global_Promise_67ea};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_1d70, __construct_at_20ad, __construct_at_242a, __construct_at_258b, __construct_at_4bbd,
    __construct_at_50c9, __construct_at_7112, __construct_at_8df5, __construct_at_9ae0, __construct_at_9c87,
    __construct_at_AsyncHooksWrap_6f62, __construct_at_BundlePart_4792, __construct_at_ExecutionItem_b022,
    __construct_at_Realm_590a, __construct_at_Realm_5d19, __construct_at_Realm_Realm_Realm_ptr,
    __construct_at_Worker_770c, __construct_at_a142, __construct_at_a23e, __construct_at_c7fd, __construct_at_de96,
    __construct_at_f496, __construct_at_fd4d, __destroy_at_1985, __destroy_at_225a, __destroy_at_3ad6,
    __destroy_at_9a88, __destroy_at_AsyncHooksWrap, __destroy_at_BundlePart, __destroy_at_DelayedTaskRunner,
    __destroy_at_ExecutionItem, __destroy_at_ModuleEmbedderData, __destroy_at_PAInSandboxAllocator, __destroy_at_Realm,
    __destroy_at_Worker, __destroy_at_d2d6, __destroy_at_pair_const_Global_Module_string,
    __destroy_at_unique_ptr_SerializationData,
};
use crate::src::d8::d8::{
    BundlePart, ModuleEmbedderData, PAInSandboxAllocator, Realm, TryExecuteBundle_ExecutionItem, Worker,
};
use crate::src::d8::d8_platforms::{DelayedTasksPlatform, DelayedTasksPlatform_DelayedTaskRunner};
use crate::src::sandbox::sandbox::Sandbox;

impl allocator_traits<allocator<TryExecuteBundle_ExecutionItem>> {
    #[inline]
    pub unsafe fn construct_ExecutionItem_ExecutionItem_0(
        p1: allocator<TryExecuteBundle_ExecutionItem>,
        __p: *mut TryExecuteBundle_ExecutionItem,
        __args: *mut TryExecuteBundle_ExecutionItem,
    ) {
        __construct_at_ExecutionItem_b022(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ExecutionItem_0(
        p1: allocator<TryExecuteBundle_ExecutionItem>,
        __p: *mut TryExecuteBundle_ExecutionItem,
    ) {
        __destroy_at_ExecutionItem(__p);
    }
}

impl allocator_traits<allocator_dcd4> {
    #[inline]
    pub unsafe fn construct_e9c0(
        p1: allocator_dcd4,
        __p: *mut pair_const_string_f64,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1d70(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_8adb> {
    #[inline]
    pub unsafe fn construct_579b(
        p1: allocator_8adb,
        __p: *mut pair_const_string_Counter_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_50c9(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_c5a5> {
    #[inline]
    pub unsafe fn construct_d56e(
        p1: allocator_c5a5,
        __p: *mut pair_const_Global_Module_string,
        __args: *mut pair_const_Global_Module_string,
    ) {
        __construct_at_fd4d(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_4047(p1: allocator_c5a5, __p: *mut pair_const_Global_Module_string) {
        __destroy_at_pair_const_Global_Module_string(__p);
    }
}

impl allocator_traits<allocator_dd20> {
    #[inline]
    pub unsafe fn construct_1148(
        p1: allocator_dd20,
        __p: *mut pair_b085,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9c87(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_6a53>> {
    #[inline]
    pub unsafe fn construct_27e4(
        p1: allocator<__tree_node_6a53>,
        __p: *mut pair<pair_const_string_i32, unique_ptr_CachedData>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const pair_const_string_i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_a23e(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_7b94(
        p1: allocator<__tree_node_6a53>,
        __p: *mut pair<pair_const_string_i32, unique_ptr_CachedData>,
    ) {
        __destroy_at_1985(__p);
    }
}

impl allocator_traits<allocator_1706> {
    #[inline]
    pub unsafe fn construct_2303(
        p1: allocator_1706,
        __p: *mut pair_ef31,
        __args: shared_ptr<Worker>,
        __args_4: *mut pair_Global_Context_Global_Function,
    ) {
        __construct_at_242a(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_11eb(p1: allocator_1706, __p: *mut pair_ef31) { __destroy_at_3ad6(__p); }
}

impl allocator_traits<allocator_0548> {
    #[inline]
    pub unsafe fn construct_52ee(
        p1: allocator_0548,
        __p: *mut pair_const_string_TimeTicks,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_39ed7<*mut TimeTicks>,
    ) {
        __construct_at_4bbd(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_c5ae>> {
    #[inline]
    pub unsafe fn construct_fc7d(
        p1: allocator<__tree_node_c5ae>,
        __p: *mut pair<*mut Isolate, pair_Global_Function_Global_Context>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *mut Isolate>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_258b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_0883(
        p1: allocator<__tree_node_c5ae>,
        __p: *mut pair<*mut Isolate, pair_Global_Function_Global_Context>,
    ) {
        __destroy_at_9a88(__p);
    }
}

impl allocator_traits<allocator<pair_const_string_Counter_ptr>> {
    #[inline]
    pub unsafe fn construct_1b25(
        p1: allocator<pair_const_string_Counter_ptr>,
        __p: *mut pair_const_string_Counter_ptr,
        __args: *mut pair_const_string_Counter_ptr,
    ) {
        __construct_at_8df5(__p, __args);
    }
}

impl allocator_traits<allocator<pair_Global_String__Global_Module>> {
    #[inline]
    pub unsafe fn construct_104f(
        p1: allocator<pair_Global_String__Global_Module>,
        __p: *mut pair_Global_String__Global_Module,
        __args: *mut pair_Global_String__Global_Module,
    ) {
        __construct_at_9ae0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fde1(
        p1: allocator<pair_Global_String__Global_Module>,
        __p: *mut pair_Global_String__Global_Module,
        __args: *mut Global<String_>,
        __args_4: *mut Global<Module>,
    ) {
        __construct_at_a142(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_f15a(
        p1: allocator<pair_Global_String__Global_Module>,
        __p: *mut pair_Global_String__Global_Module,
    ) {
        __destroy_at_d2d6(__p);
    }
}

impl allocator_traits<allocator<tuple_Global_Promise_67ea>> {
    #[inline]
    pub unsafe fn construct_3221(
        p1: allocator<tuple_Global_Promise_67ea>,
        __p: *mut tuple_Global_Promise_67ea,
        __args: *mut tuple_Global_Promise_67ea,
    ) {
        __construct_at_7112(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4045(
        p1: allocator<tuple_Global_Promise_67ea>,
        __p: *mut tuple_Global_Promise_67ea,
        __args: *mut Global<Promise>,
        __args_4: *mut Global<Message>,
        __args_5: *mut Global<Value>,
    ) {
        __construct_at_20ad(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_02e5(p1: allocator<tuple_Global_Promise_67ea>, __p: *mut tuple_Global_Promise_67ea) {
        __destroy_at_225a(__p);
    }
}

impl allocator_traits<allocator<ModuleEmbedderData>> {
    #[inline]
    pub unsafe fn construct_ModuleEmbedderData_Isolate_ptr_0(
        p1: allocator<ModuleEmbedderData>,
        __p: *mut ModuleEmbedderData,
        __args: *mut Isolate,
    ) {
        __construct_at_de96(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ModuleEmbedderData_0(p1: allocator<ModuleEmbedderData>, __p: *mut ModuleEmbedderData) {
        __destroy_at_ModuleEmbedderData(__p);
    }
}

impl allocator_traits<allocator<AsyncHooksWrap>> {
    #[inline]
    pub unsafe fn construct_AsyncHooksWrap_Isolate_ptr_ref_0(
        p1: allocator<AsyncHooksWrap>,
        __p: *mut AsyncHooksWrap,
        __args: *mut Isolate,
    ) {
        __construct_at_AsyncHooksWrap_6f62(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_AsyncHooksWrap_0(p1: allocator<AsyncHooksWrap>, __p: *mut AsyncHooksWrap) {
        __destroy_at_AsyncHooksWrap(__p);
    }
}

impl allocator_traits<allocator<BundlePart>> {
    #[inline]
    pub unsafe fn construct_BundlePart_BundlePart_0(
        p1: allocator<BundlePart>,
        __p: *mut BundlePart,
        __args: *mut BundlePart,
    ) {
        __construct_at_BundlePart_4792(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BundlePart_0(p1: allocator<BundlePart>, __p: *mut BundlePart) {
        __destroy_at_BundlePart(__p);
    }
}

impl allocator_traits<allocator<DelayedTasksPlatform_DelayedTaskRunner>> {
    #[inline]
    pub unsafe fn construct_424a(
        p1: allocator<DelayedTasksPlatform_DelayedTaskRunner>,
        __p: *mut DelayedTasksPlatform_DelayedTaskRunner,
        __args: shared_ptr<TaskRunner>,
        __args_4: *mut *mut DelayedTasksPlatform,
    ) {
        __construct_at_c7fd(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_DelayedTaskRunner_0(
        p1: allocator<DelayedTasksPlatform_DelayedTaskRunner>,
        __p: *mut DelayedTasksPlatform_DelayedTaskRunner,
    ) {
        __destroy_at_DelayedTaskRunner(__p);
    }
}

impl allocator_traits<allocator<PAInSandboxAllocator>> {
    #[inline]
    pub unsafe fn construct_aca4(
        p1: allocator<PAInSandboxAllocator>,
        __p: *mut PAInSandboxAllocator,
        __args: *mut Sandbox,
    ) {
        __construct_at_f496(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PAInSandboxAllocator_0(p1: allocator<PAInSandboxAllocator>, __p: *mut PAInSandboxAllocator) {
        __destroy_at_PAInSandboxAllocator(__p);
    }
}

impl allocator_traits<allocator<Realm>> {
    #[inline]
    pub unsafe fn construct_Realm_bc8c(
        p1: allocator<Realm>,
        __p: *mut Realm,
        __args: *mut Isolate,
        __args_4: *const Global<Context>,
    ) {
        __construct_at_Realm_590a(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_Realm_7a42(
        p1: allocator<Realm>,
        __p: *mut Realm,
        __args: *mut Isolate,
        __args_4: Local<Context>,
    ) {
        __construct_at_Realm_5d19(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_Realm_Realm_0(p1: allocator<Realm>, __p: *mut Realm, __args: *mut Realm) {
        __construct_at_Realm_Realm_Realm_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Realm_0(p1: allocator<Realm>, __p: *mut Realm) { __destroy_at_Realm(__p); }
}

impl allocator_traits<allocator<Worker>> {
    #[inline]
    pub unsafe fn construct_Worker_Isolate_ptr_ref_i8_ptr_0(
        p1: allocator<Worker>,
        __p: *mut Worker,
        __args: *mut Isolate,
        __args_4: *mut i8,
    ) {
        __construct_at_Worker_770c(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_Worker_0(p1: allocator<Worker>, __p: *mut Worker) { __destroy_at_Worker(__p); }
}

impl allocator_traits<allocator<unique_ptr_SerializationData>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_SerializationData_0(
        p1: allocator<unique_ptr_SerializationData>,
        __p: *mut unique_ptr_SerializationData,
    ) {
        __destroy_at_unique_ptr_SerializationData(__p);
    }
}

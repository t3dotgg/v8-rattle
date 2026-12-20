// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::__hash_table::__hash_node;
use crate::lib::__memory::allocator::{
    allocator, allocator_0548, allocator_0e5e, allocator_1706, allocator_8adb, allocator_c5a5, allocator_dcd4,
    allocator_dd20,
};
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr_CachedData, unique_ptr_SerializationData};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_node_6a53, __tree_node___value_type_u32_u32_void_ptr, __tree_node_c5ae,
};
use crate::lib::__utility::pair::{
    pair, pair_Global_Context_Global_Function, pair_Global_Function_Global_Context, pair_Global_String__Global_Module,
    pair_b085, pair_const_Global_Module_string, pair_const_string_Counter_ptr, pair_const_string_TimeTicks,
    pair_const_string_const_string, pair_const_string_f64, pair_const_string_i32, pair_ef31,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_Global_Promise_67ea};
use crate::opaque::{
    __hash_value_type_Global_Module_string, __hash_value_type_TaskRunner_ptr_c9b3,
    __hash_value_type_string_Counter_ptr, __hash_value_type_string_f64, __hash_value_type_string_string,
    __value_type_1711, __value_type_string_TimeTicks,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{
    BundlePart, ModuleEmbedderData, PAInSandboxAllocator, Realm, TryExecuteBundle_ExecutionItem, Worker,
};
use crate::src::d8::d8_platforms::{DelayedTasksPlatform, DelayedTasksPlatform_DelayedTaskRunner};
use crate::src::sandbox::sandbox::Sandbox;

// construct_at

#[inline]
pub unsafe fn construct_at_ExecutionItem_ExecutionItem_ptr(
    __location: *mut TryExecuteBundle_ExecutionItem,
    p1: *mut TryExecuteBundle_ExecutionItem,
) -> *mut TryExecuteBundle_ExecutionItem {
    TryExecuteBundle_ExecutionItem::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_d9a3(
    __location: *mut __hash_node<__hash_value_type_string_f64, pair_const_string_f64>,
    __hash: usize,
    __na: allocator_dcd4,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_f64, pair_const_string_f64> {
    __hash_node::<__hash_value_type_string_f64, pair_const_string_f64>::ctor_d5fd(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ae29(
    __location: *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string>,
    __hash: usize,
    __na: allocator_0e5e,
    __args: *const basic_string<i8>,
    __args_2: *const basic_string<i8>,
) -> *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string> {
    __hash_node::<__hash_value_type_string_string, pair_const_string_const_string>::ctor_6fdb(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0c99(
    __location: *mut __hash_node<__hash_value_type_string_Counter_ptr, pair_const_string_Counter_ptr>,
    __hash: usize,
    __na: allocator_8adb,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_Counter_ptr, pair_const_string_Counter_ptr> {
    __hash_node::<__hash_value_type_string_Counter_ptr, pair_const_string_Counter_ptr>::ctor_7307(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_20f7(
    __location: *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>,
    __hash: usize,
    __na: allocator_c5a5,
    __args: *mut pair_const_Global_Module_string,
) -> *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string> {
    __hash_node::<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>::ctor_066c(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_50ae(
    __location: *mut __hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085>,
    __hash: usize,
    __na: allocator_dd20,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085> {
    __hash_node::<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085>::ctor_54ea(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_016f(
    __location: *mut __tree_node_6a53,
    __na: allocator<__tree_node_6a53>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_6a53 {
    __tree_node_6a53::ctor_9228(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_31fc(
    __location: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    __na: allocator_1706,
    __args: shared_ptr<Worker>,
    __args_2: *mut pair_Global_Context_Global_Function,
) -> *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31> {
    __Cr___tree_node_c55ed::<__value_type_1711, pair_ef31>::ctor_25e2(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_51c5(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_TimeTicks, pair_const_string_TimeTicks>,
    __na: allocator_0548,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_39ed7<*mut TimeTicks>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_TimeTicks, pair_const_string_TimeTicks> {
    __Cr___tree_node_c55ed::<__value_type_string_TimeTicks, pair_const_string_TimeTicks>::ctor_0a12(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_00d8(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __na: allocator<__tree_node___value_type_u32_u32_void_ptr>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    __tree_node___value_type_u32_u32_void_ptr::ctor_8aa0(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a950(
    __location: *mut __tree_node_c5ae,
    __na: allocator<__tree_node_c5ae>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_c5ae {
    __tree_node_c5ae::ctor_142b(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_27be(
    __location: *mut pair<pair_const_string_i32, unique_ptr_CachedData>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<pair_const_string_i32, unique_ptr_CachedData> {
    pair::<pair_const_string_i32, unique_ptr_CachedData>::ctor_pair_string_ScriptType_ref(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4cf4(
    __location: *mut pair_ef31,
    __u1: shared_ptr<Worker>,
    __u2: *mut pair_Global_Context_Global_Function,
) -> *mut pair_ef31 {
    pair_ef31::ctor_0727(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_13e4(
    __location: *mut pair_const_string_f64,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_f64 {
    pair_const_string_f64::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_a41cf(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a27e(
    __location: *mut pair_const_string_Counter_ptr,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter_ptr {
    pair_const_string_Counter_ptr::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f6717(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_05c5(
    __location: *mut pair_const_string_TimeTicks,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_39ed7<*mut TimeTicks>,
) -> *mut pair_const_string_TimeTicks {
    pair_const_string_TimeTicks::ctor_string_ref_TimeTicks_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_4e1e(
    __location: *mut pair_const_Global_Module_string,
    __p: *mut pair_const_Global_Module_string,
) -> *mut pair_const_Global_Module_string {
    pair_const_Global_Module_string::ctor_Global_Module_string_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_4554(
    __location: *mut pair_const_string_Counter_ptr,
    __p: *const pair_const_string_Counter_ptr,
) -> *mut pair_const_string_Counter_ptr {
    pair_const_string_Counter_ptr::ctor_const_string_Counter_ptr_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_5786(
    __location: *mut pair_Global_String__Global_Module,
    __u1: *mut Global<String_>,
    __u2: *mut Global<Module>,
) -> *mut pair_Global_String__Global_Module {
    pair_Global_String__Global_Module::__Cr_ctor_T_T_155_082ef(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_d888(
    __location: *mut pair_Global_String__Global_Module,
    p1: *mut pair_Global_String__Global_Module,
) -> *mut pair_Global_String__Global_Module {
    pair_Global_String__Global_Module::__Cr_ctor_T_21ac9(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_5b3d(
    __location: *mut tuple_Global_Promise_67ea,
    __u: *mut Global<Promise>,
    __u_2: *mut Global<Message>,
    __u_3: *mut Global<Value>,
) -> *mut tuple_Global_Promise_67ea {
    tuple_Global_Promise_67ea::ctor_Global_Promise_852a(__location, __u, __u_2, __u_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d3fe(
    __location: *mut tuple_Global_Promise_67ea,
    p1: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    tuple_Global_Promise_67ea::ctor_tuple_Global_Promise_67ea_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_e768(__location: *mut ModuleEmbedderData, isolate: *mut Isolate) -> *mut ModuleEmbedderData {
    ModuleEmbedderData::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_BundlePart_BundlePart_ptr(
    __location: *mut BundlePart,
    p1: *mut BundlePart,
) -> *mut BundlePart {
    BundlePart::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Scope_Scope_ptr(
    __location: *mut Context_Scope,
    context: Local<Context>,
) -> *mut Context_Scope {
    Context_Scope::ctor(__location, context);
    __location
}

#[inline]
pub unsafe fn construct_at_04e0(
    __location: *mut DelayedTasksPlatform_DelayedTaskRunner,
    __args: shared_ptr<TaskRunner>,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTasksPlatform_DelayedTaskRunner {
    rt::new_at(
        __location,
        DelayedTasksPlatform_DelayedTaskRunner::new(<shared_ptr<TaskRunner>>::__Cr_new_T_d58d3(__args), *__args_3),
    )
}

#[inline]
pub unsafe fn construct_at_9aca(
    __location: *mut PAInSandboxAllocator,
    sandbox: *mut Sandbox,
) -> *mut PAInSandboxAllocator {
    PAInSandboxAllocator::ctor(__location, sandbox);
    __location
}

#[inline]
pub unsafe fn construct_at_Realm_Realm_ptr(__location: *mut Realm, p1: *mut Realm) -> *mut Realm {
    Realm::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_9a82(
    __location: *mut SharedValueConveyor,
    p1: *mut SharedValueConveyor,
) -> *mut SharedValueConveyor {
    SharedValueConveyor::ctor_SharedValueConveyor_ref(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Utf8Value_Utf8Value_ptr(
    __location: *mut String__Utf8Value,
    isolate: *mut Isolate,
    obj: Local<Value>,
) -> *mut String__Utf8Value {
    String__Utf8Value::ctor(__location, isolate, obj);
    __location
}

#[inline]
pub unsafe fn construct_at_Worker_Worker_ptr(
    __location: *mut Worker,
    parent_isolate: *mut Isolate,
    script: *const i8,
) -> *mut Worker {
    Worker::ctor(__location, parent_isolate, script);
    __location
}

#[inline]
pub unsafe fn __construct_at_ExecutionItem_b022(
    __location: *mut TryExecuteBundle_ExecutionItem,
    __args: *mut TryExecuteBundle_ExecutionItem,
) -> *mut TryExecuteBundle_ExecutionItem {
    construct_at_ExecutionItem_ExecutionItem_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_008c(
    __location: *mut __hash_node<__hash_value_type_string_f64, pair_const_string_f64>,
    __args: usize,
    __args_3: allocator_dcd4,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_f64, pair_const_string_f64> {
    construct_at_d9a3(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_5aa3(
    __location: *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string>,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const basic_string<i8>,
    __args_5: *const basic_string<i8>,
) -> *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string> {
    construct_at_ae29(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_221d(
    __location: *mut __hash_node<__hash_value_type_string_Counter_ptr, pair_const_string_Counter_ptr>,
    __args: usize,
    __args_3: allocator_8adb,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_Counter_ptr, pair_const_string_Counter_ptr> {
    construct_at_0c99(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_25a9(
    __location: *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>,
    __args: usize,
    __args_3: allocator_c5a5,
    __args_4: *mut pair_const_Global_Module_string,
) -> *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string> {
    construct_at_20f7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_21fa(
    __location: *mut __hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085>,
    __args: usize,
    __args_3: allocator_dd20,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_TaskRunner_ptr_c9b3, pair_b085> {
    construct_at_50ae(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_fc9c(
    __location: *mut __tree_node_6a53,
    __args: allocator<__tree_node_6a53>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_6a53 {
    construct_at_016f(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_57d1(
    __location: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    __args: allocator_1706,
    __args_3: shared_ptr<Worker>,
    __args_4: *mut pair_Global_Context_Global_Function,
) -> *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31> {
    construct_at_31fc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9884(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_TimeTicks, pair_const_string_TimeTicks>,
    __args: allocator_0548,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_39ed7<*mut TimeTicks>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_TimeTicks, pair_const_string_TimeTicks> {
    construct_at_51c5(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fc2c(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __args: allocator<__tree_node___value_type_u32_u32_void_ptr>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    construct_at_00d8(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_68eb(
    __location: *mut __tree_node_c5ae,
    __args: allocator<__tree_node_c5ae>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_c5ae {
    construct_at_a950(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_a23e(
    __location: *mut pair<pair_const_string_i32, unique_ptr_CachedData>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<pair_const_string_i32, unique_ptr_CachedData> {
    construct_at_27be(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_242a(
    __location: *mut pair_ef31,
    __args: shared_ptr<Worker>,
    __args_3: *mut pair_Global_Context_Global_Function,
) -> *mut pair_ef31 {
    construct_at_4cf4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1d70(
    __location: *mut pair_const_string_f64,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_f64 {
    construct_at_13e4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_50c9(
    __location: *mut pair_const_string_Counter_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter_ptr {
    construct_at_a27e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4bbd(
    __location: *mut pair_const_string_TimeTicks,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_39ed7<*mut TimeTicks>,
) -> *mut pair_const_string_TimeTicks {
    construct_at_05c5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fd4d(
    __location: *mut pair_const_Global_Module_string,
    __args: *mut pair_const_Global_Module_string,
) -> *mut pair_const_Global_Module_string {
    construct_at_4e1e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8df5(
    __location: *mut pair_const_string_Counter_ptr,
    __args: *mut pair_const_string_Counter_ptr,
) -> *mut pair_const_string_Counter_ptr {
    construct_at_4554(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9ae0(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut pair_Global_String__Global_Module,
) -> *mut pair_Global_String__Global_Module {
    construct_at_d888(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a142(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut Global<String_>,
    __args_3: *mut Global<Module>,
) -> *mut pair_Global_String__Global_Module {
    construct_at_5786(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_258b(
    __location: *mut pair<*mut Isolate, pair_Global_Function_Global_Context>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*mut Isolate, pair_Global_Function_Global_Context> {
    __Cr_construct_at_T_T_35_d9053::<pair<*mut Isolate, pair_Global_Function_Global_Context>>(__location, pair::<*mut Isolate, pair_Global_Function_Global_Context>::__Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_000ed(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_9c87(
    __location: *mut pair_b085,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_b085 {
    __Cr_construct_at_T_T_35_d9053::<pair_b085>(
        __location,
        pair_b085::new_TaskRunner_ptr_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_7112(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    construct_at_d3fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_20ad(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut Global<Promise>,
    __args_3: *mut Global<Message>,
    __args_4: *mut Global<Value>,
) -> *mut tuple_Global_Promise_67ea {
    construct_at_5b3d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_de96(
    __location: *mut ModuleEmbedderData,
    __args: *mut Isolate,
) -> *mut ModuleEmbedderData {
    construct_at_e768(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AsyncHooksWrap_6f62(
    __location: *mut AsyncHooksWrap,
    __args: *mut Isolate,
) -> *mut AsyncHooksWrap {
    __Cr_construct_at_T_T_35_d9053::<AsyncHooksWrap>(__location, AsyncHooksWrap::new(__args))
}

#[inline]
pub unsafe fn __construct_at_BundlePart_4792(__location: *mut BundlePart, __args: *mut BundlePart) -> *mut BundlePart {
    construct_at_BundlePart_BundlePart_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_644e(__location: *mut Context_Scope, __args: Local<Context>) -> *mut Context_Scope {
    construct_at_Scope_Scope_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c7fd(
    __location: *mut DelayedTasksPlatform_DelayedTaskRunner,
    __args: shared_ptr<TaskRunner>,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTasksPlatform_DelayedTaskRunner {
    construct_at_04e0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f496(
    __location: *mut PAInSandboxAllocator,
    __args: *mut Sandbox,
) -> *mut PAInSandboxAllocator {
    construct_at_9aca(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Realm_590a(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: *const Global<Context>,
) -> *mut Realm {
    __Cr_construct_at_T_T_35_d9053::<Realm>(__location, Realm::new_Global_Context_ref(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_Realm_5d19(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: Local<Context>,
) -> *mut Realm {
    __Cr_construct_at_T_T_35_d9053::<Realm>(__location, Realm::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_Realm_Realm_Realm_ptr(__location: *mut Realm, __args: *mut Realm) -> *mut Realm {
    construct_at_Realm_Realm_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_76d0(
    __location: *mut SharedValueConveyor,
    __args: *mut SharedValueConveyor,
) -> *mut SharedValueConveyor {
    construct_at_9a82(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Utf8Value_cb56(
    __location: *mut String__Utf8Value,
    __args: *mut Isolate,
    __args_3: Local<String_>,
) -> *mut String__Utf8Value {
    construct_at_Utf8Value_Utf8Value_ptr(__location, __args, Local::<Value>::new_T_373::<String_>(__args_3))
}

#[inline]
pub unsafe fn __construct_at_Worker_770c(
    __location: *mut Worker,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> *mut Worker {
    construct_at_Worker_Worker_ptr(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_ExecutionItem(__loc: *mut TryExecuteBundle_ExecutionItem) {
    TryExecuteBundle_ExecutionItem::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1985(__loc: *mut pair<pair_const_string_i32, unique_ptr_CachedData>) {
    pair::<pair_const_string_i32, unique_ptr_CachedData>::__Cr_dtor_85033(__loc);
}

#[inline]
pub unsafe fn __destroy_at_3ad6(__loc: *mut pair_ef31) { pair_ef31::__Cr_dtor_094a4(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_Global_Module_string(__loc: *mut pair_const_Global_Module_string) {
    pair_const_Global_Module_string::__Cr_dtor_75147(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d2d6(__loc: *mut pair_Global_String__Global_Module) {
    pair_Global_String__Global_Module::__Cr_dtor_455a9(__loc);
}

#[inline]
pub unsafe fn __destroy_at_9a88(__loc: *mut pair<*mut Isolate, pair_Global_Function_Global_Context>) {
    pair::<*mut Isolate, pair_Global_Function_Global_Context>::__Cr_dtor_d8b08(__loc);
}

#[inline]
pub unsafe fn __destroy_at_225a(__loc: *mut tuple_Global_Promise_67ea) {
    tuple_Global_Promise_67ea::__Cr_dtor_8d8b2(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_SerializationData(__loc: *mut unique_ptr_SerializationData) {
    unique_ptr_SerializationData::__Cr_dtor_16da6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ModuleEmbedderData(__loc: *mut ModuleEmbedderData) { ModuleEmbedderData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_AsyncHooksWrap(__loc: *mut AsyncHooksWrap) { AsyncHooksWrap::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BundlePart(__loc: *mut BundlePart) { BundlePart::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DelayedTaskRunner(__loc: *mut DelayedTasksPlatform_DelayedTaskRunner) {
    DelayedTasksPlatform_DelayedTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PAInSandboxAllocator(__loc: *mut PAInSandboxAllocator) { PAInSandboxAllocator::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Realm(__loc: *mut Realm) { Realm::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Worker(__loc: *mut Worker) { Worker::dtor(__loc); }

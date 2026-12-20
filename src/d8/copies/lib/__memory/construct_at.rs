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

use crate::include::v8_context::Context_Scope;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_Context, Local_SharedArrayBuffer, Local_String_, Local_Value, Local_WasmModuleObject,
};
use crate::include::v8_persistent_handle::{
    Global_ArrayBuffer, Global_Context, Global_Module, Global_Promise, Global_SharedArrayBuffer, Global_String_,
    Global_Value, Global_WasmModuleObject,
};
use crate::include::v8_primitive::String__Utf8Value;
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::__hash_table::__hash_node_459f;
use crate::lib::__memory::allocator::allocator_0e5e;
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_e6e27, shared_ptr_TaskRunner};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::copies::lib::__memory::allocator::allocator_cae8;
use crate::src::copies::lib::__tree::__tree_node___value_type_u32_u32_void_ptr;
use crate::src::copies::lib::tuple::{__Cr_tuple_Isolate_ptr_ref_5cd55, __Cr_tuple_u32_ref_e6c8d, tuple_void_ptr_ref};
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
use crate::src::d8::copies::include::v8_persistent_handle::Global_Message;
use crate::src::d8::copies::lib::__hash_table::{
    __hash_node_53bb, __hash_node_590e, __hash_node_DynamicImportData_ptr_void_ptr, __hash_node_b4a9, __hash_node_e68e,
    __hash_node_f514, __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_0548, allocator_1706, allocator_1bf4, allocator_3020, allocator_3778, allocator_6ad8, allocator_8adb,
    allocator_ba54, allocator_c3ac, allocator_c5a5, allocator_d320, allocator_dcd4, allocator_dd20, allocator_ebb0,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{shared_ptr_AsyncHooksWrap, shared_ptr_Worker};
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

#[inline]
pub unsafe fn construct_at_ExecutionItem_7c81(
    __location: *mut TryExecuteBundle_ExecutionItem,
    __args: *mut TryExecuteBundle_ExecutionItem,
) -> *mut TryExecuteBundle_ExecutionItem {
    TryExecuteBundle_ExecutionItem::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_16ee(
    __location: *mut __hash_node_590e,
    __args: usize,
    __args_3: allocator_dcd4,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_590e {
    __hash_node_590e::ctor_d5fd(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_a2be(
    __location: *mut __hash_node_459f,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const string,
    __args_5: *const string,
) -> *mut __hash_node_459f {
    __hash_node_459f::ctor_6fdb(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_fa2b(
    __location: *mut __hash_node_53bb,
    __args: usize,
    __args_3: allocator_8adb,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_53bb {
    __hash_node_53bb::ctor_7307(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d2f0(
    __location: *mut __hash_node_b4a9,
    __args: usize,
    __args_3: allocator_c5a5,
    __args_4: *mut pair_Global_Module_string,
) -> *mut __hash_node_b4a9 {
    __hash_node_b4a9::ctor_066c(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b5e6(
    __location: *mut __hash_node_e68e,
    __args: usize,
    __args_3: allocator_dd20,
    __args_4: piecewise_construct_t,
    __args_5: tuple_TaskRunner_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_e68e {
    __hash_node_e68e::ctor_54ea(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_8eaf(
    __location: *mut __hash_node_f514,
    __args: usize,
    __args_3: allocator_1bf4,
    __args_4: piecewise_construct_t,
    __args_5: tuple_void_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_f514 {
    __hash_node_f514::ctor_62c3(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_3300(
    __location: *mut __hash_node_shared_ptr_Worker_void_ptr,
    __args: usize,
    __args_3: allocator_3020,
    __args_4: shared_ptr_Worker,
) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
    __hash_node_shared_ptr_Worker_void_ptr::ctor_1b24(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_56c3(
    __location: *mut __hash_node_DynamicImportData_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_3778,
    __args_4: *mut DynamicImportData,
) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
    __hash_node_DynamicImportData_ptr_void_ptr::ctor_e4e7(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_cff9(
    __location: *mut __map_iterator_fbf0,
    __args: __map_iterator_fbf0,
) -> *mut __map_iterator_fbf0 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a337(
    __location: *mut __tree_node_be16,
    __args: allocator_ebb0,
    __args_3: *mut pair_cfc1,
) -> *mut __tree_node_be16 {
    __tree_node_be16::ctor_f541(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f9bb(
    __location: *mut __tree_node_87d6,
    __args: allocator_d320,
    __args_3: *mut pair_b632,
) -> *mut __tree_node_87d6 {
    __tree_node_87d6::ctor_4ea2(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e71e(
    __location: *mut __tree_node_6a53,
    __args: allocator_6ad8,
    __args_3: piecewise_construct_t,
    __args_4: tuple_pair_string_ScriptType_ref,
    __args_5: tuple,
) -> *mut __tree_node_6a53 {
    __tree_node_6a53::ctor_9228(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_ab2b(
    __location: *mut __tree_node_d746,
    __args: allocator_1706,
    __args_3: shared_ptr_Worker,
    __args_4: *mut pair_Global_Context_Global_Function,
) -> *mut __tree_node_d746 {
    __tree_node_d746::ctor_25e2(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_3352(
    __location: *mut __tree_node_60e9,
    __args: allocator_0548,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple_TimeTicks_ref,
) -> *mut __tree_node_60e9 {
    __tree_node_60e9::ctor_0a12(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_d544(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __args: allocator_cae8,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_e6c8d,
    __args_5: tuple,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    __tree_node___value_type_u32_u32_void_ptr::ctor_8aa0(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_efc4(
    __location: *mut __tree_node_c5ae,
    __args: allocator_ba54,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_Isolate_ptr_ref_5cd55,
    __args_5: tuple,
) -> *mut __tree_node_c5ae {
    __tree_node_c5ae::ctor_142b(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_15b2(
    __location: *mut __tree_node_shared_ptr_Worker_void_ptr,
    __args: allocator_c3ac,
    __args_3: *mut shared_ptr_Worker,
) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
    __tree_node_shared_ptr_Worker_void_ptr::ctor_eee6(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_9ef5(__location: *mut pair_9589, __args: *mut pair_cfc1) -> *mut pair_9589 {
    pair_9589::ctor_16d3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8259(__location: *mut pair_4c43, __args: *mut pair_b632) -> *mut pair_4c43 {
    pair_4c43::ctor_8303(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ff22(
    __location: *mut pair_f574,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_string_ScriptType_ref,
    __args_4: tuple,
) -> *mut pair_f574 {
    pair_f574::ctor_pair_string_ScriptType_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_0937(
    __location: *mut pair_ef31,
    __args: shared_ptr_Worker,
    __args_3: *mut pair_Global_Context_Global_Function,
) -> *mut pair_ef31 {
    pair_ef31::ctor_0727(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ce7d(
    __location: *mut pair_const_string_f64,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_f64 {
    pair_const_string_f64::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d676(
    __location: *mut pair_const_string_Counter_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_Counter_ptr {
    pair_const_string_Counter_ptr::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_84b4(
    __location: *mut pair_const_string_TimeTicks,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple_TimeTicks_ref,
) -> *mut pair_const_string_TimeTicks {
    pair_const_string_TimeTicks::ctor_string_ref_TimeTicks_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_bfc8(
    __location: *mut pair_const_Global_Module_string,
    __args: *mut pair_Global_Module_string,
) -> *mut pair_const_Global_Module_string {
    pair_const_Global_Module_string::ctor_Global_Module_string_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_135d(
    __location: *mut pair_string_Counter_ptr,
    __args: *mut pair_const_string_Counter_ptr,
) -> *mut pair_string_Counter_ptr {
    pair_string_Counter_ptr::ctor_const_string_Counter_ptr_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5417(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut pair_Global_String__Global_Module,
) -> *mut pair_Global_String__Global_Module {
    pair_Global_String__Global_Module::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6f8f(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut Global_String_,
    __args_3: *mut Global_Module,
) -> *mut pair_Global_String__Global_Module {
    pair_Global_String__Global_Module::ctor_Global_String__Global_Module_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_cc2a(
    __location: *mut pair_54d3,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Isolate_ptr_ref_5cd55,
    __args_4: tuple,
) -> *mut pair_54d3 {
    rt::new_at(__location, pair_54d3::new_Isolate_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_4f2b(
    __location: *mut pair_b085,
    __args: piecewise_construct_t,
    __args_3: tuple_TaskRunner_ptr_ref,
    __args_4: tuple,
) -> *mut pair_b085 {
    rt::new_at(__location, pair_b085::new_TaskRunner_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_14a8(
    __location: *mut pair_const_void_ptr_void_ptr,
    __args: piecewise_construct_t,
    __args_3: tuple_void_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_void_ptr_void_ptr {
    rt::new_at(__location, pair_const_void_ptr_void_ptr::new_void_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_615e(
    __location: *mut shared_ptr_AsyncHooksWrap,
    __args: *mut shared_ptr_AsyncHooksWrap,
) -> *mut shared_ptr_AsyncHooksWrap {
    rt::new_at(__location, shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_6ee0d(__args))
}

#[inline]
pub unsafe fn construct_at_4448(
    __location: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __args: __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    rt::new_at(__location, __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(__args))
}

#[inline]
pub unsafe fn construct_at_9882(
    __location: *mut shared_ptr_Worker,
    __args: shared_ptr_Worker,
) -> *mut shared_ptr_Worker {
    rt::new_at(__location, shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_a6a9a(__args))
}

#[inline]
pub unsafe fn construct_at_9125(
    __location: *mut shared_ptr_Worker,
    __args: *mut shared_ptr_Worker,
) -> *mut shared_ptr_Worker {
    rt::new_at(__location, shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(__args))
}

#[inline]
pub unsafe fn construct_at_7dee(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    tuple_Global_Promise_67ea::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3c58(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut Global_Promise,
    __args_3: *mut Global_Message,
    __args_4: *mut Global_Value,
) -> *mut tuple_Global_Promise_67ea {
    tuple_Global_Promise_67ea::ctor_Global_Promise_852a(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6c75(
    __location: *mut unique_ptr_SerializationData,
    __args: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    rt::new_at(__location, unique_ptr_SerializationData::new(__args))
}

#[inline]
pub unsafe fn construct_at_0506(__location: *mut ModuleEmbedderData, __args: *mut Isolate) -> *mut ModuleEmbedderData {
    ModuleEmbedderData::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_AsyncContext_ptr_278c(
    __location: *mut *mut AsyncContext,
    __args: *mut AsyncContext,
) -> *mut *mut AsyncContext {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_AsyncContext_ptr_9231(
    __location: *mut *mut AsyncContext,
    __args: *mut AsyncContext,
) -> *mut *mut AsyncContext {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_AsyncContext_ea05(__location: *mut AsyncContext, __args: AsyncContext) -> *mut AsyncContext {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_AsyncHooksWrap_98a1(
    __location: *mut AsyncHooksWrap,
    __args: *mut Isolate,
) -> *mut AsyncHooksWrap {
    rt::new_at(__location, AsyncHooksWrap::new(__args))
}

#[inline]
pub unsafe fn construct_at_BundlePart_0b17(__location: *mut BundlePart, __args: *mut BundlePart) -> *mut BundlePart {
    BundlePart::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Scope_a6f0(__location: *mut Context_Scope, __args: Local_Context) -> *mut Context_Scope {
    Context_Scope::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_04e0(
    __location: *mut DelayedTasksPlatform_DelayedTaskRunner,
    __args: shared_ptr_TaskRunner,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTasksPlatform_DelayedTaskRunner {
    rt::new_at(
        __location,
        DelayedTasksPlatform_DelayedTaskRunner::new(
            shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6(__args),
            *__args_3,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_48ca(
    __location: *mut *mut DynamicImportData,
    __args: *mut DynamicImportData,
) -> *mut *mut DynamicImportData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ed0f(
    __location: *mut Global_ArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_ArrayBuffer,
) -> *mut Global_ArrayBuffer {
    rt::new_at(__location, Global_ArrayBuffer::new_ArrayBuffer(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c3ff(
    __location: *mut Global_SharedArrayBuffer,
    __args: *mut Global_SharedArrayBuffer,
) -> *mut Global_SharedArrayBuffer {
    Global_SharedArrayBuffer::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_81c6(
    __location: *mut Global_SharedArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_SharedArrayBuffer,
) -> *mut Global_SharedArrayBuffer {
    rt::new_at(__location, Global_SharedArrayBuffer::new_SharedArrayBuffer(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_07e2(
    __location: *mut Global_WasmModuleObject,
    __args: *mut Global_WasmModuleObject,
) -> *mut Global_WasmModuleObject {
    Global_WasmModuleObject::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0451(
    __location: *mut Global_WasmModuleObject,
    __args: *mut Isolate,
    __args_3: Local_WasmModuleObject,
) -> *mut Global_WasmModuleObject {
    rt::new_at(__location, Global_WasmModuleObject::new_WasmModuleObject(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0871(
    __location: *mut PAInSandboxAllocator,
    __args: *mut Sandbox,
) -> *mut PAInSandboxAllocator {
    PAInSandboxAllocator::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Realm_2fec(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: *const Global_Context,
) -> *mut Realm {
    rt::new_at(__location, Realm::new_Global_Context_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Realm_4e00(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: Local_Context,
) -> *mut Realm {
    rt::new_at(__location, Realm::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Realm_Realm_Realm_ptr(__location: *mut Realm, __args: *mut Realm) -> *mut Realm {
    Realm::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d8b9(
    __location: *mut SharedValueConveyor,
    __args: *mut SharedValueConveyor,
) -> *mut SharedValueConveyor {
    SharedValueConveyor::ctor_SharedValueConveyor_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Utf8Value_3173(
    __location: *mut String__Utf8Value,
    __args: *mut Isolate,
    __args_3: Local_String_,
) -> *mut String__Utf8Value {
    String__Utf8Value::ctor(__location, __args, Local_Value::new_String_(__args_3));
    __location
}

#[inline]
pub unsafe fn construct_at_Worker_221f(
    __location: *mut Worker,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> *mut Worker {
    Worker::ctor(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn __construct_at_ExecutionItem_b022(
    __location: *mut TryExecuteBundle_ExecutionItem,
    __args: *mut TryExecuteBundle_ExecutionItem,
) -> *mut TryExecuteBundle_ExecutionItem {
    construct_at_ExecutionItem_7c81(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_008c(
    __location: *mut __hash_node_590e,
    __args: usize,
    __args_3: allocator_dcd4,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_590e {
    construct_at_16ee(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_5aa3(
    __location: *mut __hash_node_459f,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const string,
    __args_5: *const string,
) -> *mut __hash_node_459f {
    construct_at_a2be(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_221d(
    __location: *mut __hash_node_53bb,
    __args: usize,
    __args_3: allocator_8adb,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_53bb {
    construct_at_fa2b(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_25a9(
    __location: *mut __hash_node_b4a9,
    __args: usize,
    __args_3: allocator_c5a5,
    __args_4: *mut pair_Global_Module_string,
) -> *mut __hash_node_b4a9 {
    construct_at_d2f0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_21fa(
    __location: *mut __hash_node_e68e,
    __args: usize,
    __args_3: allocator_dd20,
    __args_4: piecewise_construct_t,
    __args_5: tuple_TaskRunner_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_e68e {
    construct_at_b5e6(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4713(
    __location: *mut __hash_node_f514,
    __args: usize,
    __args_3: allocator_1bf4,
    __args_4: piecewise_construct_t,
    __args_5: tuple_void_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_f514 {
    construct_at_8eaf(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4a07(
    __location: *mut __hash_node_shared_ptr_Worker_void_ptr,
    __args: usize,
    __args_3: allocator_3020,
    __args_4: shared_ptr_Worker,
) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
    construct_at_3300(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_26a7(
    __location: *mut __hash_node_DynamicImportData_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_3778,
    __args_4: *mut DynamicImportData,
) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
    construct_at_56c3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1ace(
    __location: *mut __map_iterator_fbf0,
    __args: __map_iterator_fbf0,
) -> *mut __map_iterator_fbf0 {
    construct_at_cff9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ae3e(
    __location: *mut __tree_node_be16,
    __args: allocator_ebb0,
    __args_3: *mut pair_cfc1,
) -> *mut __tree_node_be16 {
    construct_at_a337(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_efab(
    __location: *mut __tree_node_87d6,
    __args: allocator_d320,
    __args_3: *mut pair_b632,
) -> *mut __tree_node_87d6 {
    construct_at_f9bb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_fc9c(
    __location: *mut __tree_node_6a53,
    __args: allocator_6ad8,
    __args_3: piecewise_construct_t,
    __args_4: tuple_pair_string_ScriptType_ref,
    __args_5: tuple,
) -> *mut __tree_node_6a53 {
    construct_at_e71e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_57d1(
    __location: *mut __tree_node_d746,
    __args: allocator_1706,
    __args_3: shared_ptr_Worker,
    __args_4: *mut pair_Global_Context_Global_Function,
) -> *mut __tree_node_d746 {
    construct_at_ab2b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9884(
    __location: *mut __tree_node_60e9,
    __args: allocator_0548,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple_TimeTicks_ref,
) -> *mut __tree_node_60e9 {
    construct_at_3352(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fc2c(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __args: allocator_cae8,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_e6c8d,
    __args_5: tuple,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    construct_at_d544(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_68eb(
    __location: *mut __tree_node_c5ae,
    __args: allocator_ba54,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_Isolate_ptr_ref_5cd55,
    __args_5: tuple,
) -> *mut __tree_node_c5ae {
    construct_at_efc4(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2f60(
    __location: *mut __tree_node_shared_ptr_Worker_void_ptr,
    __args: allocator_c3ac,
    __args_3: *mut shared_ptr_Worker,
) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
    construct_at_15b2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7b8e(__location: *mut pair_9589, __args: *mut pair_cfc1) -> *mut pair_9589 {
    construct_at_9ef5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_24b7(__location: *mut pair_4c43, __args: *mut pair_b632) -> *mut pair_4c43 {
    construct_at_8259(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a23e(
    __location: *mut pair_f574,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_string_ScriptType_ref,
    __args_4: tuple,
) -> *mut pair_f574 {
    construct_at_ff22(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_242a(
    __location: *mut pair_ef31,
    __args: shared_ptr_Worker,
    __args_3: *mut pair_Global_Context_Global_Function,
) -> *mut pair_ef31 {
    construct_at_0937(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1d70(
    __location: *mut pair_const_string_f64,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_f64 {
    construct_at_ce7d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_50c9(
    __location: *mut pair_const_string_Counter_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_Counter_ptr {
    construct_at_d676(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4bbd(
    __location: *mut pair_const_string_TimeTicks,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple_TimeTicks_ref,
) -> *mut pair_const_string_TimeTicks {
    construct_at_84b4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fd4d(
    __location: *mut pair_const_Global_Module_string,
    __args: *mut pair_Global_Module_string,
) -> *mut pair_const_Global_Module_string {
    construct_at_bfc8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8df5(
    __location: *mut pair_string_Counter_ptr,
    __args: *mut pair_const_string_Counter_ptr,
) -> *mut pair_string_Counter_ptr {
    construct_at_135d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9ae0(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut pair_Global_String__Global_Module,
) -> *mut pair_Global_String__Global_Module {
    construct_at_5417(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a142(
    __location: *mut pair_Global_String__Global_Module,
    __args: *mut Global_String_,
    __args_3: *mut Global_Module,
) -> *mut pair_Global_String__Global_Module {
    construct_at_6f8f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_258b(
    __location: *mut pair_54d3,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Isolate_ptr_ref_5cd55,
    __args_4: tuple,
) -> *mut pair_54d3 {
    construct_at_cc2a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9c87(
    __location: *mut pair_b085,
    __args: piecewise_construct_t,
    __args_3: tuple_TaskRunner_ptr_ref,
    __args_4: tuple,
) -> *mut pair_b085 {
    construct_at_4f2b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2d7b(
    __location: *mut pair_const_void_ptr_void_ptr,
    __args: piecewise_construct_t,
    __args_3: tuple_void_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_void_ptr_void_ptr {
    construct_at_14a8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_cd1e(
    __location: *mut shared_ptr_AsyncHooksWrap,
    __args: *mut shared_ptr_AsyncHooksWrap,
) -> *mut shared_ptr_AsyncHooksWrap {
    construct_at_615e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ab16(
    __location: *mut __Cr_shared_ptr_BackingStore_e6e27,
    __args: __Cr_shared_ptr_BackingStore_e6e27,
) -> *mut __Cr_shared_ptr_BackingStore_e6e27 {
    construct_at_4448(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0ff1(
    __location: *mut shared_ptr_Worker,
    __args: shared_ptr_Worker,
) -> *mut shared_ptr_Worker {
    construct_at_9882(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3177(
    __location: *mut shared_ptr_Worker,
    __args: *mut shared_ptr_Worker,
) -> *mut shared_ptr_Worker {
    construct_at_9125(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7112(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    construct_at_7dee(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_20ad(
    __location: *mut tuple_Global_Promise_67ea,
    __args: *mut Global_Promise,
    __args_3: *mut Global_Message,
    __args_4: *mut Global_Value,
) -> *mut tuple_Global_Promise_67ea {
    construct_at_3c58(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4e99(
    __location: *mut unique_ptr_SerializationData,
    __args: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    construct_at_6c75(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_de96(
    __location: *mut ModuleEmbedderData,
    __args: *mut Isolate,
) -> *mut ModuleEmbedderData {
    construct_at_0506(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AsyncContext_ptr_34f7(
    __location: *mut *mut AsyncContext,
    __args: *mut AsyncContext,
) -> *mut *mut AsyncContext {
    construct_at_AsyncContext_ptr_278c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AsyncContext_ptr_ff67(
    __location: *mut *mut AsyncContext,
    __args: *mut AsyncContext,
) -> *mut *mut AsyncContext {
    construct_at_AsyncContext_ptr_9231(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AsyncContext_fbef(
    __location: *mut AsyncContext,
    __args: AsyncContext,
) -> *mut AsyncContext {
    construct_at_AsyncContext_ea05(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_AsyncHooksWrap_6f62(
    __location: *mut AsyncHooksWrap,
    __args: *mut Isolate,
) -> *mut AsyncHooksWrap {
    construct_at_AsyncHooksWrap_98a1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BundlePart_4792(__location: *mut BundlePart, __args: *mut BundlePart) -> *mut BundlePart {
    construct_at_BundlePart_0b17(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Scope_644e(__location: *mut Context_Scope, __args: Local_Context) -> *mut Context_Scope {
    construct_at_Scope_a6f0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c7fd(
    __location: *mut DelayedTasksPlatform_DelayedTaskRunner,
    __args: shared_ptr_TaskRunner,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> *mut DelayedTasksPlatform_DelayedTaskRunner {
    construct_at_04e0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4de1(
    __location: *mut *mut DynamicImportData,
    __args: *mut DynamicImportData,
) -> *mut *mut DynamicImportData {
    construct_at_48ca(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f879(
    __location: *mut Global_ArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_ArrayBuffer,
) -> *mut Global_ArrayBuffer {
    construct_at_ed0f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7aa8(
    __location: *mut Global_SharedArrayBuffer,
    __args: *mut Global_SharedArrayBuffer,
) -> *mut Global_SharedArrayBuffer {
    construct_at_c3ff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f698(
    __location: *mut Global_SharedArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_SharedArrayBuffer,
) -> *mut Global_SharedArrayBuffer {
    construct_at_81c6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a89c(
    __location: *mut Global_WasmModuleObject,
    __args: *mut Global_WasmModuleObject,
) -> *mut Global_WasmModuleObject {
    construct_at_07e2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dd5f(
    __location: *mut Global_WasmModuleObject,
    __args: *mut Isolate,
    __args_3: Local_WasmModuleObject,
) -> *mut Global_WasmModuleObject {
    construct_at_0451(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f496(
    __location: *mut PAInSandboxAllocator,
    __args: *mut Sandbox,
) -> *mut PAInSandboxAllocator {
    construct_at_0871(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Realm_590a(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: *const Global_Context,
) -> *mut Realm {
    construct_at_Realm_2fec(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Realm_5d19(
    __location: *mut Realm,
    __args: *mut Isolate,
    __args_3: Local_Context,
) -> *mut Realm {
    construct_at_Realm_4e00(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Realm_Realm_Realm_ptr(__location: *mut Realm, __args: *mut Realm) -> *mut Realm {
    construct_at_Realm_Realm_Realm_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_76d0(
    __location: *mut SharedValueConveyor,
    __args: *mut SharedValueConveyor,
) -> *mut SharedValueConveyor {
    construct_at_d8b9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Utf8Value_cb56(
    __location: *mut String__Utf8Value,
    __args: *mut Isolate,
    __args_3: Local_String_,
) -> *mut String__Utf8Value {
    construct_at_Utf8Value_3173(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Worker_770c(
    __location: *mut Worker,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> *mut Worker {
    construct_at_Worker_221f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __destroy_at_ExecutionItem(__loc: *mut TryExecuteBundle_ExecutionItem) {
    TryExecuteBundle_ExecutionItem::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_9d31(__loc: *mut __hash_node_590e) { __hash_node_590e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_edf1(__loc: *mut __hash_node_459f) { __hash_node_459f::__Cr_dtor_afb25(__loc); }

#[inline]
pub unsafe fn __destroy_at_91e0(__loc: *mut __hash_node_53bb) { __hash_node_53bb::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_450b(__loc: *mut __hash_node_b4a9) { __hash_node_b4a9::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8fd0(__loc: *mut __hash_node_e68e) { __hash_node_e68e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_5621(__loc: *mut __hash_node_shared_ptr_Worker_void_ptr) {
    __hash_node_shared_ptr_Worker_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_e770(__loc: *mut pair_9589) { pair_9589::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_08e6(__loc: *mut pair_4c43) { pair_4c43::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_1985(__loc: *mut pair_f574) { pair_f574::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_3ad6(__loc: *mut pair_ef31) { pair_ef31::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_f64(__loc: *mut pair_const_string_f64) {
    pair_const_string_f64::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Counter_ptr(__loc: *mut pair_const_string_Counter_ptr) {
    pair_const_string_Counter_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_TimeTicks(__loc: *mut pair_const_string_TimeTicks) {
    pair_const_string_TimeTicks::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_Global_Module_string(__loc: *mut pair_const_Global_Module_string) {
    pair_const_Global_Module_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_string_Counter_ptr(__loc: *mut pair_string_Counter_ptr) {
    pair_string_Counter_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d2d6(__loc: *mut pair_Global_String__Global_Module) {
    pair_Global_String__Global_Module::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_9a88(__loc: *mut pair_54d3) { pair_54d3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_3252(__loc: *mut pair_b085) { pair_b085::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_shared_ptr_AsyncHooksWrap(__loc: *mut shared_ptr_AsyncHooksWrap) {
    shared_ptr_AsyncHooksWrap::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_shared_ptr_Worker(__loc: *mut shared_ptr_Worker) { shared_ptr_Worker::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_225a(__loc: *mut tuple_Global_Promise_67ea) { tuple_Global_Promise_67ea::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_SerializationData(__loc: *mut unique_ptr_SerializationData) {
    unique_ptr_SerializationData::dtor(__loc);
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
pub unsafe fn __destroy_at_Global_SharedArrayBuffer(__loc: *mut Global_SharedArrayBuffer) {
    Global_SharedArrayBuffer::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Global_WasmModuleObject(__loc: *mut Global_WasmModuleObject) {
    Global_WasmModuleObject::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PAInSandboxAllocator(__loc: *mut PAInSandboxAllocator) { PAInSandboxAllocator::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Realm(__loc: *mut Realm) { Realm::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Worker(__loc: *mut Worker) { Worker::dtor(__loc); }

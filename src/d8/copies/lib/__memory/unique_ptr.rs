// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::libplatform::v8_tracing::TracingController;
use crate::include::v8_callbacks::WasmAsyncSuccess;
use crate::include::v8_inspector::{V8InspectorSession, V8Inspector_Channel, V8Inspector_Channel_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Function, Local_Resolver, Local_String_, Local_Value};
use crate::include::v8_platform::{IdleTask, JobTask, Platform, Task};
use crate::include::v8_script::ScriptCompiler_ExternalSourceStream;
use crate::lib::__hash_table::{
    __bucket_list_deallocator_fb24, __hash_node_459f, __hash_node_base_db03, __hash_node_destructor_a84b,
};
use crate::lib::__memory::unique_ptr::{__unique_ptr_array_bounds_stateless, unique_ptr_2c64, unique_ptr_d3c8};
use crate::src::base::platform::platform::OS_MemoryMappedFile;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_default_delete_JobTask_d3782, __Cr_default_delete_Platform_f25d7, __Cr_default_delete_Task_7c2b3,
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_Task_abff1,
    __Cr_unique_ptr_TracingController_8df68, default_delete_ExternalSourceStream, default_delete_IdleTask,
    default_delete_MemoryMappedFile, unique_ptr_CachedData, unique_ptr_ExternalSourceStream, unique_ptr_IdleTask,
    unique_ptr_MemoryMappedFile, unique_ptr_ScriptStreamingTask, unique_ptr_V8InspectorSession,
};
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__hash_table::{
    __bucket_list_deallocator_6448, __bucket_list_deallocator_65b0, __bucket_list_deallocator_83c1,
    __bucket_list_deallocator_9938, __bucket_list_deallocator_c306, __bucket_list_deallocator_cd25,
    __bucket_list_deallocator_f82e, __hash_node_53bb, __hash_node_590e, __hash_node_DynamicImportData_ptr_void_ptr,
    __hash_node_b4a9, __hash_node_base_0b61, __hash_node_base_256c, __hash_node_base_327d, __hash_node_base_5a7b,
    __hash_node_base_683f, __hash_node_base_779f, __hash_node_base_aa4e, __hash_node_destructor_37af,
    __hash_node_destructor_38be, __hash_node_destructor_83fd, __hash_node_destructor_c2f3, __hash_node_destructor_c543,
    __hash_node_destructor_cb20, __hash_node_destructor_ef75, __hash_node_e68e, __hash_node_f514,
    __hash_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::copies::lib::__memory::allocator_destructor::__allocator_destructor_allocator_AsyncContext;
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_0464, __to_address_0707, __to_address_19ff, __to_address_2a7b, __to_address_7538, __to_address_89af,
    __to_address_8beb, __to_address_f670,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__tree::{
    __tree_node_60e9, __tree_node_6a53, __tree_node_87d6, __tree_node_be16, __tree_node_c5ae, __tree_node_d746,
    __tree_node_destructor_192d, __tree_node_destructor_1998, __tree_node_destructor_87ef, __tree_node_destructor_a254,
    __tree_node_destructor_b233, __tree_node_destructor_ca1a, __tree_node_destructor_dbac,
    __tree_node_shared_ptr_Worker_void_ptr,
};
use crate::src::d8::d8::{
    CheckMessageFromWorkerTask, CheckMessageFromWorkerTask_vtable, CleanUpWorkerTask, CleanUpWorkerTask_vtable,
    CompileSourceStream, CompileSourceStream_vtable, D8WasmAsyncResolvePromiseTask,
    D8WasmAsyncResolvePromiseTask_vtable, DummySourceStream, DummySourceStream_vtable, FileSourceStream,
    FileSourceStream_vtable, OnMessageFromWorkerTask, OnMessageFromWorkerTask_vtable, SerializationData,
    SerializationData_DataDeleter, SetTimeoutTask, SetTimeoutTask_vtable,
};
use crate::src::d8::d8_platforms::{
    DelayedTasksPlatform, DelayedTasksPlatform_DelayedIdleTask, DelayedTasksPlatform_DelayedIdleTask_vtable,
    DelayedTasksPlatform_DelayedJob, DelayedTasksPlatform_DelayedJob_vtable, DelayedTasksPlatform_DelayedTask,
    DelayedTasksPlatform_DelayedTask_vtable, DelayedTasksPlatform_vtable, PredictablePlatform,
    PredictablePlatform_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_D8WasmAsyncResolvePromiseTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CheckMessageFromWorkerTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CleanUpWorkerTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CompileSourceStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DelayedIdleTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DelayedJob {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DelayedTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DelayedTasksPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DummySourceStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FileSourceStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_OnMessageFromWorkerTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PredictablePlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SerializationData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SetTimeoutTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RandomNumberGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Channel {
    pub _empty: u8,
}

impl default_delete_IdleTask {
    #[inline]
    pub unsafe fn new_DelayedIdleTask_0(p1: default_delete_DelayedIdleTask) -> Self { Self { _empty: 0 } }
}

impl __Cr_default_delete_JobTask_d3782 {
    #[inline]
    pub unsafe fn new_DelayedJob_0(p1: default_delete_DelayedJob) -> Self { Self { _empty: 0 } }
}

impl __Cr_default_delete_Platform_f25d7 {
    #[inline]
    pub unsafe fn new_DelayedTasksPlatform_0(p1: default_delete_DelayedTasksPlatform) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_PredictablePlatform_0(p1: default_delete_PredictablePlatform) -> Self { Self { _empty: 0 } }
}

impl default_delete_ExternalSourceStream {
    #[inline]
    pub unsafe fn new_CompileSourceStream_0(p1: default_delete_CompileSourceStream) -> Self { Self { _empty: 0 } }
}

impl __Cr_default_delete_Task_7c2b3 {
    #[inline]
    pub unsafe fn new_D8WasmAsyncResolvePromiseTask_0(p1: default_delete_D8WasmAsyncResolvePromiseTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_CheckMessageFromWorkerTask_0(p1: default_delete_CheckMessageFromWorkerTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_CleanUpWorkerTask_0(p1: default_delete_CleanUpWorkerTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_DelayedTask_0(p1: default_delete_DelayedTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_OnMessageFromWorkerTask_0(p1: default_delete_OnMessageFromWorkerTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_SetTimeoutTask_0(p1: default_delete_SetTimeoutTask) -> Self { Self { _empty: 0 } }
}

impl default_delete_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut D8WasmAsyncResolvePromiseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const D8WasmAsyncResolvePromiseTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CheckMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CheckMessageFromWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CleanUpWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CleanUpWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CompileSourceStream {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CompileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompileSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DelayedIdleTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DelayedTasksPlatform_DelayedIdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedIdleTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DelayedJob {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DelayedTasksPlatform_DelayedJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedJob_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DelayedTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DelayedTasksPlatform_DelayedTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DelayedTasksPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DummySourceStream {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DummySourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DummySourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FileSourceStream {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FileSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut OnMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OnMessageFromWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PredictablePlatform {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PredictablePlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PredictablePlatform_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SerializationData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SerializationData) {
        if !__ptr.is_null() {
            SerializationData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_SetTimeoutTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SetTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SetTimeoutTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_RandomNumberGenerator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RandomNumberGenerator) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Channel {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut V8Inspector_Channel) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8Inspector_Channel_vtable)).delete)(__ptr);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2abc {
    pub __ptr_: *mut __hash_node_590e,
    pub __deleter_: __hash_node_destructor_cb20,
}

impl rt::Destroy for unique_ptr_2abc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2abc) { unique_ptr_2abc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b95d {
    pub __ptr_: *mut __hash_node_53bb,
    pub __deleter_: __hash_node_destructor_37af,
}

impl rt::Destroy for unique_ptr_b95d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b95d) { unique_ptr_b95d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9b41 {
    pub __ptr_: *mut __hash_node_b4a9,
    pub __deleter_: __hash_node_destructor_ef75,
}

impl rt::Destroy for unique_ptr_9b41 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9b41) { unique_ptr_9b41::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_28c0 {
    pub __ptr_: *mut __hash_node_e68e,
    pub __deleter_: __hash_node_destructor_83fd,
}

impl rt::Destroy for unique_ptr_28c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_28c0) { unique_ptr_28c0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e2e3 {
    pub __ptr_: *mut __hash_node_f514,
    pub __deleter_: __hash_node_destructor_c2f3,
}

impl rt::Destroy for unique_ptr_e2e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e2e3) { unique_ptr_e2e3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a01d {
    pub __ptr_: *mut __hash_node_shared_ptr_Worker_void_ptr,
    pub __deleter_: __hash_node_destructor_c543,
}

impl rt::Destroy for unique_ptr_a01d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a01d) { unique_ptr_a01d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4ffa {
    pub __ptr_: *mut __hash_node_DynamicImportData_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_38be,
}

impl rt::Destroy for unique_ptr_4ffa {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4ffa) { unique_ptr_4ffa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4622 {
    pub __ptr_: *mut __tree_node_be16,
    pub __deleter_: __tree_node_destructor_ca1a,
}

impl rt::Destroy for unique_ptr_4622 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4622) { unique_ptr_4622::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_474e {
    pub __ptr_: *mut __tree_node_87d6,
    pub __deleter_: __tree_node_destructor_1998,
}

impl rt::Destroy for unique_ptr_474e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_474e) { unique_ptr_474e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_60e4 {
    pub __ptr_: *mut __tree_node_6a53,
    pub __deleter_: __tree_node_destructor_192d,
}

impl rt::Destroy for unique_ptr_60e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_60e4) { unique_ptr_60e4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_24fd {
    pub __ptr_: *mut __tree_node_d746,
    pub __deleter_: __tree_node_destructor_dbac,
}

impl rt::Destroy for unique_ptr_24fd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_24fd) { unique_ptr_24fd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_996c {
    pub __ptr_: *mut __tree_node_60e9,
    pub __deleter_: __tree_node_destructor_87ef,
}

impl rt::Destroy for unique_ptr_996c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_996c) { unique_ptr_996c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1a9f {
    pub __ptr_: *mut __tree_node_c5ae,
    pub __deleter_: __tree_node_destructor_a254,
}

impl rt::Destroy for unique_ptr_1a9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1a9f) { unique_ptr_1a9f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4c1c {
    pub __ptr_: *mut __tree_node_shared_ptr_Worker_void_ptr,
    pub __deleter_: __tree_node_destructor_b233,
}

impl rt::Destroy for unique_ptr_4c1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4c1c) { unique_ptr_4c1c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_u8_DataDeleter {
    pub __ptr_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_D8WasmAsyncResolvePromiseTask {
    pub __ptr_: *mut D8WasmAsyncResolvePromiseTask,
}

impl rt::Destroy for unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_D8WasmAsyncResolvePromiseTask) {
        unique_ptr_D8WasmAsyncResolvePromiseTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AsyncContext_ptr_54d2 {
    pub __ptr_: *mut AsyncContext,
    pub __deleter_: __allocator_destructor_allocator_AsyncContext,
}

impl rt::Destroy for unique_ptr_AsyncContext_ptr_54d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncContext_ptr_54d2) { unique_ptr_AsyncContext_ptr_54d2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CheckMessageFromWorkerTask {
    pub __ptr_: *mut CheckMessageFromWorkerTask,
}

impl rt::Destroy for unique_ptr_CheckMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CheckMessageFromWorkerTask) {
        unique_ptr_CheckMessageFromWorkerTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CleanUpWorkerTask {
    pub __ptr_: *mut CleanUpWorkerTask,
}

impl rt::Destroy for unique_ptr_CleanUpWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CleanUpWorkerTask) { unique_ptr_CleanUpWorkerTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CompileSourceStream {
    pub __ptr_: *mut CompileSourceStream,
}

impl rt::Destroy for unique_ptr_CompileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompileSourceStream) { unique_ptr_CompileSourceStream::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DelayedTasksPlatform {
    pub __ptr_: *mut DelayedTasksPlatform,
}

impl rt::Destroy for unique_ptr_DelayedTasksPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedTasksPlatform) { unique_ptr_DelayedTasksPlatform::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DelayedIdleTask {
    pub __ptr_: *mut DelayedTasksPlatform_DelayedIdleTask,
}

impl rt::Destroy for unique_ptr_DelayedIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedIdleTask) { unique_ptr_DelayedIdleTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DelayedJob {
    pub __ptr_: *mut DelayedTasksPlatform_DelayedJob,
}

impl rt::Destroy for unique_ptr_DelayedJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedJob) { unique_ptr_DelayedJob::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DelayedTask {
    pub __ptr_: *mut DelayedTasksPlatform_DelayedTask,
}

impl rt::Destroy for unique_ptr_DelayedTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedTask) { unique_ptr_DelayedTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DummySourceStream {
    pub __ptr_: *mut DummySourceStream,
}

impl rt::Destroy for unique_ptr_DummySourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DummySourceStream) { unique_ptr_DummySourceStream::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FileSourceStream {
    pub __ptr_: *mut FileSourceStream,
}

impl rt::Destroy for unique_ptr_FileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FileSourceStream) { unique_ptr_FileSourceStream::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_OnMessageFromWorkerTask {
    pub __ptr_: *mut OnMessageFromWorkerTask,
}

impl rt::Destroy for unique_ptr_OnMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OnMessageFromWorkerTask) { unique_ptr_OnMessageFromWorkerTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PredictablePlatform {
    pub __ptr_: *mut PredictablePlatform,
}

impl rt::Destroy for unique_ptr_PredictablePlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PredictablePlatform) { unique_ptr_PredictablePlatform::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SerializationData {
    pub __ptr_: *mut SerializationData,
}

impl rt::Destroy for unique_ptr_SerializationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SerializationData) { unique_ptr_SerializationData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SetTimeoutTask {
    pub __ptr_: *mut SetTimeoutTask,
}

impl rt::Destroy for unique_ptr_SetTimeoutTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SetTimeoutTask) { unique_ptr_SetTimeoutTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RandomNumberGenerator {
    pub __ptr_: *mut RandomNumberGenerator,
}

impl rt::Destroy for unique_ptr_RandomNumberGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RandomNumberGenerator) { unique_ptr_RandomNumberGenerator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Channel {
    pub __ptr_: *mut V8Inspector_Channel,
}

impl unique_ptr_u8_DataDeleter {
    #[inline]
    pub unsafe fn new_DataDeleter_0() -> Self { Self { __ptr_: std::ptr::null_mut::<u8>() } }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn new_ffd7() -> Self { Self { __ptr_: std::ptr::null_mut::<CompileSourceStream>() } }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn new_1528() -> Self { Self { __ptr_: std::ptr::null_mut::<SerializationData>() } }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn new_b9c2() -> Self { Self { __ptr_: std::ptr::null_mut::<OS_MemoryMappedFile>() } }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn new_1b33() -> Self { Self { __ptr_: std::ptr::null_mut::<RandomNumberGenerator>() } }
}

impl __Cr_unique_ptr_TracingController_8df68 {
    #[inline]
    pub unsafe fn new_b1f6() -> Self { Self { __ptr_: std::ptr::null_mut::<TracingController>() } }
}

impl unique_ptr_Channel {
    #[inline]
    pub unsafe fn new_default_delete_Channel_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<V8Inspector_Channel>() }
    }
}

impl unique_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn new_f754() -> Self { Self { __ptr_: std::ptr::null_mut::<V8InspectorSession>() } }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn new_1875(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<SerializationData>() } }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn new_3b89(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<OS_MemoryMappedFile>() } }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn new_cdb8(__p: *mut D8WasmAsyncResolvePromiseTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn new_e41f(__p: *mut CheckMessageFromWorkerTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn new_d6a3(__p: *mut CleanUpWorkerTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn new_6b0c(__p: *mut DelayedTasksPlatform) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn new_default_delete_DelayedIdleTask_0(__p: *mut DelayedTasksPlatform_DelayedIdleTask) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn new_default_delete_DelayedJob_0(__p: *mut DelayedTasksPlatform_DelayedJob) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn new_default_delete_DelayedTask_0(__p: *mut DelayedTasksPlatform_DelayedTask) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_DummySourceStream {
    #[inline]
    pub unsafe fn new_7f89(__p: *mut DummySourceStream) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn new_f745(__p: *mut FileSourceStream) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn new_5180(__p: *mut OnMessageFromWorkerTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn new_3f9b(__p: *mut PredictablePlatform) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn new_default_delete_SetTimeoutTask_0(__p: *mut SetTimeoutTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn new_2dd7(__p: *mut RandomNumberGenerator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn new_5b71(__p: *mut __hash_node_590e, __d: __hash_node_destructor_cb20) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn new_e6eb(__p: *mut __hash_node_459f, __d: __hash_node_destructor_a84b) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn new_1cc9(__p: *mut __hash_node_53bb, __d: __hash_node_destructor_37af) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn new_3243(__p: *mut __hash_node_b4a9, __d: __hash_node_destructor_ef75) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn new_a261(__p: *mut __hash_node_e68e, __d: __hash_node_destructor_83fd) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn new_2db9(__p: *mut __hash_node_f514, __d: __hash_node_destructor_c2f3) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn new_c8ce(__p: *mut __hash_node_shared_ptr_Worker_void_ptr, __d: __hash_node_destructor_c543) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn new_2f9e(
        __p: *mut __hash_node_DynamicImportData_ptr_void_ptr,
        __d: __hash_node_destructor_38be,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn new_0ecd(__p: *mut __tree_node_be16, __d: __tree_node_destructor_ca1a) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn new_45de(__p: *mut __tree_node_87d6, __d: __tree_node_destructor_1998) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn new_5ef4(__p: *mut __tree_node_6a53, __d: __tree_node_destructor_192d) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn new_348a(__p: *mut __tree_node_d746, __d: __tree_node_destructor_dbac) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn new_e3bc(__p: *mut __tree_node_60e9, __d: __tree_node_destructor_87ef) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn new_5606(__p: *mut __tree_node_c5ae, __d: __tree_node_destructor_a254) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn new_33f8(__p: *mut __tree_node_shared_ptr_Worker_void_ptr, __d: __tree_node_destructor_b233) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_AsyncContext_ptr_54d2 {
    #[inline]
    pub unsafe fn new_d89c(__p: *mut AsyncContext, __d: __allocator_destructor_allocator_AsyncContext) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_IdleTask {
    #[inline]
    pub unsafe fn new_DelayedIdleTask_7cb8(__u: *mut unique_ptr_DelayedIdleTask) -> Self {
        let this = Self { __ptr_: unique_ptr_DelayedIdleTask::release(__u) as *mut IdleTask };
        _ = default_delete_IdleTask::new_DelayedIdleTask_0(*unique_ptr_DelayedIdleTask::get_deleter(__u));
        this
    }
}

impl __Cr_unique_ptr_JobTask_1a2db {
    #[inline]
    pub unsafe fn new_DelayedJob_2977(__u: *mut unique_ptr_DelayedJob) -> Self {
        let this = Self { __ptr_: unique_ptr_DelayedJob::release(__u) as *mut JobTask };
        _ = __Cr_default_delete_JobTask_d3782::new_DelayedJob_0(*unique_ptr_DelayedJob::get_deleter(__u));
        this
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn new_8ad6(__u: *mut unique_ptr_DelayedTasksPlatform) -> Self {
        let this = Self { __ptr_: unique_ptr_DelayedTasksPlatform::release(__u) as *mut Platform };
        _ = __Cr_default_delete_Platform_f25d7::new_DelayedTasksPlatform_0(
            *unique_ptr_DelayedTasksPlatform::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ac61(__u: *mut unique_ptr_PredictablePlatform) -> Self {
        let this = Self { __ptr_: unique_ptr_PredictablePlatform::release(__u) as *mut Platform };
        _ = __Cr_default_delete_Platform_f25d7::new_PredictablePlatform_0(
            *unique_ptr_PredictablePlatform::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_ExternalSourceStream {
    #[inline]
    pub unsafe fn new_905a(__u: *mut unique_ptr_CompileSourceStream) -> Self {
        let this =
            Self { __ptr_: unique_ptr_CompileSourceStream::release(__u) as *mut ScriptCompiler_ExternalSourceStream };
        _ = default_delete_ExternalSourceStream::new_CompileSourceStream_0(
            *unique_ptr_CompileSourceStream::get_deleter(__u),
        );
        this
    }
}

impl __Cr_unique_ptr_Task_abff1 {
    #[inline]
    pub unsafe fn new_ba93(__u: *mut unique_ptr_D8WasmAsyncResolvePromiseTask) -> Self {
        let this = Self { __ptr_: unique_ptr_D8WasmAsyncResolvePromiseTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_D8WasmAsyncResolvePromiseTask_0(
            *unique_ptr_D8WasmAsyncResolvePromiseTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_49fd(__u: *mut unique_ptr_CheckMessageFromWorkerTask) -> Self {
        let this = Self { __ptr_: unique_ptr_CheckMessageFromWorkerTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_CheckMessageFromWorkerTask_0(
            *unique_ptr_CheckMessageFromWorkerTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_dc5c(__u: *mut unique_ptr_CleanUpWorkerTask) -> Self {
        let this = Self { __ptr_: unique_ptr_CleanUpWorkerTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_CleanUpWorkerTask_0(*unique_ptr_CleanUpWorkerTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_DelayedTask_293a(__u: *mut unique_ptr_DelayedTask) -> Self {
        let this = Self { __ptr_: unique_ptr_DelayedTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_DelayedTask_0(*unique_ptr_DelayedTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a034(__u: *mut unique_ptr_OnMessageFromWorkerTask) -> Self {
        let this = Self { __ptr_: unique_ptr_OnMessageFromWorkerTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_OnMessageFromWorkerTask_0(
            *unique_ptr_OnMessageFromWorkerTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_SetTimeoutTask_4113(__u: *mut unique_ptr_SetTimeoutTask) -> Self {
        let this = Self { __ptr_: unique_ptr_SetTimeoutTask::release(__u) as *mut Task };
        _ = __Cr_default_delete_Task_7c2b3::new_SetTimeoutTask_0(*unique_ptr_SetTimeoutTask::get_deleter(__u));
        this
    }
}

impl unique_ptr_CachedData {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl __Cr_unique_ptr_TracingController_8df68 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn op_assign_15bb(this: *mut Self, __u: *mut unique_ptr_DummySourceStream) -> *mut Self {
        Self::reset(this, unique_ptr_DummySourceStream::release(__u) as *mut CompileSourceStream);
        this
    }

    #[inline]
    pub unsafe fn op_assign_FileSourceStream_e074(this: *mut Self, __u: *mut unique_ptr_FileSourceStream) -> *mut Self {
        Self::reset(this, unique_ptr_FileSourceStream::release(__u) as *mut CompileSourceStream);
        this
    }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_590e>()); }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_53bb>()); }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_b4a9>()); }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_e68e>()); }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_f514>()); }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_shared_ptr_Worker_void_ptr>());
    }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_DynamicImportData_ptr_void_ptr>());
    }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_be16>()); }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_87d6>()); }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_6a53>()); }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_d746>()); }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_60e9>()); }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_c5ae>()); }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node_shared_ptr_Worker_void_ptr>());
    }
}

impl unique_ptr_u8_DataDeleter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<u8>()); }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<D8WasmAsyncResolvePromiseTask>()); }
}

impl unique_ptr_AsyncContext_ptr_54d2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AsyncContext>()); }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CheckMessageFromWorkerTask>()); }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CleanUpWorkerTask>()); }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CompileSourceStream>()); }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DelayedTasksPlatform>()); }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedIdleTask>());
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedJob>()); }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedTask>()); }
}

impl unique_ptr_DummySourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DummySourceStream>()); }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FileSourceStream>()); }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<OnMessageFromWorkerTask>()); }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PredictablePlatform>()); }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SerializationData>()); }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SetTimeoutTask>()); }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RandomNumberGenerator>()); }
}

impl unique_ptr_Channel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<V8Inspector_Channel>()); }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn op_deref_f4c9(this: *const Self) -> *mut __hash_node_590e { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn op_deref_4097(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn op_deref_1c0c(this: *const Self) -> *mut __hash_node_53bb { (*this).__ptr_ }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn op_deref_1174(this: *const Self) -> *mut __hash_node_b4a9 { (*this).__ptr_ }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn op_deref_11d5(this: *const Self) -> *mut __hash_node_e68e { (*this).__ptr_ }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn op_deref_47f7(this: *const Self) -> *mut __hash_node_f514 { (*this).__ptr_ }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn op_deref_c8ba(this: *const Self) -> *mut __hash_node_shared_ptr_Worker_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn op_deref_2bdc(this: *const Self) -> *mut __hash_node_DynamicImportData_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn op_deref_3b5b(this: *const Self) -> *mut __tree_node_be16 { (*this).__ptr_ }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn op_deref_7d9b(this: *const Self) -> *mut __tree_node_87d6 { (*this).__ptr_ }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn op_deref_043e(this: *const Self) -> *mut __tree_node_6a53 { (*this).__ptr_ }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn op_deref_70f3(this: *const Self) -> *mut __tree_node_d746 { (*this).__ptr_ }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn op_deref_1d1a(this: *const Self) -> *mut __tree_node_60e9 { (*this).__ptr_ }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn op_deref_7f01(this: *const Self) -> *mut __tree_node_c5ae { (*this).__ptr_ }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn op_deref_d993(this: *const Self) -> *mut __tree_node_shared_ptr_Worker_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_590e { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_66d0c(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_53bb { (*this).__ptr_ }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_b4a9 { (*this).__ptr_ }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_e68e { (*this).__ptr_ }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_f514 { (*this).__ptr_ }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_shared_ptr_Worker_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_DynamicImportData_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FileSourceStream { self.__ptr_ }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut SerializationData { self.__ptr_ }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut RandomNumberGenerator { self.__ptr_ }
}

impl __Cr_unique_ptr_TracingController_8df68 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TracingController { self.__ptr_ }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_590e { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_get_const_d1ad0(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_53bb { (*this).__ptr_ }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_b4a9 { (*this).__ptr_ }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_e68e { (*this).__ptr_ }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_f514 { (*this).__ptr_ }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_shared_ptr_Worker_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_DynamicImportData_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_be16 { (*this).__ptr_ }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_87d6 { (*this).__ptr_ }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_6a53 { (*this).__ptr_ }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_d746 { (*this).__ptr_ }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_60e9 { (*this).__ptr_ }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_c5ae { (*this).__ptr_ }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_shared_ptr_Worker_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_u8_DataDeleter {
    #[inline]
    pub unsafe fn get(self) -> *mut u8 { self.__ptr_ }
}

impl unique_ptr_AsyncContext_ptr_54d2 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut AsyncContext { (*this).__ptr_ }
}

impl unique_ptr_Channel {
    #[inline]
    pub unsafe fn get(self) -> *mut V8Inspector_Channel { self.__ptr_ }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_cb20 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_21f25(this: *mut Self) -> *mut __hash_node_destructor_a84b {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_37af { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_ef75 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_83fd { &raw mut (*this).__deleter_ }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_c2f3 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_c543 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_38be { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_ca1a { &raw mut (*this).__deleter_ }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_1998 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_192d { &raw mut (*this).__deleter_ }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_dbac { &raw mut (*this).__deleter_ }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_87ef { &raw mut (*this).__deleter_ }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_a254 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_b233 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_D8WasmAsyncResolvePromiseTask {
        this as *mut default_delete_D8WasmAsyncResolvePromiseTask
    }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CheckMessageFromWorkerTask {
        this as *mut default_delete_CheckMessageFromWorkerTask
    }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CleanUpWorkerTask {
        this as *mut default_delete_CleanUpWorkerTask
    }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CompileSourceStream {
        this as *mut default_delete_CompileSourceStream
    }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DelayedTasksPlatform {
        this as *mut default_delete_DelayedTasksPlatform
    }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DelayedIdleTask {
        this as *mut default_delete_DelayedIdleTask
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DelayedJob {
        this as *mut default_delete_DelayedJob
    }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DelayedTask {
        this as *mut default_delete_DelayedTask
    }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_OnMessageFromWorkerTask {
        this as *mut default_delete_OnMessageFromWorkerTask
    }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __Cr_default_delete_Platform_f25d7 {
        this as *mut __Cr_default_delete_Platform_f25d7
    }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PredictablePlatform {
        this as *mut default_delete_PredictablePlatform
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SerializationData {
        this as *mut default_delete_SerializationData
    }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SetTimeoutTask {
        this as *mut default_delete_SetTimeoutTask
    }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_MemoryMappedFile {
        this as *mut default_delete_MemoryMappedFile
    }
}

impl unique_ptr_ScriptStreamingTask {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_590e {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_590e>();
        t
    }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_release_707f8(this: *mut Self) -> *mut __hash_node_459f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_459f>();
        t
    }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_53bb {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_53bb>();
        t
    }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_b4a9 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_b4a9>();
        t
    }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_e68e {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_e68e>();
        t
    }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_f514 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_f514>();
        t
    }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_shared_ptr_Worker_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_shared_ptr_Worker_void_ptr>();
        t
    }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_DynamicImportData_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_DynamicImportData_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_be16 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_be16>();
        t
    }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_87d6 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_87d6>();
        t
    }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_6a53 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_6a53>();
        t
    }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_d746 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_d746>();
        t
    }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_60e9 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_60e9>();
        t
    }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_c5ae {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_c5ae>();
        t
    }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_shared_ptr_Worker_void_ptr>();
        t
    }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut D8WasmAsyncResolvePromiseTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<D8WasmAsyncResolvePromiseTask>();
        t
    }
}

impl unique_ptr_AsyncContext_ptr_54d2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AsyncContext {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AsyncContext>();
        t
    }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CheckMessageFromWorkerTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CheckMessageFromWorkerTask>();
        t
    }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CleanUpWorkerTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CleanUpWorkerTask>();
        t
    }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CompileSourceStream {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CompileSourceStream>();
        t
    }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DelayedTasksPlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform>();
        t
    }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DelayedTasksPlatform_DelayedIdleTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform_DelayedIdleTask>();
        t
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DelayedTasksPlatform_DelayedJob {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform_DelayedJob>();
        t
    }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DelayedTasksPlatform_DelayedTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform_DelayedTask>();
        t
    }
}

impl unique_ptr_DummySourceStream {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DummySourceStream {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DummySourceStream>();
        t
    }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FileSourceStream {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FileSourceStream>();
        t
    }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut OnMessageFromWorkerTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<OnMessageFromWorkerTask>();
        t
    }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PredictablePlatform {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PredictablePlatform>();
        t
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SerializationData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SerializationData>();
        t
    }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SetTimeoutTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SetTimeoutTask>();
        t
    }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RandomNumberGenerator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RandomNumberGenerator>();
        t
    }
}

impl unique_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut V8InspectorSession {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<V8InspectorSession>();
        t
    }
}

impl unique_ptr_2abc {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_590e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_cb20::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b95d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_53bb) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_37af::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_b4a9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_ef75::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_28c0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_e68e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_83fd::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_e2e3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_f514) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_c2f3::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a01d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_shared_ptr_Worker_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_c543::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4ffa {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_DynamicImportData_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_38be::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4622 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_be16) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_ca1a::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_474e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_87d6) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_1998::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_6a53) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_192d::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_d746) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_dbac::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_996c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_60e9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_87ef::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1a9f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_c5ae) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_a254::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4c1c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_shared_ptr_Worker_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_b233::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_u8_DataDeleter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const SerializationData_DataDeleter)).call(tmp);
        }
    }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut D8WasmAsyncResolvePromiseTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_D8WasmAsyncResolvePromiseTask)).call(tmp);
        }
    }
}

impl unique_ptr_AsyncContext_ptr_54d2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AsyncContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_AsyncContext::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CheckMessageFromWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CheckMessageFromWorkerTask)).call(tmp);
        }
    }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CleanUpWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CleanUpWorkerTask)).call(tmp);
        }
    }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CompileSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CompileSourceStream)).call(tmp);
        }
    }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DelayedTasksPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DelayedTasksPlatform)).call(tmp);
        }
    }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedIdleTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DelayedIdleTask)).call(tmp);
        }
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DelayedJob)).call(tmp);
        }
    }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DelayedTask)).call(tmp);
        }
    }
}

impl unique_ptr_DummySourceStream {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DummySourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DummySourceStream)).call(tmp);
        }
    }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FileSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FileSourceStream)).call(tmp);
        }
    }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut OnMessageFromWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_OnMessageFromWorkerTask)).call(tmp);
        }
    }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PredictablePlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PredictablePlatform)).call(tmp);
        }
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SerializationData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SerializationData)).call(tmp);
        }
    }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SetTimeoutTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SetTimeoutTask)).call(tmp);
        }
    }
}

impl unique_ptr_RandomNumberGenerator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RandomNumberGenerator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RandomNumberGenerator)).call(tmp);
        }
    }
}

impl unique_ptr_Channel {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut V8Inspector_Channel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Channel)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_37bb(self, p1: *mut *mut __hash_node_base_779f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_6e7a(self, p1: *mut *mut __hash_node_base_db03, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_cf47(self, p1: *mut *mut __hash_node_base_aa4e, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_fc17(self, p1: *mut *mut __hash_node_base_327d, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_42d4(self, p1: *mut *mut __hash_node_base_683f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_f2fb(self, p1: *mut *mut __hash_node_base_0b61, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_9ac3(self, p1: *mut *mut __hash_node_base_5a7b, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_6c6f(self, p1: *mut *mut __hash_node_base_256c, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_55a1 {
    pub __ptr_: *mut *mut __hash_node_base_779f,
    pub __deleter_: __bucket_list_deallocator_cd25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6688 {
    pub __ptr_: *mut *mut __hash_node_base_aa4e,
    pub __deleter_: __bucket_list_deallocator_6448,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0bc8 {
    pub __ptr_: *mut *mut __hash_node_base_327d,
    pub __deleter_: __bucket_list_deallocator_9938,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8bbe {
    pub __ptr_: *mut *mut __hash_node_base_683f,
    pub __deleter_: __bucket_list_deallocator_65b0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6871 {
    pub __ptr_: *mut *mut __hash_node_base_0b61,
    pub __deleter_: __bucket_list_deallocator_83c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b4c7 {
    pub __ptr_: *mut *mut __hash_node_base_5a7b,
    pub __deleter_: __bucket_list_deallocator_f82e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_43de {
    pub __ptr_: *mut *mut __hash_node_base_256c,
    pub __deleter_: __bucket_list_deallocator_c306,
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn new_c469() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_779f>(),
            __deleter_: __bucket_list_deallocator_cd25::new(),
        }
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn new_bc52() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_db03>(),
            __deleter_: __bucket_list_deallocator_fb24::__Cr_new_42c83(),
        }
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn new_c8cc() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_aa4e>(),
            __deleter_: __bucket_list_deallocator_6448::new(),
        }
    }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn new_4a0b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_683f>(),
            __deleter_: __bucket_list_deallocator_65b0::new(),
        }
    }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn new_94bb() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_0b61>(),
            __deleter_: __bucket_list_deallocator_83c1::new(),
        }
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn new_4f4b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_5a7b>(),
            __deleter_: __bucket_list_deallocator_f82e::new(),
        }
    }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn new_50ed() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_256c>(),
            __deleter_: __bucket_list_deallocator_c306::new(),
        }
    }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn new_4549(p1: *mut rt::c_void, __deleter: *mut __bucket_list_deallocator_9938) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_327d>(),
            __deleter_: __bucket_list_deallocator_9938::new___bucket_list_deallocator_9938_ref(__deleter),
        }
    }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_779f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_37bb(__to_address_19ff((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_1f656(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_db03 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_6e7a(__to_address_0707((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_aa4e {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_cf47(__to_address_f670((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_327d {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_fc17(__to_address_2a7b((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_683f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_42d4(__to_address_7538((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_0b61 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_f2fb(__to_address_89af((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_5a7b {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_9ac3(__to_address_0464((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_256c {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_6c6f(__to_address_8beb((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_cd25 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_19d6a(this: *mut Self) -> *mut __bucket_list_deallocator_fb24 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_6448 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_9938 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_65b0 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_83c1 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_f82e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_c306 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_cd25 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_38537(this: *const Self) -> *const __bucket_list_deallocator_fb24 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_6448 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_9938 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_65b0 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_83c1 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_f82e {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_c306 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut __hash_node_base_5a7b {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_5a7b>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn reset_990b(this: *mut Self, __ptr: *mut *mut __hash_node_base_779f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_cd25::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn reset_e98b(this: *mut Self, __ptr: *mut *mut __hash_node_base_db03) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_fb24::__Cr_call___hash_node_base_db03_ptr_ptr_e73d2(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn reset_623e(this: *mut Self, __ptr: *mut *mut __hash_node_base_aa4e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_6448::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn reset_7c3d(this: *mut Self, __ptr: *mut *mut __hash_node_base_327d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_9938::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn reset_97b7(this: *mut Self, __ptr: *mut *mut __hash_node_base_683f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_65b0::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn reset_9640(this: *mut Self, __ptr: *mut *mut __hash_node_base_0b61) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_83c1::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn reset_2866(this: *mut Self, __ptr: *mut *mut __hash_node_base_5a7b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_f82e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn reset_6ea9(this: *mut Self, __ptr: *mut *mut __hash_node_base_256c) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_c306::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_55a1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_779f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_cd25::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6688 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_aa4e>();
        if !tmp.is_null() {
            __bucket_list_deallocator_6448::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0bc8 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_327d>();
        if !tmp.is_null() {
            __bucket_list_deallocator_9938::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8bbe {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_683f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_65b0::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6871 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_0b61>();
        if !tmp.is_null() {
            __bucket_list_deallocator_83c1::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b4c7 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_5a7b>();
        if !tmp.is_null() {
            __bucket_list_deallocator_f82e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_43de {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_256c>();
        if !tmp.is_null() {
            __bucket_list_deallocator_c306::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_8d4f(
    __args: *mut Isolate,
    __args_2: Local_Context,
    __args_3: Local_Resolver,
    __args_4: Local_Value,
    __args_5: WasmAsyncSuccess,
) -> unique_ptr_D8WasmAsyncResolvePromiseTask {
    unique_ptr_D8WasmAsyncResolvePromiseTask::new_cdb8(rt::new_at(
        rt::operator_new(size_of::<D8WasmAsyncResolvePromiseTask>()) as *mut D8WasmAsyncResolvePromiseTask,
        D8WasmAsyncResolvePromiseTask::new(__args, __args_2, __args_3, __args_4, __args_5),
    ))
}

#[inline]
pub unsafe fn make_unique_29ac(
    __args: *mut Isolate,
    __args_2: *mut shared_ptr_Worker,
) -> unique_ptr_CheckMessageFromWorkerTask {
    unique_ptr_CheckMessageFromWorkerTask::new_e41f(rt::new_at(
        rt::operator_new(size_of::<CheckMessageFromWorkerTask>()) as *mut CheckMessageFromWorkerTask,
        CheckMessageFromWorkerTask::new(__args, shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_848e(__args: *mut Isolate, __args_2: *mut shared_ptr_Worker) -> unique_ptr_CleanUpWorkerTask {
    unique_ptr_CleanUpWorkerTask::new_d6a3(rt::new_at(
        rt::operator_new(size_of::<CleanUpWorkerTask>()) as *mut CleanUpWorkerTask,
        CleanUpWorkerTask::new(__args, shared_ptr_Worker::__Cr_new_shared_ptr_Worker_ref_850fd(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_42d5(__args: *mut __Cr_unique_ptr_Platform_41566) -> unique_ptr_DelayedTasksPlatform {
    let p_1 = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::ctor(p_1, __Cr_unique_ptr_Platform_41566::new(__args));
    unique_ptr_DelayedTasksPlatform::new_6b0c(p_1)
}

#[inline]
pub unsafe fn make_unique_cc9f(
    __args: *mut __Cr_unique_ptr_Platform_41566,
    __args_2: *mut isize,
) -> unique_ptr_DelayedTasksPlatform {
    let p_1 = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::ctor_isize(p_1, __Cr_unique_ptr_Platform_41566::new(__args), *__args_2);
    unique_ptr_DelayedTasksPlatform::new_6b0c(p_1)
}

#[inline]
pub unsafe fn make_unique_DelayedIdleTask_f93f(
    __args: *mut unique_ptr_IdleTask,
    __args_2: *mut i32,
) -> unique_ptr_DelayedIdleTask {
    unique_ptr_DelayedIdleTask::new_default_delete_DelayedIdleTask_0(rt::new_at(
        rt::operator_new(size_of::<DelayedTasksPlatform_DelayedIdleTask>())
            as *mut DelayedTasksPlatform_DelayedIdleTask,
        DelayedTasksPlatform_DelayedIdleTask::new(unique_ptr_IdleTask::new(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_DelayedJob_757c(
    __args: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_2: *mut i32,
) -> unique_ptr_DelayedJob {
    unique_ptr_DelayedJob::new_default_delete_DelayedJob_0(rt::new_at(
        rt::operator_new(size_of::<DelayedTasksPlatform_DelayedJob>()) as *mut DelayedTasksPlatform_DelayedJob,
        DelayedTasksPlatform_DelayedJob::new(__Cr_unique_ptr_JobTask_1a2db::new(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_DelayedTask_1995(
    __args: *mut __Cr_unique_ptr_Task_abff1,
    __args_2: *mut i32,
) -> unique_ptr_DelayedTask {
    unique_ptr_DelayedTask::new_default_delete_DelayedTask_0(rt::new_at(
        rt::operator_new(size_of::<DelayedTasksPlatform_DelayedTask>()) as *mut DelayedTasksPlatform_DelayedTask,
        DelayedTasksPlatform_DelayedTask::new(__Cr_unique_ptr_Task_abff1::new(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_7533(__args: *mut Isolate, __args_2: Local_String_) -> unique_ptr_DummySourceStream {
    let p_1 = rt::operator_new(size_of::<DummySourceStream>()) as *mut DummySourceStream;
    DummySourceStream::ctor(p_1, __args, __args_2);
    unique_ptr_DummySourceStream::new_7f89(p_1)
}

#[inline]
pub unsafe fn make_unique_FileSourceStream_ce65(
    __args: *mut Isolate,
    __args_2: *const i8,
) -> unique_ptr_FileSourceStream {
    let p_1 = rt::operator_new(size_of::<FileSourceStream>()) as *mut FileSourceStream;
    FileSourceStream::ctor(p_1, __args, __args_2);
    unique_ptr_FileSourceStream::new_f745(p_1)
}

#[inline]
pub unsafe fn make_unique_bc28(
    __args: *mut Isolate,
    __args_2: Local_Context,
    __args_3: Local_Function,
    __args_4: *mut unique_ptr_SerializationData,
) -> unique_ptr_OnMessageFromWorkerTask {
    unique_ptr_OnMessageFromWorkerTask::new_5180(rt::new_at(
        rt::operator_new(size_of::<OnMessageFromWorkerTask>()) as *mut OnMessageFromWorkerTask,
        OnMessageFromWorkerTask::new(
            __args,
            __args_2,
            Local_Value::new_Function(__args_3),
            unique_ptr_SerializationData::new(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_b41d(__args: *mut __Cr_unique_ptr_Platform_41566) -> unique_ptr_PredictablePlatform {
    unique_ptr_PredictablePlatform::new_3f9b(rt::new_at(
        rt::operator_new(size_of::<PredictablePlatform>()) as *mut PredictablePlatform,
        PredictablePlatform::new(__Cr_unique_ptr_Platform_41566::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_SetTimeoutTask_8983(
    __args: *mut Isolate,
    __args_2: Local_Context,
    __args_3: Local_Function,
) -> unique_ptr_SetTimeoutTask {
    unique_ptr_SetTimeoutTask::new_default_delete_SetTimeoutTask_0(rt::new_at(
        rt::operator_new(size_of::<SetTimeoutTask>()) as *mut SetTimeoutTask,
        SetTimeoutTask::new(__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_RandomNumberGenerator_0() -> unique_ptr_RandomNumberGenerator {
    let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::ctor(p_1);
    unique_ptr_RandomNumberGenerator::new_2dd7(p_1)
}

#[inline]
pub unsafe fn make_unique_30c3(__args: isize) -> unique_ptr_RandomNumberGenerator {
    let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::ctor_isize(p_1, __args);
    unique_ptr_RandomNumberGenerator::new_2dd7(p_1)
}

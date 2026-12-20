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

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{V8Inspector_Channel, V8Inspector_Channel_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::__memory::allocator::{allocator, allocator_1706, allocator_6ad8, allocator_c5a5};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_1a9f_01a9f, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_4622_94622,
    __Cr_unique_ptr_4ffa_a4ffa, __Cr_unique_ptr_996c_f996c, __Cr_unique_ptr_DummySourceStream_39059,
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_SetTimeoutTask_28c8b,
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_8df68, __Cr_unique_ptr_b95d_cb95d, unique_ptr_24fd,
    unique_ptr_28c0, unique_ptr_2abc, unique_ptr_474e, unique_ptr_4c1c, unique_ptr_60e4, unique_ptr_9b41,
    unique_ptr_AsyncContext_ptr_54d2, unique_ptr_CachedData, unique_ptr_Channel, unique_ptr_CheckMessageFromWorkerTask,
    unique_ptr_CleanUpWorkerTask, unique_ptr_CompileSourceStream, unique_ptr_D8WasmAsyncResolvePromiseTask,
    unique_ptr_DelayedIdleTask, unique_ptr_DelayedJob, unique_ptr_DelayedTask, unique_ptr_DelayedTasksPlatform,
    unique_ptr_FileSourceStream, unique_ptr_IdleTask, unique_ptr_MemoryMappedFile, unique_ptr_OnMessageFromWorkerTask,
    unique_ptr_PredictablePlatform, unique_ptr_RandomNumberGenerator, unique_ptr_SerializationData,
    unique_ptr_V8InspectorSession, unique_ptr_a01d, unique_ptr_e2e3,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_c5ae, __tree_node_destructor};
use crate::lib::__utility::pair::{pair_const_Global_Module_string, pair_ef31, pair_f574};
use crate::opaque::{__hash_value_type_Global_Module_string, __value_type_1711, __value_type_4569};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::d8::{
    CheckMessageFromWorkerTask, CheckMessageFromWorkerTask_vtable, CleanUpWorkerTask, CleanUpWorkerTask_vtable,
    CompileSourceStream, CompileSourceStream_vtable, D8WasmAsyncResolvePromiseTask,
    D8WasmAsyncResolvePromiseTask_vtable, DummySourceStream, DummySourceStream_vtable, FileSourceStream,
    FileSourceStream_vtable, OnMessageFromWorkerTask, OnMessageFromWorkerTask_vtable, SerializationData,
    SerializationData_DataDeleter, SetTimeoutTask, SetTimeoutTask_vtable, Worker,
};
use crate::src::d8::d8_platforms::{
    DelayedTasksPlatform, DelayedTasksPlatform_DelayedIdleTask, DelayedTasksPlatform_DelayedIdleTask_vtable,
    DelayedTasksPlatform_DelayedJob, DelayedTasksPlatform_DelayedJob_vtable, DelayedTasksPlatform_DelayedTask,
    DelayedTasksPlatform_DelayedTask_vtable, DelayedTasksPlatform_vtable, PredictablePlatform,
    PredictablePlatform_vtable,
};

impl __Cr_default_delete_b7b17<D8WasmAsyncResolvePromiseTask> {
    #[inline]
    pub unsafe fn call_D8WasmAsyncResolvePromiseTask_ptr(self, __ptr: *mut D8WasmAsyncResolvePromiseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const D8WasmAsyncResolvePromiseTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CheckMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call_CheckMessageFromWorkerTask_ptr(self, __ptr: *mut CheckMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CheckMessageFromWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CleanUpWorkerTask> {
    #[inline]
    pub unsafe fn call_CleanUpWorkerTask_ptr(self, __ptr: *mut CleanUpWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CleanUpWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CompileSourceStream> {
    #[inline]
    pub unsafe fn call_CompileSourceStream_ptr(self, __ptr: *mut CompileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompileSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DelayedTasksPlatform_DelayedIdleTask> {
    #[inline]
    pub unsafe fn call_DelayedIdleTask_ptr(self, __ptr: *mut DelayedTasksPlatform_DelayedIdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedIdleTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DelayedTasksPlatform_DelayedJob> {
    #[inline]
    pub unsafe fn call_DelayedJob_ptr(self, __ptr: *mut DelayedTasksPlatform_DelayedJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedJob_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DelayedTasksPlatform_DelayedTask> {
    #[inline]
    pub unsafe fn call_DelayedTask_ptr(self, __ptr: *mut DelayedTasksPlatform_DelayedTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_DelayedTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DelayedTasksPlatform> {
    #[inline]
    pub unsafe fn call_DelayedTasksPlatform_ptr(self, __ptr: *mut DelayedTasksPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedTasksPlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DummySourceStream> {
    #[inline]
    pub unsafe fn __Cr_call_DummySourceStream_ptr_const_e8ca2(self, __ptr: *mut DummySourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DummySourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FileSourceStream> {
    #[inline]
    pub unsafe fn call_FileSourceStream_ptr(self, __ptr: *mut FileSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FileSourceStream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<OnMessageFromWorkerTask> {
    #[inline]
    pub unsafe fn call_OnMessageFromWorkerTask_ptr(self, __ptr: *mut OnMessageFromWorkerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OnMessageFromWorkerTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PredictablePlatform> {
    #[inline]
    pub unsafe fn call_PredictablePlatform_ptr(self, __ptr: *mut PredictablePlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PredictablePlatform_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SerializationData> {
    #[inline]
    pub unsafe fn call_SerializationData_ptr(self, __ptr: *mut SerializationData) {
        if !__ptr.is_null() {
            SerializationData::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<SetTimeoutTask> {
    #[inline]
    pub unsafe fn __Cr_call_SetTimeoutTask_ptr_const_206e5(self, __ptr: *mut SetTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SetTimeoutTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<V8Inspector_Channel> {
    #[inline]
    pub unsafe fn call_Channel_ptr(self, __ptr: *mut V8Inspector_Channel) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8Inspector_Channel_vtable)).delete)(__ptr);
        }
    }
}

impl rt::Destroy for unique_ptr_2abc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2abc) { unique_ptr_2abc::__Cr_dtor_b6919(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b95d_cb95d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b95d_cb95d) { __Cr_unique_ptr_b95d_cb95d::__Cr_dtor_b6919(this) }
}

impl rt::Destroy for unique_ptr_9b41 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9b41) { unique_ptr_9b41::__Cr_dtor_1acf7(this) }
}

impl rt::Destroy for unique_ptr_28c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_28c0) { unique_ptr_28c0::__Cr_dtor_f65f1(this) }
}

impl rt::Destroy for unique_ptr_e2e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e2e3) { unique_ptr_e2e3::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for unique_ptr_a01d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a01d) { unique_ptr_a01d::__Cr_dtor_c5ae3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4ffa_a4ffa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4ffa_a4ffa) { __Cr_unique_ptr_4ffa_a4ffa::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4622_94622 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4622_94622) { __Cr_unique_ptr_4622_94622::__Cr_dtor_b155b(this) }
}

impl rt::Destroy for unique_ptr_474e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_474e) { unique_ptr_474e::__Cr_dtor_b155b(this) }
}

impl rt::Destroy for unique_ptr_60e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_60e4) { unique_ptr_60e4::__Cr_dtor_1b608(this) }
}

impl rt::Destroy for unique_ptr_24fd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_24fd) { unique_ptr_24fd::__Cr_dtor_f5cae(this) }
}

impl rt::Destroy for __Cr_unique_ptr_996c_f996c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_996c_f996c) { __Cr_unique_ptr_996c_f996c::__Cr_dtor_c1fd1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_1a9f_01a9f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_1a9f_01a9f) { __Cr_unique_ptr_1a9f_01a9f::__Cr_dtor_42e4a(this) }
}

impl rt::Destroy for unique_ptr_4c1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4c1c) { unique_ptr_4c1c::__Cr_dtor_f9d8b(this) }
}

impl rt::Destroy for unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_D8WasmAsyncResolvePromiseTask) {
        unique_ptr_D8WasmAsyncResolvePromiseTask::__Cr_dtor_db4b3(this)
    }
}

impl rt::Destroy for unique_ptr_AsyncContext_ptr_54d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncContext_ptr_54d2) {
        unique_ptr_AsyncContext_ptr_54d2::__Cr_dtor_492bf(this)
    }
}

impl rt::Destroy for unique_ptr_CheckMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CheckMessageFromWorkerTask) {
        unique_ptr_CheckMessageFromWorkerTask::__Cr_dtor_73ad5(this)
    }
}

impl rt::Destroy for unique_ptr_CleanUpWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CleanUpWorkerTask) { unique_ptr_CleanUpWorkerTask::__Cr_dtor_3b1ef(this) }
}

impl rt::Destroy for unique_ptr_CompileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CompileSourceStream) {
        unique_ptr_CompileSourceStream::__Cr_dtor_96968(this)
    }
}

impl rt::Destroy for unique_ptr_DelayedTasksPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedTasksPlatform) {
        unique_ptr_DelayedTasksPlatform::__Cr_dtor_cf0bc(this)
    }
}

impl rt::Destroy for unique_ptr_DelayedIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedIdleTask) { unique_ptr_DelayedIdleTask::__Cr_dtor_b1316(this) }
}

impl rt::Destroy for unique_ptr_DelayedJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedJob) { unique_ptr_DelayedJob::__Cr_dtor_408b6(this) }
}

impl rt::Destroy for unique_ptr_DelayedTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DelayedTask) { unique_ptr_DelayedTask::__Cr_dtor_abcad(this) }
}

impl rt::Destroy for __Cr_unique_ptr_DummySourceStream_39059 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_DummySourceStream_39059) {
        __Cr_unique_ptr_DummySourceStream_39059::__Cr_dtor_4fbf3(this)
    }
}

impl rt::Destroy for unique_ptr_FileSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FileSourceStream) { unique_ptr_FileSourceStream::__Cr_dtor_397ee(this) }
}

impl rt::Destroy for unique_ptr_OnMessageFromWorkerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_OnMessageFromWorkerTask) {
        unique_ptr_OnMessageFromWorkerTask::__Cr_dtor_215fb(this)
    }
}

impl rt::Destroy for unique_ptr_PredictablePlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PredictablePlatform) {
        unique_ptr_PredictablePlatform::__Cr_dtor_db3c5(this)
    }
}

impl rt::Destroy for unique_ptr_SerializationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SerializationData) { unique_ptr_SerializationData::__Cr_dtor_16da6(this) }
}

impl rt::Destroy for __Cr_unique_ptr_SetTimeoutTask_28c8b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SetTimeoutTask_28c8b) {
        __Cr_unique_ptr_SetTimeoutTask_28c8b::__Cr_dtor_bf957(this)
    }
}

impl rt::Destroy for unique_ptr_RandomNumberGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RandomNumberGenerator) {
        unique_ptr_RandomNumberGenerator::__Cr_dtor_e449d(this)
    }
}

impl unique_ptr_CachedData {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_CachedData_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_CachedData_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl unique_ptr_SerializationData {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_SerializationData_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_SerializationData_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_16da6(this: *mut Self) {
        Self::reset_SerializationData_ptr(this, std::ptr::null_mut::<SerializationData>());
    }

    #[inline]
    pub unsafe fn reset_SerializationData_ptr(this: *mut Self, __p: *mut SerializationData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SerializationData> { _empty: 0, _of: std::marker::PhantomData }
                .call_SerializationData_ptr(tmp);
        }
    }
}

impl unique_ptr_MemoryMappedFile {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MemoryMappedFile_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MemoryMappedFile_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl __Cr_unique_ptr_TracingController_8df68 {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_TracingController_ref_5c4d8(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_TracingController_ptr_ddc13(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl unique_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_V8InspectorSession_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_V8InspectorSession_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl unique_ptr_9b41 {
    #[inline]
    pub unsafe fn __Cr_dtor_1acf7(this: *mut Self) {
        Self::reset___hash_node_b4a9_ptr(
            this,
            std::ptr::null_mut::<__hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_b4a9_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_Global_Module_string, pair_const_Global_Module_string>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_c5a5>::call___hash_node_b4a9_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_60e4 {
    #[inline]
    pub unsafe fn __Cr_dtor_1b608(this: *mut Self) {
        Self::reset___tree_node_6a53_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_4569, pair_f574>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_6a53_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_4569, pair_f574>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_6ad8>::call___tree_node_6a53_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_24fd {
    #[inline]
    pub unsafe fn __Cr_dtor_f5cae(this: *mut Self) {
        Self::reset___tree_node_d746_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_1711, pair_ef31>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_d746_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_1711, pair_ef31>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_1706>::call___tree_node_d746_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl __Cr_unique_ptr_1a9f_01a9f {
    #[inline]
    pub unsafe fn __Cr_dtor_42e4a(this: *mut Self) {
        Self::reset___tree_node_c5ae_ptr(this, std::ptr::null_mut::<__tree_node_c5ae>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_c5ae_ptr(this: *mut Self, __p: *mut __tree_node_c5ae) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_c5ae>>::call___tree_node_c5ae_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_3dab3<u8, SerializationData_DataDeleter> {
    #[inline]
    pub unsafe fn __Cr_dtor_c0228(this: *mut Self) { Self::__Cr_reset_u8_ptr_e3fc1(this, std::ptr::null_mut::<u8>()); }

    #[inline]
    pub unsafe fn __Cr_reset_u8_ptr_e3fc1(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            SerializationData_DataDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl unique_ptr_D8WasmAsyncResolvePromiseTask {
    #[inline]
    pub unsafe fn __Cr_dtor_db4b3(this: *mut Self) {
        Self::reset_D8WasmAsyncResolvePromiseTask_ptr(this, std::ptr::null_mut::<D8WasmAsyncResolvePromiseTask>());
    }

    #[inline]
    pub unsafe fn reset_D8WasmAsyncResolvePromiseTask_ptr(this: *mut Self, __p: *mut D8WasmAsyncResolvePromiseTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<D8WasmAsyncResolvePromiseTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_D8WasmAsyncResolvePromiseTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CheckMessageFromWorkerTask {
    #[inline]
    pub unsafe fn __Cr_dtor_73ad5(this: *mut Self) {
        Self::reset_CheckMessageFromWorkerTask_ptr(this, std::ptr::null_mut::<CheckMessageFromWorkerTask>());
    }

    #[inline]
    pub unsafe fn reset_CheckMessageFromWorkerTask_ptr(this: *mut Self, __p: *mut CheckMessageFromWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CheckMessageFromWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CheckMessageFromWorkerTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CleanUpWorkerTask {
    #[inline]
    pub unsafe fn __Cr_dtor_3b1ef(this: *mut Self) {
        Self::reset_CleanUpWorkerTask_ptr(this, std::ptr::null_mut::<CleanUpWorkerTask>());
    }

    #[inline]
    pub unsafe fn reset_CleanUpWorkerTask_ptr(this: *mut Self, __p: *mut CleanUpWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CleanUpWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_CleanUpWorkerTask_ptr(tmp);
        }
    }
}

impl unique_ptr_CompileSourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_96968(this: *mut Self) {
        Self::reset_CompileSourceStream_ptr(this, std::ptr::null_mut::<CompileSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_CompileSourceStream_ptr(this: *mut Self, __p: *mut CompileSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CompileSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_CompileSourceStream_ptr(tmp);
        }
    }
}

impl unique_ptr_DelayedTasksPlatform {
    #[inline]
    pub unsafe fn __Cr_dtor_cf0bc(this: *mut Self) {
        Self::reset_DelayedTasksPlatform_ptr(this, std::ptr::null_mut::<DelayedTasksPlatform>());
    }

    #[inline]
    pub unsafe fn reset_DelayedTasksPlatform_ptr(this: *mut Self, __p: *mut DelayedTasksPlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DelayedTasksPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_DelayedTasksPlatform_ptr(tmp);
        }
    }
}

impl unique_ptr_DelayedIdleTask {
    #[inline]
    pub unsafe fn __Cr_dtor_b1316(this: *mut Self) {
        Self::reset_DelayedIdleTask_ptr(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedIdleTask>());
    }

    #[inline]
    pub unsafe fn reset_DelayedIdleTask_ptr(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedIdleTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DelayedTasksPlatform_DelayedIdleTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DelayedIdleTask_ptr(tmp);
        }
    }
}

impl unique_ptr_DelayedJob {
    #[inline]
    pub unsafe fn __Cr_dtor_408b6(this: *mut Self) {
        Self::reset_DelayedJob_ptr(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedJob>());
    }

    #[inline]
    pub unsafe fn reset_DelayedJob_ptr(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DelayedTasksPlatform_DelayedJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_DelayedJob_ptr(tmp);
        }
    }
}

impl unique_ptr_DelayedTask {
    #[inline]
    pub unsafe fn __Cr_dtor_abcad(this: *mut Self) {
        Self::reset_DelayedTask_ptr(this, std::ptr::null_mut::<DelayedTasksPlatform_DelayedTask>());
    }

    #[inline]
    pub unsafe fn reset_DelayedTask_ptr(this: *mut Self, __p: *mut DelayedTasksPlatform_DelayedTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DelayedTasksPlatform_DelayedTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_DelayedTask_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_DummySourceStream_39059 {
    #[inline]
    pub unsafe fn __Cr_dtor_4fbf3(this: *mut Self) {
        Self::__Cr_reset_DummySourceStream_ptr_796a6(this, std::ptr::null_mut::<DummySourceStream>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_DummySourceStream_ptr_796a6(this: *mut Self, __p: *mut DummySourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DummySourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_DummySourceStream_ptr_const_e8ca2(tmp);
        }
    }
}

impl unique_ptr_FileSourceStream {
    #[inline]
    pub unsafe fn __Cr_dtor_397ee(this: *mut Self) {
        Self::reset_FileSourceStream_ptr(this, std::ptr::null_mut::<FileSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_FileSourceStream_ptr(this: *mut Self, __p: *mut FileSourceStream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FileSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_FileSourceStream_ptr(tmp);
        }
    }
}

impl unique_ptr_OnMessageFromWorkerTask {
    #[inline]
    pub unsafe fn __Cr_dtor_215fb(this: *mut Self) {
        Self::reset_OnMessageFromWorkerTask_ptr(this, std::ptr::null_mut::<OnMessageFromWorkerTask>());
    }

    #[inline]
    pub unsafe fn reset_OnMessageFromWorkerTask_ptr(this: *mut Self, __p: *mut OnMessageFromWorkerTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<OnMessageFromWorkerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_OnMessageFromWorkerTask_ptr(tmp);
        }
    }
}

impl unique_ptr_PredictablePlatform {
    #[inline]
    pub unsafe fn __Cr_dtor_db3c5(this: *mut Self) {
        Self::reset_PredictablePlatform_ptr(this, std::ptr::null_mut::<PredictablePlatform>());
    }

    #[inline]
    pub unsafe fn reset_PredictablePlatform_ptr(this: *mut Self, __p: *mut PredictablePlatform) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PredictablePlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_PredictablePlatform_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_SetTimeoutTask_28c8b {
    #[inline]
    pub unsafe fn __Cr_dtor_bf957(this: *mut Self) {
        Self::__Cr_reset_SetTimeoutTask_ptr_78ed6(this, std::ptr::null_mut::<SetTimeoutTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_SetTimeoutTask_ptr_78ed6(this: *mut Self, __p: *mut SetTimeoutTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SetTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_SetTimeoutTask_ptr_const_206e5(tmp);
        }
    }
}

impl unique_ptr_Channel {
    #[inline]
    pub unsafe fn __Cr_dtor_6ffe3(this: *mut Self) {
        Self::reset_Channel_ptr(this, std::ptr::null_mut::<V8Inspector_Channel>());
    }

    #[inline]
    pub unsafe fn reset_Channel_ptr(this: *mut Self, __p: *mut V8Inspector_Channel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<V8Inspector_Channel> { _empty: 0, _of: std::marker::PhantomData }
                .call_Channel_ptr(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_29ac(
    __args: *mut Isolate,
    __args_2: *mut shared_ptr<Worker, *mut Worker>,
) -> unique_ptr_CheckMessageFromWorkerTask {
    unique_ptr_CheckMessageFromWorkerTask::new_165(rt::new_at(
        rt::operator_new(size_of::<CheckMessageFromWorkerTask>()) as *mut CheckMessageFromWorkerTask,
        CheckMessageFromWorkerTask::new(__args, shared_ptr::<Worker, *mut Worker>::__Cr_new_T_8c1f9(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_848e(
    __args: *mut Isolate,
    __args_2: *mut shared_ptr<Worker, *mut Worker>,
) -> unique_ptr_CleanUpWorkerTask {
    unique_ptr_CleanUpWorkerTask::new_165(rt::new_at(
        rt::operator_new(size_of::<CleanUpWorkerTask>()) as *mut CleanUpWorkerTask,
        CleanUpWorkerTask::new(__args, shared_ptr::<Worker, *mut Worker>::__Cr_new_T_8c1f9(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_42d5(__args: *mut __Cr_unique_ptr_Platform_41566) -> unique_ptr_DelayedTasksPlatform {
    let p_1 = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::ctor(p_1, __Cr_unique_ptr_Platform_41566::new(__args));
    unique_ptr_DelayedTasksPlatform::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_cc9f(
    __args: *mut __Cr_unique_ptr_Platform_41566,
    __args_2: *mut isize,
) -> unique_ptr_DelayedTasksPlatform {
    let p_1 = rt::operator_new(size_of::<DelayedTasksPlatform>()) as *mut DelayedTasksPlatform;
    DelayedTasksPlatform::ctor_isize(p_1, __Cr_unique_ptr_Platform_41566::new(__args), *__args_2);
    unique_ptr_DelayedTasksPlatform::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_DelayedIdleTask_f93f(
    __args: *mut unique_ptr_IdleTask,
    __args_2: *mut i32,
) -> unique_ptr_DelayedIdleTask {
    unique_ptr_DelayedIdleTask::new_165(rt::new_at(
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
    unique_ptr_DelayedJob::new_165(rt::new_at(
        rt::operator_new(size_of::<DelayedTasksPlatform_DelayedJob>()) as *mut DelayedTasksPlatform_DelayedJob,
        DelayedTasksPlatform_DelayedJob::new(__Cr_unique_ptr_JobTask_1a2db::new(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_DelayedTask_1995(
    __args: *mut __Cr_unique_ptr_Task_abff1,
    __args_2: *mut i32,
) -> unique_ptr_DelayedTask {
    unique_ptr_DelayedTask::new_165(rt::new_at(
        rt::operator_new(size_of::<DelayedTasksPlatform_DelayedTask>()) as *mut DelayedTasksPlatform_DelayedTask,
        DelayedTasksPlatform_DelayedTask::new(__Cr_unique_ptr_Task_abff1::new(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_DummySourceStream_0(
    isolate: *mut Isolate,
    source: Local<String_>,
) -> __Cr_unique_ptr_DummySourceStream_39059 {
    let p_1 = rt::operator_new(size_of::<DummySourceStream>()) as *mut DummySourceStream;
    DummySourceStream::ctor(p_1, isolate, source);
    __Cr_unique_ptr_DummySourceStream_39059::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FileSourceStream_0(
    isolate: *mut Isolate,
    filename: *const i8,
) -> unique_ptr_FileSourceStream {
    let p_1 = rt::operator_new(size_of::<FileSourceStream>()) as *mut FileSourceStream;
    FileSourceStream::ctor(p_1, isolate, filename);
    unique_ptr_FileSourceStream::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_bc28(
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<Function>,
    __args_4: *mut unique_ptr_SerializationData,
) -> unique_ptr_OnMessageFromWorkerTask {
    unique_ptr_OnMessageFromWorkerTask::new_165(rt::new_at(
        rt::operator_new(size_of::<OnMessageFromWorkerTask>()) as *mut OnMessageFromWorkerTask,
        OnMessageFromWorkerTask::new(
            __args,
            __args_2,
            Local::<Value>::new_T_373::<Function>(__args_3),
            unique_ptr_SerializationData::new(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_b41d(__args: *mut __Cr_unique_ptr_Platform_41566) -> unique_ptr_PredictablePlatform {
    unique_ptr_PredictablePlatform::new_165(rt::new_at(
        rt::operator_new(size_of::<PredictablePlatform>()) as *mut PredictablePlatform,
        PredictablePlatform::new(__Cr_unique_ptr_Platform_41566::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_RandomNumberGenerator_0() -> unique_ptr_RandomNumberGenerator {
    let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::ctor(p_1);
    unique_ptr_RandomNumberGenerator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_RandomNumberGenerator_0_isize(seed: isize) -> unique_ptr_RandomNumberGenerator {
    let p_1 = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
    RandomNumberGenerator::ctor_isize(p_1, seed);
    unique_ptr_RandomNumberGenerator::new_165(p_1)
}

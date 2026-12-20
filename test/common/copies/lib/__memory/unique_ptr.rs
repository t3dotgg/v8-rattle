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

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Boolean, Integer, String_};
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::{
    allocator, allocator_6714, allocator___tree_node_Expectation_void_ptr, allocator_a564, allocator_ce09,
};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_141e_5141e, __Cr_unique_ptr_1cb9_41cb9, __Cr_unique_ptr_3dab3,
    __Cr_unique_ptr_4681_addf9cb1d1a74681, __Cr_unique_ptr_4823_c4823, __Cr_unique_ptr_546d_8546d,
    __Cr_unique_ptr_554c_d554c, __Cr_unique_ptr_5d23_25d23, __Cr_unique_ptr_5f30_b5f30, __Cr_unique_ptr_7f51_07f51,
    __Cr_unique_ptr_8026_08026, __Cr_unique_ptr_9213_b9213, __Cr_unique_ptr_923c_c923c,
    __Cr_unique_ptr_Inspectable_48599, __Cr_unique_ptr_SetTimeoutTask_da058, __Cr_unique_ptr_Task_e37ca,
    __Cr_unique_ptr_a298_0a298, __Cr_unique_ptr_b539b, __Cr_unique_ptr_b9cf3, __Cr_unique_ptr_d776_6a99087003dcd776,
    __Cr_unique_ptr_e79e_0e79e, __Cr_unique_ptr_f541_cf541, unique_ptr_0368, unique_ptr_0798, unique_ptr_1963,
    unique_ptr_1b56, unique_ptr_1bff, unique_ptr_1ca6, unique_ptr_1d9a, unique_ptr_24db, unique_ptr_293f,
    unique_ptr_2ad5, unique_ptr_2de0, unique_ptr_304e, unique_ptr_32a6, unique_ptr_3a23, unique_ptr_3f75,
    unique_ptr_4770, unique_ptr_51bb, unique_ptr_53e9, unique_ptr_5685, unique_ptr_606c, unique_ptr_6142,
    unique_ptr_63e2, unique_ptr_65be, unique_ptr_663b, unique_ptr_6d09, unique_ptr_6e88, unique_ptr_77cc,
    unique_ptr_79ea, unique_ptr_7c39, unique_ptr_80b2, unique_ptr_82f9, unique_ptr_84f5, unique_ptr_8616,
    unique_ptr_884c, unique_ptr_8904, unique_ptr_8afd, unique_ptr_8b44, unique_ptr_8c2b, unique_ptr_8dd1,
    unique_ptr_9164, unique_ptr_9566, unique_ptr_98ea, unique_ptr_AbstractSocketWriter, unique_ptr_AccountingAllocator,
    unique_ptr_AsyncTask, unique_ptr_DeathTestFactory, unique_ptr_DispatchResponseTask, unique_ptr_ExecuteStringTask,
    unique_ptr_ExecuteWrappedStringTask, unique_ptr_Expectation, unique_ptr_FuzzerSupport, unique_ptr_GTestFlagSaver,
    unique_ptr_InspectorIsolateData, unique_ptr_InternalRunDeathTestFlag, unique_ptr_Node_ptr_array,
    unique_ptr_Segment_fn, unique_ptr_SendMessageTask, unique_ptr_SendMessageToBackendTask, unique_ptr_SetupGlobalTask,
    unique_ptr_StringBuffer, unique_ptr_StringBufferImpl, unique_ptr_SyncTask, unique_ptr_TaskWrapper,
    unique_ptr_TestInfo_ptr_da0a, unique_ptr_WasmModule, unique_ptr_Zone, unique_ptr_a74f, unique_ptr_a98a,
    unique_ptr_abc7, unique_ptr_af80, unique_ptr_b564, unique_ptr_bc02, unique_ptr_c0bd, unique_ptr_c525,
    unique_ptr_c528, unique_ptr_cb44, unique_ptr_cd44, unique_ptr_const_i8_array, unique_ptr_d039, unique_ptr_dcad,
    unique_ptr_de2d, unique_ptr_e074, unique_ptr_e186, unique_ptr_e660, unique_ptr_e818, unique_ptr_ea5b,
    unique_ptr_ec05, unique_ptr_efd6, unique_ptr_f2e5, unique_ptr_ffb6, unique_ptr_ffc2, unique_ptr_string,
    unique_ptr_stringstream,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_32b9___tree_deleter, __tree_node_4bde, __tree_node_505a,
    __tree_node___value_type_u32_u32_void_ptr, __tree_node_ae30, __tree_node_destructor,
};
use crate::lib::__utility::pair::{pair_const_i32_deb7, pair_const_string_fc4f, pair_const_vector_u16_Global_Module};
use crate::lib::__vector::vector::vector_u16;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_b790;
use crate::opaque::{__value_type_i32_fd3b, __value_type_string_2407, __value_type_vector_u16_Global_Module};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::bigint::bigint::{Processor, Processor_Destroyer};
use crate::src::heap::base::worklist::Worklist_Segment;
use crate::src::wasm::c_api::{
    StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t,
    wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::{AccountingAllocator, AccountingAllocator_vtable};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::sstream::stringstream_vtable;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::{
    FrontendChannelImpl, FrontendChannelImpl_SendMessageTask, FrontendChannelImpl_SendMessageTask_vtable,
};
use crate::test_::inspector::isolate_data::{
    Inspectable, Inspectable_vtable, InspectorIsolateData, InspectorIsolateData_IsolateDeleter,
    InspectorIsolateData_SetupGlobalTask, InspectorIsolateData_SetupGlobalTask_vtable, InspectorIsolateData_vtable,
    StringBufferImpl, StringBufferImpl_vtable,
};
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunner_Task, TaskRunner_Task_vtable};
use crate::test_::inspector::tasks::{
    ExecuteStringTask, ExecuteStringTask_vtable, ExecuteWrappedStringTask, ExecuteWrappedStringTask_vtable,
    RunAsyncTask_AsyncTask, RunAsyncTask_AsyncTask_vtable, RunSimpleAsyncTask_DispatchResponseTask,
    RunSimpleAsyncTask_DispatchResponseTask_vtable, RunSimpleAsyncTask_TaskWrapper,
    RunSimpleAsyncTask_TaskWrapper_vtable, RunSyncTask_SyncTask, RunSyncTask_SyncTask_vtable, SendMessageToBackendTask,
    SendMessageToBackendTask_vtable, SetTimeoutTask, SetTimeoutTask_vtable,
};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    CardinalityInterface, CardinalityInterface_vtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DeathTestFactory_vtable, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    GTestFlagSaver, StreamingListener_AbstractSocketWriter, StreamingListener_AbstractSocketWriter_vtable,
};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType, ImportType,
    Instance, Memory, MemoryType, Module, Ref, Shared_Module, Store, Table, TableType, Trap, ValType, destroyer,
};

impl __Cr_default_delete_b7b17<RunAsyncTask_AsyncTask> {
    #[inline]
    pub unsafe fn call_AsyncTask_ptr(self, __ptr: *mut RunAsyncTask_AsyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunAsyncTask_AsyncTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RunSimpleAsyncTask_DispatchResponseTask> {
    #[inline]
    pub unsafe fn call_DispatchResponseTask_ptr(self, __ptr: *mut RunSimpleAsyncTask_DispatchResponseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSimpleAsyncTask_DispatchResponseTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RunSyncTask_SyncTask> {
    #[inline]
    pub unsafe fn call_SyncTask_ptr(self, __ptr: *mut RunSyncTask_SyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSyncTask_SyncTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<RunSimpleAsyncTask_TaskWrapper> {
    #[inline]
    pub unsafe fn call_TaskWrapper_ptr(self, __ptr: *mut RunSimpleAsyncTask_TaskWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSimpleAsyncTask_TaskWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_call_string_ptr_const_53f1c(self, __ptr: *const basic_string<i8>) {
        if !(__ptr as *mut basic_string<i8>).is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b(__ptr as *mut basic_string<i8>);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_const_f276f(self, __ptr: *mut basic_string<i8>) {
        if !__ptr.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<CardinalityInterface> {
    #[inline]
    pub unsafe fn call_CardinalityInterface_ptr(self, __ptr: *const CardinalityInterface) {
        if !(__ptr as *mut CardinalityInterface).is_null() {
            ((**(__ptr as *const *const CardinalityInterface_vtable)).delete)(__ptr as *mut CardinalityInterface);
        }
    }
}

impl __Cr_default_delete_b7b17<stringstream> {
    #[inline]
    pub unsafe fn call_stringstream_ptr(self, __ptr: *mut stringstream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const stringstream_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<tuple_b790> {
    #[inline]
    pub unsafe fn call_tuple_b790_ptr(self, __ptr: *mut tuple_b790) {
        if !__ptr.is_null() {
            tuple_b790::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Expectation> {
    #[inline]
    pub unsafe fn call_Expectation_ptr(self, __ptr: *mut Expectation) {
        if !__ptr.is_null() {
            Expectation::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<DeathTestFactory> {
    #[inline]
    pub unsafe fn call_DeathTestFactory_ptr(self, __ptr: *mut DeathTestFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeathTestFactory_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GTestFlagSaver> {
    #[inline]
    pub unsafe fn call_GTestFlagSaver_ptr(self, __ptr: *mut GTestFlagSaver) {
        if !__ptr.is_null() {
            GTestFlagSaver::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<InternalRunDeathTestFlag> {
    #[inline]
    pub unsafe fn call_InternalRunDeathTestFlag_ptr(self, __ptr: *mut InternalRunDeathTestFlag) {
        if !__ptr.is_null() {
            InternalRunDeathTestFlag::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<StreamingListener_AbstractSocketWriter> {
    #[inline]
    pub unsafe fn call_AbstractSocketWriter_ptr(self, __ptr: *mut StreamingListener_AbstractSocketWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingListener_AbstractSocketWriter_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Inspectable> {
    #[inline]
    pub unsafe fn __Cr_call_Inspectable_ptr_const_eb298(self, __ptr: *mut Inspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Inspectable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringBufferImpl> {
    #[inline]
    pub unsafe fn call_StringBufferImpl_ptr(self, __ptr: *mut StringBufferImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferImpl_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AccountingAllocator> {
    #[inline]
    pub unsafe fn call_AccountingAllocator_ptr(self, __ptr: *mut AccountingAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AccountingAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExecuteStringTask> {
    #[inline]
    pub unsafe fn call_ExecuteStringTask_ptr(self, __ptr: *mut ExecuteStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteStringTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExecuteWrappedStringTask> {
    #[inline]
    pub unsafe fn call_ExecuteWrappedStringTask_ptr(self, __ptr: *mut ExecuteWrappedStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteWrappedStringTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FrontendChannelImpl_SendMessageTask> {
    #[inline]
    pub unsafe fn call_SendMessageTask_ptr(self, __ptr: *mut FrontendChannelImpl_SendMessageTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FrontendChannelImpl_SendMessageTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InspectorIsolateData_SetupGlobalTask> {
    #[inline]
    pub unsafe fn call_SetupGlobalTask_ptr(self, __ptr: *mut InspectorIsolateData_SetupGlobalTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectorIsolateData_SetupGlobalTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InspectorIsolateData> {
    #[inline]
    pub unsafe fn call_InspectorIsolateData_ptr(self, __ptr: *mut InspectorIsolateData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectorIsolateData_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SendMessageToBackendTask> {
    #[inline]
    pub unsafe fn call_SendMessageToBackendTask_ptr(self, __ptr: *mut SendMessageToBackendTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SendMessageToBackendTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SetTimeoutTask> {
    #[inline]
    pub unsafe fn __Cr_call_SetTimeoutTask_ptr_const_6e3bd(self, __ptr: *mut SetTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SetTimeoutTask_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TaskRunner_Task> {
    #[inline]
    pub unsafe fn __Cr_call_Task_ptr_const_dfddd(self, __ptr: *mut TaskRunner_Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskRunner_Task_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WasmModule> {
    #[inline]
    pub unsafe fn call_WasmModule_ptr(self, __ptr: *mut WasmModule) {
        if !__ptr.is_null() {
            WasmModule::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<FuzzerSupport> {
    #[inline]
    pub unsafe fn call_FuzzerSupport_ptr(self, __ptr: *mut FuzzerSupport) {
        if !__ptr.is_null() {
            FuzzerSupport::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl rt::Destroy for unique_ptr_AsyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncTask) { unique_ptr_AsyncTask::__Cr_dtor_ac18a(this) }
}

impl rt::Destroy for unique_ptr_DispatchResponseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DispatchResponseTask) {
        unique_ptr_DispatchResponseTask::__Cr_dtor_57875(this)
    }
}

impl rt::Destroy for unique_ptr_SyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SyncTask) { unique_ptr_SyncTask::__Cr_dtor_b95cc(this) }
}

impl rt::Destroy for unique_ptr_TaskWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TaskWrapper) { unique_ptr_TaskWrapper::__Cr_dtor_c0f12(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b9cf3<CardinalityInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b9cf3<CardinalityInterface>) {
        __Cr_unique_ptr_b9cf3::<CardinalityInterface>::__Cr_dtor_4226b(this)
    }
}

impl rt::Destroy for unique_ptr_Segment_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Segment_fn) { unique_ptr_Segment_fn::__Cr_dtor_94a9d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4823_c4823 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4823_c4823) { __Cr_unique_ptr_4823_c4823::__Cr_dtor_b6919(this) }
}

impl rt::Destroy for unique_ptr_9164 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9164) { unique_ptr_9164::__Cr_dtor_2c3a9(this) }
}

impl rt::Destroy for __Cr_unique_ptr_141e_5141e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_141e_5141e) { __Cr_unique_ptr_141e_5141e::__Cr_dtor_c48b7(this) }
}

impl rt::Destroy for unique_ptr_c0bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c0bd) { unique_ptr_c0bd::__Cr_dtor_a80ce(this) }
}

impl rt::Destroy for unique_ptr_0368 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0368) { unique_ptr_0368::__Cr_dtor_2d3c1(this) }
}

impl rt::Destroy for unique_ptr_32a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_32a6) { unique_ptr_32a6::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_1b56 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1b56) { unique_ptr_1b56::__Cr_dtor_38392(this) }
}

impl rt::Destroy for unique_ptr_abc7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_abc7) { unique_ptr_abc7::__Cr_dtor_dd4a3(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<__tree_node___value_type_u32_u32_void_ptr, __tree_32b9___tree_deleter> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_unique_ptr_b539b<__tree_node___value_type_u32_u32_void_ptr, __tree_32b9___tree_deleter>,
    ) {
        <__Cr_unique_ptr_b539b<__tree_node___value_type_u32_u32_void_ptr, __tree_32b9___tree_deleter>>::__Cr_dtor_64c97(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2de0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2de0) { unique_ptr_2de0::__Cr_dtor_5bcf5(this) }
}

impl rt::Destroy for unique_ptr_53e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_53e9) { unique_ptr_53e9::__Cr_dtor_7d169(this) }
}

impl rt::Destroy for unique_ptr_e074 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e074) { unique_ptr_e074::__Cr_dtor_7add3(this) }
}

impl rt::Destroy for unique_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_string) { unique_ptr_string::__Cr_dtor_d8c1c(this) }
}

impl rt::Destroy for unique_ptr_884c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_884c) { unique_ptr_884c::__Cr_dtor_c2c90(this) }
}

impl rt::Destroy for unique_ptr_Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Expectation) { unique_ptr_Expectation::__Cr_dtor_40a7d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>) {
        <__Cr_unique_ptr_b539b<*mut TestInfo, *mut __destruct_n>>::__Cr_dtor_7edc1(this)
    }
}

impl rt::Destroy for unique_ptr_TestInfo_ptr_da0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestInfo_ptr_da0a) { unique_ptr_TestInfo_ptr_da0a::__Cr_dtor_e70fb(this) }
}

impl rt::Destroy for unique_ptr_ffc2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ffc2) { unique_ptr_ffc2::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_a74f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a74f) { unique_ptr_a74f::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_cb44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cb44) { unique_ptr_cb44::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_e186 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e186) { unique_ptr_e186::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_1bff {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1bff) { unique_ptr_1bff::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_6142 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6142) { unique_ptr_6142::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_b564 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b564) { unique_ptr_b564::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_3f75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3f75) { unique_ptr_3f75::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_d776_6a99087003dcd776 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_d776_6a99087003dcd776) {
        __Cr_unique_ptr_d776_6a99087003dcd776::__Cr_dtor_b68f7(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_5f30_b5f30 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_5f30_b5f30) { __Cr_unique_ptr_5f30_b5f30::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_4770 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4770) { unique_ptr_4770::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_554c_d554c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_554c_d554c) { __Cr_unique_ptr_554c_d554c::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_79ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_79ea) { unique_ptr_79ea::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_546d_8546d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_546d_8546d) { __Cr_unique_ptr_546d_8546d::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_ea5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ea5b) { unique_ptr_ea5b::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_82f9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_82f9) { unique_ptr_82f9::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_d039 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d039) { unique_ptr_d039::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_bc02 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bc02) { unique_ptr_bc02::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_663b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_663b) { unique_ptr_663b::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_80b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_80b2) { unique_ptr_80b2::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8b44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8b44) { unique_ptr_8b44::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_1d9a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1d9a) { unique_ptr_1d9a::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_84f5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_84f5) { unique_ptr_84f5::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8904 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8904) { unique_ptr_8904::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_51bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_51bb) { unique_ptr_51bb::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_24db {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_24db) { unique_ptr_24db::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_9566 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9566) { unique_ptr_9566::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_3a23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3a23) { unique_ptr_3a23::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_a98a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a98a) { unique_ptr_a98a::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_e660 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e660) { unique_ptr_e660::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_c528 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c528) { unique_ptr_c528::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_98ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_98ea) { unique_ptr_98ea::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_7c39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7c39) { unique_ptr_7c39::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_304e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_304e) { unique_ptr_304e::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_dcad {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dcad) { unique_ptr_dcad::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_0798 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0798) { unique_ptr_0798::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8c2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8c2b) { unique_ptr_8c2b::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_606c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_606c) { unique_ptr_606c::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_af80 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_af80) { unique_ptr_af80::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_5685 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5685) { unique_ptr_5685::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_f2e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f2e5) { unique_ptr_f2e5::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_5d23_25d23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_5d23_25d23) { __Cr_unique_ptr_5d23_25d23::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8026_08026 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8026_08026) { __Cr_unique_ptr_8026_08026::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_77cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_77cc) { unique_ptr_77cc::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8616 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8616) { unique_ptr_8616::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_923c_c923c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_923c_c923c) { __Cr_unique_ptr_923c_c923c::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_efd6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_efd6) { unique_ptr_efd6::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_e79e_0e79e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_e79e_0e79e) { __Cr_unique_ptr_e79e_0e79e::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_1963 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1963) { unique_ptr_1963::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_2ad5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2ad5) { unique_ptr_2ad5::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_6d09 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d09) { unique_ptr_6d09::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_293f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_293f) { unique_ptr_293f::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_7f51_07f51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_7f51_07f51) { __Cr_unique_ptr_7f51_07f51::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a298_0a298 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a298_0a298) { __Cr_unique_ptr_a298_0a298::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_1cb9_41cb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_1cb9_41cb9) { __Cr_unique_ptr_1cb9_41cb9::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8afd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8afd) { unique_ptr_8afd::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_e818 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e818) { unique_ptr_e818::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_9213_b9213 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_9213_b9213) { __Cr_unique_ptr_9213_b9213::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_f541_cf541 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_f541_cf541) { __Cr_unique_ptr_f541_cf541::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_1ca6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1ca6) { unique_ptr_1ca6::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_8dd1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8dd1) { unique_ptr_8dd1::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_6e88 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6e88) { unique_ptr_6e88::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_ec05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ec05) { unique_ptr_ec05::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_de2d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_de2d) { unique_ptr_de2d::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_cd44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd44) { unique_ptr_cd44::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_ffb6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ffb6) { unique_ptr_ffb6::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_4681_addf9cb1d1a74681 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_4681_addf9cb1d1a74681) {
        __Cr_unique_ptr_4681_addf9cb1d1a74681::__Cr_dtor_b68f7(this)
    }
}

impl rt::Destroy for unique_ptr_63e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_63e2) { unique_ptr_63e2::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_65be {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_65be) { unique_ptr_65be::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for unique_ptr_c525 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c525) { unique_ptr_c525::__Cr_dtor_b68f7(this) }
}

impl rt::Destroy for __Cr_unique_ptr_Inspectable_48599 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Inspectable_48599) {
        __Cr_unique_ptr_Inspectable_48599::__Cr_dtor_b7a3d(this)
    }
}

impl rt::Destroy for unique_ptr_StringBufferImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringBufferImpl) { unique_ptr_StringBufferImpl::__Cr_dtor_7b299(this) }
}

impl rt::Destroy for unique_ptr_ExecuteStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExecuteStringTask) { unique_ptr_ExecuteStringTask::__Cr_dtor_efc12(this) }
}

impl rt::Destroy for unique_ptr_ExecuteWrappedStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExecuteWrappedStringTask) {
        unique_ptr_ExecuteWrappedStringTask::__Cr_dtor_5c2cb(this)
    }
}

impl rt::Destroy for unique_ptr_SendMessageTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SendMessageTask) { unique_ptr_SendMessageTask::__Cr_dtor_e656b(this) }
}

impl rt::Destroy for unique_ptr_SendMessageToBackendTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SendMessageToBackendTask) {
        unique_ptr_SendMessageToBackendTask::__Cr_dtor_70aad(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_SetTimeoutTask_da058 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_SetTimeoutTask_da058) {
        __Cr_unique_ptr_SetTimeoutTask_da058::__Cr_dtor_738bc(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_Task_e37ca {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_Task_e37ca) { __Cr_unique_ptr_Task_e37ca::__Cr_dtor_145d3(this) }
}

impl rt::Destroy for unique_ptr_WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmModule) { unique_ptr_WasmModule::__Cr_dtor_46553(this) }
}

impl rt::Destroy for unique_ptr_FuzzerSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FuzzerSupport) { unique_ptr_FuzzerSupport::__Cr_dtor_d9ef5(this) }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Config, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Config, destroyer>) {
        __Cr_unique_ptr_3dab3::<Config, destroyer>::__Cr_dtor_758bd(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Engine, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Engine, destroyer>) {
        __Cr_unique_ptr_3dab3::<Engine, destroyer>::__Cr_dtor_ff24c(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<ExportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<ExportType, destroyer>) {
        __Cr_unique_ptr_3dab3::<ExportType, destroyer>::__Cr_dtor_34ea5(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Extern, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Extern, destroyer>) {
        __Cr_unique_ptr_3dab3::<Extern, destroyer>::__Cr_dtor_c13eb(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<ExternType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<ExternType, destroyer>) {
        __Cr_unique_ptr_3dab3::<ExternType, destroyer>::__Cr_dtor_11d23(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Foreign, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Foreign, destroyer>) {
        __Cr_unique_ptr_3dab3::<Foreign, destroyer>::__Cr_dtor_73e34(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Frame, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Frame, destroyer>) {
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::__Cr_dtor_de7fa(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Func, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Func, destroyer>) {
        __Cr_unique_ptr_3dab3::<Func, destroyer>::__Cr_dtor_5cd0d(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<FuncType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<FuncType, destroyer>) {
        __Cr_unique_ptr_3dab3::<FuncType, destroyer>::__Cr_dtor_2f47f(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Global, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Global, destroyer>) {
        __Cr_unique_ptr_3dab3::<Global, destroyer>::__Cr_dtor_5dbac(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<GlobalType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<GlobalType, destroyer>) {
        __Cr_unique_ptr_3dab3::<GlobalType, destroyer>::__Cr_dtor_9c2a2(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<ImportType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<ImportType, destroyer>) {
        __Cr_unique_ptr_3dab3::<ImportType, destroyer>::__Cr_dtor_05bdd(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Instance, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Instance, destroyer>) {
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::__Cr_dtor_7e7ca(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Memory, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Memory, destroyer>) {
        __Cr_unique_ptr_3dab3::<Memory, destroyer>::__Cr_dtor_46d49(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<MemoryType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<MemoryType, destroyer>) {
        __Cr_unique_ptr_3dab3::<MemoryType, destroyer>::__Cr_dtor_9b2c5(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Module, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Module, destroyer>) {
        __Cr_unique_ptr_3dab3::<Module, destroyer>::__Cr_dtor_3616e(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Ref, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Ref, destroyer>) {
        __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_dtor_3c030(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Shared_Module, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Shared_Module, destroyer>) {
        __Cr_unique_ptr_3dab3::<Shared_Module, destroyer>::__Cr_dtor_1b969(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Store, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Store, destroyer>) {
        __Cr_unique_ptr_3dab3::<Store, destroyer>::__Cr_dtor_be83e(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<StoreImpl, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<StoreImpl, destroyer>) {
        __Cr_unique_ptr_3dab3::<StoreImpl, destroyer>::__Cr_dtor_1cd7f(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Table, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Table, destroyer>) {
        __Cr_unique_ptr_3dab3::<Table, destroyer>::__Cr_dtor_d3a15(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<TableType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<TableType, destroyer>) {
        __Cr_unique_ptr_3dab3::<TableType, destroyer>::__Cr_dtor_cda22(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<Trap, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<Trap, destroyer>) {
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::__Cr_dtor_18caa(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<ValType, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<ValType, destroyer>) {
        __Cr_unique_ptr_3dab3::<ValType, destroyer>::__Cr_dtor_7d081(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_config_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_config_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_config_t, destroyer>::__Cr_dtor_46906(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_exporttype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_exporttype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_exporttype_t, destroyer>::__Cr_dtor_3ee80(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_extern_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_extern_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_extern_t, destroyer>::__Cr_dtor_782e7(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_externtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_externtype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_externtype_t, destroyer>::__Cr_dtor_f6c21(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_frame_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_frame_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_frame_t, destroyer>::__Cr_dtor_4d1cb(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_functype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_functype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_functype_t, destroyer>::__Cr_dtor_6be34(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_globaltype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_globaltype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_globaltype_t, destroyer>::__Cr_dtor_fbf5d(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_importtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_importtype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_importtype_t, destroyer>::__Cr_dtor_23639(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_memorytype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_memorytype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_memorytype_t, destroyer>::__Cr_dtor_ee8e6(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_ref_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_ref_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_ref_t, destroyer>::__Cr_dtor_d3c74(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_tabletype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_tabletype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_tabletype_t, destroyer>::__Cr_dtor_dd754(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_trap_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_trap_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_trap_t, destroyer>::__Cr_dtor_e618f(this)
    }
}

impl rt::Destroy for __Cr_unique_ptr_3dab3<wasm_valtype_t, destroyer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3dab3<wasm_valtype_t, destroyer>) {
        __Cr_unique_ptr_3dab3::<wasm_valtype_t, destroyer>::__Cr_dtor_6807a(this)
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_string_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_string_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d8c1c(this: *mut Self) {
        Self::reset_string_ptr(this, std::ptr::null_mut::<basic_string<i8>>());
    }

    #[inline]
    pub unsafe fn reset_string_ptr(this: *mut Self, __p: *mut basic_string<i8>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_string_ptr_const_f276f(tmp);
        }
    }
}

impl __Cr_unique_ptr_Task_e37ca {
    #[inline]
    pub unsafe fn __Cr_op_assign_unique_ptr_Task_ref_78913(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__Cr_reset_Task_ptr_4bd76(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_145d3(this: *mut Self) {
        Self::__Cr_reset_Task_ptr_4bd76(this, std::ptr::null_mut::<TaskRunner_Task>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Task_ptr_4bd76(this: *mut Self, __p: *mut TaskRunner_Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TaskRunner_Task> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Task_ptr_const_dfddd(tmp);
        }
    }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_FuzzerSupport_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_FuzzerSupport_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d9ef5(this: *mut Self) {
        Self::reset_FuzzerSupport_ptr(this, std::ptr::null_mut::<FuzzerSupport>());
    }

    #[inline]
    pub unsafe fn reset_FuzzerSupport_ptr(this: *mut Self, __p: *mut FuzzerSupport) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FuzzerSupport> { _empty: 0, _of: std::marker::PhantomData }
                .call_FuzzerSupport_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<ExportType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ExportType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ExportType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_34ea5(this: *mut Self) {
        Self::reset_ExportType_ptr(this, std::ptr::null_mut::<ExportType>());
    }

    #[inline]
    pub unsafe fn reset_ExportType_ptr(this: *mut Self, __p: *mut ExportType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ExportType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Extern, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Extern_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Extern_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c13eb(this: *mut Self) { Self::reset_Extern_ptr(this, std::ptr::null_mut::<Extern>()); }

    #[inline]
    pub unsafe fn reset_Extern_ptr(this: *mut Self, __p: *mut Extern) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Extern(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<ExternType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ExternType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ExternType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_11d23(this: *mut Self) {
        Self::reset_ExternType_ptr(this, std::ptr::null_mut::<ExternType>());
    }

    #[inline]
    pub unsafe fn reset_ExternType_ptr(this: *mut Self, __p: *mut ExternType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ExternType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Frame, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Frame_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Frame_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_de7fa(this: *mut Self) { Self::reset_Frame_ptr(this, std::ptr::null_mut::<Frame>()); }

    #[inline]
    pub unsafe fn reset_Frame_ptr(this: *mut Self, __p: *mut Frame) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Frame(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Func, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Func_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Func_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5cd0d(this: *mut Self) { Self::reset_Func_ptr(this, std::ptr::null_mut::<Func>()); }

    #[inline]
    pub unsafe fn reset_Func_ptr(this: *mut Self, __p: *mut Func) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Func(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<FuncType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_FuncType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_FuncType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2f47f(this: *mut Self) { Self::reset_FuncType_ptr(this, std::ptr::null_mut::<FuncType>()); }

    #[inline]
    pub unsafe fn reset_FuncType_ptr(this: *mut Self, __p: *mut FuncType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_FuncType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<GlobalType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_GlobalType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_GlobalType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9c2a2(this: *mut Self) {
        Self::reset_GlobalType_ptr(this, std::ptr::null_mut::<GlobalType>());
    }

    #[inline]
    pub unsafe fn reset_GlobalType_ptr(this: *mut Self, __p: *mut GlobalType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_GlobalType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<ImportType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ImportType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ImportType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_05bdd(this: *mut Self) {
        Self::reset_ImportType_ptr(this, std::ptr::null_mut::<ImportType>());
    }

    #[inline]
    pub unsafe fn reset_ImportType_ptr(this: *mut Self, __p: *mut ImportType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ImportType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Instance, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Instance_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Instance_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7e7ca(this: *mut Self) { Self::reset_Instance_ptr(this, std::ptr::null_mut::<Instance>()); }

    #[inline]
    pub unsafe fn reset_Instance_ptr(this: *mut Self, __p: *mut Instance) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Instance(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<MemoryType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_MemoryType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_MemoryType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9b2c5(this: *mut Self) {
        Self::reset_MemoryType_ptr(this, std::ptr::null_mut::<MemoryType>());
    }

    #[inline]
    pub unsafe fn reset_MemoryType_ptr(this: *mut Self, __p: *mut MemoryType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_MemoryType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Module, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Module_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Module_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3616e(this: *mut Self) { Self::reset_Module_ptr(this, std::ptr::null_mut::<Module>()); }

    #[inline]
    pub unsafe fn reset_Module_ptr(this: *mut Self, __p: *mut Module) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Module(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Store, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Store_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Store_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_be83e(this: *mut Self) { Self::reset_Store_ptr(this, std::ptr::null_mut::<Store>()); }

    #[inline]
    pub unsafe fn reset_Store_ptr(this: *mut Self, __p: *mut Store) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Store(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<TableType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_TableType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TableType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cda22(this: *mut Self) {
        Self::reset_TableType_ptr(this, std::ptr::null_mut::<TableType>());
    }

    #[inline]
    pub unsafe fn reset_TableType_ptr(this: *mut Self, __p: *mut TableType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_TableType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Trap, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Trap_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_Trap_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_18caa(this: *mut Self) { Self::reset_Trap_ptr(this, std::ptr::null_mut::<Trap>()); }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_d2b5d(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_Trap_ptr(this, std::ptr::null_mut::<Trap>());
        this
    }

    #[inline]
    pub unsafe fn reset_Trap_ptr(this: *mut Self, __p: *mut Trap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Trap(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<ValType, destroyer> {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_ValType_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ValType_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7d081(this: *mut Self) { Self::reset_ValType_ptr(this, std::ptr::null_mut::<ValType>()); }

    #[inline]
    pub unsafe fn reset_ValType_ptr(this: *mut Self, __p: *mut ValType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ValType(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn __Cr_dtor_ac18a(this: *mut Self) {
        Self::reset_AsyncTask_ptr(this, std::ptr::null_mut::<RunAsyncTask_AsyncTask>());
    }

    #[inline]
    pub unsafe fn reset_AsyncTask_ptr(this: *mut Self, __p: *mut RunAsyncTask_AsyncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunAsyncTask_AsyncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_AsyncTask_ptr(tmp);
        }
    }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn __Cr_dtor_57875(this: *mut Self) {
        Self::reset_DispatchResponseTask_ptr(this, std::ptr::null_mut::<RunSimpleAsyncTask_DispatchResponseTask>());
    }

    #[inline]
    pub unsafe fn reset_DispatchResponseTask_ptr(this: *mut Self, __p: *mut RunSimpleAsyncTask_DispatchResponseTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunSimpleAsyncTask_DispatchResponseTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_DispatchResponseTask_ptr(tmp);
        }
    }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn __Cr_dtor_b95cc(this: *mut Self) {
        Self::reset_SyncTask_ptr(this, std::ptr::null_mut::<RunSyncTask_SyncTask>());
    }

    #[inline]
    pub unsafe fn reset_SyncTask_ptr(this: *mut Self, __p: *mut RunSyncTask_SyncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunSyncTask_SyncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_SyncTask_ptr(tmp);
        }
    }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn __Cr_dtor_c0f12(this: *mut Self) {
        Self::reset_TaskWrapper_ptr(this, std::ptr::null_mut::<RunSimpleAsyncTask_TaskWrapper>());
    }

    #[inline]
    pub unsafe fn reset_TaskWrapper_ptr(this: *mut Self, __p: *mut RunSimpleAsyncTask_TaskWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RunSimpleAsyncTask_TaskWrapper> { _empty: 0, _of: std::marker::PhantomData }
                .call_TaskWrapper_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_b9cf3<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b8d58(this: *mut Self) {
        Self::reset_string_ptr(this, std::ptr::null::<basic_string<i8>>());
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }

    #[inline]
    pub unsafe fn reset_string_ptr(this: *mut Self, __p: *const basic_string<i8>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_string_ptr_const_53f1c(tmp);
        }
    }
}

impl __Cr_unique_ptr_b9cf3<CardinalityInterface> {
    #[inline]
    pub unsafe fn __Cr_dtor_4226b(this: *mut Self) {
        Self::reset_CardinalityInterface_ptr(this, std::ptr::null::<CardinalityInterface>());
    }

    #[inline]
    pub unsafe fn reset_CardinalityInterface_ptr(this: *mut Self, __p: *const CardinalityInterface) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CardinalityInterface> { _empty: 0, _of: std::marker::PhantomData }
                .call_CardinalityInterface_ptr(tmp);
        }
    }
}

impl unique_ptr_Segment_fn {
    #[inline]
    pub unsafe fn __Cr_dtor_94a9d(this: *mut Self) {
        Self::reset_Segment_ptr(this, std::ptr::null_mut::<Worklist_Segment<*mut SomeObject, 64>>());
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_84ff0(self) -> *mut Worklist_Segment<*mut SomeObject, 64> { self.__ptr_ }

    #[inline]
    pub unsafe fn reset_Segment_ptr(this: *mut Self, __p: *mut Worklist_Segment<*mut SomeObject, 64>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            rt::known((*this).__deleter_)(tmp);
        }
    }
}

impl __Cr_unique_ptr_141e_5141e {
    #[inline]
    pub unsafe fn __Cr_dtor_c48b7(this: *mut Self) {
        Self::reset___tree_node_ae30_ptr(this, std::ptr::null_mut::<__tree_node_ae30>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_ae30_ptr(this: *mut Self, __p: *mut __tree_node_ae30) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_ae30>>::call___tree_node_ae30_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn __Cr_dtor_a80ce(this: *mut Self) {
        Self::reset___tree_node_1b90_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_1b90_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_a564>::call___tree_node_1b90_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn __Cr_dtor_2d3c1(this: *mut Self) {
        Self::reset___tree_node_505a_ptr(this, std::ptr::null_mut::<__tree_node_505a>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_505a_ptr(this: *mut Self, __p: *mut __tree_node_505a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_505a>>::call___tree_node_505a_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn __Cr_dtor_38392(this: *mut Self) {
        Self::reset___tree_node_050a_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_050a_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_6714>::call___tree_node_050a_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn __Cr_dtor_dd4a3(this: *mut Self) {
        Self::reset___tree_node_6795_ptr(
            this,
            std::ptr::null_mut::<
                __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_6795_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_ce09>::call___tree_node_6795_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn __Cr_dtor_5bcf5(this: *mut Self) {
        Self::reset___tree_node_4bde_ptr(this, std::ptr::null_mut::<__tree_node_4bde>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_4bde_ptr(this: *mut Self, __p: *mut __tree_node_4bde) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_4bde>>::call___tree_node_4bde_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn __Cr_dtor_7d169(this: *mut Self) {
        Self::reset___tree_node_Expectation_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<Expectation, Expectation>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_Expectation_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator___tree_node_Expectation_void_ptr>::call___tree_node_Expectation_void_ptr_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn __Cr_dtor_67040(this: *mut Self) {
        Self::reset_stringstream_ptr(this, std::ptr::null_mut::<stringstream>());
    }

    #[inline]
    pub unsafe fn reset_stringstream_ptr(this: *mut Self, __p: *mut stringstream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<stringstream> { _empty: 0, _of: std::marker::PhantomData }
                .call_stringstream_ptr(tmp);
        }
    }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn __Cr_dtor_c2c90(this: *mut Self) {
        Self::reset_tuple_b790_ptr(this, std::ptr::null_mut::<tuple_b790>());
    }

    #[inline]
    pub unsafe fn reset_tuple_b790_ptr(this: *mut Self, __p: *mut tuple_b790) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<tuple_b790> { _empty: 0, _of: std::marker::PhantomData }
                .call_tuple_b790_ptr(tmp);
        }
    }
}

impl unique_ptr_Expectation {
    #[inline]
    pub unsafe fn __Cr_dtor_40a7d(this: *mut Self) {
        Self::reset_Expectation_ptr(this, std::ptr::null_mut::<Expectation>());
    }

    #[inline]
    pub unsafe fn reset_Expectation_ptr(this: *mut Self, __p: *mut Expectation) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Expectation> { _empty: 0, _of: std::marker::PhantomData }
                .call_Expectation_ptr(tmp);
        }
    }
}

impl unique_ptr_DeathTestFactory {
    #[inline]
    pub unsafe fn __Cr_dtor_e0b73(this: *mut Self) {
        Self::reset_DeathTestFactory_ptr(this, std::ptr::null_mut::<DeathTestFactory>());
    }

    #[inline]
    pub unsafe fn reset_DeathTestFactory_ptr(this: *mut Self, __p: *mut DeathTestFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DeathTestFactory> { _empty: 0, _of: std::marker::PhantomData }
                .call_DeathTestFactory_ptr(tmp);
        }
    }
}

impl unique_ptr_GTestFlagSaver {
    #[inline]
    pub unsafe fn __Cr_dtor_e2590(this: *mut Self) {
        Self::reset_GTestFlagSaver_ptr(this, std::ptr::null_mut::<GTestFlagSaver>());
    }

    #[inline]
    pub unsafe fn reset_GTestFlagSaver_ptr(this: *mut Self, __p: *mut GTestFlagSaver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GTestFlagSaver> { _empty: 0, _of: std::marker::PhantomData }
                .call_GTestFlagSaver_ptr(tmp);
        }
    }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn __Cr_dtor_cc208(this: *mut Self) {
        Self::reset_InternalRunDeathTestFlag_ptr(this, std::ptr::null_mut::<InternalRunDeathTestFlag>());
    }

    #[inline]
    pub unsafe fn reset_InternalRunDeathTestFlag_ptr(this: *mut Self, __p: *mut InternalRunDeathTestFlag) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InternalRunDeathTestFlag> { _empty: 0, _of: std::marker::PhantomData }
                .call_InternalRunDeathTestFlag_ptr(tmp);
        }
    }
}

impl unique_ptr_AbstractSocketWriter {
    #[inline]
    pub unsafe fn __Cr_dtor_6f366(this: *mut Self) {
        Self::reset_AbstractSocketWriter_ptr(this, std::ptr::null_mut::<StreamingListener_AbstractSocketWriter>());
    }

    #[inline]
    pub unsafe fn reset_AbstractSocketWriter_ptr(this: *mut Self, __p: *mut StreamingListener_AbstractSocketWriter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StreamingListener_AbstractSocketWriter> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_AbstractSocketWriter_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Isolate, InspectorIsolateData_IsolateDeleter> {
    #[inline]
    pub unsafe fn __Cr_dtor_53fdd(this: *mut Self) { Self::reset_Isolate_ptr(this, std::ptr::null_mut::<Isolate>()); }

    #[inline]
    pub unsafe fn reset_Isolate_ptr(this: *mut Self, __p: *mut Isolate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            InspectorIsolateData_IsolateDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Processor, Processor_Destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_7d814(this: *mut Self) {
        Self::reset_Processor_ptr(this, std::ptr::null_mut::<Processor>());
    }

    #[inline]
    pub unsafe fn reset_Processor_ptr(this: *mut Self, __p: *mut Processor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            Processor_Destroyer::call(&raw mut (*this).__ptr_ as *mut Processor_Destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_Inspectable_48599 {
    #[inline]
    pub unsafe fn __Cr_dtor_b7a3d(this: *mut Self) {
        Self::__Cr_reset_Inspectable_ptr_09c43(this, std::ptr::null_mut::<Inspectable>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_Inspectable_ptr_09c43(this: *mut Self, __p: *mut Inspectable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Inspectable> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_Inspectable_ptr_const_eb298(tmp);
        }
    }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn __Cr_dtor_7b299(this: *mut Self) {
        Self::reset_StringBufferImpl_ptr(this, std::ptr::null_mut::<StringBufferImpl>());
    }

    #[inline]
    pub unsafe fn reset_StringBufferImpl_ptr(this: *mut Self, __p: *mut StringBufferImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringBufferImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringBufferImpl_ptr(tmp);
        }
    }
}

impl unique_ptr_AccountingAllocator {
    #[inline]
    pub unsafe fn __Cr_dtor_f6c27(this: *mut Self) {
        Self::reset_AccountingAllocator_ptr(this, std::ptr::null_mut::<AccountingAllocator>());
    }

    #[inline]
    pub unsafe fn reset_AccountingAllocator_ptr(this: *mut Self, __p: *mut AccountingAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AccountingAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_AccountingAllocator_ptr(tmp);
        }
    }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn __Cr_dtor_efc12(this: *mut Self) {
        Self::reset_ExecuteStringTask_ptr(this, std::ptr::null_mut::<ExecuteStringTask>());
    }

    #[inline]
    pub unsafe fn reset_ExecuteStringTask_ptr(this: *mut Self, __p: *mut ExecuteStringTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExecuteStringTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExecuteStringTask_ptr(tmp);
        }
    }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn __Cr_dtor_5c2cb(this: *mut Self) {
        Self::reset_ExecuteWrappedStringTask_ptr(this, std::ptr::null_mut::<ExecuteWrappedStringTask>());
    }

    #[inline]
    pub unsafe fn reset_ExecuteWrappedStringTask_ptr(this: *mut Self, __p: *mut ExecuteWrappedStringTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExecuteWrappedStringTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExecuteWrappedStringTask_ptr(tmp);
        }
    }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn __Cr_dtor_e656b(this: *mut Self) {
        Self::reset_SendMessageTask_ptr(this, std::ptr::null_mut::<FrontendChannelImpl_SendMessageTask>());
    }

    #[inline]
    pub unsafe fn reset_SendMessageTask_ptr(this: *mut Self, __p: *mut FrontendChannelImpl_SendMessageTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FrontendChannelImpl_SendMessageTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SendMessageTask_ptr(tmp);
        }
    }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn __Cr_dtor_951ab(this: *mut Self) {
        Self::reset_InspectorIsolateData_ptr(this, std::ptr::null_mut::<InspectorIsolateData>());
    }

    #[inline]
    pub unsafe fn reset_InspectorIsolateData_ptr(this: *mut Self, __p: *mut InspectorIsolateData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InspectorIsolateData> { _empty: 0, _of: std::marker::PhantomData }
                .call_InspectorIsolateData_ptr(tmp);
        }
    }
}

impl unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __Cr_dtor_d7570(this: *mut Self) {
        Self::reset_SetupGlobalTask_ptr(this, std::ptr::null_mut::<InspectorIsolateData_SetupGlobalTask>());
    }

    #[inline]
    pub unsafe fn reset_SetupGlobalTask_ptr(this: *mut Self, __p: *mut InspectorIsolateData_SetupGlobalTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InspectorIsolateData_SetupGlobalTask> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_SetupGlobalTask_ptr(tmp);
        }
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn __Cr_dtor_70aad(this: *mut Self) {
        Self::reset_SendMessageToBackendTask_ptr(this, std::ptr::null_mut::<SendMessageToBackendTask>());
    }

    #[inline]
    pub unsafe fn reset_SendMessageToBackendTask_ptr(this: *mut Self, __p: *mut SendMessageToBackendTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SendMessageToBackendTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_SendMessageToBackendTask_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_SetTimeoutTask_da058 {
    #[inline]
    pub unsafe fn __Cr_dtor_738bc(this: *mut Self) {
        Self::__Cr_reset_SetTimeoutTask_ptr_cebb1(this, std::ptr::null_mut::<SetTimeoutTask>());
    }

    #[inline]
    pub unsafe fn __Cr_reset_SetTimeoutTask_ptr_cebb1(this: *mut Self, __p: *mut SetTimeoutTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SetTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .__Cr_call_SetTimeoutTask_ptr_const_6e3bd(tmp);
        }
    }
}

impl unique_ptr_WasmModule {
    #[inline]
    pub unsafe fn __Cr_dtor_46553(this: *mut Self) {
        Self::reset_WasmModule_ptr(this, std::ptr::null_mut::<WasmModule>());
    }

    #[inline]
    pub unsafe fn reset_WasmModule_ptr(this: *mut Self, __p: *mut WasmModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WasmModule> { _empty: 0, _of: std::marker::PhantomData }
                .call_WasmModule_ptr(tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Config, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_758bd(this: *mut Self) { Self::reset_Config_ptr(this, std::ptr::null_mut::<Config>()); }

    #[inline]
    pub unsafe fn reset_Config_ptr(this: *mut Self, __p: *mut Config) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Config(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Engine, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_ff24c(this: *mut Self) { Self::reset_Engine_ptr(this, std::ptr::null_mut::<Engine>()); }

    #[inline]
    pub unsafe fn reset_Engine_ptr(this: *mut Self, __p: *mut Engine) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Engine(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Foreign, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_73e34(this: *mut Self) { Self::reset_Foreign_ptr(this, std::ptr::null_mut::<Foreign>()); }

    #[inline]
    pub unsafe fn reset_Foreign_ptr(this: *mut Self, __p: *mut Foreign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Foreign(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Global, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_5dbac(this: *mut Self) { Self::reset_Global_ptr(this, std::ptr::null_mut::<Global>()); }

    #[inline]
    pub unsafe fn reset_Global_ptr(this: *mut Self, __p: *mut Global) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Global(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Memory, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_46d49(this: *mut Self) { Self::reset_Memory_ptr(this, std::ptr::null_mut::<Memory>()); }

    #[inline]
    pub unsafe fn reset_Memory_ptr(this: *mut Self, __p: *mut Memory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Memory(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Ref, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_3c030(this: *mut Self) { Self::reset_Ref_ptr(this, std::ptr::null_mut::<Ref>()); }

    #[inline]
    pub unsafe fn reset_Ref_ptr(this: *mut Self, __p: *mut Ref) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Ref(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Shared_Module, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_1b969(this: *mut Self) {
        Self::reset_Shared_Module_ptr(this, std::ptr::null_mut::<Shared_Module>());
    }

    #[inline]
    pub unsafe fn reset_Shared_Module_ptr(this: *mut Self, __p: *mut Shared_Module) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Shared_Module(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<StoreImpl, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_1cd7f(this: *mut Self) {
        Self::reset_StoreImpl_ptr(this, std::ptr::null_mut::<StoreImpl>());
    }

    #[inline]
    pub unsafe fn reset_StoreImpl_ptr(this: *mut Self, __p: *mut StoreImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_StoreImpl(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<Table, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_d3a15(this: *mut Self) { Self::reset_Table_ptr(this, std::ptr::null_mut::<Table>()); }

    #[inline]
    pub unsafe fn reset_Table_ptr(this: *mut Self, __p: *mut Table) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Table(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_config_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_46906(this: *mut Self) {
        Self::reset_wasm_config_t_ptr(this, std::ptr::null_mut::<wasm_config_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_config_t_ptr(this: *mut Self, __p: *mut wasm_config_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_config_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_exporttype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_3ee80(this: *mut Self) {
        Self::reset_wasm_exporttype_t_ptr(this, std::ptr::null_mut::<wasm_exporttype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_exporttype_t_ptr(this: *mut Self, __p: *mut wasm_exporttype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_exporttype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_extern_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_782e7(this: *mut Self) {
        Self::reset_wasm_extern_t_ptr(this, std::ptr::null_mut::<wasm_extern_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_extern_t_ptr(this: *mut Self, __p: *mut wasm_extern_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_extern_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_externtype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_f6c21(this: *mut Self) {
        Self::reset_wasm_externtype_t_ptr(this, std::ptr::null_mut::<wasm_externtype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_externtype_t_ptr(this: *mut Self, __p: *mut wasm_externtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_externtype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_frame_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_4d1cb(this: *mut Self) {
        Self::reset_wasm_frame_t_ptr(this, std::ptr::null_mut::<wasm_frame_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_frame_t_ptr(this: *mut Self, __p: *mut wasm_frame_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_frame_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_functype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_6be34(this: *mut Self) {
        Self::reset_wasm_functype_t_ptr(this, std::ptr::null_mut::<wasm_functype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_functype_t_ptr(this: *mut Self, __p: *mut wasm_functype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_functype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_globaltype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_fbf5d(this: *mut Self) {
        Self::reset_wasm_globaltype_t_ptr(this, std::ptr::null_mut::<wasm_globaltype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_globaltype_t_ptr(this: *mut Self, __p: *mut wasm_globaltype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_globaltype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_importtype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_23639(this: *mut Self) {
        Self::reset_wasm_importtype_t_ptr(this, std::ptr::null_mut::<wasm_importtype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_importtype_t_ptr(this: *mut Self, __p: *mut wasm_importtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_importtype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_memorytype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_ee8e6(this: *mut Self) {
        Self::reset_wasm_memorytype_t_ptr(this, std::ptr::null_mut::<wasm_memorytype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_memorytype_t_ptr(this: *mut Self, __p: *mut wasm_memorytype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_memorytype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_ref_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_d3c74(this: *mut Self) {
        Self::reset_wasm_ref_t_ptr(this, std::ptr::null_mut::<wasm_ref_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_ref_t_ptr(this: *mut Self, __p: *mut wasm_ref_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_ref_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_tabletype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_dd754(this: *mut Self) {
        Self::reset_wasm_tabletype_t_ptr(this, std::ptr::null_mut::<wasm_tabletype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_tabletype_t_ptr(this: *mut Self, __p: *mut wasm_tabletype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_tabletype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_trap_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_e618f(this: *mut Self) {
        Self::reset_wasm_trap_t_ptr(this, std::ptr::null_mut::<wasm_trap_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_trap_t_ptr(this: *mut Self, __p: *mut wasm_trap_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_trap_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl __Cr_unique_ptr_3dab3<wasm_valtype_t, destroyer> {
    #[inline]
    pub unsafe fn __Cr_dtor_6807a(this: *mut Self) {
        Self::reset_wasm_valtype_t_ptr(this, std::ptr::null_mut::<wasm_valtype_t>());
    }

    #[inline]
    pub unsafe fn reset_wasm_valtype_t_ptr(this: *mut Self, __p: *mut wasm_valtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_valtype_t(&raw mut (*this).__ptr_ as *mut destroyer, tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_Node_ptr_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node_ptr_array) { unique_ptr_Node_ptr_array::__Cr_dtor_1d923(this) }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_f345d(self) -> bool { !self.__ptr_.is_null() }
}

#[inline]
pub unsafe fn op_eq_const_i8_array_569b(__x: unique_ptr_const_i8_array, p2: *mut rt::c_void) -> bool {
    !__x.__Cr_to_bool_const_f345d()
}

#[inline]
pub unsafe fn op_eq_const_string_6f57(__x: __Cr_unique_ptr_b9cf3<basic_string<i8>>, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn make_unique_AsyncTask_unique_ptr_Task_0(__args: *mut __Cr_unique_ptr_Task_e37ca) -> unique_ptr_AsyncTask {
    unique_ptr_AsyncTask::new_165(rt::new_at(
        rt::operator_new(size_of::<RunAsyncTask_AsyncTask>()) as *mut RunAsyncTask_AsyncTask,
        RunAsyncTask_AsyncTask::new(__Cr_unique_ptr_Task_e37ca::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_SyncTask_d273(
    __args: *mut Semaphore,
    __args_2: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
) -> unique_ptr_SyncTask {
    unique_ptr_SyncTask::new_165(rt::new_at(rt::operator_new(size_of::<RunSyncTask_SyncTask>()) as *mut RunSyncTask_SyncTask, RunSyncTask_SyncTask::new(__args, &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_new_function_fn_ref_c540c(__args_2)).0)))
}

#[inline]
pub unsafe fn make_unique_TaskWrapper_5b6f(
    __args: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>,
    __args_2: *mut *mut TaskRunner,
    __args_3: *mut unique_ptr_DispatchResponseTask,
) -> unique_ptr_TaskWrapper {
    unique_ptr_TaskWrapper::new_165(rt::new_at(rt::operator_new(size_of::<RunSimpleAsyncTask_TaskWrapper>()) as *mut RunSimpleAsyncTask_TaskWrapper, RunSimpleAsyncTask_TaskWrapper::new(&mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_new_function_fn_ref_149b3(__args)).0, *__args_2, __Cr_unique_ptr_Task_e37ca::__Cr_new_T_192_5224d::<RunSimpleAsyncTask_DispatchResponseTask>(__args_3))))
}

#[inline]
pub unsafe fn make_unique_string_0() -> unique_ptr_string {
    let p_1 = rt::operator_new(size_of::<basic_string<i8>>()) as *mut basic_string<i8>;
    <basic_string<i8>>::ctor(p_1);
    unique_ptr_string::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_StringBufferImpl_0(
    isolate: *mut Isolate,
    string: Local<String_>,
) -> unique_ptr_StringBufferImpl {
    let p_1 = rt::operator_new(size_of::<StringBufferImpl>()) as *mut StringBufferImpl;
    StringBufferImpl::ctor(p_1, isolate, string);
    unique_ptr_StringBufferImpl::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_AccountingAllocator_0() -> unique_ptr_AccountingAllocator {
    let p_1 = rt::operator_new(size_of::<AccountingAllocator>()) as *mut AccountingAllocator;
    AccountingAllocator::ctor(p_1);
    unique_ptr_AccountingAllocator::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExecuteStringTask_0(
    expression: *const basic_string<i8>,
    context_group_id: i32,
) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor(p_1, expression, context_group_id);
    unique_ptr_ExecuteStringTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExecuteStringTask_0_Isolate_ptr(
    isolate: *mut Isolate,
    context_group_id: i32,
    expression: *const vector_u16,
    name: Local<String_>,
    line_offset: Local<Integer>,
    column_offset: Local<Integer>,
    is_module: Local<Boolean>,
    evaluate: bool,
) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor_Isolate_ptr(
        p_1,
        isolate,
        context_group_id,
        expression,
        name,
        line_offset,
        column_offset,
        is_module,
        evaluate,
    );
    unique_ptr_ExecuteStringTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_ExecuteWrappedStringTask_0(
    isolate: *mut Isolate,
    context_group_id: i32,
    expression: *const vector_u16,
    name: Local<String_>,
) -> unique_ptr_ExecuteWrappedStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteWrappedStringTask>()) as *mut ExecuteWrappedStringTask;
    ExecuteWrappedStringTask::ctor(p_1, isolate, context_group_id, expression, name);
    unique_ptr_ExecuteWrappedStringTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_SendMessageTask_d611(
    __args: *mut shared_ptr<FrontendChannelImpl>,
    __args_2: *mut unique_ptr_StringBuffer,
) -> unique_ptr_SendMessageTask {
    unique_ptr_SendMessageTask::new_165(rt::new_at(
        rt::operator_new(size_of::<FrontendChannelImpl_SendMessageTask>()) as *mut FrontendChannelImpl_SendMessageTask,
        FrontendChannelImpl_SendMessageTask::new(
            <shared_ptr<FrontendChannelImpl>>::__Cr_new_T_8c1f9(__args),
            unique_ptr_StringBuffer::new(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_SendMessageToBackendTask_0(
    session_id: i32,
    message: *const vector_u16,
) -> unique_ptr_SendMessageToBackendTask {
    let p_1 = rt::operator_new(size_of::<SendMessageToBackendTask>()) as *mut SendMessageToBackendTask;
    SendMessageToBackendTask::ctor(p_1, session_id, message);
    unique_ptr_SendMessageToBackendTask::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_Zone_0(allocator: *mut AccountingAllocator, name: *const i8) -> unique_ptr_Zone {
    let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
    Zone::ctor(p_1, allocator, name);
    unique_ptr_Zone::new_165(p_1)
}

#[inline]
pub unsafe fn make_unique_FuzzerSupport_0(argc: *mut i32, argv: *mut *mut *mut i8) -> unique_ptr_FuzzerSupport {
    let p_1 = rt::operator_new(size_of::<FuzzerSupport>()) as *mut FuzzerSupport;
    FuzzerSupport::ctor(p_1, argc, argv);
    unique_ptr_FuzzerSupport::new_165(p_1)
}

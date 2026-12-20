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
use crate::include::v8_inspector::{StringBuffer, V8Inspector, V8InspectorSession_Inspectable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Boolean, Local_Function, Local_Int32, Local_Integer, Local_String_};
use crate::include::v8_platform::Platform;
use crate::lib::__hash_table::{
    __bucket_list_deallocator_0095, __bucket_list_deallocator_b6cf, __hash_node_base_5e66,
    __hash_node_base___hash_node_string_void_ptr_ptr,
};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    __unique_ptr_array_bounds_stateless, unique_ptr_f517, unique_ptr_ff13, unique_ptr_i8_array,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::vector::Vector_const_u8;
use crate::src::bigint::bigint::{Processor, Processor_Destroyer};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Platform_41566, default_delete_StringBuffer, default_delete_const_i8_array,
    unique_ptr_IncrementalMarkingSchedule, unique_ptr_NamesProvider, unique_ptr_StringBuffer, unique_ptr_V8Inspector,
    unique_ptr_Zone, unique_ptr_const_i8_array,
};
use crate::src::copies::lib::__tree::{__tree_32b9___tree_deleter, __tree_node___value_type_u32_u32_void_ptr};
use crate::src::copies::lib::__utility::swap::swap_string_ptr;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::wasm::c_api::{
    StoreImpl, wasm_config_t, wasm_exporttype_t, wasm_extern_t, wasm_externtype_t, wasm_frame_t, wasm_functype_t,
    wasm_globaltype_t, wasm_importtype_t, wasm_memorytype_t, wasm_ref_t, wasm_tabletype_t, wasm_trap_t, wasm_valtype_t,
};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::{AccountingAllocator, AccountingAllocator_vtable};
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__functional::function::function_fn;
use crate::test_::common::copies::lib::__hash_table::{
    __bucket_list_deallocator_021f, __bucket_list_deallocator_c1eb, __bucket_list_deallocator_c657, __hash_node_06fd,
    __hash_node_b3e6, __hash_node_base_0a3e, __hash_node_base_1805, __hash_node_base_d262, __hash_node_destructor_0ad2,
    __hash_node_destructor_1982, __hash_node_destructor_ccc3, __hash_node_e3c2,
};
use crate::test_::common::copies::lib::__memory::array_cookie::{
    __get_array_cookie_Val, __get_array_cookie_unique_ptr_ExportType_destroyer,
    __get_array_cookie_unique_ptr_ExternType_destroyer, __get_array_cookie_unique_ptr_Extern_destroyer,
    __get_array_cookie_unique_ptr_Frame_destroyer, __get_array_cookie_unique_ptr_FuncType_destroyer,
    __get_array_cookie_unique_ptr_GlobalType_destroyer, __get_array_cookie_unique_ptr_ImportType_destroyer,
    __get_array_cookie_unique_ptr_MemoryType_destroyer, __get_array_cookie_unique_ptr_TableType_destroyer,
    __get_array_cookie_unique_ptr_ValType_destroyer,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __to_address_19fc, __to_address_7b98, __to_address_8f45, __to_address_Extern_ptr, __to_address_Val,
    __to_address_unique_ptr_ExportType_destroyer, __to_address_unique_ptr_ExternType_destroyer,
    __to_address_unique_ptr_Extern_destroyer, __to_address_unique_ptr_Frame_destroyer,
    __to_address_unique_ptr_FuncType_destroyer, __to_address_unique_ptr_GlobalType_destroyer,
    __to_address_unique_ptr_ImportType_destroyer, __to_address_unique_ptr_MemoryType_destroyer,
    __to_address_unique_ptr_TableType_destroyer, __to_address_unique_ptr_ValType_destroyer,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_FrontendChannelImpl;
use crate::test_::common::copies::lib::__memory::unique_temporary_buffer::__temporary_buffer_deleter_TestInfo_ptr;
use crate::test_::common::copies::lib::__tree::{
    __tree_node_050a, __tree_node_1b90, __tree_node_4bde, __tree_node_505a, __tree_node_6795,
    __tree_node_Expectation_void_ptr, __tree_node___value_type_i32_u32_void_ptr, __tree_node_a95f, __tree_node_ae30,
    __tree_node_destructor_223b, __tree_node_destructor_26e6, __tree_node_destructor_2d27, __tree_node_destructor_593a,
    __tree_node_destructor_79b2, __tree_node_destructor_a6ea, __tree_node_destructor_d1c4, __tree_node_destructor_f4a5,
    __tree_node_destructor_f62f,
};
use crate::test_::common::copies::lib::__utility::swap::swap_default_delete_string;
use crate::test_::common::copies::lib::sstream::stringstream_vtable;
use crate::test_::common::copies::lib::tuple::tuple_b790;
use crate::test_::common::copies::src::heap::base::worklist::Worklist_SomeObject_ptr_64_Segment;
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::test_::inspector::frontend_channel::{
    FrontendChannelImpl_SendMessageTask, FrontendChannelImpl_SendMessageTask_vtable,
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
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::{
    CardinalityInterface, CardinalityInterface_vtable,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, DeathTestFactory_vtable, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    TestFactoryImpl_01ab, TestFactoryImpl_01ab_vtable, TestFactoryImpl_047d, TestFactoryImpl_047d_vtable,
    TestFactoryImpl_26dd, TestFactoryImpl_26dd_vtable, TestFactoryImpl_3408, TestFactoryImpl_3408_vtable,
    TestFactoryImpl_3545, TestFactoryImpl_3545_vtable, TestFactoryImpl_3ae7, TestFactoryImpl_3ae7_vtable,
    TestFactoryImpl_4e96, TestFactoryImpl_4e96_vtable, TestFactoryImpl_4ff3, TestFactoryImpl_4ff3_vtable,
    TestFactoryImpl_61ba, TestFactoryImpl_61ba_vtable, TestFactoryImpl_7802, TestFactoryImpl_7802_vtable,
    TestFactoryImpl_7d32, TestFactoryImpl_7d32_vtable, TestFactoryImpl_86bf, TestFactoryImpl_86bf_vtable,
    TestFactoryImpl_89d2, TestFactoryImpl_89d2_vtable, TestFactoryImpl_8b6b, TestFactoryImpl_8b6b_vtable,
    TestFactoryImpl_927a, TestFactoryImpl_927a_vtable, TestFactoryImpl_96d0, TestFactoryImpl_96d0_vtable,
    TestFactoryImpl_99f2, TestFactoryImpl_99f2_vtable, TestFactoryImpl_9acf, TestFactoryImpl_9acf_vtable,
    TestFactoryImpl_ActiveSystemPagesTest_Add_Test, TestFactoryImpl_ActiveSystemPagesTest_Add_Test_vtable,
    TestFactoryImpl_ActiveSystemPagesTest_Clear_Test, TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_vtable,
    TestFactoryImpl_BasicSlotSet_Iterate_Test, TestFactoryImpl_BasicSlotSet_Iterate_Test_vtable,
    TestFactoryImpl_BasicSlotSet_RemoveRange_Test, TestFactoryImpl_BasicSlotSet_RemoveRange_Test_vtable,
    TestFactoryImpl_BasicSlotSet_Remove_Test, TestFactoryImpl_BasicSlotSet_Remove_Test_vtable,
    TestFactoryImpl_BytesAndDurationTest_Clear_Test, TestFactoryImpl_BytesAndDurationTest_Clear_Test_vtable,
    TestFactoryImpl_BytesAndDurationTest_Empty_Test, TestFactoryImpl_BytesAndDurationTest_Empty_Test_vtable,
    TestFactoryImpl_WasmCapiCallbacksTest_GC_Test, TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_vtable,
    TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test, TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Globals_Test, TestFactoryImpl_WasmCapiTest_Globals_Test_vtable,
    TestFactoryImpl_WasmCapiTest_HostRef_Test, TestFactoryImpl_WasmCapiTest_HostRef_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Memory_Test, TestFactoryImpl_WasmCapiTest_Memory_Test_vtable,
    TestFactoryImpl_WasmCapiTest_MultiReturn_Test, TestFactoryImpl_WasmCapiTest_MultiReturn_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Recursion_Test, TestFactoryImpl_WasmCapiTest_Recursion_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Reflect_Test, TestFactoryImpl_WasmCapiTest_Reflect_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Regressions_Test, TestFactoryImpl_WasmCapiTest_Regressions_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Serialize_Test, TestFactoryImpl_WasmCapiTest_Serialize_Test_vtable,
    TestFactoryImpl_WasmCapiTest_StartupErrors_Test, TestFactoryImpl_WasmCapiTest_StartupErrors_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Table_Test, TestFactoryImpl_WasmCapiTest_Table_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Threads_Test, TestFactoryImpl_WasmCapiTest_Threads_Test_vtable,
    TestFactoryImpl_WasmCapiTest_Traps_Test, TestFactoryImpl_WasmCapiTest_Traps_Test_vtable,
    TestFactoryImpl_WorkListTest_Clear_Test, TestFactoryImpl_WorkListTest_Clear_Test_vtable,
    TestFactoryImpl_WorkListTest_CreateEmpty_Test, TestFactoryImpl_WorkListTest_CreateEmpty_Test_vtable,
    TestFactoryImpl_WorkListTest_GlobalUpdate_Test, TestFactoryImpl_WorkListTest_GlobalUpdate_Test_vtable,
    TestFactoryImpl_WorkListTest_LocalClear_Test, TestFactoryImpl_WorkListTest_LocalClear_Test_vtable,
    TestFactoryImpl_WorkListTest_LocalPushPop_Test, TestFactoryImpl_WorkListTest_LocalPushPop_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentClear_Test, TestFactoryImpl_WorkListTest_SegmentClear_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentCreate_Test, TestFactoryImpl_WorkListTest_SegmentCreate_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test, TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentIsFull_Test, TestFactoryImpl_WorkListTest_SegmentIsFull_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentPushPop_Test, TestFactoryImpl_WorkListTest_SegmentPushPop_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentPush_Test, TestFactoryImpl_WorkListTest_SegmentPush_Test_vtable,
    TestFactoryImpl_WorkListTest_SegmentUpdate_Test, TestFactoryImpl_WorkListTest_SegmentUpdate_Test_vtable,
    TestFactoryImpl_a15a, TestFactoryImpl_a15a_vtable, TestFactoryImpl_a449, TestFactoryImpl_a449_vtable,
    TestFactoryImpl_a4d7, TestFactoryImpl_a4d7_vtable, TestFactoryImpl_ac96, TestFactoryImpl_ac96_vtable,
    TestFactoryImpl_bcf7, TestFactoryImpl_bcf7_vtable, TestFactoryImpl_be43, TestFactoryImpl_be43_vtable,
    TestFactoryImpl_bfb5, TestFactoryImpl_bfb5_vtable, TestFactoryImpl_c29c, TestFactoryImpl_c29c_vtable,
    TestFactoryImpl_c7c9, TestFactoryImpl_c7c9_vtable, TestFactoryImpl_c83a, TestFactoryImpl_c83a_vtable,
    TestFactoryImpl_cc9b, TestFactoryImpl_cc9b_vtable, TestFactoryImpl_d71e, TestFactoryImpl_d71e_vtable,
    TestFactoryImpl_d7f3, TestFactoryImpl_d7f3_vtable, TestFactoryImpl_ec47, TestFactoryImpl_ec47_vtable,
    TestFactoryImpl_ec56, TestFactoryImpl_ec56_vtable, TestFactoryImpl_f50f, TestFactoryImpl_f50f_vtable,
    TestFactoryImpl_f6f7, TestFactoryImpl_f6f7_vtable, TestFactoryImpl_fa16, TestFactoryImpl_fa16_vtable,
    TestFactoryImpl_feda, TestFactoryImpl_feda_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    ThreadLocal_Sequence_ptr_ValueHolderFactory, ThreadLocal_Sequence_ptr_ValueHolderFactory_vtable,
    ThreadLocal_a690_ValueHolderFactory, ThreadLocal_a690_ValueHolderFactory_vtable,
    ThreadLocal_vector_TraceInfo_ValueHolderFactory, ThreadLocal_vector_TraceInfo_ValueHolderFactory_vtable,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    GTestFlagSaver, StreamingListener_AbstractSocketWriter, StreamingListener_AbstractSocketWriter_vtable,
};
use crate::third_party::wasm_api::wasm::{
    Config, Engine, ExportType, Extern, ExternType, Foreign, Frame, Func, FuncType, Global, GlobalType, ImportType,
    Instance, Memory, MemoryType, Module, Ref, Shared_Module, Store, Table, TableType, Trap, Val, ValType, destroyer,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AsyncTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DispatchResponseTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SyncTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TaskWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_const_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_const_CardinalityInterface {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_stringstream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_3086 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Expectation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DeathTestFactory {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GTestFlagSaver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InternalRunDeathTestFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AbstractSocketWriter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_333f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_322d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_a328 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9f75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ec98 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_348a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_24fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6c90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2cf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_52a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_eb04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_7a65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_68cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_dc2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_5188 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_b94d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_c914 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9dd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_f8c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6dfa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_c48f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_48c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9bb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_553f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_7229 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_60b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_bb2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_1445 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_4348 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6026 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_8502 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2f9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_24f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_1e41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_068b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_5564 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_4b2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_99a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_b208 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_0cd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_e483 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9f66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9445 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_8e0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_5c21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_67d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_3ca2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_906a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_dd77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2f78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_3f40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_71c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_1297 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_8f09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_7ca5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_de41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_4d4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_6f5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_096a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_b51a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_0abb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_c3b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_4dd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ac06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_0a31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_44f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_86b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_df99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_a552 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_d58c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_ValueHolderFactory_4c6d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_ValueHolderFactory_fe721 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_default_delete_ValueHolderFactory_43144 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Inspectable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StringBufferImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AccountingAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExecuteStringTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExecuteWrappedStringTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SendMessageTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SetupGlobalTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InspectorIsolateData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SendMessageToBackendTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SetTimeoutTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Task {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WasmModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FuzzerSupport {
    pub _empty: u8,
}

impl default_delete_Task {
    #[inline]
    pub unsafe fn new_AsyncTask_0(p1: default_delete_AsyncTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_DispatchResponseTask_0(p1: default_delete_DispatchResponseTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_SyncTask_0(p1: default_delete_SyncTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TaskWrapper_0(p1: default_delete_TaskWrapper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExecuteStringTask_0(p1: default_delete_ExecuteStringTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExecuteWrappedStringTask_0(p1: default_delete_ExecuteWrappedStringTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_SendMessageTask_0(p1: default_delete_SendMessageTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_SendMessageToBackendTask_0(p1: default_delete_SendMessageToBackendTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_SetTimeoutTask_0(p1: default_delete_SetTimeoutTask) -> Self { Self { _empty: 0 } }
}

impl default_delete_StringBuffer {
    #[inline]
    pub unsafe fn new_StringBufferImpl_0(p1: default_delete_StringBufferImpl) -> Self { Self { _empty: 0 } }
}

impl crate::src::copies::lib::__memory::unique_ptr::default_delete_Inspectable {
    #[inline]
    pub unsafe fn new_Inspectable_0(p1: default_delete_Inspectable) -> Self { Self { _empty: 0 } }
}

impl default_delete_AsyncTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RunAsyncTask_AsyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunAsyncTask_AsyncTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DispatchResponseTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RunSimpleAsyncTask_DispatchResponseTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSimpleAsyncTask_DispatchResponseTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SyncTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RunSyncTask_SyncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSyncTask_SyncTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TaskWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RunSimpleAsyncTask_TaskWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunSimpleAsyncTask_TaskWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_const_string {
    #[inline]
    pub unsafe fn call(self, __ptr: *const string) {
        if !(__ptr as *mut string).is_null() {
            string::dtor(__ptr as *mut string);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_const_CardinalityInterface {
    #[inline]
    pub unsafe fn call(self, __ptr: *const CardinalityInterface) {
        if !(__ptr as *mut CardinalityInterface).is_null() {
            ((**(__ptr as *const *const CardinalityInterface_vtable)).delete)(__ptr as *mut CardinalityInterface);
        }
    }
}

impl default_delete_string {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut string) {
        if !__ptr.is_null() {
            string::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_stringstream {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut stringstream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const stringstream_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_3086 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut tuple_b790) {
        if !__ptr.is_null() {
            tuple_b790::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Expectation {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Expectation) {
        if !__ptr.is_null() {
            Expectation::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_DeathTestFactory {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DeathTestFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeathTestFactory_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GTestFlagSaver {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GTestFlagSaver) {
        if !__ptr.is_null() {
            GTestFlagSaver::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InternalRunDeathTestFlag) {
        if !__ptr.is_null() {
            InternalRunDeathTestFlag::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_AbstractSocketWriter {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StreamingListener_AbstractSocketWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingListener_AbstractSocketWriter_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_333f {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_4ff3) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_4ff3_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_322d {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_8b6b) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_8b6b_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_a328 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_ActiveSystemPagesTest_Add_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_9f75 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_ActiveSystemPagesTest_Clear_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ec98 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_7d32) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_7d32_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_348a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_be43) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_be43_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_24fa {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_d71e) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_d71e_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6c90 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_61ba) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_61ba_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_2cf9 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_96d0) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_96d0_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_52a2 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_BasicSlotSet_Iterate_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_BasicSlotSet_Iterate_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_eb04 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_BasicSlotSet_RemoveRange_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_7a65 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_BasicSlotSet_Remove_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_BasicSlotSet_Remove_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_68cb {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_BytesAndDurationTest_Clear_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_dc2f {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_BytesAndDurationTest_Empty_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_5188 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_927a) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_927a_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_b94d {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_3545) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_3545_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_c914 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_9acf) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_9acf_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_9dd4 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_3408) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_3408_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_f8c7 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_f50f) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_f50f_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6dfa {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_ec56) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_ec56_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_c48f {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_89d2) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_89d2_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_48c5 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_bfb5) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_bfb5_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_9bb9 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_c29c) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_c29c_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_553f {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_a449) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_a449_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_7229 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_ac96) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_ac96_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_60b2 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_fa16) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_fa16_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_bb2c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_feda) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_feda_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_1445 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_bcf7) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_bcf7_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_4348 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_7802) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_7802_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6026 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_d7f3) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_d7f3_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_8502 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_Clear_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_Clear_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_2f9c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_CreateEmpty_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_24f1 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_a4d7) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_a4d7_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_1e41 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_99f2) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_99f2_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_068b {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_c7c9) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_c7c9_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_5564 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_GlobalUpdate_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_4b2c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_LocalClear_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_LocalClear_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_99a6 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_LocalPushPop_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_b208 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_047d) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_047d_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_0cd4 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_c83a) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_c83a_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_e483 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_cc9b) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_cc9b_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_9f66 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentClear_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentClear_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_9445 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentCreate_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_8e0c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_5c21 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentIsFull_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_67d6 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentPushPop_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_3ca2 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentPush_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentPush_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_906a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_f6f7) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_f6f7_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_dd77 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WorkListTest_SegmentUpdate_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_2f78 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_3ae7) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_3ae7_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_3f40 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiCallbacksTest_GC_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_71c5 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_1297 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_ec47) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_ec47_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_8f09 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_86bf) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_86bf_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_7ca5 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_4e96) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_4e96_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_de41 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_01ab) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_01ab_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_4d4a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Globals_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Globals_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_6f5a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_HostRef_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_HostRef_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_096a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_26dd) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_26dd_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_b51a {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Memory_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Memory_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_0abb {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_MultiReturn_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_c3b4 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_a15a) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_a15a_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_4dd1 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Recursion_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Recursion_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ac06 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Reflect_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Reflect_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_0a31 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Regressions_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Regressions_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_44f1 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Serialize_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Serialize_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_86b4 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_StartupErrors_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_df99 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Table_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Table_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_a552 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Threads_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Threads_Test_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_d58c {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TestFactoryImpl_WasmCapiTest_Traps_Test) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestFactoryImpl_WasmCapiTest_Traps_Test_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_ValueHolderFactory_4c6d5 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadLocal_vector_TraceInfo_ValueHolderFactory_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_ValueHolderFactory_fe721 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadLocal_Sequence_ptr_ValueHolderFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadLocal_Sequence_ptr_ValueHolderFactory_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_ValueHolderFactory_43144 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ThreadLocal_a690_ValueHolderFactory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ThreadLocal_a690_ValueHolderFactory_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Inspectable {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Inspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Inspectable_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StringBufferImpl {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StringBufferImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferImpl_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AccountingAllocator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AccountingAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AccountingAllocator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExecuteStringTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExecuteStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteStringTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExecuteWrappedStringTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecuteWrappedStringTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SendMessageTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FrontendChannelImpl_SendMessageTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FrontendChannelImpl_SendMessageTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SetupGlobalTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InspectorIsolateData_SetupGlobalTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectorIsolateData_SetupGlobalTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_InspectorIsolateData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InspectorIsolateData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectorIsolateData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SendMessageToBackendTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SendMessageToBackendTask_vtable)).delete)(__ptr);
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

impl default_delete_Task {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TaskRunner_Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskRunner_Task_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WasmModule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WasmModule) {
        if !__ptr.is_null() {
            WasmModule::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_FuzzerSupport {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FuzzerSupport) {
        if !__ptr.is_null() {
            FuzzerSupport::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_9fe3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_1eaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_c0ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_unique_ptr_Frame_destroyer_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_113e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_cfd3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_a185 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_95d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_2cae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_052e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Node_ptr_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Extern_ptr_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Val_array {
    pub _empty: u8,
}

impl default_delete_9fe3 {
    #[inline]
    pub unsafe fn call_c60f(self, __ptr: *mut unique_ptr_ExportType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_1eaa {
    #[inline]
    pub unsafe fn call_unique_ptr_Extern_destroyer_0(self, __ptr: *mut unique_ptr_Extern_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_c0ba {
    #[inline]
    pub unsafe fn call_fc98(self, __ptr: *mut unique_ptr_ExternType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn call_unique_ptr_Frame_destroyer_0(self, __ptr: *mut unique_ptr_Frame_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_113e {
    #[inline]
    pub unsafe fn call_unique_ptr_FuncType_destroyer_0(self, __ptr: *mut unique_ptr_FuncType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_cfd3 {
    #[inline]
    pub unsafe fn call_4d6f(self, __ptr: *mut unique_ptr_GlobalType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_a185 {
    #[inline]
    pub unsafe fn call_2608(self, __ptr: *mut unique_ptr_ImportType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_95d3 {
    #[inline]
    pub unsafe fn call_c38e(self, __ptr: *mut unique_ptr_MemoryType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_2cae {
    #[inline]
    pub unsafe fn call_unique_ptr_TableType_destroyer_0(self, __ptr: *mut unique_ptr_TableType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_052e {
    #[inline]
    pub unsafe fn call_unique_ptr_ValType_destroyer_0(self, __ptr: *mut unique_ptr_ValType_destroyer) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

impl default_delete_Node_ptr_array {
    #[inline]
    pub unsafe fn call_Node_ptr_0(self, __ptr: *mut *mut Node) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Extern_ptr_array {
    #[inline]
    pub unsafe fn call_Extern_ptr_0(self, __ptr: *mut *mut Extern) {
        if !__ptr.is_null() {
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Val_array {
    #[inline]
    pub unsafe fn call_Val_0(self, __ptr: *mut Val) {
        if !__ptr.is_null() {
            let n_1 = rt::array_count(__ptr);
            rt::destroy_array(__ptr, n_1);
            rt::operator_delete(rt::array_room(__ptr));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AsyncTask {
    pub __ptr_: *mut RunAsyncTask_AsyncTask,
}

impl rt::Destroy for unique_ptr_AsyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AsyncTask) { unique_ptr_AsyncTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DispatchResponseTask {
    pub __ptr_: *mut RunSimpleAsyncTask_DispatchResponseTask,
}

impl rt::Destroy for unique_ptr_DispatchResponseTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DispatchResponseTask) { unique_ptr_DispatchResponseTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SyncTask {
    pub __ptr_: *mut RunSyncTask_SyncTask,
}

impl rt::Destroy for unique_ptr_SyncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SyncTask) { unique_ptr_SyncTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TaskWrapper {
    pub __ptr_: *mut RunSimpleAsyncTask_TaskWrapper,
}

impl rt::Destroy for unique_ptr_TaskWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TaskWrapper) { unique_ptr_TaskWrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_const_string {
    pub __ptr_: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_const_CardinalityInterface {
    pub __ptr_: *const CardinalityInterface,
}

impl rt::Destroy for unique_ptr_const_CardinalityInterface {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_const_CardinalityInterface) {
        unique_ptr_const_CardinalityInterface::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Segment_fn {
    pub __ptr_: *mut Worklist_SomeObject_ptr_64_Segment,
    pub __deleter_: Option<unsafe fn(*mut Worklist_SomeObject_ptr_64_Segment)>,
}

impl rt::Destroy for unique_ptr_Segment_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Segment_fn) { unique_ptr_Segment_fn::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4823 {
    pub __ptr_: *mut __hash_node_b3e6,
    pub __deleter_: __hash_node_destructor_1982,
}

impl rt::Destroy for unique_ptr_4823 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4823) { unique_ptr_4823::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c59f {
    pub __ptr_: *mut __hash_node_e3c2,
    pub __deleter_: __hash_node_destructor_ccc3,
}

impl rt::Destroy for unique_ptr_c59f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c59f) { unique_ptr_c59f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9164 {
    pub __ptr_: *mut __hash_node_06fd,
    pub __deleter_: __hash_node_destructor_0ad2,
}

impl rt::Destroy for unique_ptr_9164 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9164) { unique_ptr_9164::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_141e {
    pub __ptr_: *mut __tree_node_ae30,
    pub __deleter_: __tree_node_destructor_26e6,
}

impl rt::Destroy for unique_ptr_141e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_141e) { unique_ptr_141e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c0bd {
    pub __ptr_: *mut __tree_node_1b90,
    pub __deleter_: __tree_node_destructor_79b2,
}

impl rt::Destroy for unique_ptr_c0bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c0bd) { unique_ptr_c0bd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0368 {
    pub __ptr_: *mut __tree_node_505a,
    pub __deleter_: __tree_node_destructor_a6ea,
}

impl rt::Destroy for unique_ptr_0368 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0368) { unique_ptr_0368::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_32a6 {
    pub __ptr_: *mut __tree_node___value_type_i32_u32_void_ptr,
    pub __deleter_: __tree_node_destructor_d1c4,
}

impl rt::Destroy for unique_ptr_32a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_32a6) { unique_ptr_32a6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1b56 {
    pub __ptr_: *mut __tree_node_050a,
    pub __deleter_: __tree_node_destructor_f62f,
}

impl rt::Destroy for unique_ptr_1b56 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1b56) { unique_ptr_1b56::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_abc7 {
    pub __ptr_: *mut __tree_node_6795,
    pub __deleter_: __tree_node_destructor_593a,
}

impl rt::Destroy for unique_ptr_abc7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_abc7) { unique_ptr_abc7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_179b {
    pub __ptr_: *mut __tree_node___value_type_u32_u32_void_ptr,
    pub __deleter_: __tree_32b9___tree_deleter,
}

impl rt::Destroy for unique_ptr_179b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_179b) { unique_ptr_179b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2de0 {
    pub __ptr_: *mut __tree_node_4bde,
    pub __deleter_: __tree_node_destructor_2d27,
}

impl rt::Destroy for unique_ptr_2de0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2de0) { unique_ptr_2de0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_53e9 {
    pub __ptr_: *mut __tree_node_Expectation_void_ptr,
    pub __deleter_: __tree_node_destructor_f4a5,
}

impl rt::Destroy for unique_ptr_53e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_53e9) { unique_ptr_53e9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e074 {
    pub __ptr_: *mut __tree_node_a95f,
    pub __deleter_: __tree_node_destructor_223b,
}

impl rt::Destroy for unique_ptr_e074 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e074) { unique_ptr_e074::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_string {
    pub __ptr_: *mut string,
}

impl rt::Destroy for unique_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_string) { unique_ptr_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_stringstream {
    pub __ptr_: *mut stringstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_884c {
    pub __ptr_: *mut tuple_b790,
}

impl rt::Destroy for unique_ptr_884c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_884c) { unique_ptr_884c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Expectation {
    pub __ptr_: *mut Expectation,
}

impl rt::Destroy for unique_ptr_Expectation {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Expectation) { unique_ptr_Expectation::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TestInfo_ptr___destruct_n_ref {
    pub __ptr_: *mut *mut TestInfo,
    pub __deleter_: *mut __destruct_n,
}

impl rt::Destroy for unique_ptr_TestInfo_ptr___destruct_n_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestInfo_ptr___destruct_n_ref) {
        unique_ptr_TestInfo_ptr___destruct_n_ref::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TestInfo_ptr_da0a {
    pub __ptr_: *mut *mut TestInfo,
    pub __deleter_: __temporary_buffer_deleter_TestInfo_ptr,
}

impl rt::Destroy for unique_ptr_TestInfo_ptr_da0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TestInfo_ptr_da0a) { unique_ptr_TestInfo_ptr_da0a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DeathTestFactory {
    pub __ptr_: *mut DeathTestFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GTestFlagSaver {
    pub __ptr_: *mut GTestFlagSaver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InternalRunDeathTestFlag {
    pub __ptr_: *mut InternalRunDeathTestFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AbstractSocketWriter {
    pub __ptr_: *mut StreamingListener_AbstractSocketWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ffc2 {
    pub __ptr_: *mut TestFactoryImpl_4ff3,
}

impl rt::Destroy for unique_ptr_ffc2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ffc2) { unique_ptr_ffc2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a74f {
    pub __ptr_: *mut TestFactoryImpl_8b6b,
}

impl rt::Destroy for unique_ptr_a74f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a74f) { unique_ptr_a74f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cb44 {
    pub __ptr_: *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test,
}

impl rt::Destroy for unique_ptr_cb44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cb44) { unique_ptr_cb44::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e186 {
    pub __ptr_: *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test,
}

impl rt::Destroy for unique_ptr_e186 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e186) { unique_ptr_e186::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1bff {
    pub __ptr_: *mut TestFactoryImpl_7d32,
}

impl rt::Destroy for unique_ptr_1bff {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1bff) { unique_ptr_1bff::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6142 {
    pub __ptr_: *mut TestFactoryImpl_be43,
}

impl rt::Destroy for unique_ptr_6142 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6142) { unique_ptr_6142::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b564 {
    pub __ptr_: *mut TestFactoryImpl_d71e,
}

impl rt::Destroy for unique_ptr_b564 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b564) { unique_ptr_b564::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3f75 {
    pub __ptr_: *mut TestFactoryImpl_61ba,
}

impl rt::Destroy for unique_ptr_3f75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3f75) { unique_ptr_3f75::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_d776 {
    pub __ptr_: *mut TestFactoryImpl_96d0,
}

impl rt::Destroy for unique_ptr_d776 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d776) { unique_ptr_d776::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5f30 {
    pub __ptr_: *mut TestFactoryImpl_BasicSlotSet_Iterate_Test,
}

impl rt::Destroy for unique_ptr_5f30 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5f30) { unique_ptr_5f30::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4770 {
    pub __ptr_: *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test,
}

impl rt::Destroy for unique_ptr_4770 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4770) { unique_ptr_4770::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_554c {
    pub __ptr_: *mut TestFactoryImpl_BasicSlotSet_Remove_Test,
}

impl rt::Destroy for unique_ptr_554c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_554c) { unique_ptr_554c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_79ea {
    pub __ptr_: *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test,
}

impl rt::Destroy for unique_ptr_79ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_79ea) { unique_ptr_79ea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_546d {
    pub __ptr_: *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test,
}

impl rt::Destroy for unique_ptr_546d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_546d) { unique_ptr_546d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ea5b {
    pub __ptr_: *mut TestFactoryImpl_927a,
}

impl rt::Destroy for unique_ptr_ea5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ea5b) { unique_ptr_ea5b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_82f9 {
    pub __ptr_: *mut TestFactoryImpl_3545,
}

impl rt::Destroy for unique_ptr_82f9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_82f9) { unique_ptr_82f9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_d039 {
    pub __ptr_: *mut TestFactoryImpl_9acf,
}

impl rt::Destroy for unique_ptr_d039 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d039) { unique_ptr_d039::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_bc02 {
    pub __ptr_: *mut TestFactoryImpl_3408,
}

impl rt::Destroy for unique_ptr_bc02 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bc02) { unique_ptr_bc02::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_663b {
    pub __ptr_: *mut TestFactoryImpl_f50f,
}

impl rt::Destroy for unique_ptr_663b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_663b) { unique_ptr_663b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_80b2 {
    pub __ptr_: *mut TestFactoryImpl_ec56,
}

impl rt::Destroy for unique_ptr_80b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_80b2) { unique_ptr_80b2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8b44 {
    pub __ptr_: *mut TestFactoryImpl_89d2,
}

impl rt::Destroy for unique_ptr_8b44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8b44) { unique_ptr_8b44::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1d9a {
    pub __ptr_: *mut TestFactoryImpl_bfb5,
}

impl rt::Destroy for unique_ptr_1d9a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1d9a) { unique_ptr_1d9a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_84f5 {
    pub __ptr_: *mut TestFactoryImpl_c29c,
}

impl rt::Destroy for unique_ptr_84f5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_84f5) { unique_ptr_84f5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8904 {
    pub __ptr_: *mut TestFactoryImpl_a449,
}

impl rt::Destroy for unique_ptr_8904 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8904) { unique_ptr_8904::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_51bb {
    pub __ptr_: *mut TestFactoryImpl_ac96,
}

impl rt::Destroy for unique_ptr_51bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_51bb) { unique_ptr_51bb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_24db {
    pub __ptr_: *mut TestFactoryImpl_fa16,
}

impl rt::Destroy for unique_ptr_24db {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_24db) { unique_ptr_24db::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9566 {
    pub __ptr_: *mut TestFactoryImpl_feda,
}

impl rt::Destroy for unique_ptr_9566 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9566) { unique_ptr_9566::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3a23 {
    pub __ptr_: *mut TestFactoryImpl_bcf7,
}

impl rt::Destroy for unique_ptr_3a23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3a23) { unique_ptr_3a23::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a98a {
    pub __ptr_: *mut TestFactoryImpl_7802,
}

impl rt::Destroy for unique_ptr_a98a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a98a) { unique_ptr_a98a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e660 {
    pub __ptr_: *mut TestFactoryImpl_d7f3,
}

impl rt::Destroy for unique_ptr_e660 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e660) { unique_ptr_e660::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c528 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_Clear_Test,
}

impl rt::Destroy for unique_ptr_c528 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c528) { unique_ptr_c528::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_98ea {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test,
}

impl rt::Destroy for unique_ptr_98ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_98ea) { unique_ptr_98ea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_7c39 {
    pub __ptr_: *mut TestFactoryImpl_a4d7,
}

impl rt::Destroy for unique_ptr_7c39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7c39) { unique_ptr_7c39::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_304e {
    pub __ptr_: *mut TestFactoryImpl_99f2,
}

impl rt::Destroy for unique_ptr_304e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_304e) { unique_ptr_304e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_dcad {
    pub __ptr_: *mut TestFactoryImpl_c7c9,
}

impl rt::Destroy for unique_ptr_dcad {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dcad) { unique_ptr_dcad::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0798 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test,
}

impl rt::Destroy for unique_ptr_0798 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0798) { unique_ptr_0798::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8c2b {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_LocalClear_Test,
}

impl rt::Destroy for unique_ptr_8c2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8c2b) { unique_ptr_8c2b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_606c {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test,
}

impl rt::Destroy for unique_ptr_606c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_606c) { unique_ptr_606c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_af80 {
    pub __ptr_: *mut TestFactoryImpl_047d,
}

impl rt::Destroy for unique_ptr_af80 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_af80) { unique_ptr_af80::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5685 {
    pub __ptr_: *mut TestFactoryImpl_c83a,
}

impl rt::Destroy for unique_ptr_5685 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5685) { unique_ptr_5685::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f2e5 {
    pub __ptr_: *mut TestFactoryImpl_cc9b,
}

impl rt::Destroy for unique_ptr_f2e5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f2e5) { unique_ptr_f2e5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5d23 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentClear_Test,
}

impl rt::Destroy for unique_ptr_5d23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5d23) { unique_ptr_5d23::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8026 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test,
}

impl rt::Destroy for unique_ptr_8026 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8026) { unique_ptr_8026::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_77cc {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test,
}

impl rt::Destroy for unique_ptr_77cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_77cc) { unique_ptr_77cc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8616 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test,
}

impl rt::Destroy for unique_ptr_8616 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8616) { unique_ptr_8616::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_923c {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test,
}

impl rt::Destroy for unique_ptr_923c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_923c) { unique_ptr_923c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_efd6 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentPush_Test,
}

impl rt::Destroy for unique_ptr_efd6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_efd6) { unique_ptr_efd6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e79e {
    pub __ptr_: *mut TestFactoryImpl_f6f7,
}

impl rt::Destroy for unique_ptr_e79e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e79e) { unique_ptr_e79e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1963 {
    pub __ptr_: *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test,
}

impl rt::Destroy for unique_ptr_1963 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1963) { unique_ptr_1963::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2ad5 {
    pub __ptr_: *mut TestFactoryImpl_3ae7,
}

impl rt::Destroy for unique_ptr_2ad5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2ad5) { unique_ptr_2ad5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6d09 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test,
}

impl rt::Destroy for unique_ptr_6d09 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d09) { unique_ptr_6d09::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_293f {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test,
}

impl rt::Destroy for unique_ptr_293f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_293f) { unique_ptr_293f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_7f51 {
    pub __ptr_: *mut TestFactoryImpl_ec47,
}

impl rt::Destroy for unique_ptr_7f51 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7f51) { unique_ptr_7f51::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a298 {
    pub __ptr_: *mut TestFactoryImpl_86bf,
}

impl rt::Destroy for unique_ptr_a298 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a298) { unique_ptr_a298::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1cb9 {
    pub __ptr_: *mut TestFactoryImpl_4e96,
}

impl rt::Destroy for unique_ptr_1cb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1cb9) { unique_ptr_1cb9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8afd {
    pub __ptr_: *mut TestFactoryImpl_01ab,
}

impl rt::Destroy for unique_ptr_8afd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8afd) { unique_ptr_8afd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e818 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Globals_Test,
}

impl rt::Destroy for unique_ptr_e818 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e818) { unique_ptr_e818::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_9213 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_HostRef_Test,
}

impl rt::Destroy for unique_ptr_9213 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_9213) { unique_ptr_9213::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f541 {
    pub __ptr_: *mut TestFactoryImpl_26dd,
}

impl rt::Destroy for unique_ptr_f541 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f541) { unique_ptr_f541::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1ca6 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Memory_Test,
}

impl rt::Destroy for unique_ptr_1ca6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1ca6) { unique_ptr_1ca6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8dd1 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test,
}

impl rt::Destroy for unique_ptr_8dd1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8dd1) { unique_ptr_8dd1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6e88 {
    pub __ptr_: *mut TestFactoryImpl_a15a,
}

impl rt::Destroy for unique_ptr_6e88 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6e88) { unique_ptr_6e88::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ec05 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Recursion_Test,
}

impl rt::Destroy for unique_ptr_ec05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ec05) { unique_ptr_ec05::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_de2d {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Reflect_Test,
}

impl rt::Destroy for unique_ptr_de2d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_de2d) { unique_ptr_de2d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cd44 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Regressions_Test,
}

impl rt::Destroy for unique_ptr_cd44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd44) { unique_ptr_cd44::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ffb6 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Serialize_Test,
}

impl rt::Destroy for unique_ptr_ffb6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ffb6) { unique_ptr_ffb6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4681 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test,
}

impl rt::Destroy for unique_ptr_4681 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4681) { unique_ptr_4681::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_63e2 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Table_Test,
}

impl rt::Destroy for unique_ptr_63e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_63e2) { unique_ptr_63e2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_65be {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Threads_Test,
}

impl rt::Destroy for unique_ptr_65be {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_65be) { unique_ptr_65be::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c525 {
    pub __ptr_: *mut TestFactoryImpl_WasmCapiTest_Traps_Test,
}

impl rt::Destroy for unique_ptr_c525 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c525) { unique_ptr_c525::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_ValueHolderFactory_1bc62 {
    pub __ptr_: *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_ValueHolderFactory_ce79c {
    pub __ptr_: *mut ThreadLocal_Sequence_ptr_ValueHolderFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_unique_ptr_ValueHolderFactory_83256 {
    pub __ptr_: *mut ThreadLocal_a690_ValueHolderFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Isolate_IsolateDeleter {
    pub __ptr_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Processor_Destroyer {
    pub __ptr_: *mut Processor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Inspectable {
    pub __ptr_: *mut Inspectable,
}

impl rt::Destroy for unique_ptr_Inspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Inspectable) { unique_ptr_Inspectable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StringBufferImpl {
    pub __ptr_: *mut StringBufferImpl,
}

impl rt::Destroy for unique_ptr_StringBufferImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringBufferImpl) { unique_ptr_StringBufferImpl::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AccountingAllocator {
    pub __ptr_: *mut AccountingAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExecuteStringTask {
    pub __ptr_: *mut ExecuteStringTask,
}

impl rt::Destroy for unique_ptr_ExecuteStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExecuteStringTask) { unique_ptr_ExecuteStringTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExecuteWrappedStringTask {
    pub __ptr_: *mut ExecuteWrappedStringTask,
}

impl rt::Destroy for unique_ptr_ExecuteWrappedStringTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExecuteWrappedStringTask) {
        unique_ptr_ExecuteWrappedStringTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SendMessageTask {
    pub __ptr_: *mut FrontendChannelImpl_SendMessageTask,
}

impl rt::Destroy for unique_ptr_SendMessageTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SendMessageTask) { unique_ptr_SendMessageTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InspectorIsolateData {
    pub __ptr_: *mut InspectorIsolateData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SetupGlobalTask {
    pub __ptr_: *mut InspectorIsolateData_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SendMessageToBackendTask {
    pub __ptr_: *mut SendMessageToBackendTask,
}

impl rt::Destroy for unique_ptr_SendMessageToBackendTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SendMessageToBackendTask) {
        unique_ptr_SendMessageToBackendTask::dtor(this)
    }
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
pub struct unique_ptr_Task {
    pub __ptr_: *mut TaskRunner_Task,
}

impl rt::Destroy for unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Task) { unique_ptr_Task::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WasmFunctionCompiler {
    pub __ptr_: *mut WasmFunctionCompiler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WasmModule {
    pub __ptr_: *mut WasmModule,
}

impl rt::Destroy for unique_ptr_WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WasmModule) { unique_ptr_WasmModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FuzzerSupport {
    pub __ptr_: *mut FuzzerSupport,
}

impl rt::Destroy for unique_ptr_FuzzerSupport {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FuzzerSupport) { unique_ptr_FuzzerSupport::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Config_destroyer {
    pub __ptr_: *mut Config,
}

impl rt::Destroy for unique_ptr_Config_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Config_destroyer) { unique_ptr_Config_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Engine_destroyer {
    pub __ptr_: *mut Engine,
}

impl rt::Destroy for unique_ptr_Engine_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Engine_destroyer) { unique_ptr_Engine_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExportType_destroyer {
    pub __ptr_: *mut ExportType,
}

impl rt::Destroy for unique_ptr_ExportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExportType_destroyer) { unique_ptr_ExportType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Extern_destroyer {
    pub __ptr_: *mut Extern,
}

impl rt::Destroy for unique_ptr_Extern_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Extern_destroyer) { unique_ptr_Extern_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternType_destroyer {
    pub __ptr_: *mut ExternType,
}

impl rt::Destroy for unique_ptr_ExternType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternType_destroyer) { unique_ptr_ExternType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Foreign_destroyer {
    pub __ptr_: *mut Foreign,
}

impl rt::Destroy for unique_ptr_Foreign_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Foreign_destroyer) { unique_ptr_Foreign_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Frame_destroyer {
    pub __ptr_: *mut Frame,
}

impl rt::Destroy for unique_ptr_Frame_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Frame_destroyer) { unique_ptr_Frame_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Func_destroyer {
    pub __ptr_: *mut Func,
}

impl rt::Destroy for unique_ptr_Func_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Func_destroyer) { unique_ptr_Func_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FuncType_destroyer {
    pub __ptr_: *mut FuncType,
}

impl rt::Destroy for unique_ptr_FuncType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FuncType_destroyer) { unique_ptr_FuncType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Global_destroyer {
    pub __ptr_: *mut Global,
}

impl rt::Destroy for unique_ptr_Global_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Global_destroyer) { unique_ptr_Global_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GlobalType_destroyer {
    pub __ptr_: *mut GlobalType,
}

impl rt::Destroy for unique_ptr_GlobalType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GlobalType_destroyer) { unique_ptr_GlobalType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ImportType_destroyer {
    pub __ptr_: *mut ImportType,
}

impl rt::Destroy for unique_ptr_ImportType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ImportType_destroyer) { unique_ptr_ImportType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Instance_destroyer {
    pub __ptr_: *mut Instance,
}

impl rt::Destroy for unique_ptr_Instance_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Instance_destroyer) { unique_ptr_Instance_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Memory_destroyer {
    pub __ptr_: *mut Memory,
}

impl rt::Destroy for unique_ptr_Memory_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Memory_destroyer) { unique_ptr_Memory_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_MemoryType_destroyer {
    pub __ptr_: *mut MemoryType,
}

impl rt::Destroy for unique_ptr_MemoryType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_MemoryType_destroyer) { unique_ptr_MemoryType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Module_destroyer {
    pub __ptr_: *mut Module,
}

impl rt::Destroy for unique_ptr_Module_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Module_destroyer) { unique_ptr_Module_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Ref_destroyer {
    pub __ptr_: *mut Ref,
}

impl rt::Destroy for unique_ptr_Ref_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Ref_destroyer) { unique_ptr_Ref_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Shared_Module_destroyer {
    pub __ptr_: *mut Shared_Module,
}

impl rt::Destroy for unique_ptr_Shared_Module_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Shared_Module_destroyer) { unique_ptr_Shared_Module_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Store_destroyer {
    pub __ptr_: *mut Store,
}

impl rt::Destroy for unique_ptr_Store_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Store_destroyer) { unique_ptr_Store_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StoreImpl_destroyer {
    pub __ptr_: *mut StoreImpl,
}

impl rt::Destroy for unique_ptr_StoreImpl_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StoreImpl_destroyer) { unique_ptr_StoreImpl_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Table_destroyer {
    pub __ptr_: *mut Table,
}

impl rt::Destroy for unique_ptr_Table_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Table_destroyer) { unique_ptr_Table_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TableType_destroyer {
    pub __ptr_: *mut TableType,
}

impl rt::Destroy for unique_ptr_TableType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TableType_destroyer) { unique_ptr_TableType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Trap_destroyer {
    pub __ptr_: *mut Trap,
}

impl rt::Destroy for unique_ptr_Trap_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Trap_destroyer) { unique_ptr_Trap_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ValType_destroyer {
    pub __ptr_: *mut ValType,
}

impl rt::Destroy for unique_ptr_ValType_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ValType_destroyer) { unique_ptr_ValType_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_config_t_destroyer {
    pub __ptr_: *mut wasm_config_t,
}

impl rt::Destroy for unique_ptr_wasm_config_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_config_t_destroyer) { unique_ptr_wasm_config_t_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_exporttype_t_destroyer {
    pub __ptr_: *mut wasm_exporttype_t,
}

impl rt::Destroy for unique_ptr_wasm_exporttype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_exporttype_t_destroyer) {
        unique_ptr_wasm_exporttype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_extern_t_destroyer {
    pub __ptr_: *mut wasm_extern_t,
}

impl rt::Destroy for unique_ptr_wasm_extern_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_extern_t_destroyer) { unique_ptr_wasm_extern_t_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_externtype_t_destroyer {
    pub __ptr_: *mut wasm_externtype_t,
}

impl rt::Destroy for unique_ptr_wasm_externtype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_externtype_t_destroyer) {
        unique_ptr_wasm_externtype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_frame_t_destroyer {
    pub __ptr_: *mut wasm_frame_t,
}

impl rt::Destroy for unique_ptr_wasm_frame_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_frame_t_destroyer) { unique_ptr_wasm_frame_t_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_functype_t_destroyer {
    pub __ptr_: *mut wasm_functype_t,
}

impl rt::Destroy for unique_ptr_wasm_functype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_functype_t_destroyer) {
        unique_ptr_wasm_functype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_globaltype_t_destroyer {
    pub __ptr_: *mut wasm_globaltype_t,
}

impl rt::Destroy for unique_ptr_wasm_globaltype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_globaltype_t_destroyer) {
        unique_ptr_wasm_globaltype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_importtype_t_destroyer {
    pub __ptr_: *mut wasm_importtype_t,
}

impl rt::Destroy for unique_ptr_wasm_importtype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_importtype_t_destroyer) {
        unique_ptr_wasm_importtype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_memorytype_t_destroyer {
    pub __ptr_: *mut wasm_memorytype_t,
}

impl rt::Destroy for unique_ptr_wasm_memorytype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_memorytype_t_destroyer) {
        unique_ptr_wasm_memorytype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_ref_t_destroyer {
    pub __ptr_: *mut wasm_ref_t,
}

impl rt::Destroy for unique_ptr_wasm_ref_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_ref_t_destroyer) { unique_ptr_wasm_ref_t_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_tabletype_t_destroyer {
    pub __ptr_: *mut wasm_tabletype_t,
}

impl rt::Destroy for unique_ptr_wasm_tabletype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_tabletype_t_destroyer) {
        unique_ptr_wasm_tabletype_t_destroyer::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_trap_t_destroyer {
    pub __ptr_: *mut wasm_trap_t,
}

impl rt::Destroy for unique_ptr_wasm_trap_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_trap_t_destroyer) { unique_ptr_wasm_trap_t_destroyer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_wasm_valtype_t_destroyer {
    pub __ptr_: *mut wasm_valtype_t,
}

impl rt::Destroy for unique_ptr_wasm_valtype_t_destroyer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_wasm_valtype_t_destroyer) {
        unique_ptr_wasm_valtype_t_destroyer::dtor(this)
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn new_default_delete_string_0() -> Self { Self { __ptr_: std::ptr::null_mut::<string>() } }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn new_b3b4() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut TestInfo>(),
            __deleter_: __temporary_buffer_deleter_TestInfo_ptr::new(),
        }
    }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn new_3161() -> Self { Self { __ptr_: std::ptr::null_mut::<InternalRunDeathTestFlag>() } }
}

impl unique_ptr_Isolate_IsolateDeleter {
    #[inline]
    pub unsafe fn new_IsolateDeleter_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Isolate>() } }
}

impl __Cr_unique_ptr_Platform_41566 {
    #[inline]
    pub unsafe fn new_default_delete_Platform_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Platform>() } }
}

impl unique_ptr_Processor_Destroyer {
    #[inline]
    pub unsafe fn new_Destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Processor>() } }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn new_default_delete_Task_0() -> Self { Self { __ptr_: std::ptr::null_mut::<TaskRunner_Task>() } }
}

impl unique_ptr_WasmModule {
    #[inline]
    pub unsafe fn new_default_delete_WasmModule_0() -> Self { Self { __ptr_: std::ptr::null_mut::<WasmModule>() } }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Engine>() } }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ExportType>() } }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Extern>() } }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ExternType>() } }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Frame>() } }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Func>() } }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<FuncType>() } }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<GlobalType>() } }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ImportType>() } }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Instance>() } }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Memory>() } }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<MemoryType>() } }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Module>() } }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Ref>() } }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Store>() } }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<TableType>() } }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<Trap>() } }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0() -> Self { Self { __ptr_: std::ptr::null_mut::<ValType>() } }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn new_99a7(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<InspectorIsolateData>() }
    }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn new_default_delete_Task_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<TaskRunner_Task>() }
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Extern>() }
    }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<Foreign>() } }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Func>() }
    }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Global>() }
    }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Instance>() }
    }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Memory>() }
    }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Module>() }
    }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Ref>() }
    }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Table>() }
    }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Trap>() }
    }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn new_default_delete_AsyncTask_0(__p: *mut RunAsyncTask_AsyncTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn new_7b1a(__p: *mut RunSimpleAsyncTask_DispatchResponseTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn new_default_delete_SyncTask_0(__p: *mut RunSyncTask_SyncTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn new_default_delete_TaskWrapper_0(__p: *mut RunSimpleAsyncTask_TaskWrapper) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_const_string {
    #[inline]
    pub unsafe fn new_default_delete_const_string_0(__p: *const string) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn new_8c3f(__p: *const CardinalityInterface) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn new_default_delete_string_0_string_ptr(__p: *mut string) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn new_default_delete_stringstream_0(__p: *mut stringstream) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn new_9eef(__p: *mut tuple_b790) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Expectation {
    #[inline]
    pub unsafe fn new_default_delete_Expectation_0(__p: *mut Expectation) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DeathTestFactory {
    #[inline]
    pub unsafe fn new_9d75(__p: *mut DeathTestFactory) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GTestFlagSaver {
    #[inline]
    pub unsafe fn new_default_delete_GTestFlagSaver_0(__p: *mut GTestFlagSaver) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AbstractSocketWriter {
    #[inline]
    pub unsafe fn new_9669(__p: *mut StreamingListener_AbstractSocketWriter) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ffc2 {
    #[inline]
    pub unsafe fn new_d289(__p: *mut TestFactoryImpl_4ff3) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_a74f {
    #[inline]
    pub unsafe fn new_4534(__p: *mut TestFactoryImpl_8b6b) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_cb44 {
    #[inline]
    pub unsafe fn new_8d92(__p: *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_e186 {
    #[inline]
    pub unsafe fn new_e2cd(__p: *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1bff {
    #[inline]
    pub unsafe fn new_3e2c(__p: *mut TestFactoryImpl_7d32) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_6142 {
    #[inline]
    pub unsafe fn new_3655(__p: *mut TestFactoryImpl_be43) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_b564 {
    #[inline]
    pub unsafe fn new_c7fc(__p: *mut TestFactoryImpl_d71e) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_3f75 {
    #[inline]
    pub unsafe fn new_3c96(__p: *mut TestFactoryImpl_61ba) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_d776 {
    #[inline]
    pub unsafe fn new_539e(__p: *mut TestFactoryImpl_96d0) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_5f30 {
    #[inline]
    pub unsafe fn new_3ed7(__p: *mut TestFactoryImpl_BasicSlotSet_Iterate_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_4770 {
    #[inline]
    pub unsafe fn new_2456(__p: *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_554c {
    #[inline]
    pub unsafe fn new_a550(__p: *mut TestFactoryImpl_BasicSlotSet_Remove_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_79ea {
    #[inline]
    pub unsafe fn new_8e2f(__p: *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_546d {
    #[inline]
    pub unsafe fn new_755a(__p: *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ea5b {
    #[inline]
    pub unsafe fn new_cacc(__p: *mut TestFactoryImpl_927a) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_82f9 {
    #[inline]
    pub unsafe fn new_ad86(__p: *mut TestFactoryImpl_3545) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_d039 {
    #[inline]
    pub unsafe fn new_fffe(__p: *mut TestFactoryImpl_9acf) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_bc02 {
    #[inline]
    pub unsafe fn new_2022(__p: *mut TestFactoryImpl_3408) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_663b {
    #[inline]
    pub unsafe fn new_67a1(__p: *mut TestFactoryImpl_f50f) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_80b2 {
    #[inline]
    pub unsafe fn new_748d(__p: *mut TestFactoryImpl_ec56) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8b44 {
    #[inline]
    pub unsafe fn new_a888(__p: *mut TestFactoryImpl_89d2) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1d9a {
    #[inline]
    pub unsafe fn new_f2a2(__p: *mut TestFactoryImpl_bfb5) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_84f5 {
    #[inline]
    pub unsafe fn new_1f0c(__p: *mut TestFactoryImpl_c29c) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8904 {
    #[inline]
    pub unsafe fn new_3346(__p: *mut TestFactoryImpl_a449) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_51bb {
    #[inline]
    pub unsafe fn new_a0a8(__p: *mut TestFactoryImpl_ac96) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_24db {
    #[inline]
    pub unsafe fn new_5bf9(__p: *mut TestFactoryImpl_fa16) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_9566 {
    #[inline]
    pub unsafe fn new_c343(__p: *mut TestFactoryImpl_feda) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_3a23 {
    #[inline]
    pub unsafe fn new_ec46(__p: *mut TestFactoryImpl_bcf7) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_a98a {
    #[inline]
    pub unsafe fn new_db75(__p: *mut TestFactoryImpl_7802) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_e660 {
    #[inline]
    pub unsafe fn new_6e0d(__p: *mut TestFactoryImpl_d7f3) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_c528 {
    #[inline]
    pub unsafe fn new_635e(__p: *mut TestFactoryImpl_WorkListTest_Clear_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_98ea {
    #[inline]
    pub unsafe fn new_96ce(__p: *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_7c39 {
    #[inline]
    pub unsafe fn new_abea(__p: *mut TestFactoryImpl_a4d7) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_304e {
    #[inline]
    pub unsafe fn new_84d3(__p: *mut TestFactoryImpl_99f2) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_dcad {
    #[inline]
    pub unsafe fn new_f357(__p: *mut TestFactoryImpl_c7c9) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_0798 {
    #[inline]
    pub unsafe fn new_8e3e(__p: *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8c2b {
    #[inline]
    pub unsafe fn new_c87a(__p: *mut TestFactoryImpl_WorkListTest_LocalClear_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_606c {
    #[inline]
    pub unsafe fn new_f8cb(__p: *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_af80 {
    #[inline]
    pub unsafe fn new_143a(__p: *mut TestFactoryImpl_047d) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_5685 {
    #[inline]
    pub unsafe fn new_0b19(__p: *mut TestFactoryImpl_c83a) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_f2e5 {
    #[inline]
    pub unsafe fn new_467b(__p: *mut TestFactoryImpl_cc9b) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_5d23 {
    #[inline]
    pub unsafe fn new_2834(__p: *mut TestFactoryImpl_WorkListTest_SegmentClear_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8026 {
    #[inline]
    pub unsafe fn new_5b8d(__p: *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_77cc {
    #[inline]
    pub unsafe fn new_82f6(__p: *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8616 {
    #[inline]
    pub unsafe fn new_58a9(__p: *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_923c {
    #[inline]
    pub unsafe fn new_5591(__p: *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_efd6 {
    #[inline]
    pub unsafe fn new_38b6(__p: *mut TestFactoryImpl_WorkListTest_SegmentPush_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_e79e {
    #[inline]
    pub unsafe fn new_079e(__p: *mut TestFactoryImpl_f6f7) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1963 {
    #[inline]
    pub unsafe fn new_d960(__p: *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_2ad5 {
    #[inline]
    pub unsafe fn new_37cc(__p: *mut TestFactoryImpl_3ae7) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_6d09 {
    #[inline]
    pub unsafe fn new_30de(__p: *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_293f {
    #[inline]
    pub unsafe fn new_61c6(__p: *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_7f51 {
    #[inline]
    pub unsafe fn new_9b8d(__p: *mut TestFactoryImpl_ec47) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn new_7696(__p: *mut TestFactoryImpl_86bf) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1cb9 {
    #[inline]
    pub unsafe fn new_17aa(__p: *mut TestFactoryImpl_4e96) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8afd {
    #[inline]
    pub unsafe fn new_7b4e(__p: *mut TestFactoryImpl_01ab) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_e818 {
    #[inline]
    pub unsafe fn new_f474(__p: *mut TestFactoryImpl_WasmCapiTest_Globals_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_9213 {
    #[inline]
    pub unsafe fn new_9474(__p: *mut TestFactoryImpl_WasmCapiTest_HostRef_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_f541 {
    #[inline]
    pub unsafe fn new_3843(__p: *mut TestFactoryImpl_26dd) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_1ca6 {
    #[inline]
    pub unsafe fn new_0d4c(__p: *mut TestFactoryImpl_WasmCapiTest_Memory_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_8dd1 {
    #[inline]
    pub unsafe fn new_3647(__p: *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_6e88 {
    #[inline]
    pub unsafe fn new_ce3a(__p: *mut TestFactoryImpl_a15a) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ec05 {
    #[inline]
    pub unsafe fn new_3786(__p: *mut TestFactoryImpl_WasmCapiTest_Recursion_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_de2d {
    #[inline]
    pub unsafe fn new_5be9(__p: *mut TestFactoryImpl_WasmCapiTest_Reflect_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_cd44 {
    #[inline]
    pub unsafe fn new_da5e(__p: *mut TestFactoryImpl_WasmCapiTest_Regressions_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ffb6 {
    #[inline]
    pub unsafe fn new_fc91(__p: *mut TestFactoryImpl_WasmCapiTest_Serialize_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_4681 {
    #[inline]
    pub unsafe fn new_6913(__p: *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_63e2 {
    #[inline]
    pub unsafe fn new_c71a(__p: *mut TestFactoryImpl_WasmCapiTest_Table_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_65be {
    #[inline]
    pub unsafe fn new_b4e7(__p: *mut TestFactoryImpl_WasmCapiTest_Threads_Test) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_c525 {
    #[inline]
    pub unsafe fn new_838b(__p: *mut TestFactoryImpl_WasmCapiTest_Traps_Test) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_ValueHolderFactory_1bc62 {
    #[inline]
    pub unsafe fn new_73fa(__p: *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_ValueHolderFactory_ce79c {
    #[inline]
    pub unsafe fn new_8c46(__p: *mut ThreadLocal_Sequence_ptr_ValueHolderFactory) -> Self { Self { __ptr_: __p } }
}

impl __Cr_unique_ptr_ValueHolderFactory_83256 {
    #[inline]
    pub unsafe fn new_3d68(__p: *mut ThreadLocal_a690_ValueHolderFactory) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn new_default_delete_Inspectable_0(__p: *mut Inspectable) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn new_2e7c(__p: *mut StringBufferImpl) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AccountingAllocator {
    #[inline]
    pub unsafe fn new_f2b5(__p: *mut AccountingAllocator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn new_fd4e(__p: *mut ExecuteStringTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn new_543b(__p: *mut ExecuteWrappedStringTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn new_default_delete_SendMessageTask_0(__p: *mut FrontendChannelImpl_SendMessageTask) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn new_default_delete_SetupGlobalTask_0(__p: *mut InspectorIsolateData_SetupGlobalTask) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn new_e25c(__p: *mut SendMessageToBackendTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn new_default_delete_SetTimeoutTask_0(__p: *mut SetTimeoutTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn new_default_delete_FuzzerSupport_0(__p: *mut FuzzerSupport) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Config_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut Config) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Engine_ptr(__p: *mut Engine) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_ExportType_ptr(__p: *mut ExportType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Extern_ptr(__p: *mut Extern) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Foreign_ptr(__p: *mut Foreign) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Frame_ptr(__p: *mut Frame) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Func_ptr(__p: *mut Func) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_FuncType_ptr(__p: *mut FuncType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut Global) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_GlobalType_ptr(__p: *mut GlobalType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_ImportType_ptr(__p: *mut ImportType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Instance_ptr(__p: *mut Instance) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Memory_ptr(__p: *mut Memory) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_MemoryType_ptr(__p: *mut MemoryType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Module_ptr(__p: *mut Module) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Ref_ptr(__p: *mut Ref) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Shared_Module_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut Shared_Module) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Store_ptr(__p: *mut Store) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut StoreImpl) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut Table) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_TableType_ptr(__p: *mut TableType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_Trap_ptr(__p: *mut Trap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0_ValType_ptr(__p: *mut ValType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_config_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_config_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_exporttype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_exporttype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_extern_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_extern_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_externtype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_externtype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_frame_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_frame_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_functype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_functype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_globaltype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_globaltype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_importtype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_importtype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_memorytype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_memorytype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_ref_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_ref_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_tabletype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_tabletype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_trap_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_trap_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_wasm_valtype_t_destroyer {
    #[inline]
    pub unsafe fn new_destroyer_0(__p: *mut wasm_valtype_t) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TestInfo_ptr___destruct_n_ref {
    #[inline]
    pub unsafe fn new___destruct_n_ref_0(__p: *mut *mut TestInfo, __d: *mut __destruct_n) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Segment_fn {
    #[inline]
    pub unsafe fn new_fn_0(
        __p: *mut Worklist_SomeObject_ptr_64_Segment,
        __d: Option<unsafe fn(*mut Worklist_SomeObject_ptr_64_Segment)>,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn new_42eb(__p: *mut __hash_node_b3e6, __d: __hash_node_destructor_1982) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn new_1eaa(__p: *mut __hash_node_e3c2, __d: __hash_node_destructor_ccc3) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn new_6374(__p: *mut __hash_node_06fd, __d: __hash_node_destructor_0ad2) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn new_1b73(__p: *mut __tree_node_ae30, __d: __tree_node_destructor_26e6) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn new_ad58(__p: *mut __tree_node_1b90, __d: __tree_node_destructor_79b2) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn new_f0bd(__p: *mut __tree_node_505a, __d: __tree_node_destructor_a6ea) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn new_e931(
        __p: *mut __tree_node___value_type_i32_u32_void_ptr,
        __d: __tree_node_destructor_d1c4,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn new_75ce(__p: *mut __tree_node_050a, __d: __tree_node_destructor_f62f) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn new_f775(__p: *mut __tree_node_6795, __d: __tree_node_destructor_593a) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_179b {
    #[inline]
    pub unsafe fn new___tree_deleter_0(
        __p: *mut __tree_node___value_type_u32_u32_void_ptr,
        __d: __tree_32b9___tree_deleter,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn new_cd6e(__p: *mut __tree_node_4bde, __d: __tree_node_destructor_2d27) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn new_633f(__p: *mut __tree_node_Expectation_void_ptr, __d: __tree_node_destructor_f4a5) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn new_0cce(__p: *mut __tree_node_a95f, __d: __tree_node_destructor_223b) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn new_0e84(__p: *mut *mut TestInfo, __d: __temporary_buffer_deleter_TestInfo_ptr) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn new_AsyncTask_a8bc(__u: *mut unique_ptr_AsyncTask) -> Self {
        let this = Self { __ptr_: unique_ptr_AsyncTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_AsyncTask_0(*unique_ptr_AsyncTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_c22c(__u: *mut unique_ptr_DispatchResponseTask) -> Self {
        let this = Self { __ptr_: unique_ptr_DispatchResponseTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_DispatchResponseTask_0(*unique_ptr_DispatchResponseTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SyncTask_95e8(__u: *mut unique_ptr_SyncTask) -> Self {
        let this = Self { __ptr_: unique_ptr_SyncTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_SyncTask_0(*unique_ptr_SyncTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TaskWrapper_d7bd(__u: *mut unique_ptr_TaskWrapper) -> Self {
        let this = Self { __ptr_: unique_ptr_TaskWrapper::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_TaskWrapper_0(*unique_ptr_TaskWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a0ba(__u: *mut unique_ptr_ExecuteStringTask) -> Self {
        let this = Self { __ptr_: unique_ptr_ExecuteStringTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_ExecuteStringTask_0(*unique_ptr_ExecuteStringTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f37d(__u: *mut unique_ptr_ExecuteWrappedStringTask) -> Self {
        let this = Self { __ptr_: unique_ptr_ExecuteWrappedStringTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_ExecuteWrappedStringTask_0(*unique_ptr_ExecuteWrappedStringTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SendMessageTask_65d0(__u: *mut unique_ptr_SendMessageTask) -> Self {
        let this = Self { __ptr_: unique_ptr_SendMessageTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_SendMessageTask_0(*unique_ptr_SendMessageTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_75a1(__u: *mut unique_ptr_SendMessageToBackendTask) -> Self {
        let this = Self { __ptr_: unique_ptr_SendMessageToBackendTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_SendMessageToBackendTask_0(*unique_ptr_SendMessageToBackendTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SetTimeoutTask_afca(__u: *mut unique_ptr_SetTimeoutTask) -> Self {
        let this = Self { __ptr_: unique_ptr_SetTimeoutTask::release(__u) as *mut TaskRunner_Task };
        _ = default_delete_Task::new_SetTimeoutTask_0(*unique_ptr_SetTimeoutTask::get_deleter(__u));
        this
    }
}

impl unique_ptr_StringBuffer {
    #[inline]
    pub unsafe fn new_StringBufferImpl_5d60(__u: *mut unique_ptr_StringBufferImpl) -> Self {
        let this = Self { __ptr_: unique_ptr_StringBufferImpl::release(__u) as *mut StringBuffer };
        _ = default_delete_StringBuffer::new_StringBufferImpl_0(*unique_ptr_StringBufferImpl::get_deleter(__u));
        this
    }
}

impl crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn new_Inspectable_0a48(__u: *mut unique_ptr_Inspectable) -> Self {
        let this = Self { __ptr_: unique_ptr_Inspectable::release(__u) as *mut V8InspectorSession_Inspectable };
        _ = crate::src::copies::lib::__memory::unique_ptr::default_delete_Inspectable::new_Inspectable_0(
            *unique_ptr_Inspectable::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_Config_destroyer {
    #[inline]
    pub unsafe fn new_wasm_config_t_0467(__u: *mut unique_ptr_wasm_config_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_config_t_destroyer::release(__u) as *mut Config };
        _ = *unique_ptr_wasm_config_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn new_91b4(__u: *mut unique_ptr_wasm_exporttype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_exporttype_t_destroyer::release(__u) as *mut ExportType };
        _ = *unique_ptr_wasm_exporttype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn new_wasm_extern_t_1b3a(__u: *mut unique_ptr_wasm_extern_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_extern_t_destroyer::release(__u) as *mut Extern };
        _ = *unique_ptr_wasm_extern_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn new_FuncType_destroyer_void_void(__u: *mut unique_ptr_FuncType_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_FuncType_destroyer::release(__u) as *mut ExternType };
        _ = *unique_ptr_FuncType_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_GlobalType_destroyer_void_void(__u: *mut unique_ptr_GlobalType_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_GlobalType_destroyer::release(__u) as *mut ExternType };
        _ = *unique_ptr_GlobalType_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_MemoryType_destroyer_void_void(__u: *mut unique_ptr_MemoryType_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_MemoryType_destroyer::release(__u) as *mut ExternType };
        _ = *unique_ptr_MemoryType_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_TableType_destroyer_void_void(__u: *mut unique_ptr_TableType_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_TableType_destroyer::release(__u) as *mut ExternType };
        _ = *unique_ptr_TableType_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_2393(__u: *mut unique_ptr_wasm_externtype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_externtype_t_destroyer::release(__u) as *mut ExternType };
        _ = *unique_ptr_wasm_externtype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn new_wasm_frame_t_destroyer_void_void(__u: *mut unique_ptr_wasm_frame_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_frame_t_destroyer::release(__u) as *mut Frame };
        _ = *unique_ptr_wasm_frame_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn new_wasm_functype_t_5901(__u: *mut unique_ptr_wasm_functype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_functype_t_destroyer::release(__u) as *mut FuncType };
        _ = *unique_ptr_wasm_functype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn new_e0d0(__u: *mut unique_ptr_wasm_globaltype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_globaltype_t_destroyer::release(__u) as *mut GlobalType };
        _ = *unique_ptr_wasm_globaltype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn new_61d5(__u: *mut unique_ptr_wasm_importtype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_importtype_t_destroyer::release(__u) as *mut ImportType };
        _ = *unique_ptr_wasm_importtype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn new_543a(__u: *mut unique_ptr_wasm_memorytype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_memorytype_t_destroyer::release(__u) as *mut MemoryType };
        _ = *unique_ptr_wasm_memorytype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn new_Foreign_destroyer_void_void(__u: *mut unique_ptr_Foreign_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_Foreign_destroyer::release(__u) as *mut Ref };
        _ = *unique_ptr_Foreign_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_Func_destroyer_void_void(__u: *mut unique_ptr_Func_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_Func_destroyer::release(__u) as *mut Ref };
        _ = *unique_ptr_Func_destroyer::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_wasm_ref_t_destroyer_void_void(__u: *mut unique_ptr_wasm_ref_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_ref_t_destroyer::release(__u) as *mut Ref };
        _ = *unique_ptr_wasm_ref_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn new_wasm_tabletype_t_6754(__u: *mut unique_ptr_wasm_tabletype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_tabletype_t_destroyer::release(__u) as *mut TableType };
        _ = *unique_ptr_wasm_tabletype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn new_wasm_trap_t_destroyer_void_void(__u: *mut unique_ptr_wasm_trap_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_trap_t_destroyer::release(__u) as *mut Trap };
        _ = *unique_ptr_wasm_trap_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn new_wasm_valtype_t_2d03(__u: *mut unique_ptr_wasm_valtype_t_destroyer) -> Self {
        let this = Self { __ptr_: unique_ptr_wasm_valtype_t_destroyer::release(__u) as *mut ValType };
        _ = *unique_ptr_wasm_valtype_t_destroyer::get_deleter(__u);
        this
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_Trap_destroyer_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_assign_Func_destroyer_void_void(
        this: *mut Self,
        __u: *mut unique_ptr_Func_destroyer,
    ) -> *mut Self {
        Self::reset(this, unique_ptr_Func_destroyer::release(__u) as *mut Extern);
        this
    }

    #[inline]
    pub unsafe fn op_assign_Global_destroyer_void_void(
        this: *mut Self,
        __u: *mut unique_ptr_Global_destroyer,
    ) -> *mut Self {
        Self::reset(this, unique_ptr_Global_destroyer::release(__u) as *mut Extern);
        this
    }

    #[inline]
    pub unsafe fn op_assign_Memory_destroyer_void_void(
        this: *mut Self,
        __u: *mut unique_ptr_Memory_destroyer,
    ) -> *mut Self {
        Self::reset(this, unique_ptr_Memory_destroyer::release(__u) as *mut Extern);
        this
    }

    #[inline]
    pub unsafe fn op_assign_Table_destroyer_void_void(
        this: *mut Self,
        __u: *mut unique_ptr_Table_destroyer,
    ) -> *mut Self {
        Self::reset(this, unique_ptr_Table_destroyer::release(__u) as *mut Extern);
        this
    }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RunAsyncTask_AsyncTask>()); }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<RunSimpleAsyncTask_DispatchResponseTask>());
    }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RunSyncTask_SyncTask>()); }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RunSimpleAsyncTask_TaskWrapper>()); }
}

impl unique_ptr_const_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null::<string>()); }
}

impl unique_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null::<CardinalityInterface>()); }
}

impl unique_ptr_Segment_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<Worklist_SomeObject_ptr_64_Segment>());
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_b3e6>()); }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_e3c2>()); }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_06fd>()); }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_ae30>()); }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_1b90>()); }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_505a>()); }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>());
    }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_050a>()); }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_6795>()); }
}

impl unique_ptr_179b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>());
    }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_4bde>()); }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_Expectation_void_ptr>()); }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_a95f>()); }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<string>()); }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<stringstream>()); }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<tuple_b790>()); }
}

impl unique_ptr_Expectation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Expectation>()); }
}

impl unique_ptr_TestInfo_ptr___destruct_n_ref {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*mut TestInfo>()); }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*mut TestInfo>()); }
}

impl unique_ptr_DeathTestFactory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DeathTestFactory>()); }
}

impl unique_ptr_GTestFlagSaver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GTestFlagSaver>()); }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InternalRunDeathTestFlag>()); }
}

impl unique_ptr_AbstractSocketWriter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<StreamingListener_AbstractSocketWriter>());
    }
}

impl unique_ptr_ffc2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_4ff3>()); }
}

impl unique_ptr_a74f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_8b6b>()); }
}

impl unique_ptr_cb44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_ActiveSystemPagesTest_Add_Test>());
    }
}

impl unique_ptr_e186 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_ActiveSystemPagesTest_Clear_Test>());
    }
}

impl unique_ptr_1bff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_7d32>()); }
}

impl unique_ptr_6142 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_be43>()); }
}

impl unique_ptr_b564 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_d71e>()); }
}

impl unique_ptr_3f75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_61ba>()); }
}

impl unique_ptr_d776 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_96d0>()); }
}

impl unique_ptr_5f30 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_Iterate_Test>());
    }
}

impl unique_ptr_4770 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_RemoveRange_Test>());
    }
}

impl unique_ptr_554c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_Remove_Test>());
    }
}

impl unique_ptr_79ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_BytesAndDurationTest_Clear_Test>());
    }
}

impl unique_ptr_546d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_BytesAndDurationTest_Empty_Test>());
    }
}

impl unique_ptr_ea5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_927a>()); }
}

impl unique_ptr_82f9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_3545>()); }
}

impl unique_ptr_d039 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_9acf>()); }
}

impl unique_ptr_bc02 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_3408>()); }
}

impl unique_ptr_663b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_f50f>()); }
}

impl unique_ptr_80b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_ec56>()); }
}

impl unique_ptr_8b44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_89d2>()); }
}

impl unique_ptr_1d9a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_bfb5>()); }
}

impl unique_ptr_84f5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_c29c>()); }
}

impl unique_ptr_8904 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_a449>()); }
}

impl unique_ptr_51bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_ac96>()); }
}

impl unique_ptr_24db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_fa16>()); }
}

impl unique_ptr_9566 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_feda>()); }
}

impl unique_ptr_3a23 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_bcf7>()); }
}

impl unique_ptr_a98a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_7802>()); }
}

impl unique_ptr_e660 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_d7f3>()); }
}

impl unique_ptr_c528 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_Clear_Test>());
    }
}

impl unique_ptr_98ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_CreateEmpty_Test>());
    }
}

impl unique_ptr_7c39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_a4d7>()); }
}

impl unique_ptr_304e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_99f2>()); }
}

impl unique_ptr_dcad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_c7c9>()); }
}

impl unique_ptr_0798 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_GlobalUpdate_Test>());
    }
}

impl unique_ptr_8c2b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_LocalClear_Test>());
    }
}

impl unique_ptr_606c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_LocalPushPop_Test>());
    }
}

impl unique_ptr_af80 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_047d>()); }
}

impl unique_ptr_5685 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_c83a>()); }
}

impl unique_ptr_f2e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_cc9b>()); }
}

impl unique_ptr_5d23 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentClear_Test>());
    }
}

impl unique_ptr_8026 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentCreate_Test>());
    }
}

impl unique_ptr_77cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test>());
    }
}

impl unique_ptr_8616 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentIsFull_Test>());
    }
}

impl unique_ptr_923c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentPushPop_Test>());
    }
}

impl unique_ptr_efd6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentPush_Test>());
    }
}

impl unique_ptr_e79e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_f6f7>()); }
}

impl unique_ptr_1963 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentUpdate_Test>());
    }
}

impl unique_ptr_2ad5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_3ae7>()); }
}

impl unique_ptr_6d09 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiCallbacksTest_GC_Test>());
    }
}

impl unique_ptr_293f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test>());
    }
}

impl unique_ptr_7f51 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_ec47>()); }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_86bf>()); }
}

impl unique_ptr_1cb9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_4e96>()); }
}

impl unique_ptr_8afd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_01ab>()); }
}

impl unique_ptr_e818 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Globals_Test>());
    }
}

impl unique_ptr_9213 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_HostRef_Test>());
    }
}

impl unique_ptr_f541 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_26dd>()); }
}

impl unique_ptr_1ca6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Memory_Test>());
    }
}

impl unique_ptr_8dd1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_MultiReturn_Test>());
    }
}

impl unique_ptr_6e88 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_a15a>()); }
}

impl unique_ptr_ec05 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Recursion_Test>());
    }
}

impl unique_ptr_de2d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Reflect_Test>());
    }
}

impl unique_ptr_cd44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Regressions_Test>());
    }
}

impl unique_ptr_ffb6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Serialize_Test>());
    }
}

impl unique_ptr_4681 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_StartupErrors_Test>());
    }
}

impl unique_ptr_63e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Table_Test>());
    }
}

impl unique_ptr_65be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Threads_Test>());
    }
}

impl unique_ptr_c525 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Traps_Test>());
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_1bc62 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<ThreadLocal_vector_TraceInfo_ValueHolderFactory>());
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_ce79c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<ThreadLocal_Sequence_ptr_ValueHolderFactory>());
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_83256 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<ThreadLocal_a690_ValueHolderFactory>());
    }
}

impl unique_ptr_Isolate_IsolateDeleter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Isolate>()); }
}

impl unique_ptr_Processor_Destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Processor>()); }
}

impl unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Inspectable>()); }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StringBufferImpl>()); }
}

impl unique_ptr_AccountingAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AccountingAllocator>()); }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExecuteStringTask>()); }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExecuteWrappedStringTask>()); }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<FrontendChannelImpl_SendMessageTask>());
    }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InspectorIsolateData>()); }
}

impl unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<InspectorIsolateData_SetupGlobalTask>());
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SendMessageToBackendTask>()); }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SetTimeoutTask>()); }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TaskRunner_Task>()); }
}

impl unique_ptr_WasmModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WasmModule>()); }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FuzzerSupport>()); }
}

impl unique_ptr_Config_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Config>()); }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Engine>()); }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExportType>()); }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Extern>()); }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternType>()); }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Foreign>()); }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Frame>()); }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Func>()); }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FuncType>()); }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Global>()); }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GlobalType>()); }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ImportType>()); }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Instance>()); }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Memory>()); }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<MemoryType>()); }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Module>()); }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Ref>()); }
}

impl unique_ptr_Shared_Module_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Shared_Module>()); }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Store>()); }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StoreImpl>()); }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Table>()); }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TableType>()); }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Trap>()); }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ValType>()); }
}

impl unique_ptr_wasm_config_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_config_t>()); }
}

impl unique_ptr_wasm_exporttype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_exporttype_t>()); }
}

impl unique_ptr_wasm_extern_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_extern_t>()); }
}

impl unique_ptr_wasm_externtype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_externtype_t>()); }
}

impl unique_ptr_wasm_frame_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_frame_t>()); }
}

impl unique_ptr_wasm_functype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_functype_t>()); }
}

impl unique_ptr_wasm_globaltype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_globaltype_t>()); }
}

impl unique_ptr_wasm_importtype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_importtype_t>()); }
}

impl unique_ptr_wasm_memorytype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_memorytype_t>()); }
}

impl unique_ptr_wasm_ref_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_ref_t>()); }
}

impl unique_ptr_wasm_tabletype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_tabletype_t>()); }
}

impl unique_ptr_wasm_trap_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_trap_t>()); }
}

impl unique_ptr_wasm_valtype_t_destroyer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<wasm_valtype_t>()); }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset(this, std::ptr::null_mut::<Trap>());
        this
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn op_deref_cc41(this: *const Self) -> *mut __hash_node_b3e6 { (*this).__ptr_ }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn op_deref_6094(this: *const Self) -> *mut __hash_node_e3c2 { (*this).__ptr_ }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn op_deref_cd6e(this: *const Self) -> *mut __hash_node_06fd { (*this).__ptr_ }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn op_deref_0b94(this: *const Self) -> *mut __tree_node_ae30 { (*this).__ptr_ }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn op_deref_6637(this: *const Self) -> *mut __tree_node_1b90 { (*this).__ptr_ }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn op_deref_340e(this: *const Self) -> *mut __tree_node_505a { (*this).__ptr_ }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn op_deref_77ce(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn op_deref_244f(this: *const Self) -> *mut __tree_node_050a { (*this).__ptr_ }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn op_deref_5913(this: *const Self) -> *mut __tree_node_6795 { (*this).__ptr_ }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn op_deref_e393(this: *const Self) -> *mut __tree_node_4bde { (*this).__ptr_ }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn op_deref_5ebc(this: *const Self) -> *mut __tree_node_Expectation_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn op_deref_edb5(this: *const Self) -> *mut __tree_node_a95f { (*this).__ptr_ }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn op_deref_string_ptr_0(self) -> *mut string { self.__ptr_ }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn op_deref_stringstream_ptr_0(self) -> *mut stringstream { self.__ptr_ }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn op_deref_Frame_ptr_0(self) -> *mut Frame { self.__ptr_ }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn op_deref_Func_ptr_0(self) -> *mut Func { self.__ptr_ }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn op_deref_Instance_ptr_0(self) -> *mut Instance { self.__ptr_ }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn op_deref_Ref_ptr_0(self) -> *mut Ref { self.__ptr_ }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn op_deref_Trap_ptr_0(self) -> *mut Trap { self.__ptr_ }
}

impl unique_ptr_const_string {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const string { self.__ptr_ }
}

impl unique_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut IncrementalMarkingSchedule { self.__ptr_ }
}

impl unique_ptr_Segment_fn {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Worklist_SomeObject_ptr_64_Segment { self.__ptr_ }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_b3e6 { (*this).__ptr_ }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_e3c2 { (*this).__ptr_ }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_06fd { (*this).__ptr_ }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut string { self.__ptr_ }
}

impl unique_ptr_AbstractSocketWriter {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StreamingListener_AbstractSocketWriter { self.__ptr_ }
}

impl __Cr_unique_ptr_ValueHolderFactory_1bc62 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory { self.__ptr_ }
}

impl __Cr_unique_ptr_ValueHolderFactory_ce79c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ThreadLocal_Sequence_ptr_ValueHolderFactory { self.__ptr_ }
}

impl __Cr_unique_ptr_ValueHolderFactory_83256 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ThreadLocal_a690_ValueHolderFactory { self.__ptr_ }
}

impl unique_ptr_Isolate_IsolateDeleter {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Isolate { self.__ptr_ }
}

impl unique_ptr_Processor_Destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Processor { self.__ptr_ }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InspectorIsolateData { self.__ptr_ }
}

impl unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InspectorIsolateData_SetupGlobalTask { self.__ptr_ }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TaskRunner_Task { self.__ptr_ }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ExportType { self.__ptr_ }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Extern { self.__ptr_ }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Foreign { self.__ptr_ }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Frame { self.__ptr_ }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Func { self.__ptr_ }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut FuncType { self.__ptr_ }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Global { self.__ptr_ }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Instance { self.__ptr_ }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Memory { self.__ptr_ }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Module { self.__ptr_ }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Ref { self.__ptr_ }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StoreImpl { self.__ptr_ }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Table { self.__ptr_ }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Trap { self.__ptr_ }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ValType { self.__ptr_ }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_b3e6 { (*this).__ptr_ }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_e3c2 { (*this).__ptr_ }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_06fd { (*this).__ptr_ }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_ae30 { (*this).__ptr_ }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_1b90 { (*this).__ptr_ }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_505a { (*this).__ptr_ }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_050a { (*this).__ptr_ }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_6795 { (*this).__ptr_ }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_4bde { (*this).__ptr_ }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_Expectation_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_a95f { (*this).__ptr_ }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn get(self) -> *mut stringstream { self.__ptr_ }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_b790 { self.__ptr_ }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn get(self) -> *mut *mut TestInfo { self.__ptr_ }
}

impl unique_ptr_DeathTestFactory {
    #[inline]
    pub unsafe fn get(self) -> *mut DeathTestFactory { self.__ptr_ }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn get(self) -> *mut InternalRunDeathTestFlag { self.__ptr_ }
}

impl unique_ptr_Isolate_IsolateDeleter {
    #[inline]
    pub unsafe fn get(self) -> *mut Isolate { self.__ptr_ }
}

impl unique_ptr_Processor_Destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Processor { self.__ptr_ }
}

impl unique_ptr_AccountingAllocator {
    #[inline]
    pub unsafe fn get(self) -> *mut AccountingAllocator { self.__ptr_ }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn get(self) -> *mut InspectorIsolateData { self.__ptr_ }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn get(self) -> *mut TaskRunner_Task { self.__ptr_ }
}

impl unique_ptr_WasmModule {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmModule { self.__ptr_ }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn get(self) -> *mut FuzzerSupport { self.__ptr_ }
}

impl unique_ptr_V8Inspector {
    #[inline]
    pub unsafe fn get(self) -> *mut V8Inspector { self.__ptr_ }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Engine { self.__ptr_ }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Extern { self.__ptr_ }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternType { self.__ptr_ }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Foreign { self.__ptr_ }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Frame { self.__ptr_ }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Func { self.__ptr_ }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut FuncType { self.__ptr_ }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Global { self.__ptr_ }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut GlobalType { self.__ptr_ }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut ImportType { self.__ptr_ }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Instance { self.__ptr_ }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut MemoryType { self.__ptr_ }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Module { self.__ptr_ }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Ref { self.__ptr_ }
}

impl unique_ptr_Shared_Module_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Shared_Module { self.__ptr_ }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Store { self.__ptr_ }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut StoreImpl { self.__ptr_ }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut TableType { self.__ptr_ }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut Trap { self.__ptr_ }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn get(self) -> *mut ValType { self.__ptr_ }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AsyncTask {
        this as *mut default_delete_AsyncTask
    }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DispatchResponseTask {
        this as *mut default_delete_DispatchResponseTask
    }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SyncTask { this as *mut default_delete_SyncTask }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TaskWrapper {
        this as *mut default_delete_TaskWrapper
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_1982 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_ccc3 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_0ad2 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_26e6 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_79b2 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_a6ea { &raw mut (*this).__deleter_ }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_d1c4 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_f62f { &raw mut (*this).__deleter_ }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_593a { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_2d27 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_f4a5 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_223b { &raw mut (*this).__deleter_ }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __temporary_buffer_deleter_TestInfo_ptr {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Inspectable {
        this as *mut default_delete_Inspectable
    }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StringBufferImpl {
        this as *mut default_delete_StringBufferImpl
    }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExecuteStringTask {
        this as *mut default_delete_ExecuteStringTask
    }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExecuteWrappedStringTask {
        this as *mut default_delete_ExecuteWrappedStringTask
    }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SendMessageTask {
        this as *mut default_delete_SendMessageTask
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SendMessageToBackendTask {
        this as *mut default_delete_SendMessageToBackendTask
    }
}

impl unique_ptr_SetTimeoutTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SetTimeoutTask {
        this as *mut default_delete_SetTimeoutTask
    }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Task { this as *mut default_delete_Task }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_config_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_exporttype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_extern_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_externtype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_frame_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_functype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_globaltype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_importtype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_memorytype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_ref_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_tabletype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_trap_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_wasm_valtype_t_destroyer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut destroyer { this as *mut destroyer }
}

impl unique_ptr_const_string {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_V8Inspector {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RunAsyncTask_AsyncTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RunAsyncTask_AsyncTask>();
        t
    }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RunSimpleAsyncTask_DispatchResponseTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RunSimpleAsyncTask_DispatchResponseTask>();
        t
    }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RunSyncTask_SyncTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RunSyncTask_SyncTask>();
        t
    }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RunSimpleAsyncTask_TaskWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RunSimpleAsyncTask_TaskWrapper>();
        t
    }
}

impl unique_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *const CardinalityInterface {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null::<CardinalityInterface>();
        t
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_b3e6 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_b3e6>();
        t
    }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_e3c2 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_e3c2>();
        t
    }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_06fd {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_06fd>();
        t
    }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_ae30 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_ae30>();
        t
    }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_1b90 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_1b90>();
        t
    }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_505a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_505a>();
        t
    }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>();
        t
    }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_050a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_050a>();
        t
    }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_6795 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_6795>();
        t
    }
}

impl unique_ptr_179b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>();
        t
    }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_4bde {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_4bde>();
        t
    }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_Expectation_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_Expectation_void_ptr>();
        t
    }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_a95f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_a95f>();
        t
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut string {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<string>();
        t
    }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut tuple_b790 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<tuple_b790>();
        t
    }
}

impl unique_ptr_Expectation {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Expectation {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Expectation>();
        t
    }
}

impl unique_ptr_TestInfo_ptr___destruct_n_ref {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut TestInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut TestInfo>();
        t
    }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut TestInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut TestInfo>();
        t
    }
}

impl unique_ptr_ffc2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_4ff3 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_4ff3>();
        t
    }
}

impl unique_ptr_a74f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_8b6b {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_8b6b>();
        t
    }
}

impl unique_ptr_cb44 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_ActiveSystemPagesTest_Add_Test>();
        t
    }
}

impl unique_ptr_e186 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_ActiveSystemPagesTest_Clear_Test>();
        t
    }
}

impl unique_ptr_1bff {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_7d32 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_7d32>();
        t
    }
}

impl unique_ptr_6142 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_be43 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_be43>();
        t
    }
}

impl unique_ptr_b564 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_d71e {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_d71e>();
        t
    }
}

impl unique_ptr_3f75 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_61ba {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_61ba>();
        t
    }
}

impl unique_ptr_d776 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_96d0 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_96d0>();
        t
    }
}

impl unique_ptr_5f30 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_BasicSlotSet_Iterate_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_Iterate_Test>();
        t
    }
}

impl unique_ptr_4770 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_RemoveRange_Test>();
        t
    }
}

impl unique_ptr_554c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_BasicSlotSet_Remove_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_BasicSlotSet_Remove_Test>();
        t
    }
}

impl unique_ptr_79ea {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_BytesAndDurationTest_Clear_Test>();
        t
    }
}

impl unique_ptr_546d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_BytesAndDurationTest_Empty_Test>();
        t
    }
}

impl unique_ptr_ea5b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_927a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_927a>();
        t
    }
}

impl unique_ptr_82f9 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_3545 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_3545>();
        t
    }
}

impl unique_ptr_d039 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_9acf {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_9acf>();
        t
    }
}

impl unique_ptr_bc02 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_3408 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_3408>();
        t
    }
}

impl unique_ptr_663b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_f50f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_f50f>();
        t
    }
}

impl unique_ptr_80b2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_ec56 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_ec56>();
        t
    }
}

impl unique_ptr_8b44 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_89d2 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_89d2>();
        t
    }
}

impl unique_ptr_1d9a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_bfb5 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_bfb5>();
        t
    }
}

impl unique_ptr_84f5 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_c29c {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_c29c>();
        t
    }
}

impl unique_ptr_8904 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_a449 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_a449>();
        t
    }
}

impl unique_ptr_51bb {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_ac96 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_ac96>();
        t
    }
}

impl unique_ptr_24db {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_fa16 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_fa16>();
        t
    }
}

impl unique_ptr_9566 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_feda {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_feda>();
        t
    }
}

impl unique_ptr_3a23 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_bcf7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_bcf7>();
        t
    }
}

impl unique_ptr_a98a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_7802 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_7802>();
        t
    }
}

impl unique_ptr_e660 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_d7f3 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_d7f3>();
        t
    }
}

impl unique_ptr_c528 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_Clear_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_Clear_Test>();
        t
    }
}

impl unique_ptr_98ea {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_CreateEmpty_Test>();
        t
    }
}

impl unique_ptr_7c39 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_a4d7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_a4d7>();
        t
    }
}

impl unique_ptr_304e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_99f2 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_99f2>();
        t
    }
}

impl unique_ptr_dcad {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_c7c9 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_c7c9>();
        t
    }
}

impl unique_ptr_0798 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_GlobalUpdate_Test>();
        t
    }
}

impl unique_ptr_8c2b {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_LocalClear_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_LocalClear_Test>();
        t
    }
}

impl unique_ptr_606c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_LocalPushPop_Test>();
        t
    }
}

impl unique_ptr_af80 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_047d {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_047d>();
        t
    }
}

impl unique_ptr_5685 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_c83a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_c83a>();
        t
    }
}

impl unique_ptr_f2e5 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_cc9b {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_cc9b>();
        t
    }
}

impl unique_ptr_5d23 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentClear_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentClear_Test>();
        t
    }
}

impl unique_ptr_8026 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentCreate_Test>();
        t
    }
}

impl unique_ptr_77cc {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test>();
        t
    }
}

impl unique_ptr_8616 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentIsFull_Test>();
        t
    }
}

impl unique_ptr_923c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentPushPop_Test>();
        t
    }
}

impl unique_ptr_efd6 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentPush_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentPush_Test>();
        t
    }
}

impl unique_ptr_e79e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_f6f7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_f6f7>();
        t
    }
}

impl unique_ptr_1963 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WorkListTest_SegmentUpdate_Test>();
        t
    }
}

impl unique_ptr_2ad5 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_3ae7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_3ae7>();
        t
    }
}

impl unique_ptr_6d09 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiCallbacksTest_GC_Test>();
        t
    }
}

impl unique_ptr_293f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test>();
        t
    }
}

impl unique_ptr_7f51 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_ec47 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_ec47>();
        t
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_86bf {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_86bf>();
        t
    }
}

impl unique_ptr_1cb9 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_4e96 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_4e96>();
        t
    }
}

impl unique_ptr_8afd {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_01ab {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_01ab>();
        t
    }
}

impl unique_ptr_e818 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Globals_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Globals_Test>();
        t
    }
}

impl unique_ptr_9213 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_HostRef_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_HostRef_Test>();
        t
    }
}

impl unique_ptr_f541 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_26dd {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_26dd>();
        t
    }
}

impl unique_ptr_1ca6 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Memory_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Memory_Test>();
        t
    }
}

impl unique_ptr_8dd1 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_MultiReturn_Test>();
        t
    }
}

impl unique_ptr_6e88 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_a15a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_a15a>();
        t
    }
}

impl unique_ptr_ec05 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Recursion_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Recursion_Test>();
        t
    }
}

impl unique_ptr_de2d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Reflect_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Reflect_Test>();
        t
    }
}

impl unique_ptr_cd44 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Regressions_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Regressions_Test>();
        t
    }
}

impl unique_ptr_ffb6 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Serialize_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Serialize_Test>();
        t
    }
}

impl unique_ptr_4681 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_StartupErrors_Test>();
        t
    }
}

impl unique_ptr_63e2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Table_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Table_Test>();
        t
    }
}

impl unique_ptr_65be {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Threads_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Threads_Test>();
        t
    }
}

impl unique_ptr_c525 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TestFactoryImpl_WasmCapiTest_Traps_Test {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TestFactoryImpl_WasmCapiTest_Traps_Test>();
        t
    }
}

impl unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Inspectable {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Inspectable>();
        t
    }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StringBufferImpl {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StringBufferImpl>();
        t
    }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExecuteStringTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExecuteStringTask>();
        t
    }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExecuteWrappedStringTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExecuteWrappedStringTask>();
        t
    }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FrontendChannelImpl_SendMessageTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FrontendChannelImpl_SendMessageTask>();
        t
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SendMessageToBackendTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SendMessageToBackendTask>();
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

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TaskRunner_Task {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TaskRunner_Task>();
        t
    }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FuzzerSupport {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FuzzerSupport>();
        t
    }
}

impl unique_ptr_Config_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Config {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Config>();
        t
    }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Engine {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Engine>();
        t
    }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExportType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExportType>();
        t
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Extern {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Extern>();
        t
    }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternType>();
        t
    }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Foreign {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Foreign>();
        t
    }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Frame {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Frame>();
        t
    }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Func {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Func>();
        t
    }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FuncType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FuncType>();
        t
    }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Global {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Global>();
        t
    }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GlobalType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GlobalType>();
        t
    }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ImportType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ImportType>();
        t
    }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Instance {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Instance>();
        t
    }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Memory {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Memory>();
        t
    }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut MemoryType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<MemoryType>();
        t
    }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Module {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Module>();
        t
    }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Ref {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Ref>();
        t
    }
}

impl unique_ptr_Shared_Module_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Shared_Module {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Shared_Module>();
        t
    }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Store {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Store>();
        t
    }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StoreImpl {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StoreImpl>();
        t
    }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Table {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Table>();
        t
    }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TableType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TableType>();
        t
    }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Trap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Trap>();
        t
    }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ValType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ValType>();
        t
    }
}

impl unique_ptr_wasm_config_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_config_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_config_t>();
        t
    }
}

impl unique_ptr_wasm_exporttype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_exporttype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_exporttype_t>();
        t
    }
}

impl unique_ptr_wasm_extern_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_extern_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_extern_t>();
        t
    }
}

impl unique_ptr_wasm_externtype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_externtype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_externtype_t>();
        t
    }
}

impl unique_ptr_wasm_frame_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_frame_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_frame_t>();
        t
    }
}

impl unique_ptr_wasm_functype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_functype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_functype_t>();
        t
    }
}

impl unique_ptr_wasm_globaltype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_globaltype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_globaltype_t>();
        t
    }
}

impl unique_ptr_wasm_importtype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_importtype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_importtype_t>();
        t
    }
}

impl unique_ptr_wasm_memorytype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_memorytype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_memorytype_t>();
        t
    }
}

impl unique_ptr_wasm_ref_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_ref_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_ref_t>();
        t
    }
}

impl unique_ptr_wasm_tabletype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_tabletype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_tabletype_t>();
        t
    }
}

impl unique_ptr_wasm_trap_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_trap_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_trap_t>();
        t
    }
}

impl unique_ptr_wasm_valtype_t_destroyer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut wasm_valtype_t {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<wasm_valtype_t>();
        t
    }
}

impl unique_ptr_AsyncTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RunAsyncTask_AsyncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AsyncTask)).call(tmp);
        }
    }
}

impl unique_ptr_DispatchResponseTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RunSimpleAsyncTask_DispatchResponseTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DispatchResponseTask)).call(tmp);
        }
    }
}

impl unique_ptr_SyncTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RunSyncTask_SyncTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SyncTask)).call(tmp);
        }
    }
}

impl unique_ptr_TaskWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RunSimpleAsyncTask_TaskWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TaskWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_const_string {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *const string) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_const_string)).call(tmp);
        }
    }
}

impl unique_ptr_const_CardinalityInterface {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *const CardinalityInterface) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_const_CardinalityInterface)).call(tmp);
        }
    }
}

impl unique_ptr_Segment_fn {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Worklist_SomeObject_ptr_64_Segment) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            rt::known((*this).__deleter_)(tmp);
        }
    }
}

impl unique_ptr_4823 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_b3e6) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_1982::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c59f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_e3c2) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_ccc3::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_9164 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_06fd) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_0ad2::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_141e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_ae30) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_26e6::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c0bd {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_1b90) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_79b2::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0368 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_505a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_a6ea::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_32a6 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node___value_type_i32_u32_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_d1c4::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1b56 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_050a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_f62f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_abc7 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_6795) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_593a::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_179b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node___value_type_u32_u32_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_32b9___tree_deleter::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2de0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_4bde) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_2d27::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_53e9 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_Expectation_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_f4a5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_e074 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_a95f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_223b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut string) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_string)).call(tmp);
        }
    }
}

impl unique_ptr_stringstream {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut stringstream) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_stringstream)).call(tmp);
        }
    }
}

impl unique_ptr_884c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut tuple_b790) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_3086)).call(tmp);
        }
    }
}

impl unique_ptr_Expectation {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Expectation) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Expectation)).call(tmp);
        }
    }
}

impl unique_ptr_TestInfo_ptr___destruct_n_ref {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *mut TestInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {}
    }
}

impl unique_ptr_TestInfo_ptr_da0a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *mut TestInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter_TestInfo_ptr::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_DeathTestFactory {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DeathTestFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DeathTestFactory)).call(tmp);
        }
    }
}

impl unique_ptr_GTestFlagSaver {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GTestFlagSaver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GTestFlagSaver)).call(tmp);
        }
    }
}

impl unique_ptr_InternalRunDeathTestFlag {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InternalRunDeathTestFlag) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InternalRunDeathTestFlag)).call(tmp);
        }
    }
}

impl unique_ptr_AbstractSocketWriter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StreamingListener_AbstractSocketWriter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AbstractSocketWriter)).call(tmp);
        }
    }
}

impl unique_ptr_ffc2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_4ff3) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_333f)).call(tmp);
        }
    }
}

impl unique_ptr_a74f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_8b6b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_322d)).call(tmp);
        }
    }
}

impl unique_ptr_cb44 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_a328)).call(tmp);
        }
    }
}

impl unique_ptr_e186 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_9f75)).call(tmp);
        }
    }
}

impl unique_ptr_1bff {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_7d32) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ec98)).call(tmp);
        }
    }
}

impl unique_ptr_6142 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_be43) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_348a)).call(tmp);
        }
    }
}

impl unique_ptr_b564 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_d71e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_24fa)).call(tmp);
        }
    }
}

impl unique_ptr_3f75 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_61ba) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6c90)).call(tmp);
        }
    }
}

impl unique_ptr_d776 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_96d0) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_2cf9)).call(tmp);
        }
    }
}

impl unique_ptr_5f30 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_BasicSlotSet_Iterate_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_52a2)).call(tmp);
        }
    }
}

impl unique_ptr_4770 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_eb04)).call(tmp);
        }
    }
}

impl unique_ptr_554c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_BasicSlotSet_Remove_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_7a65)).call(tmp);
        }
    }
}

impl unique_ptr_79ea {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_68cb)).call(tmp);
        }
    }
}

impl unique_ptr_546d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_dc2f)).call(tmp);
        }
    }
}

impl unique_ptr_ea5b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_927a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_5188)).call(tmp);
        }
    }
}

impl unique_ptr_82f9 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_3545) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_b94d)).call(tmp);
        }
    }
}

impl unique_ptr_d039 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_9acf) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_c914)).call(tmp);
        }
    }
}

impl unique_ptr_bc02 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_3408) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_9dd4)).call(tmp);
        }
    }
}

impl unique_ptr_663b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_f50f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_f8c7)).call(tmp);
        }
    }
}

impl unique_ptr_80b2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_ec56) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6dfa)).call(tmp);
        }
    }
}

impl unique_ptr_8b44 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_89d2) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_c48f)).call(tmp);
        }
    }
}

impl unique_ptr_1d9a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_bfb5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_48c5)).call(tmp);
        }
    }
}

impl unique_ptr_84f5 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_c29c) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_9bb9)).call(tmp);
        }
    }
}

impl unique_ptr_8904 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_a449) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_553f)).call(tmp);
        }
    }
}

impl unique_ptr_51bb {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_ac96) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_7229)).call(tmp);
        }
    }
}

impl unique_ptr_24db {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_fa16) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_60b2)).call(tmp);
        }
    }
}

impl unique_ptr_9566 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_feda) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_bb2c)).call(tmp);
        }
    }
}

impl unique_ptr_3a23 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_bcf7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_1445)).call(tmp);
        }
    }
}

impl unique_ptr_a98a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_7802) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_4348)).call(tmp);
        }
    }
}

impl unique_ptr_e660 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_d7f3) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6026)).call(tmp);
        }
    }
}

impl unique_ptr_c528 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_Clear_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_8502)).call(tmp);
        }
    }
}

impl unique_ptr_98ea {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_2f9c)).call(tmp);
        }
    }
}

impl unique_ptr_7c39 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_a4d7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_24f1)).call(tmp);
        }
    }
}

impl unique_ptr_304e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_99f2) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_1e41)).call(tmp);
        }
    }
}

impl unique_ptr_dcad {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_c7c9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_068b)).call(tmp);
        }
    }
}

impl unique_ptr_0798 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_5564)).call(tmp);
        }
    }
}

impl unique_ptr_8c2b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_LocalClear_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_4b2c)).call(tmp);
        }
    }
}

impl unique_ptr_606c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_99a6)).call(tmp);
        }
    }
}

impl unique_ptr_af80 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_047d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_b208)).call(tmp);
        }
    }
}

impl unique_ptr_5685 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_c83a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_0cd4)).call(tmp);
        }
    }
}

impl unique_ptr_f2e5 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_cc9b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_e483)).call(tmp);
        }
    }
}

impl unique_ptr_5d23 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentClear_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_9f66)).call(tmp);
        }
    }
}

impl unique_ptr_8026 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_9445)).call(tmp);
        }
    }
}

impl unique_ptr_77cc {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_8e0c)).call(tmp);
        }
    }
}

impl unique_ptr_8616 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_5c21)).call(tmp);
        }
    }
}

impl unique_ptr_923c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_67d6)).call(tmp);
        }
    }
}

impl unique_ptr_efd6 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentPush_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_3ca2)).call(tmp);
        }
    }
}

impl unique_ptr_e79e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_f6f7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_906a)).call(tmp);
        }
    }
}

impl unique_ptr_1963 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_dd77)).call(tmp);
        }
    }
}

impl unique_ptr_2ad5 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_3ae7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_2f78)).call(tmp);
        }
    }
}

impl unique_ptr_6d09 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_3f40)).call(tmp);
        }
    }
}

impl unique_ptr_293f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_71c5)).call(tmp);
        }
    }
}

impl unique_ptr_7f51 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_ec47) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_1297)).call(tmp);
        }
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_86bf) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_8f09)).call(tmp);
        }
    }
}

impl unique_ptr_1cb9 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_4e96) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_7ca5)).call(tmp);
        }
    }
}

impl unique_ptr_8afd {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_01ab) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_de41)).call(tmp);
        }
    }
}

impl unique_ptr_e818 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Globals_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_4d4a)).call(tmp);
        }
    }
}

impl unique_ptr_9213 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_HostRef_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_6f5a)).call(tmp);
        }
    }
}

impl unique_ptr_f541 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_26dd) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_096a)).call(tmp);
        }
    }
}

impl unique_ptr_1ca6 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Memory_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_b51a)).call(tmp);
        }
    }
}

impl unique_ptr_8dd1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_0abb)).call(tmp);
        }
    }
}

impl unique_ptr_6e88 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_a15a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_c3b4)).call(tmp);
        }
    }
}

impl unique_ptr_ec05 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Recursion_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_4dd1)).call(tmp);
        }
    }
}

impl unique_ptr_de2d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Reflect_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ac06)).call(tmp);
        }
    }
}

impl unique_ptr_cd44 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Regressions_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_0a31)).call(tmp);
        }
    }
}

impl unique_ptr_ffb6 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Serialize_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_44f1)).call(tmp);
        }
    }
}

impl unique_ptr_4681 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_86b4)).call(tmp);
        }
    }
}

impl unique_ptr_63e2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Table_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_df99)).call(tmp);
        }
    }
}

impl unique_ptr_65be {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Threads_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_a552)).call(tmp);
        }
    }
}

impl unique_ptr_c525 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TestFactoryImpl_WasmCapiTest_Traps_Test) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_d58c)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_1bc62 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadLocal_vector_TraceInfo_ValueHolderFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_ValueHolderFactory_4c6d5)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_ce79c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadLocal_Sequence_ptr_ValueHolderFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_ValueHolderFactory_fe721)).call(tmp);
        }
    }
}

impl __Cr_unique_ptr_ValueHolderFactory_83256 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ThreadLocal_a690_ValueHolderFactory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const __Cr_default_delete_ValueHolderFactory_43144)).call(tmp);
        }
    }
}

impl unique_ptr_Isolate_IsolateDeleter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Isolate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const InspectorIsolateData_IsolateDeleter)).call(tmp);
        }
    }
}

impl unique_ptr_Processor_Destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Processor) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            Processor_Destroyer::call(this as *mut Processor_Destroyer, tmp);
        }
    }
}

impl unique_ptr_Inspectable {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Inspectable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Inspectable)).call(tmp);
        }
    }
}

impl unique_ptr_StringBufferImpl {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StringBufferImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StringBufferImpl)).call(tmp);
        }
    }
}

impl unique_ptr_AccountingAllocator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AccountingAllocator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AccountingAllocator)).call(tmp);
        }
    }
}

impl unique_ptr_ExecuteStringTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExecuteStringTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExecuteStringTask)).call(tmp);
        }
    }
}

impl unique_ptr_ExecuteWrappedStringTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExecuteWrappedStringTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExecuteWrappedStringTask)).call(tmp);
        }
    }
}

impl unique_ptr_SendMessageTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FrontendChannelImpl_SendMessageTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SendMessageTask)).call(tmp);
        }
    }
}

impl unique_ptr_InspectorIsolateData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InspectorIsolateData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InspectorIsolateData)).call(tmp);
        }
    }
}

impl unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InspectorIsolateData_SetupGlobalTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SetupGlobalTask)).call(tmp);
        }
    }
}

impl unique_ptr_SendMessageToBackendTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SendMessageToBackendTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SendMessageToBackendTask)).call(tmp);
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

impl unique_ptr_Task {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TaskRunner_Task) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Task)).call(tmp);
        }
    }
}

impl unique_ptr_WasmModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WasmModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WasmModule)).call(tmp);
        }
    }
}

impl unique_ptr_FuzzerSupport {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FuzzerSupport) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FuzzerSupport)).call(tmp);
        }
    }
}

impl unique_ptr_Config_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Config) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Config(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Engine_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Engine) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Engine(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_ExportType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExportType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ExportType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Extern_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Extern) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Extern(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_ExternType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ExternType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Foreign_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Foreign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Foreign(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Frame_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Frame) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Frame(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Func_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Func) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Func(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_FuncType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FuncType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_FuncType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Global_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Global) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Global(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_GlobalType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GlobalType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_GlobalType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_ImportType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ImportType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ImportType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Instance_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Instance) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Instance(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Memory_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Memory) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Memory(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_MemoryType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut MemoryType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_MemoryType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Module_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Module) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Module(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Ref_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Ref) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Ref(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Shared_Module_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Shared_Module) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Shared_Module(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Store_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Store) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Store(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_StoreImpl_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StoreImpl) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_StoreImpl(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Table_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Table) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Table(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_TableType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TableType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_TableType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_Trap_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Trap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_Trap(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_ValType_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ValType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_ValType(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_config_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_config_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_config_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_exporttype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_exporttype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_exporttype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_extern_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_extern_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_extern_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_externtype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_externtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_externtype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_frame_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_frame_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_frame_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_functype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_functype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_functype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_globaltype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_globaltype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_globaltype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_importtype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_importtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_importtype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_memorytype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_memorytype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_memorytype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_ref_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_ref_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_ref_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_tabletype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_tabletype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_tabletype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_trap_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_trap_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_trap_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_wasm_valtype_t_destroyer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut wasm_valtype_t) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            destroyer::call_wasm_valtype_t(this as *mut destroyer, tmp);
        }
    }
}

impl unique_ptr_string {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        swap_string_ptr(&raw mut (*this).__ptr_, &raw mut (*__u).__ptr_);
        swap_default_delete_string(this as *mut default_delete_string, __u as *mut default_delete_string);
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_dd70(self, __ptr: *mut unique_ptr_ExportType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_ExportType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_4955(self, __ptr: *mut unique_ptr_Extern_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_Extern_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_b7f2(self, __ptr: *mut unique_ptr_ExternType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_ExternType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_b157(self, __ptr: *mut unique_ptr_Frame_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_Frame_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_37c2(self, __ptr: *mut unique_ptr_FuncType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_FuncType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_2db4(self, __ptr: *mut unique_ptr_GlobalType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_GlobalType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_2377(self, __ptr: *mut unique_ptr_ImportType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_ImportType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_94fc(self, __ptr: *mut unique_ptr_MemoryType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_MemoryType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_738f(self, __ptr: *mut unique_ptr_TableType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_TableType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_dda8(self, __ptr: *mut unique_ptr_ValType_destroyer, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_unique_ptr_ValType_destroyer(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_default_delete_Val_array_Val_0(self, __ptr: *mut Val, __index: usize) -> bool {
        // In constant expressions, we can't check the array cookie so we just pretend that the index
        // is in-bounds. The compiler catches invalid accesses anyway.
        let cookie = __get_array_cookie_Val(__ptr);
        __index < cookie
    }

    #[inline]
    pub unsafe fn __in_bounds_ff67(self, p1: *mut *mut __hash_node_base_1805, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_4085(self, p1: *mut *mut __hash_node_base_0a3e, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_e514(self, p1: *mut *mut __hash_node_base_d262, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_03b4(self, p1: *mut *mut Node, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_76e0(self, p1: *mut *mut Extern, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cfe2 {
    pub __ptr_: *mut *mut __hash_node_base_1805,
    pub __deleter_: __bucket_list_deallocator_c657,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b8b8 {
    pub __ptr_: *mut *mut __hash_node_base_0a3e,
    pub __deleter_: __bucket_list_deallocator_c1eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_657a {
    pub __ptr_: *mut *mut __hash_node_base_d262,
    pub __deleter_: __bucket_list_deallocator_021f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5116 {
    pub __ptr_: *mut unique_ptr_ExportType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1c29 {
    pub __ptr_: *mut unique_ptr_Extern_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ef9a {
    pub __ptr_: *mut unique_ptr_ExternType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_unique_ptr_Frame_destroyer_array {
    pub __ptr_: *mut unique_ptr_Frame_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2de3 {
    pub __ptr_: *mut unique_ptr_FuncType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4eb0 {
    pub __ptr_: *mut unique_ptr_GlobalType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_7ed1 {
    pub __ptr_: *mut unique_ptr_ImportType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_bdaf {
    pub __ptr_: *mut unique_ptr_MemoryType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_4e3d {
    pub __ptr_: *mut unique_ptr_TableType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8a25 {
    pub __ptr_: *mut unique_ptr_ValType_destroyer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Node_ptr_array {
    pub __ptr_: *mut *mut Node,
}

impl rt::Destroy for unique_ptr_Node_ptr_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Node_ptr_array) { unique_ptr_Node_ptr_array::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Extern_ptr_array {
    pub __ptr_: *mut *mut Extern,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Val_array {
    pub __ptr_: *mut Val,
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn new_e40d() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_1805>(),
            __deleter_: __bucket_list_deallocator_c657::new(),
        }
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn new_4fa3() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_5e66>(),
            __deleter_: __bucket_list_deallocator_b6cf::__Cr_new_c2039(),
        }
    }
}

impl unique_ptr_b8b8 {
    #[inline]
    pub unsafe fn new_efc9() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_0a3e>(),
            __deleter_: __bucket_list_deallocator_c1eb::new(),
        }
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn new_1f52() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_d262>(),
            __deleter_: __bucket_list_deallocator_021f::new(),
        }
    }
}

impl unique_ptr_5116 {
    #[inline]
    pub unsafe fn new_5497(__ptr: *mut unique_ptr_ExportType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn new_66ca(__ptr: *mut unique_ptr_Extern_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_ef9a {
    #[inline]
    pub unsafe fn new_4c92(__ptr: *mut unique_ptr_ExternType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn new_04eb(__ptr: *mut unique_ptr_Frame_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_2de3 {
    #[inline]
    pub unsafe fn new_9bac(__ptr: *mut unique_ptr_FuncType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_4eb0 {
    #[inline]
    pub unsafe fn new_8269(__ptr: *mut unique_ptr_GlobalType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_7ed1 {
    #[inline]
    pub unsafe fn new_5142(__ptr: *mut unique_ptr_ImportType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_bdaf {
    #[inline]
    pub unsafe fn new_93a1(__ptr: *mut unique_ptr_MemoryType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_4e3d {
    #[inline]
    pub unsafe fn new_c395(__ptr: *mut unique_ptr_TableType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_8a25 {
    #[inline]
    pub unsafe fn new_96de(__ptr: *mut unique_ptr_ValType_destroyer) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_Node_ptr_array {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr_33a1(__ptr: *mut *mut Node) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_Extern_ptr_array {
    #[inline]
    pub unsafe fn new_Extern_ptr_ptr_16a2(__ptr: *mut *mut Extern) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_Val_array {
    #[inline]
    pub unsafe fn new_Val_ptr_20f0(__ptr: *mut Val) -> Self { Self { __ptr_: __ptr } }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn op_assign_i8_array_2faf(this: *mut Self, __u: *mut unique_ptr_i8_array) -> *mut Self {
        Self::reset_i8_ptr_0(this, unique_ptr_i8_array::release(__u));
        this
    }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_dtor_6025a(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_0f54c(this, std::ptr::null_mut::<rt::c_void>());
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff424(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_867bd(this, std::ptr::null_mut::<rt::c_void>());
    }
}

impl unique_ptr_5116 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_ef9a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_2de3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_4eb0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_7ed1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_bdaf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_4e3d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_8a25 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_Node_ptr_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_Extern_ptr_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_Val_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_1805 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_ff67(__to_address_19fc((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_b8b8 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_0a3e {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4085(__to_address_7b98((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_d262 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_e514(__to_address_8f45((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_5116 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_ExportType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_dd70(__to_address_unique_ptr_ExportType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_Extern_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4955(__to_address_unique_ptr_Extern_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_ef9a {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_ExternType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_b7f2(__to_address_unique_ptr_ExternType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_Frame_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_b157(__to_address_unique_ptr_Frame_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_2de3 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_FuncType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_37c2(__to_address_unique_ptr_FuncType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_4eb0 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_GlobalType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_2db4(__to_address_unique_ptr_GlobalType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_7ed1 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_ImportType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_2377(__to_address_unique_ptr_ImportType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_bdaf {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_MemoryType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_94fc(__to_address_unique_ptr_MemoryType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_4e3d {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_TableType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_738f(__to_address_unique_ptr_TableType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_8a25 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut unique_ptr_ValType_destroyer {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_dda8(__to_address_unique_ptr_ValType_destroyer((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_Node_ptr_array {
    #[inline]
    pub unsafe fn op_index(mut self, __i: usize) -> *mut *mut Node {
        rt::check!((*(&raw mut self as *const __unique_ptr_array_bounds_stateless)).__in_bounds_03b4(__Cr___to_address_Node_ptr_Node_ptr_ptr_141_7512d(self.__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        self.__ptr_.add(__i)
    }
}

impl unique_ptr_Extern_ptr_array {
    #[inline]
    pub unsafe fn op_index(mut self, __i: usize) -> *mut *mut Extern {
        rt::check!((*(&raw mut self as *const __unique_ptr_array_bounds_stateless)).__in_bounds_76e0(__to_address_Extern_ptr(self.__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        self.__ptr_.add(__i)
    }
}

impl unique_ptr_Val_array {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut Val {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_default_delete_Val_array_Val_0(__to_address_Val((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn get(self) -> *const i8 { self.__ptr_ }
}

impl unique_ptr_Node_ptr_array {
    #[inline]
    pub unsafe fn get(self) -> *mut *mut Node { self.__ptr_ }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_const_i8_array {
        this as *mut default_delete_const_i8_array
    }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_c657 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b8b8 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_c1eb { &raw mut (*this).__deleter_ }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_021f { &raw mut (*this).__deleter_ }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_c657 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_b8b8 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_c1eb {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_021f {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> *const i8 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null::<i8>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_5116 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ExportType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ExportType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_Extern_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_Extern_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_ef9a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ExternType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ExternType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_Frame_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_Frame_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_2de3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_FuncType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_FuncType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_4eb0 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_GlobalType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_GlobalType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_7ed1 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ImportType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ImportType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_bdaf {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_MemoryType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_MemoryType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_4e3d {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_TableType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_TableType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_8a25 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut unique_ptr_ValType_destroyer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ValType_destroyer>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_Val_array {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Val {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Val>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_const_i8_array {
    #[inline]
    pub unsafe fn reset_i8_ptr_0(this: *mut Self, __ptr: *mut i8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            (*(this as *const default_delete_const_i8_array)).call_const_i8_0(tmp);
        }
    }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn reset_faf6(this: *mut Self, __ptr: *mut *mut __hash_node_base_1805) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_c657::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b8b8 {
    #[inline]
    pub unsafe fn reset_0b95(this: *mut Self, __ptr: *mut *mut __hash_node_base_0a3e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_c1eb::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn reset_7fdf(this: *mut Self, __ptr: *mut *mut __hash_node_base_d262) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_021f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn reset_3a53(this: *mut Self, __ptr: *mut unique_ptr_Extern_destroyer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            (*(this as *const default_delete_1eaa)).call_unique_ptr_Extern_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn reset_unique_ptr_Frame_destroyer_ptr_0(this: *mut Self, __ptr: *mut unique_ptr_Frame_destroyer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            (*(this as *const default_delete_unique_ptr_Frame_destroyer_array)).call_unique_ptr_Frame_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_cfe2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_1805>();
        if !tmp.is_null() {
            __bucket_list_deallocator_c657::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_0f54c(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_5e66>();
        if !tmp.is_null() {
            __bucket_list_deallocator_b6cf::__Cr_call___hash_node_base_5e66_ptr_ptr_02191(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_657a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_d262>();
        if !tmp.is_null() {
            __bucket_list_deallocator_021f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_867bd(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>();
        if !tmp.is_null() {
            __bucket_list_deallocator_0095::__Cr_call___hash_node_base___hash_node_string_void_ptr_pt_24b30(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_5116 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ExportType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_9fe3)).call_c60f(tmp);
        }
    }
}

impl unique_ptr_1c29 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_Extern_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_1eaa)).call_unique_ptr_Extern_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_ef9a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ExternType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_c0ba)).call_fc98(tmp);
        }
    }
}

impl unique_ptr_unique_ptr_Frame_destroyer_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_Frame_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_unique_ptr_Frame_destroyer_array)).call_unique_ptr_Frame_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_2de3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_FuncType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_113e)).call_unique_ptr_FuncType_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_4eb0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_GlobalType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_cfd3)).call_4d6f(tmp);
        }
    }
}

impl unique_ptr_7ed1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ImportType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_a185)).call_2608(tmp);
        }
    }
}

impl unique_ptr_bdaf {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_MemoryType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_95d3)).call_c38e(tmp);
        }
    }
}

impl unique_ptr_4e3d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_TableType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_2cae)).call_unique_ptr_TableType_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_8a25 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<unique_ptr_ValType_destroyer>();
        if !tmp.is_null() {
            (*(this as *const default_delete_052e)).call_unique_ptr_ValType_destroyer_0(tmp);
        }
    }
}

impl unique_ptr_Node_ptr_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut Node>();
        if !tmp.is_null() {
            (*(this as *const default_delete_Node_ptr_array)).call_Node_ptr_0(tmp);
        }
    }
}

impl unique_ptr_Extern_ptr_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut Extern>();
        if !tmp.is_null() {
            (*(this as *const default_delete_Extern_ptr_array)).call_Extern_ptr_0(tmp);
        }
    }
}

impl unique_ptr_Val_array {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Val>();
        if !tmp.is_null() {
            (*(this as *const default_delete_Val_array)).call_Val_0(tmp);
        }
    }
}

#[inline]
pub unsafe fn swap_string_default_delete_string_0(__x: *mut unique_ptr_string, __y: *mut unique_ptr_string) {
    unique_ptr_string::swap(__x, __y);
}

#[inline]
pub unsafe fn op_eq_const_i8_array_569b(__x: unique_ptr_const_i8_array, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_const_string_6f57(__x: unique_ptr_const_string, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_string_default_delete_string(__x: unique_ptr_string, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_6b0e(__x: unique_ptr_InternalRunDeathTestFlag, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Frame_destroyer(__x: unique_ptr_Frame_destroyer, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Func_destroyer(__x: unique_ptr_Func_destroyer, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Instance_destroyer(__x: unique_ptr_Instance_destroyer, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_Ref_destroyer(__x: unique_ptr_Ref_destroyer, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Trap_destroyer(__x: unique_ptr_Trap_destroyer, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_AsyncTask_unique_ptr_Task_0(__args: *mut unique_ptr_Task) -> unique_ptr_AsyncTask {
    unique_ptr_AsyncTask::new_default_delete_AsyncTask_0(rt::new_at(
        rt::operator_new(size_of::<RunAsyncTask_AsyncTask>()) as *mut RunAsyncTask_AsyncTask,
        RunAsyncTask_AsyncTask::new(unique_ptr_Task::new(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_adfc(__args: Local_Function) -> unique_ptr_DispatchResponseTask {
    unique_ptr_DispatchResponseTask::new_7b1a(rt::new_at(
        rt::operator_new(size_of::<RunSimpleAsyncTask_DispatchResponseTask>())
            as *mut RunSimpleAsyncTask_DispatchResponseTask,
        RunSimpleAsyncTask_DispatchResponseTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_SyncTask_d273(__args: *mut Semaphore, __args_2: *mut function_fn) -> unique_ptr_SyncTask {
    unique_ptr_SyncTask::new_default_delete_SyncTask_0(rt::new_at(
        rt::operator_new(size_of::<RunSyncTask_SyncTask>()) as *mut RunSyncTask_SyncTask,
        RunSyncTask_SyncTask::new(__args, &mut rt::scoped(function_fn::__Cr_new_function_fn_ref_c540c(__args_2)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_TaskWrapper_5b6f(
    __args: *mut function_fn,
    __args_2: *mut *mut TaskRunner,
    __args_3: *mut unique_ptr_DispatchResponseTask,
) -> unique_ptr_TaskWrapper {
    unique_ptr_TaskWrapper::new_default_delete_TaskWrapper_0(rt::new_at(
        rt::operator_new(size_of::<RunSimpleAsyncTask_TaskWrapper>()) as *mut RunSimpleAsyncTask_TaskWrapper,
        RunSimpleAsyncTask_TaskWrapper::new(
            &mut rt::scoped(function_fn::__Cr_new_function_fn_ref_149b3(__args)).0,
            *__args_2,
            unique_ptr_Task::new_c22c(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_string_0() -> unique_ptr_string {
    let p_1 = rt::operator_new(size_of::<string>()) as *mut string;
    string::ctor(p_1);
    unique_ptr_string::new_default_delete_string_0_string_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_5f88() -> unique_ptr_ffc2 {
    unique_ptr_ffc2::new_d289(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_4ff3>()) as *mut TestFactoryImpl_4ff3,
        TestFactoryImpl_4ff3::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_58fe() -> unique_ptr_a74f {
    unique_ptr_a74f::new_4534(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_8b6b>()) as *mut TestFactoryImpl_8b6b,
        TestFactoryImpl_8b6b::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_09dd() -> unique_ptr_cb44 {
    unique_ptr_cb44::new_8d92(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_ActiveSystemPagesTest_Add_Test>())
            as *mut TestFactoryImpl_ActiveSystemPagesTest_Add_Test,
        TestFactoryImpl_ActiveSystemPagesTest_Add_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_8abb() -> unique_ptr_e186 {
    unique_ptr_e186::new_e2cd(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_ActiveSystemPagesTest_Clear_Test>())
            as *mut TestFactoryImpl_ActiveSystemPagesTest_Clear_Test,
        TestFactoryImpl_ActiveSystemPagesTest_Clear_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_7ce0() -> unique_ptr_1bff {
    unique_ptr_1bff::new_3e2c(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_7d32>()) as *mut TestFactoryImpl_7d32,
        TestFactoryImpl_7d32::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_1ab8() -> unique_ptr_6142 {
    unique_ptr_6142::new_3655(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_be43>()) as *mut TestFactoryImpl_be43,
        TestFactoryImpl_be43::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b23f() -> unique_ptr_b564 {
    unique_ptr_b564::new_c7fc(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_d71e>()) as *mut TestFactoryImpl_d71e,
        TestFactoryImpl_d71e::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_71e1() -> unique_ptr_3f75 {
    unique_ptr_3f75::new_3c96(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_61ba>()) as *mut TestFactoryImpl_61ba,
        TestFactoryImpl_61ba::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_bb6d() -> unique_ptr_d776 {
    unique_ptr_d776::new_539e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_96d0>()) as *mut TestFactoryImpl_96d0,
        TestFactoryImpl_96d0::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b2e4() -> unique_ptr_5f30 {
    unique_ptr_5f30::new_3ed7(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_BasicSlotSet_Iterate_Test>())
            as *mut TestFactoryImpl_BasicSlotSet_Iterate_Test,
        TestFactoryImpl_BasicSlotSet_Iterate_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_8b9c() -> unique_ptr_4770 {
    unique_ptr_4770::new_2456(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_BasicSlotSet_RemoveRange_Test>())
            as *mut TestFactoryImpl_BasicSlotSet_RemoveRange_Test,
        TestFactoryImpl_BasicSlotSet_RemoveRange_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_bbd0() -> unique_ptr_554c {
    unique_ptr_554c::new_a550(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_BasicSlotSet_Remove_Test>())
            as *mut TestFactoryImpl_BasicSlotSet_Remove_Test,
        TestFactoryImpl_BasicSlotSet_Remove_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_29e5() -> unique_ptr_79ea {
    unique_ptr_79ea::new_8e2f(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_BytesAndDurationTest_Clear_Test>())
            as *mut TestFactoryImpl_BytesAndDurationTest_Clear_Test,
        TestFactoryImpl_BytesAndDurationTest_Clear_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_491e() -> unique_ptr_546d {
    unique_ptr_546d::new_755a(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_BytesAndDurationTest_Empty_Test>())
            as *mut TestFactoryImpl_BytesAndDurationTest_Empty_Test,
        TestFactoryImpl_BytesAndDurationTest_Empty_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_824c() -> unique_ptr_ea5b {
    unique_ptr_ea5b::new_cacc(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_927a>()) as *mut TestFactoryImpl_927a,
        TestFactoryImpl_927a::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_861e() -> unique_ptr_82f9 {
    unique_ptr_82f9::new_ad86(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_3545>()) as *mut TestFactoryImpl_3545,
        TestFactoryImpl_3545::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_13e9() -> unique_ptr_d039 {
    unique_ptr_d039::new_fffe(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_9acf>()) as *mut TestFactoryImpl_9acf,
        TestFactoryImpl_9acf::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_cbbf() -> unique_ptr_bc02 {
    unique_ptr_bc02::new_2022(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_3408>()) as *mut TestFactoryImpl_3408,
        TestFactoryImpl_3408::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c0db() -> unique_ptr_663b {
    unique_ptr_663b::new_67a1(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_f50f>()) as *mut TestFactoryImpl_f50f,
        TestFactoryImpl_f50f::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_dc9e() -> unique_ptr_80b2 {
    unique_ptr_80b2::new_748d(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_ec56>()) as *mut TestFactoryImpl_ec56,
        TestFactoryImpl_ec56::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_778f() -> unique_ptr_8b44 {
    unique_ptr_8b44::new_a888(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_89d2>()) as *mut TestFactoryImpl_89d2,
        TestFactoryImpl_89d2::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_ed85() -> unique_ptr_1d9a {
    unique_ptr_1d9a::new_f2a2(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_bfb5>()) as *mut TestFactoryImpl_bfb5,
        TestFactoryImpl_bfb5::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_7943() -> unique_ptr_84f5 {
    unique_ptr_84f5::new_1f0c(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_c29c>()) as *mut TestFactoryImpl_c29c,
        TestFactoryImpl_c29c::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b082() -> unique_ptr_8904 {
    unique_ptr_8904::new_3346(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_a449>()) as *mut TestFactoryImpl_a449,
        TestFactoryImpl_a449::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_255f() -> unique_ptr_51bb {
    unique_ptr_51bb::new_a0a8(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_ac96>()) as *mut TestFactoryImpl_ac96,
        TestFactoryImpl_ac96::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_73e8() -> unique_ptr_24db {
    unique_ptr_24db::new_5bf9(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_fa16>()) as *mut TestFactoryImpl_fa16,
        TestFactoryImpl_fa16::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_ae2b() -> unique_ptr_9566 {
    unique_ptr_9566::new_c343(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_feda>()) as *mut TestFactoryImpl_feda,
        TestFactoryImpl_feda::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_4d31() -> unique_ptr_3a23 {
    unique_ptr_3a23::new_ec46(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_bcf7>()) as *mut TestFactoryImpl_bcf7,
        TestFactoryImpl_bcf7::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_5e39() -> unique_ptr_a98a {
    unique_ptr_a98a::new_db75(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_7802>()) as *mut TestFactoryImpl_7802,
        TestFactoryImpl_7802::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_a146() -> unique_ptr_e660 {
    unique_ptr_e660::new_6e0d(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_d7f3>()) as *mut TestFactoryImpl_d7f3,
        TestFactoryImpl_d7f3::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_7acc() -> unique_ptr_c528 {
    unique_ptr_c528::new_635e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_Clear_Test>())
            as *mut TestFactoryImpl_WorkListTest_Clear_Test,
        TestFactoryImpl_WorkListTest_Clear_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_8494() -> unique_ptr_98ea {
    unique_ptr_98ea::new_96ce(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_CreateEmpty_Test>())
            as *mut TestFactoryImpl_WorkListTest_CreateEmpty_Test,
        TestFactoryImpl_WorkListTest_CreateEmpty_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_a3d4() -> unique_ptr_7c39 {
    unique_ptr_7c39::new_abea(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_a4d7>()) as *mut TestFactoryImpl_a4d7,
        TestFactoryImpl_a4d7::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_1432() -> unique_ptr_304e {
    unique_ptr_304e::new_84d3(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_99f2>()) as *mut TestFactoryImpl_99f2,
        TestFactoryImpl_99f2::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b1fb() -> unique_ptr_dcad {
    unique_ptr_dcad::new_f357(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_c7c9>()) as *mut TestFactoryImpl_c7c9,
        TestFactoryImpl_c7c9::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_ce16() -> unique_ptr_0798 {
    unique_ptr_0798::new_8e3e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_GlobalUpdate_Test>())
            as *mut TestFactoryImpl_WorkListTest_GlobalUpdate_Test,
        TestFactoryImpl_WorkListTest_GlobalUpdate_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_1ee7() -> unique_ptr_8c2b {
    unique_ptr_8c2b::new_c87a(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_LocalClear_Test>())
            as *mut TestFactoryImpl_WorkListTest_LocalClear_Test,
        TestFactoryImpl_WorkListTest_LocalClear_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b7a2() -> unique_ptr_606c {
    unique_ptr_606c::new_f8cb(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_LocalPushPop_Test>())
            as *mut TestFactoryImpl_WorkListTest_LocalPushPop_Test,
        TestFactoryImpl_WorkListTest_LocalPushPop_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_52ca() -> unique_ptr_af80 {
    unique_ptr_af80::new_143a(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_047d>()) as *mut TestFactoryImpl_047d,
        TestFactoryImpl_047d::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_3327() -> unique_ptr_5685 {
    unique_ptr_5685::new_0b19(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_c83a>()) as *mut TestFactoryImpl_c83a,
        TestFactoryImpl_c83a::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_f3f6() -> unique_ptr_f2e5 {
    unique_ptr_f2e5::new_467b(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_cc9b>()) as *mut TestFactoryImpl_cc9b,
        TestFactoryImpl_cc9b::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_1b71() -> unique_ptr_5d23 {
    unique_ptr_5d23::new_2834(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentClear_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentClear_Test,
        TestFactoryImpl_WorkListTest_SegmentClear_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_0669() -> unique_ptr_8026 {
    unique_ptr_8026::new_5b8d(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentCreate_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentCreate_Test,
        TestFactoryImpl_WorkListTest_SegmentCreate_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_32fe() -> unique_ptr_77cc {
    unique_ptr_77cc::new_82f6(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test,
        TestFactoryImpl_WorkListTest_SegmentIsEmpty_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_27bf() -> unique_ptr_8616 {
    unique_ptr_8616::new_58a9(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentIsFull_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentIsFull_Test,
        TestFactoryImpl_WorkListTest_SegmentIsFull_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_9758() -> unique_ptr_923c {
    unique_ptr_923c::new_5591(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentPushPop_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentPushPop_Test,
        TestFactoryImpl_WorkListTest_SegmentPushPop_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c4d5() -> unique_ptr_efd6 {
    unique_ptr_efd6::new_38b6(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentPush_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentPush_Test,
        TestFactoryImpl_WorkListTest_SegmentPush_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_22fe() -> unique_ptr_e79e {
    unique_ptr_e79e::new_079e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_f6f7>()) as *mut TestFactoryImpl_f6f7,
        TestFactoryImpl_f6f7::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c2cc() -> unique_ptr_1963 {
    unique_ptr_1963::new_d960(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WorkListTest_SegmentUpdate_Test>())
            as *mut TestFactoryImpl_WorkListTest_SegmentUpdate_Test,
        TestFactoryImpl_WorkListTest_SegmentUpdate_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_76d4() -> unique_ptr_2ad5 {
    unique_ptr_2ad5::new_37cc(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_3ae7>()) as *mut TestFactoryImpl_3ae7,
        TestFactoryImpl_3ae7::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_8fe3() -> unique_ptr_6d09 {
    unique_ptr_6d09::new_30de(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiCallbacksTest_GC_Test>())
            as *mut TestFactoryImpl_WasmCapiCallbacksTest_GC_Test,
        TestFactoryImpl_WasmCapiCallbacksTest_GC_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_24c6() -> unique_ptr_293f {
    unique_ptr_293f::new_61c6(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test>())
            as *mut TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test,
        TestFactoryImpl_WasmCapiCallbacksTest_Trap_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_f127() -> unique_ptr_7f51 {
    unique_ptr_7f51::new_9b8d(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_ec47>()) as *mut TestFactoryImpl_ec47,
        TestFactoryImpl_ec47::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c02f() -> unique_ptr_a298 {
    unique_ptr_a298::new_7696(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_86bf>()) as *mut TestFactoryImpl_86bf,
        TestFactoryImpl_86bf::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c2e3() -> unique_ptr_1cb9 {
    unique_ptr_1cb9::new_17aa(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_4e96>()) as *mut TestFactoryImpl_4e96,
        TestFactoryImpl_4e96::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_1a82() -> unique_ptr_8afd {
    unique_ptr_8afd::new_7b4e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_01ab>()) as *mut TestFactoryImpl_01ab,
        TestFactoryImpl_01ab::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_4aa2() -> unique_ptr_e818 {
    unique_ptr_e818::new_f474(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Globals_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Globals_Test,
        TestFactoryImpl_WasmCapiTest_Globals_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_2e04() -> unique_ptr_9213 {
    unique_ptr_9213::new_9474(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_HostRef_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_HostRef_Test,
        TestFactoryImpl_WasmCapiTest_HostRef_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_4b03() -> unique_ptr_f541 {
    unique_ptr_f541::new_3843(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_26dd>()) as *mut TestFactoryImpl_26dd,
        TestFactoryImpl_26dd::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_0cc4() -> unique_ptr_1ca6 {
    unique_ptr_1ca6::new_0d4c(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Memory_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Memory_Test,
        TestFactoryImpl_WasmCapiTest_Memory_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_5d7e() -> unique_ptr_8dd1 {
    unique_ptr_8dd1::new_3647(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_MultiReturn_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_MultiReturn_Test,
        TestFactoryImpl_WasmCapiTest_MultiReturn_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_7c30() -> unique_ptr_6e88 {
    unique_ptr_6e88::new_ce3a(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_a15a>()) as *mut TestFactoryImpl_a15a,
        TestFactoryImpl_a15a::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_34c6() -> unique_ptr_ec05 {
    unique_ptr_ec05::new_3786(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Recursion_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Recursion_Test,
        TestFactoryImpl_WasmCapiTest_Recursion_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_a8ad() -> unique_ptr_de2d {
    unique_ptr_de2d::new_5be9(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Reflect_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Reflect_Test,
        TestFactoryImpl_WasmCapiTest_Reflect_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_3fbe() -> unique_ptr_cd44 {
    unique_ptr_cd44::new_da5e(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Regressions_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Regressions_Test,
        TestFactoryImpl_WasmCapiTest_Regressions_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_2eef() -> unique_ptr_ffb6 {
    unique_ptr_ffb6::new_fc91(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Serialize_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Serialize_Test,
        TestFactoryImpl_WasmCapiTest_Serialize_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_b8b0() -> unique_ptr_4681 {
    unique_ptr_4681::new_6913(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_StartupErrors_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_StartupErrors_Test,
        TestFactoryImpl_WasmCapiTest_StartupErrors_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_086d() -> unique_ptr_63e2 {
    unique_ptr_63e2::new_c71a(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Table_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Table_Test,
        TestFactoryImpl_WasmCapiTest_Table_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_c864() -> unique_ptr_65be {
    unique_ptr_65be::new_b4e7(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Threads_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Threads_Test,
        TestFactoryImpl_WasmCapiTest_Threads_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_8151() -> unique_ptr_c525 {
    unique_ptr_c525::new_838b(rt::new_at(
        rt::operator_new(size_of::<TestFactoryImpl_WasmCapiTest_Traps_Test>())
            as *mut TestFactoryImpl_WasmCapiTest_Traps_Test,
        TestFactoryImpl_WasmCapiTest_Traps_Test::new(),
    ))
}

#[inline]
pub unsafe fn make_unique_StringBufferImpl_2817(
    __args: *mut Isolate,
    __args_2: Local_String_,
) -> unique_ptr_StringBufferImpl {
    let p_1 = rt::operator_new(size_of::<StringBufferImpl>()) as *mut StringBufferImpl;
    StringBufferImpl::ctor(p_1, __args, __args_2);
    unique_ptr_StringBufferImpl::new_2e7c(p_1)
}

#[inline]
pub unsafe fn make_unique_AccountingAllocator_0() -> unique_ptr_AccountingAllocator {
    let p_1 = rt::operator_new(size_of::<AccountingAllocator>()) as *mut AccountingAllocator;
    AccountingAllocator::ctor(p_1);
    unique_ptr_AccountingAllocator::new_f2b5(p_1)
}

#[inline]
pub unsafe fn make_unique_2650(__args: *mut string, __args_2: i32) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor(p_1, __args, __args_2);
    unique_ptr_ExecuteStringTask::new_fd4e(p_1)
}

#[inline]
pub unsafe fn make_unique_8606(__args: *mut string, __args_2: i32) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor(p_1, __args, __args_2);
    unique_ptr_ExecuteStringTask::new_fd4e(p_1)
}

#[inline]
pub unsafe fn make_unique_0d53(
    __args: *mut Isolate,
    __args_2: i32,
    __args_3: *mut __Cr_vector_u16_afb8d,
    __args_4: Local_String_,
    __args_5: Local_Integer,
    __args_6: Local_Integer,
    __args_7: Local_Boolean,
) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor_Isolate_ptr(p_1, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, true);
    unique_ptr_ExecuteStringTask::new_fd4e(p_1)
}

#[inline]
pub unsafe fn make_unique_72fa(
    __args: *mut Isolate,
    __args_2: i32,
    __args_3: *mut __Cr_vector_u16_afb8d,
    __args_4: Local_String_,
    __args_5: Local_Int32,
    __args_6: Local_Int32,
    __args_7: Local_Boolean,
) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor_Isolate_ptr(
        p_1,
        __args,
        __args_2,
        __args_3,
        __args_4,
        Local_Integer::new_Int32(__args_5),
        Local_Integer::new_Int32(__args_6),
        __args_7,
        true,
    );
    unique_ptr_ExecuteStringTask::new_fd4e(p_1)
}

#[inline]
pub unsafe fn make_unique_10bf(
    __args: *mut Isolate,
    __args_2: i32,
    __args_3: *mut __Cr_vector_u16_afb8d,
    __args_4: Local_String_,
    __args_5: Local_Int32,
    __args_6: Local_Int32,
    __args_7: Local_Boolean,
    __args_8: bool,
) -> unique_ptr_ExecuteStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteStringTask>()) as *mut ExecuteStringTask;
    ExecuteStringTask::ctor_Isolate_ptr(
        p_1,
        __args,
        __args_2,
        __args_3,
        __args_4,
        Local_Integer::new_Int32(__args_5),
        Local_Integer::new_Int32(__args_6),
        __args_7,
        __args_8,
    );
    unique_ptr_ExecuteStringTask::new_fd4e(p_1)
}

#[inline]
pub unsafe fn make_unique_145c(
    __args: *mut Isolate,
    __args_2: i32,
    __args_3: *mut __Cr_vector_u16_afb8d,
    __args_4: Local_String_,
) -> unique_ptr_ExecuteWrappedStringTask {
    let p_1 = rt::operator_new(size_of::<ExecuteWrappedStringTask>()) as *mut ExecuteWrappedStringTask;
    ExecuteWrappedStringTask::ctor(p_1, __args, __args_2, __args_3, __args_4);
    unique_ptr_ExecuteWrappedStringTask::new_543b(p_1)
}

#[inline]
pub unsafe fn make_unique_SendMessageTask_d611(
    __args: *mut shared_ptr_FrontendChannelImpl,
    __args_2: *mut unique_ptr_StringBuffer,
) -> unique_ptr_SendMessageTask {
    unique_ptr_SendMessageTask::new_default_delete_SendMessageTask_0(rt::new_at(
        rt::operator_new(size_of::<FrontendChannelImpl_SendMessageTask>()) as *mut FrontendChannelImpl_SendMessageTask,
        FrontendChannelImpl_SendMessageTask::new(
            shared_ptr_FrontendChannelImpl::new_shared_ptr_FrontendChannelImpl_ref(__args),
            unique_ptr_StringBuffer::new(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_03e3(
    __args: i32,
    __args_2: *mut __Cr_vector_u16_afb8d,
) -> unique_ptr_SendMessageToBackendTask {
    let p_1 = rt::operator_new(size_of::<SendMessageToBackendTask>()) as *mut SendMessageToBackendTask;
    SendMessageToBackendTask::ctor(p_1, __args, __args_2);
    unique_ptr_SendMessageToBackendTask::new_e25c(p_1)
}

#[inline]
pub unsafe fn make_unique_SetTimeoutTask_7763(
    __args: i32,
    __args_2: *mut Isolate,
    __args_3: Local_Function,
) -> unique_ptr_SetTimeoutTask {
    unique_ptr_SetTimeoutTask::new_default_delete_SetTimeoutTask_0(rt::new_at(
        rt::operator_new(size_of::<SetTimeoutTask>()) as *mut SetTimeoutTask,
        SetTimeoutTask::new(__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_Zone_89dc(__args: *mut AccountingAllocator, __args_2: *const [i8; 13]) -> unique_ptr_Zone {
    let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
    Zone::ctor(p_1, __args, __args_2 as *const i8);
    unique_ptr_Zone::new_default_delete_Zone_0_Zone_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_NamesProvider_8cb0(
    __args: *mut WasmModule,
    __args_2: Vector_const_u8,
) -> unique_ptr_NamesProvider {
    let p_1 = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
    NamesProvider::ctor(p_1, __args, __args_2);
    unique_ptr_NamesProvider::new_default_delete_NamesProvider_0_NamesProvider_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_FuzzerSupport_b11b(
    __args: *mut i32,
    __args_2: *mut *mut *mut i8,
) -> unique_ptr_FuzzerSupport {
    let p_1 = rt::operator_new(size_of::<FuzzerSupport>()) as *mut FuzzerSupport;
    FuzzerSupport::ctor(p_1, __args, __args_2);
    unique_ptr_FuzzerSupport::new_default_delete_FuzzerSupport_0(p_1)
}

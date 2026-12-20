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

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Function};
use crate::include::v8_locker::Locker;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_string_void_ptr};
use crate::lib::__memory::allocator::{allocator___hash_node_string_void_ptr, allocator_i8};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::fstream::ofstream;
use crate::lib::string::string;
use crate::lib::tuple::{tuple, tuple_usize_ref};
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::__memory::allocator::allocator_cae8;
use crate::src::copies::lib::__tree::__tree_node___value_type_u32_u32_void_ptr;
use crate::src::copies::lib::__utility::in_place::{in_place_index_t_0, in_place_index_t_1};
use crate::src::copies::lib::__utility::pair::{pair_const_u32_u32, pair_u32_u32};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_f64};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_usize_ref_70780};
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmDataSegment, WasmTag};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__hash_table::{__hash_node_06fd, __hash_node_b3e6, __hash_node_e3c2};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_14c0, allocator_1d31, allocator_3366, allocator_357c, allocator_634c, allocator_6714, allocator_8e76,
    allocator_9645, allocator___tree_node_Expectation_void_ptr, allocator_a564, allocator_a902, allocator_ce09,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__tree::{
    __tree_node_050a, __tree_node_1b90, __tree_node_4bde, __tree_node_505a, __tree_node_6795,
    __tree_node_Expectation_void_ptr, __tree_node___value_type_i32_u32_void_ptr, __tree_node_a95f, __tree_node_ae30,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_WasmValue_WasmValue, pair_const_WasmOpcode_Entry, pair_const_WasmOpcode_map_i32_u32, pair_const_i32_deb7,
    pair_const_i32_u32, pair_const_i32_vector_Global_Context, pair_const_string_TestSuite_ptr, pair_const_string_fc4f,
    pair_const_usize_CallReaction, pair_const_vector_u16_Global_Module, pair_const_void_ptr_MockObjectState,
    pair_i8_const_i8_ptr,
};
use crate::test_::common::copies::lib::__vector::vector::vector_EditType;
use crate::test_::common::copies::lib::list::{
    __list_node_base_pair_i8_const_i8_ptr_void_ptr, __list_node_base_vector_u16_void_ptr,
    __list_node_pair_i8_const_i8_ptr_void_ptr, __list_node_vector_u16_void_ptr,
};
use crate::test_::common::copies::lib::tuple::{
    __Cr_tuple_vector_u16_ref_0ae57, __Cr_tuple_vector_u16_ref_1bb5f, tuple_WasmOpcode_ref, tuple_void_ptr_ref,
};
use crate::test_::common::copies::lib::variant::{
    __union_1_0_i32_string, variant_WasmValue_PrintSymbol, variant_i32_string,
};
use crate::test_::fuzzer::wasm::async_::{AsyncFuzzerResolver, AsyncFuzzerResolver_vtable};
use crate::test_::fuzzer::wasm::streaming::{TestResolver, TestResolver_vtable};
use crate::test_::inspector::frontend_channel::{FrontendChannelImpl, FrontendChannelImpl_vtable};
use crate::test_::inspector::inspector_test::{
    ConsoleExtension, GlobalToStringTagExtension, InspectorExtension, UtilsExtension,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData_SetupGlobalTask;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::test_::inspector::tasks::SetTimeoutExtension;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationBase, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::third_party::wasm_api::wasm::{FuncType, Store};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[inline]
pub unsafe fn construct_at_31f5(
    __location: *mut *const ExpectationBase,
    __args: *const ExpectationBase,
) -> *mut *const ExpectationBase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f64_f64_ptr(__location: *mut f64) -> *mut f64 { rt::new_at(__location, 0.0f64) }

#[inline]
pub unsafe fn construct_at_77cb(
    __location: *mut __hash_node_b3e6,
    __args: usize,
    __args_3: allocator_9645,
    __args_4: *const string,
    __args_5: *const *mut TestSuite,
) -> *mut __hash_node_b3e6 {
    __hash_node_b3e6::ctor_1d65(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_d951(
    __location: *mut __hash_node_e3c2,
    __args: usize,
    __args_3: allocator_634c,
    __args_4: piecewise_construct_t,
    __args_5: tuple_usize_ref,
    __args_6: tuple,
) -> *mut __hash_node_e3c2 {
    __hash_node_e3c2::ctor_a211(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_65bf(
    __location: *mut __hash_node_e3c2,
    __args: usize,
    __args_3: allocator_634c,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_usize_ref_70780,
    __args_6: tuple,
) -> *mut __hash_node_e3c2 {
    __hash_node_e3c2::ctor_4a99(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_4031(
    __location: *mut __hash_node_06fd,
    __args: usize,
    __args_3: allocator_14c0,
    __args_4: piecewise_construct_t,
    __args_5: tuple_WasmOpcode_ref,
    __args_6: tuple,
) -> *mut __hash_node_06fd {
    __hash_node_06fd::ctor_8259(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_402b(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_string_void_ptr,
    __args_4: *mut string,
) -> *mut __hash_node_string_void_ptr {
    __hash_node_string_void_ptr::ctor_d884(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_2364(
    __location: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
    __args: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    __args_3: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
    rt::new_at(__location, __list_node_pair_i8_const_i8_ptr_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_00d2(
    __location: *mut __list_node_vector_u16_void_ptr,
    __args: *mut __list_node_base_vector_u16_void_ptr,
    __args_3: *mut __list_node_base_vector_u16_void_ptr,
) -> *mut __list_node_vector_u16_void_ptr {
    rt::new_at(__location, __list_node_vector_u16_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fd39(
    __location: *mut __tree_node_ae30,
    __args: allocator_3366,
    __args_3: piecewise_construct_t,
    __args_4: tuple_void_ptr_ref,
    __args_5: tuple,
) -> *mut __tree_node_ae30 {
    __tree_node_ae30::ctor_d3ce(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_1d9d(
    __location: *mut __tree_node_1b90,
    __args: allocator_a564,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node_1b90 {
    __tree_node_1b90::ctor_5112(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_3901(
    __location: *mut __tree_node_505a,
    __args: allocator_a902,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_505a {
    __tree_node_505a::ctor_0be9(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_0726(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: allocator_8e76,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    __tree_node___value_type_i32_u32_void_ptr::ctor_a925(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_1579(
    __location: *mut __tree_node_050a,
    __args: allocator_6714,
    __args_3: *mut string,
    __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut __tree_node_050a {
    __tree_node_050a::ctor_7ab5(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_de88(
    __location: *mut __tree_node_6795,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_vector_u16_ref_1bb5f,
    __args_5: tuple,
) -> *mut __tree_node_6795 {
    __tree_node_6795::ctor_e687(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_e63d(
    __location: *mut __tree_node_6795,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_vector_u16_ref_0ae57,
    __args_5: tuple,
) -> *mut __tree_node_6795 {
    __tree_node_6795::ctor_305e(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_ed2c(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __args: allocator_cae8,
    __args_3: pair_const_u32_u32,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    __tree_node___value_type_u32_u32_void_ptr::ctor_b95e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_fac5(
    __location: *mut __tree_node_4bde,
    __args: allocator_357c,
    __args_3: piecewise_construct_t,
    __args_4: tuple_WasmOpcode_ref,
    __args_5: tuple,
) -> *mut __tree_node_4bde {
    __tree_node_4bde::ctor_748f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_c117(
    __location: *mut __tree_node_Expectation_void_ptr,
    __args: allocator___tree_node_Expectation_void_ptr,
    __args_3: *const Expectation,
) -> *mut __tree_node_Expectation_void_ptr {
    __tree_node_Expectation_void_ptr::ctor_de5a(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4c55(
    __location: *mut __tree_node_a95f,
    __args: allocator_1d31,
    __args_3: *mut UntypedFunctionMockerBase,
) -> *mut __tree_node_a95f {
    __tree_node_a95f::ctor_797a(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1d78(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t_0,
    __args_3: i32,
) -> *mut __union_1_0_i32_string {
    rt::new_at(__location, __union_1_0_i32_string::new_i32_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_4e35(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t_1,
    __args_3: *mut string,
) -> *mut __union_1_0_i32_string {
    __union_1_0_i32_string::ctor_1_string(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_path_path_ref_path_ptr(__location: *mut path, __args: *const path) -> *mut path {
    path::filesystem_ctor_path_ref_0a18a(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_path_path_path_ptr(__location: *mut path, __args: *mut path) -> *mut path {
    path::filesystem_ctor_path_ref_ca1c9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ofstream_883e(__location: *mut ofstream, __args: *const i8, __args_3: u32) -> *mut ofstream {
    ofstream::ctor_i8_ptr(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7844(
    __location: *mut pair_i8_const_i8_ptr,
    __args: pair_i8_const_i8_ptr,
) -> *mut pair_i8_const_i8_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d9df(
    __location: *mut pair_const_i32_deb7,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_deb7 {
    rt::new_at(__location, pair_const_i32_deb7::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_cae1(
    __location: *mut pair_const_i32_vector_Global_Context,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_vector_Global_Context {
    rt::new_at(__location, pair_const_i32_vector_Global_Context::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_6ae8(
    __location: *mut pair_const_i32_u32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_u32 {
    rt::new_at(__location, pair_const_i32_u32::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_1a1b(
    __location: *mut pair_const_string_TestSuite_ptr,
    __args: *const string,
    __args_3: *const *mut TestSuite,
) -> *mut pair_const_string_TestSuite_ptr {
    pair_const_string_TestSuite_ptr::ctor_d0c5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1e75(
    __location: *mut pair_const_string_fc4f,
    __args: *mut string,
    __args_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut pair_const_string_fc4f {
    pair_const_string_fc4f::ctor_string_d851(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a320(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_vector_u16_ref_1bb5f,
    __args_4: tuple,
) -> *mut pair_const_vector_u16_Global_Module {
    pair_const_vector_u16_Global_Module::ctor_vector_u16_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1fcf(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_vector_u16_ref_0ae57,
    __args_4: tuple,
) -> *mut pair_const_vector_u16_Global_Module {
    rt::new_at(__location, pair_const_vector_u16_Global_Module::new_vector_u16_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_3126(
    __location: *mut pair_const_u32_u32,
    __args: pair_const_u32_u32,
) -> *mut pair_const_u32_u32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a56c(
    __location: *mut pair_const_usize_CallReaction,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_CallReaction {
    rt::new_at(
        __location,
        pair_const_usize_CallReaction::__Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_02594(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_e63f(
    __location: *mut pair_const_usize_CallReaction,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_CallReaction {
    rt::new_at(
        __location,
        pair_const_usize_CallReaction::__Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_a8fbf(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_d6fb(
    __location: *mut pair_const_WasmOpcode_map_i32_u32,
    __args: piecewise_construct_t,
    __args_3: tuple_WasmOpcode_ref,
    __args_4: tuple,
) -> *mut pair_const_WasmOpcode_map_i32_u32 {
    pair_const_WasmOpcode_map_i32_u32::ctor_WasmOpcode_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d831(
    __location: *mut pair_const_WasmOpcode_Entry,
    __args: piecewise_construct_t,
    __args_3: tuple_WasmOpcode_ref,
    __args_4: tuple,
) -> *mut pair_const_WasmOpcode_Entry {
    rt::new_at(__location, pair_const_WasmOpcode_Entry::new_WasmOpcode_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_0eed(
    __location: *mut pair_const_void_ptr_MockObjectState,
    __args: piecewise_construct_t,
    __args_3: tuple_void_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_void_ptr_MockObjectState {
    pair_const_void_ptr_MockObjectState::ctor_void_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_u32_u32_fff1(
    __location: *mut pair_u32_u32,
    __args: pair_const_u32_u32,
) -> *mut pair_u32_u32 {
    rt::new_at(__location, pair_u32_u32::new_const_u32_u32_0(__args))
}

#[inline]
pub unsafe fn construct_at_aa76(
    __location: *mut pair_WasmValue_WasmValue,
    __args: *const pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_e3cb(
    __location: *mut pair_WasmValue_WasmValue,
    __args: *mut WasmValue,
    __args_3: *mut WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    rt::new_at(__location, pair_WasmValue_WasmValue::new_WasmValue_WasmValue_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *const i8) -> *mut string {
    string::ctor_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_c54a(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut ConsoleExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_6f74(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut GlobalToStringTagExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_9335(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut InspectorExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_5f5e(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_3a9c(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut UtilsExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_b8b1(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_1947(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut SetTimeoutExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    rt::new_at(
        __location,
        unique_ptr_SetupGlobalTask::new_default_delete_SetupGlobalTask_0(
            __args as *mut InspectorIsolateData_SetupGlobalTask,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_c8e8(__location: *mut variant_i32_string, __args: *const i8) -> *mut variant_i32_string {
    variant_i32_string::ctor_const_i8_ptr_0_0_0_string_1_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8382(__location: *mut variant_i32_string, __args: i32) -> *mut variant_i32_string {
    rt::new_at(__location, variant_i32_string::new_i32_ref_0_0_0_i32_0_0(__args))
}

#[inline]
pub unsafe fn construct_at_e5bf(
    __location: *mut variant_WasmValue_PrintSymbol,
    __args: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_vector_f64_820d(__location: *mut vector_f64, __args: *const vector_f64) -> *mut vector_f64 {
    vector_f64::ctor_vector_f64_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_EditType_795d(
    __location: *mut vector_EditType,
    __args: *const vector_EditType,
) -> *mut vector_EditType {
    vector_EditType::ctor_vector_EditType_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_u16_371a(
    __location: *mut __Cr_vector_u16_afb8d,
    __args: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    rt::new_at(__location, __Cr_vector_u16_afb8d::new_vector_u16_ref(__args))
}

#[inline]
pub unsafe fn construct_at_Environment_ptr_2ff6(
    __location: *mut *mut Environment,
    __args: *mut Environment,
) -> *mut *mut Environment {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Expectation_05b6(
    __location: *mut Expectation,
    __args: *const Expectation,
) -> *mut Expectation {
    rt::new_at(__location, Expectation::new(__args))
}

#[inline]
pub unsafe fn construct_at_63ba(
    __location: *mut *mut TestEventListener,
    __args: *mut TestEventListener,
) -> *mut *mut TestEventListener {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestInfo_ptr_64a0(
    __location: *mut *mut TestInfo,
    __args: *mut TestInfo,
) -> *mut *mut TestInfo {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestInfo_ptr_ab2a(
    __location: *mut *mut TestInfo,
    __args: *mut TestInfo,
) -> *mut *mut TestInfo {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestPartResult_65cc(
    __location: *mut TestPartResult,
    __args: *const TestPartResult,
) -> *mut TestPartResult {
    TestPartResult::testing_ctor_TestPartResult_ref_57178(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestPartResult_964d(
    __location: *mut TestPartResult,
    __args: *mut TestPartResult,
) -> *mut TestPartResult {
    TestPartResult::testing_ctor_TestPartResult_ref_2ed4b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestProperty_ab63(
    __location: *mut TestProperty,
    __args: *const TestProperty,
) -> *mut TestProperty {
    TestProperty::testing_ctor_TestProperty_ref_7912d(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestProperty_035b(
    __location: *mut TestProperty,
    __args: *mut TestProperty,
) -> *mut TestProperty {
    TestProperty::testing_ctor_TestProperty_ref_c1088(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestSuite_ptr_decf(
    __location: *mut *mut TestSuite,
    __args: *mut TestSuite,
) -> *mut *mut TestSuite {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestSuite_ptr_9b9f(
    __location: *mut *mut TestSuite,
    __args: *mut TestSuite,
) -> *mut *mut TestSuite {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_89cc(
    __location: *mut *mut ExpectationBase,
    __args: *mut ExpectationBase,
) -> *mut *mut ExpectationBase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TraceInfo_60ec(__location: *mut TraceInfo, __args: *const TraceInfo) -> *mut TraceInfo {
    TraceInfo::internal_ctor_TraceInfo_ref_563be(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TraceInfo_72fd(__location: *mut TraceInfo, __args: *mut TraceInfo) -> *mut TraceInfo {
    TraceInfo::internal_ctor_TraceInfo_ref_93d7a(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4062(
    __location: *mut *mut UntypedFunctionMockerBase,
    __args: *mut UntypedFunctionMockerBase,
) -> *mut *mut UntypedFunctionMockerBase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_EditType_c28c(__location: *mut EditType, __args: EditType) -> *mut EditType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_EditType_EditType_ptr(__location: *mut EditType) -> *mut EditType {
    rt::new_at(__location, 0 as EditType)
}

#[inline]
pub unsafe fn construct_at_u8_i8_u8_ptr(__location: *mut u8, __args: i8) -> *mut u8 {
    rt::new_at(__location, __args as u8)
}

#[inline]
pub unsafe fn construct_at_Global_Context_9f6a(
    __location: *mut Global_Context,
    __args: *mut Global_Context,
) -> *mut Global_Context {
    Global_Context::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Global_Context_aa8f(
    __location: *mut Global_Context,
    __args: *mut Isolate,
    __args_3: Local_Context,
) -> *mut Global_Context {
    rt::new_at(__location, Global_Context::new_Context(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Locker_Isolate_ptr_Locker_ptr(__location: *mut Locker, __args: *mut Isolate) -> *mut Locker {
    Locker::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e18c(
    __location: *mut FrontendChannelImpl,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local_Function,
) -> *mut FrontendChannelImpl {
    FrontendChannelImpl::ctor(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_Entry_Entry_ref_Entry_ptr(
    __location: *mut InstructionStatistics_Entry,
    __args: InstructionStatistics_Entry,
) -> *mut InstructionStatistics_Entry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_LabelInfo_usize_bebe(
    __location: *mut LabelInfo,
    __args: usize,
    __args_3: usize,
    __args_4: u32,
) -> *mut LabelInfo {
    rt::new_at(__location, LabelInfo::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_TypeDefinition_c171(
    __location: *mut TypeDefinition,
    __args: *const TypeDefinition,
) -> *mut TypeDefinition {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_WasmDataSegment_eac6(
    __location: *mut WasmDataSegment,
    __args: *mut WasmDataSegment,
) -> *mut WasmDataSegment {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_WasmTag_57fb(
    __location: *mut WasmTag,
    __args: *const FunctionSig,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    rt::new_at(__location, WasmTag::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_1ef2(
    __location: *mut AsyncFuzzerResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut bool,
) -> *mut AsyncFuzzerResolver {
    rt::new_at(__location, AsyncFuzzerResolver::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_TestResolver_0e35(
    __location: *mut TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut TestResolver {
    TestResolver::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_V8URLBreakpoint_793a(
    __location: *mut V8URLBreakpoint,
    __args: *const V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_FuncData_567e(
    __location: *mut FuncData,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> *mut FuncData {
    rt::new_at(__location, FuncData::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_ManagedData_95ce(
    __location: *mut ManagedData,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> *mut ManagedData {
    rt::new_at(__location, ManagedData::new(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_5016(
    __location: *mut *const ExpectationBase,
    __args: *const ExpectationBase,
) -> *mut *const ExpectationBase {
    construct_at_31f5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f64_f64_ptr(__location: *mut f64) -> *mut f64 { construct_at_f64_f64_ptr(__location) }

#[inline]
pub unsafe fn __construct_at_8d50(
    __location: *mut __hash_node_b3e6,
    __args: usize,
    __args_3: allocator_9645,
    __args_4: *const string,
    __args_5: *const *mut TestSuite,
) -> *mut __hash_node_b3e6 {
    construct_at_77cb(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_a56d(
    __location: *mut __hash_node_e3c2,
    __args: usize,
    __args_3: allocator_634c,
    __args_4: piecewise_construct_t,
    __args_5: tuple_usize_ref,
    __args_6: tuple,
) -> *mut __hash_node_e3c2 {
    construct_at_d951(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1838(
    __location: *mut __hash_node_e3c2,
    __args: usize,
    __args_3: allocator_634c,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_usize_ref_70780,
    __args_6: tuple,
) -> *mut __hash_node_e3c2 {
    construct_at_65bf(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7f3a(
    __location: *mut __hash_node_06fd,
    __args: usize,
    __args_3: allocator_14c0,
    __args_4: piecewise_construct_t,
    __args_5: tuple_WasmOpcode_ref,
    __args_6: tuple,
) -> *mut __hash_node_06fd {
    construct_at_4031(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_b51a(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_string_void_ptr,
    __args_4: *mut string,
) -> *mut __hash_node_string_void_ptr {
    construct_at_402b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1233(
    __location: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
    __args: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    __args_3: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
    construct_at_2364(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dfbb(
    __location: *mut __list_node_vector_u16_void_ptr,
    __args: *mut __list_node_base_vector_u16_void_ptr,
    __args_3: *mut __list_node_base_vector_u16_void_ptr,
) -> *mut __list_node_vector_u16_void_ptr {
    construct_at_00d2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4f2b(
    __location: *mut __tree_node_ae30,
    __args: allocator_3366,
    __args_3: piecewise_construct_t,
    __args_4: tuple_void_ptr_ref,
    __args_5: tuple,
) -> *mut __tree_node_ae30 {
    construct_at_fd39(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_bdf2(
    __location: *mut __tree_node_1b90,
    __args: allocator_a564,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node_1b90 {
    construct_at_1d9d(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_478a(
    __location: *mut __tree_node_505a,
    __args: allocator_a902,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_505a {
    construct_at_3901(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_cf1b(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: allocator_8e76,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    construct_at_0726(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7ef4(
    __location: *mut __tree_node_050a,
    __args: allocator_6714,
    __args_3: *mut string,
    __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut __tree_node_050a {
    construct_at_1579(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0f9b(
    __location: *mut __tree_node_6795,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_vector_u16_ref_1bb5f,
    __args_5: tuple,
) -> *mut __tree_node_6795 {
    construct_at_de88(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c1a2(
    __location: *mut __tree_node_6795,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_vector_u16_ref_0ae57,
    __args_5: tuple,
) -> *mut __tree_node_6795 {
    construct_at_e63d(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2ca5(
    __location: *mut __tree_node___value_type_u32_u32_void_ptr,
    __args: allocator_cae8,
    __args_3: pair_const_u32_u32,
) -> *mut __tree_node___value_type_u32_u32_void_ptr {
    construct_at_ed2c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5235(
    __location: *mut __tree_node_4bde,
    __args: allocator_357c,
    __args_3: piecewise_construct_t,
    __args_4: tuple_WasmOpcode_ref,
    __args_5: tuple,
) -> *mut __tree_node_4bde {
    construct_at_fac5(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_f9f1(
    __location: *mut __tree_node_Expectation_void_ptr,
    __args: allocator___tree_node_Expectation_void_ptr,
    __args_3: *const Expectation,
) -> *mut __tree_node_Expectation_void_ptr {
    construct_at_c117(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cc8f(
    __location: *mut __tree_node_a95f,
    __args: allocator_1d31,
    __args_3: *mut UntypedFunctionMockerBase,
) -> *mut __tree_node_a95f {
    construct_at_4c55(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a22f(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t_0,
    __args_3: i32,
) -> *mut __union_1_0_i32_string {
    construct_at_1d78(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5e3b(
    __location: *mut __union_1_0_i32_string,
    __args: in_place_index_t_1,
    __args_3: *mut string,
) -> *mut __union_1_0_i32_string {
    construct_at_4e35(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_path_path_ref_path_ptr(__location: *mut path, __args: *const path) -> *mut path {
    construct_at_path_path_ref_path_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_path_path_path_ptr(__location: *mut path, __args: *mut path) -> *mut path {
    construct_at_path_path_path_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ofstream_856b(
    __location: *mut ofstream,
    __args: *const i8,
    __args_3: u32,
) -> *mut ofstream {
    construct_at_ofstream_883e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b665(
    __location: *mut pair_i8_const_i8_ptr,
    __args: pair_i8_const_i8_ptr,
) -> *mut pair_i8_const_i8_ptr {
    construct_at_7844(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_22b8(
    __location: *mut pair_const_i32_deb7,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_deb7 {
    construct_at_d9df(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3d11(
    __location: *mut pair_const_i32_vector_Global_Context,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_vector_Global_Context {
    construct_at_cae1(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_936a(
    __location: *mut pair_const_i32_u32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_u32 {
    construct_at_6ae8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5ae6(
    __location: *mut pair_const_string_TestSuite_ptr,
    __args: *const string,
    __args_3: *const *mut TestSuite,
) -> *mut pair_const_string_TestSuite_ptr {
    construct_at_1a1b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3662(
    __location: *mut pair_const_string_fc4f,
    __args: *mut string,
    __args_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut pair_const_string_fc4f {
    construct_at_1e75(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_599b(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_vector_u16_ref_1bb5f,
    __args_4: tuple,
) -> *mut pair_const_vector_u16_Global_Module {
    construct_at_a320(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3a37(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_vector_u16_ref_0ae57,
    __args_4: tuple,
) -> *mut pair_const_vector_u16_Global_Module {
    construct_at_1fcf(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f72d(
    __location: *mut pair_const_u32_u32,
    __args: pair_const_u32_u32,
) -> *mut pair_const_u32_u32 {
    construct_at_3126(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0141(
    __location: *mut pair_const_usize_CallReaction,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_CallReaction {
    construct_at_a56c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6ffc(
    __location: *mut pair_const_usize_CallReaction,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_CallReaction {
    construct_at_e63f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a42b(
    __location: *mut pair_const_WasmOpcode_map_i32_u32,
    __args: piecewise_construct_t,
    __args_3: tuple_WasmOpcode_ref,
    __args_4: tuple,
) -> *mut pair_const_WasmOpcode_map_i32_u32 {
    construct_at_d6fb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_afa4(
    __location: *mut pair_const_WasmOpcode_Entry,
    __args: piecewise_construct_t,
    __args_3: tuple_WasmOpcode_ref,
    __args_4: tuple,
) -> *mut pair_const_WasmOpcode_Entry {
    construct_at_d831(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_48a7(
    __location: *mut pair_const_void_ptr_MockObjectState,
    __args: piecewise_construct_t,
    __args_3: tuple_void_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_void_ptr_MockObjectState {
    construct_at_0eed(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_u32_87ee(
    __location: *mut pair_u32_u32,
    __args: pair_const_u32_u32,
) -> *mut pair_u32_u32 {
    construct_at_pair_u32_u32_fff1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_42b5(
    __location: *mut pair_WasmValue_WasmValue,
    __args: *const pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    construct_at_aa76(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_35d2(
    __location: *mut pair_WasmValue_WasmValue,
    __args: *mut WasmValue,
    __args_3: *mut WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    construct_at_e3cb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *const i8) -> *mut string {
    construct_at_string_i8_ptr_ref_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a273(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut ConsoleExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_c54a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c3b4(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut GlobalToStringTagExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_6f74(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7c05(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut InspectorExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_9335(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4400(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_5f5e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_24c1(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut UtilsExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_3a9c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2236(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_b8b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5573(
    __location: *mut unique_ptr_SetupGlobalTask,
    __args: *mut SetTimeoutExtension,
) -> *mut unique_ptr_SetupGlobalTask {
    construct_at_1947(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_10e6(__location: *mut variant_i32_string, __args: *const i8) -> *mut variant_i32_string {
    construct_at_c8e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4f16(__location: *mut variant_i32_string, __args: i32) -> *mut variant_i32_string {
    construct_at_8382(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2d12(
    __location: *mut variant_WasmValue_PrintSymbol,
    __args: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    construct_at_e5bf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_f64_591e(
    __location: *mut vector_f64,
    __args: *const vector_f64,
) -> *mut vector_f64 {
    construct_at_vector_f64_820d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_EditType_cd0e(
    __location: *mut vector_EditType,
    __args: *const vector_EditType,
) -> *mut vector_EditType {
    construct_at_vector_EditType_795d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_u16_a8dc(
    __location: *mut __Cr_vector_u16_afb8d,
    __args: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    construct_at_vector_u16_371a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Environment_ptr_a9e1(
    __location: *mut *mut Environment,
    __args: *mut Environment,
) -> *mut *mut Environment {
    construct_at_Environment_ptr_2ff6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Expectation_cad3(
    __location: *mut Expectation,
    __args: *const Expectation,
) -> *mut Expectation {
    construct_at_Expectation_05b6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_47b9(
    __location: *mut *mut TestEventListener,
    __args: *mut TestEventListener,
) -> *mut *mut TestEventListener {
    construct_at_63ba(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestInfo_ptr_9eda(
    __location: *mut *mut TestInfo,
    __args: *mut TestInfo,
) -> *mut *mut TestInfo {
    construct_at_TestInfo_ptr_64a0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestInfo_ptr_95b7(
    __location: *mut *mut TestInfo,
    __args: *mut TestInfo,
) -> *mut *mut TestInfo {
    construct_at_TestInfo_ptr_ab2a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestPartResult_c6e1(
    __location: *mut TestPartResult,
    __args: *const TestPartResult,
) -> *mut TestPartResult {
    construct_at_TestPartResult_65cc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestPartResult_0f31(
    __location: *mut TestPartResult,
    __args: *mut TestPartResult,
) -> *mut TestPartResult {
    construct_at_TestPartResult_964d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestProperty_241f(
    __location: *mut TestProperty,
    __args: *const TestProperty,
) -> *mut TestProperty {
    construct_at_TestProperty_ab63(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestProperty_fc1f(
    __location: *mut TestProperty,
    __args: *mut TestProperty,
) -> *mut TestProperty {
    construct_at_TestProperty_035b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestSuite_ptr_4231(
    __location: *mut *mut TestSuite,
    __args: *mut TestSuite,
) -> *mut *mut TestSuite {
    construct_at_TestSuite_ptr_decf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestSuite_ptr_2b24(
    __location: *mut *mut TestSuite,
    __args: *mut TestSuite,
) -> *mut *mut TestSuite {
    construct_at_TestSuite_ptr_9b9f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_60f1(
    __location: *mut *mut ExpectationBase,
    __args: *mut ExpectationBase,
) -> *mut *mut ExpectationBase {
    construct_at_89cc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TraceInfo_14a5(__location: *mut TraceInfo, __args: *const TraceInfo) -> *mut TraceInfo {
    construct_at_TraceInfo_60ec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TraceInfo_1fc8(__location: *mut TraceInfo, __args: *mut TraceInfo) -> *mut TraceInfo {
    construct_at_TraceInfo_72fd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_83c1(
    __location: *mut *mut UntypedFunctionMockerBase,
    __args: *mut UntypedFunctionMockerBase,
) -> *mut *mut UntypedFunctionMockerBase {
    construct_at_4062(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EditType_621e(__location: *mut EditType, __args: EditType) -> *mut EditType {
    construct_at_EditType_c28c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EditType_EditType_ptr(__location: *mut EditType) -> *mut EditType {
    construct_at_EditType_EditType_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_u8_i8_u8_ptr(__location: *mut u8, __args: i8) -> *mut u8 {
    construct_at_u8_i8_u8_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Global_Context_5af8(
    __location: *mut Global_Context,
    __args: *mut Global_Context,
) -> *mut Global_Context {
    construct_at_Global_Context_9f6a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Global_Context_6721(
    __location: *mut Global_Context,
    __args: *mut Isolate,
    __args_3: Local_Context,
) -> *mut Global_Context {
    construct_at_Global_Context_aa8f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Locker_Isolate_ptr_Locker_ptr(
    __location: *mut Locker,
    __args: *mut Isolate,
) -> *mut Locker {
    construct_at_Locker_Isolate_ptr_Locker_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fd26(
    __location: *mut FrontendChannelImpl,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local_Function,
) -> *mut FrontendChannelImpl {
    construct_at_e18c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_ref_Entry_ptr(
    __location: *mut InstructionStatistics_Entry,
    __args: InstructionStatistics_Entry,
) -> *mut InstructionStatistics_Entry {
    construct_at_Entry_Entry_ref_Entry_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_LabelInfo_usize_9715(
    __location: *mut LabelInfo,
    __args: usize,
    __args_3: usize,
    __args_4: u32,
) -> *mut LabelInfo {
    construct_at_LabelInfo_usize_bebe(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_TypeDefinition_c3cb(
    __location: *mut TypeDefinition,
    __args: *const TypeDefinition,
) -> *mut TypeDefinition {
    construct_at_TypeDefinition_c171(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmDataSegment_f848(
    __location: *mut WasmDataSegment,
    __args: *mut WasmDataSegment,
) -> *mut WasmDataSegment {
    construct_at_WasmDataSegment_eac6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmTag_cf7d(
    __location: *mut WasmTag,
    __args: *const FunctionSig,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    construct_at_WasmTag_57fb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_47a5(
    __location: *mut AsyncFuzzerResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut bool,
) -> *mut AsyncFuzzerResolver {
    construct_at_1ef2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_TestResolver_b075(
    __location: *mut TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut TestResolver {
    construct_at_TestResolver_0e35(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_V8URLBreakpoint_92b3(
    __location: *mut V8URLBreakpoint,
    __args: *const V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    construct_at_V8URLBreakpoint_793a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FuncData_823f(
    __location: *mut FuncData,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> *mut FuncData {
    construct_at_FuncData_567e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ManagedData_3668(
    __location: *mut ManagedData,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> *mut ManagedData {
    construct_at_ManagedData_95ce(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __destroy_at_f3df(__loc: *mut __hash_node_b3e6) { __hash_node_b3e6::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ad8a(__loc: *mut __hash_node_5ff8) { __hash_node_5ff8::__Cr_dtor_0a83c(__loc); }

#[inline]
pub unsafe fn __destroy_at___hash_node_string_void_ptr(__loc: *mut __hash_node_string_void_ptr) {
    __hash_node_string_void_ptr::__Cr_dtor_4d598(__loc);
}

#[inline]
pub unsafe fn __destroy_at___list_node_vector_u16_void_ptr(__loc: *mut __list_node_vector_u16_void_ptr) {
    __list_node_vector_u16_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_path(__loc: *mut path) { path::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_59ea(__loc: *mut pair_const_i32_deb7) { pair_const_i32_deb7::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_7c1d(__loc: *mut pair_const_i32_vector_Global_Context) {
    pair_const_i32_vector_Global_Context::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_TestSuite_ptr(__loc: *mut pair_const_string_TestSuite_ptr) {
    pair_const_string_TestSuite_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_18e0(__loc: *mut pair_const_string_fc4f) { pair_const_string_fc4f::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_35c5(__loc: *mut pair_const_vector_u16_Global_Module) {
    pair_const_vector_u16_Global_Module::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_95b4(__loc: *mut pair_const_WasmOpcode_map_i32_u32) {
    pair_const_WasmOpcode_map_i32_u32::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_234b(__loc: *mut pair_const_void_ptr_MockObjectState) {
    pair_const_void_ptr_MockObjectState::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_shared_ptr_ExpectationBase(__loc: *mut shared_ptr_ExpectationBase) {
    shared_ptr_ExpectationBase::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_SetupGlobalTask(__loc: *mut unique_ptr_SetupGlobalTask) {
    unique_ptr_SetupGlobalTask::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_variant_i32_string(__loc: *mut variant_i32_string) { variant_i32_string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_f64(__loc: *mut vector_f64) { vector_f64::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_EditType(__loc: *mut vector_EditType) { vector_EditType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Expectation(__loc: *mut Expectation) { Expectation::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TestPartResult(__loc: *mut TestPartResult) { TestPartResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TestProperty(__loc: *mut TestProperty) { TestProperty::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TraceInfo(__loc: *mut TraceInfo) { TraceInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Global_Context(__loc: *mut Global_Context) { Global_Context::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_FrontendChannelImpl(__loc: *mut FrontendChannelImpl) {
    ((**(__loc as *const *const FrontendChannelImpl_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_AsyncFuzzerResolver(__loc: *mut AsyncFuzzerResolver) {
    ((**(__loc as *const *const AsyncFuzzerResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_TestResolver(__loc: *mut TestResolver) {
    ((**(__loc as *const *const TestResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FuncData(__loc: *mut FuncData) { FuncData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ManagedData(__loc: *mut ManagedData) { ManagedData::dtor(__loc); }

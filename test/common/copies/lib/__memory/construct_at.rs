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

use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_locker::Locker;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node, __hash_node_06fd, __hash_node_string_void_ptr};
use crate::lib::__memory::allocator::{
    allocator, allocator_6714, allocator_9645, allocator___tree_node_Expectation_void_ptr, allocator_a564,
    allocator_ce09,
};
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_4bde, __tree_node_ae30};
use crate::lib::__utility::pair::{
    pair, pair_const_i32_deb7, pair_const_string_TestSuite_ptr, pair_const_string_fc4f,
    pair_const_vector_u16_Global_Module,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Global_Context, vector_u16};
use crate::lib::fstream::ofstream;
use crate::lib::map::map_i32_u32;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{
    __hash_value_type_string_TestSuite_ptr, __value_type_i32_fd3b, __value_type_string_2407,
    __value_type_vector_u16_Global_Module,
};
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::inspector::frontend_channel::{FrontendChannelImpl, FrontendChannelImpl_vtable};
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestProperty, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::third_party::wasm_api::wasm::{FuncType, Store};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

// construct_at

#[inline]
pub unsafe fn construct_at_6e41(
    __location: *mut __hash_node<__hash_value_type_string_TestSuite_ptr, pair_const_string_TestSuite_ptr>,
    __hash: usize,
    __na: allocator_9645,
    __args: *const basic_string<i8>,
    __args_2: *const *mut TestSuite,
) -> *mut __hash_node<__hash_value_type_string_TestSuite_ptr, pair_const_string_TestSuite_ptr> {
    __hash_node::<__hash_value_type_string_TestSuite_ptr, pair_const_string_TestSuite_ptr>::ctor_1d65(
        __location, __hash, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_80f1(
    __location: *mut __hash_node_06fd,
    __hash: usize,
    __na: allocator<__hash_node_06fd>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node_06fd {
    __hash_node_06fd::ctor_8259(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c1bb(
    __location: *mut __hash_node_string_void_ptr,
    __hash: usize,
    __na: allocator<__hash_node_string_void_ptr>,
    __args: *mut basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    __hash_node_string_void_ptr::ctor_d884(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_89a2(
    __location: *mut __tree_node_ae30,
    __na: allocator<__tree_node_ae30>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const *const rt::c_void>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_ae30 {
    __tree_node_ae30::ctor_d3ce(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b305(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    __na: allocator_a564,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut i32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7> {
    __Cr___tree_node_c55ed::<__value_type_i32_fd3b, pair_const_i32_deb7>::ctor_5112(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1fdc(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    __na: allocator_6714,
    __args: *mut basic_string<i8>,
    __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f> {
    __Cr___tree_node_c55ed::<__value_type_string_2407, pair_const_string_fc4f>::ctor_7ab5(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cc5b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    __na: allocator_ce09,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut vector_u16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module> {
    __Cr___tree_node_c55ed::<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>::ctor_305e(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e7e0(
    __location: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    __na: allocator_ce09,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const vector_u16>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module> {
    __Cr___tree_node_c55ed::<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>::ctor_e687(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b472(
    __location: *mut __tree_node_4bde,
    __na: allocator<__tree_node_4bde>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_4bde {
    __tree_node_4bde::ctor_748f(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_38ad(
    __location: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    __na: allocator___tree_node_Expectation_void_ptr,
    __args: *const Expectation,
) -> *mut __Cr___tree_node_c55ed<Expectation, Expectation> {
    __Cr___tree_node_c55ed::<Expectation, Expectation>::ctor_de5a(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_path_path_ptr_path_ptr_path_ref_35_42d8a(
    __location: *mut path,
    __p: *const path,
) -> *mut path {
    path::filesystem_ctor_path_ref_0a18a(__location, __p);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_path_path_ptr_path_ptr_path_ref_35_3854c(
    __location: *mut path,
    __p: *mut path,
) -> *mut path {
    path::filesystem_ctor_path_ref_ca1c9(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_ofstream_ofstream_ptr(
    __location: *mut ofstream,
    __s: *const i8,
    __mode: u32,
) -> *mut ofstream {
    ofstream::ctor_i8_ptr(__location, __s, __mode);
    __location
}

#[inline]
pub unsafe fn construct_at_2547(
    __location: *mut pair_const_string_fc4f,
    __u1: *mut basic_string<i8>,
    __u2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut pair_const_string_fc4f {
    pair_const_string_fc4f::ctor_string_d851(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_0339(
    __location: *mut pair_const_vector_u16_Global_Module,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const vector_u16>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_vector_u16_Global_Module {
    pair_const_vector_u16_Global_Module::ctor_vector_u16_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_67b5(
    __location: *mut pair<*const rt::c_void, MockObjectState>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const *const rt::c_void>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<*const rt::c_void, MockObjectState> {
    pair::<*const rt::c_void, MockObjectState>::ctor_void_ptr_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestPartResult_5354(
    __location: *mut TestPartResult,
    p1: *const TestPartResult,
) -> *mut TestPartResult {
    TestPartResult::testing_ctor_TestPartResult_ref_57178(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_TestPartResult_34b4(
    __location: *mut TestPartResult,
    p1: *mut TestPartResult,
) -> *mut TestPartResult {
    TestPartResult::testing_ctor_TestPartResult_ref_2ed4b(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestProperty_TestProperty_ptr_TestProperty_ptr_TestProperty_ref_35_7763a(
    __location: *mut TestProperty,
    p1: *const TestProperty,
) -> *mut TestProperty {
    TestProperty::testing_ctor_TestProperty_ref_7912d(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TestProperty_TestProperty_ptr_TestProperty_ptr_TestProperty_ref_35_933f6(
    __location: *mut TestProperty,
    p1: *mut TestProperty,
) -> *mut TestProperty {
    TestProperty::testing_ctor_TestProperty_ref_c1088(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TraceInfo_TraceInfo_ptr_TraceInfo_ptr_TraceInfo_ref_35_8ba21(
    __location: *mut TraceInfo,
    p1: *const TraceInfo,
) -> *mut TraceInfo {
    TraceInfo::internal_ctor_TraceInfo_ref_563be(__location, p1);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_TraceInfo_TraceInfo_ptr_TraceInfo_ptr_TraceInfo_ref_35_b23b5(
    __location: *mut TraceInfo,
    p1: *mut TraceInfo,
) -> *mut TraceInfo {
    TraceInfo::internal_ctor_TraceInfo_ref_93d7a(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_Locker_Locker_ptr(__location: *mut Locker, isolate: *mut Isolate) -> *mut Locker {
    Locker::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_f0ce(
    __location: *mut FrontendChannelImpl,
    task_runner: *mut TaskRunner,
    context_group_id: i32,
    isolate: *mut Isolate,
    function: Local<Function>,
) -> *mut FrontendChannelImpl {
    FrontendChannelImpl::ctor(__location, task_runner, context_group_id, isolate, function);
    __location
}

#[inline]
pub unsafe fn __construct_at_f64_f64_ptr(__location: *mut f64) -> *mut f64 {
    __Cr_construct_at_T_T_35_d9053::<f64>(__location, 0.0)
}

#[inline]
pub unsafe fn __construct_at_8d50(
    __location: *mut __hash_node<__hash_value_type_string_TestSuite_ptr, pair_const_string_TestSuite_ptr>,
    __args: usize,
    __args_3: allocator_9645,
    __args_4: *const basic_string<i8>,
    __args_5: *const *mut TestSuite,
) -> *mut __hash_node<__hash_value_type_string_TestSuite_ptr, pair_const_string_TestSuite_ptr> {
    construct_at_6e41(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7f3a(
    __location: *mut __hash_node_06fd,
    __args: usize,
    __args_3: allocator<__hash_node_06fd>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const u32>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_06fd {
    construct_at_80f1(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_b51a(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator<__hash_node_string_void_ptr>,
    __args_4: *mut basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    construct_at_c1bb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4f2b(
    __location: *mut __tree_node_ae30,
    __args: allocator<__tree_node_ae30>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *const rt::c_void>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_ae30 {
    construct_at_89a2(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_bdf2(
    __location: *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7>,
    __args: allocator_a564,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut i32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_i32_fd3b, pair_const_i32_deb7> {
    construct_at_b305(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_7ef4(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f>,
    __args: allocator_6714,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_2407, pair_const_string_fc4f> {
    construct_at_1fdc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0f9b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const vector_u16>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module> {
    construct_at_e7e0(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c1a2(
    __location: *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module>,
    __args: allocator_ce09,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut vector_u16>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_vector_u16_Global_Module, pair_const_vector_u16_Global_Module> {
    construct_at_cc5b(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5235(
    __location: *mut __tree_node_4bde,
    __args: allocator<__tree_node_4bde>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const u32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_4bde {
    construct_at_b472(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_f9f1(
    __location: *mut __Cr___tree_node_c55ed<Expectation, Expectation>,
    __args: allocator___tree_node_Expectation_void_ptr,
    __args_3: *const Expectation,
) -> *mut __Cr___tree_node_c55ed<Expectation, Expectation> {
    construct_at_38ad(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_path_path_ref_path_ptr(__location: *mut path, __args: *const path) -> *mut path {
    __Cr_construct_at_path_path_ptr_path_ptr_path_ref_35_42d8a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_path_path_path_ptr(__location: *mut path, __args: *mut path) -> *mut path {
    __Cr_construct_at_path_path_ptr_path_ptr_path_ref_35_3854c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ofstream_856b(
    __location: *mut ofstream,
    __args: *const i8,
    __args_3: u32,
) -> *mut ofstream {
    construct_at_ofstream_ofstream_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_22b8(
    __location: *mut pair_const_i32_deb7,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut i32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_i32_deb7 {
    __Cr_construct_at_T_T_35_d9053::<pair_const_i32_deb7>(
        __location,
        pair_const_i32_deb7::__Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_7a09c(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn __construct_at_3662(
    __location: *mut pair_const_string_fc4f,
    __args: *mut basic_string<i8>,
    __args_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> *mut pair_const_string_fc4f {
    construct_at_2547(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_599b(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const vector_u16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_vector_u16_Global_Module {
    construct_at_0339(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3a37(
    __location: *mut pair_const_vector_u16_Global_Module,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut vector_u16>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_vector_u16_Global_Module {
    __Cr_construct_at_T_T_35_d9053::<pair_const_vector_u16_Global_Module>(
        __location,
        pair_const_vector_u16_Global_Module::new_vector_u16_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_afa4(
    __location: *mut pair<WasmOpcode, InstructionStatistics_Entry>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<WasmOpcode, InstructionStatistics_Entry> {
    __Cr_construct_at_T_T_35_d9053::<pair<WasmOpcode, InstructionStatistics_Entry>>(
        __location,
        pair::<WasmOpcode, InstructionStatistics_Entry>::new_WasmOpcode_ref(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_48a7(
    __location: *mut pair<*const rt::c_void, MockObjectState>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const rt::c_void>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const rt::c_void, MockObjectState> {
    construct_at_67b5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_35d2(
    __location: *mut pair<WasmValue, WasmValue>,
    __args: *mut WasmValue,
    __args_3: *mut WasmValue,
) -> *mut pair<WasmValue, WasmValue> {
    __Cr_construct_at_T_T_35_d9053::<pair<WasmValue, WasmValue>>(
        __location,
        pair::<WasmValue, WasmValue>::__Cr_new_T_T_155_70917(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_Expectation_cad3(
    __location: *mut Expectation,
    __args: *const Expectation,
) -> *mut Expectation {
    __Cr_construct_at_T_T_35_d9053::<Expectation>(__location, Expectation::new(__args))
}

#[inline]
pub unsafe fn __construct_at_TestPartResult_c6e1(
    __location: *mut TestPartResult,
    __args: *const TestPartResult,
) -> *mut TestPartResult {
    construct_at_TestPartResult_5354(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestPartResult_0f31(
    __location: *mut TestPartResult,
    __args: *mut TestPartResult,
) -> *mut TestPartResult {
    construct_at_TestPartResult_34b4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestProperty_241f(
    __location: *mut TestProperty,
    __args: *const TestProperty,
) -> *mut TestProperty {
    __Cr_construct_at_TestProperty_TestProperty_ptr_TestProperty_ptr_TestProperty_ref_35_7763a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestProperty_fc1f(
    __location: *mut TestProperty,
    __args: *mut TestProperty,
) -> *mut TestProperty {
    __Cr_construct_at_TestProperty_TestProperty_ptr_TestProperty_ptr_TestProperty_ref_35_933f6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TraceInfo_14a5(__location: *mut TraceInfo, __args: *const TraceInfo) -> *mut TraceInfo {
    __Cr_construct_at_TraceInfo_TraceInfo_ptr_TraceInfo_ptr_TraceInfo_ref_35_8ba21(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TraceInfo_1fc8(__location: *mut TraceInfo, __args: *mut TraceInfo) -> *mut TraceInfo {
    __Cr_construct_at_TraceInfo_TraceInfo_ptr_TraceInfo_ptr_TraceInfo_ref_35_b23b5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Locker_Isolate_ptr_Locker_ptr(
    __location: *mut Locker,
    __args: *mut Isolate,
) -> *mut Locker {
    construct_at_Locker_Locker_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fd26(
    __location: *mut FrontendChannelImpl,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local<Function>,
) -> *mut FrontendChannelImpl {
    construct_at_f0ce(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_LabelInfo_usize_9715(
    __location: *mut LabelInfo,
    __args: usize,
    __args_3: usize,
    __args_4: u32,
) -> *mut LabelInfo {
    __Cr_construct_at_T_T_35_d9053::<LabelInfo>(__location, LabelInfo::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_FuncData_823f(
    __location: *mut FuncData,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> *mut FuncData {
    __Cr_construct_at_T_T_35_d9053::<FuncData>(__location, FuncData::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_ManagedData_3668(
    __location: *mut ManagedData,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> *mut ManagedData {
    __Cr_construct_at_T_T_35_d9053::<ManagedData>(__location, ManagedData::new(__args, __args_3))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_path(__loc: *mut path) { path::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_59ea(__loc: *mut pair_const_i32_deb7) { pair_const_i32_deb7::__Cr_dtor_b7da7(__loc); }

#[inline]
pub unsafe fn __destroy_at_7c1d(__loc: *mut pair<i32, vector_Global_Context>) {
    pair::<i32, vector_Global_Context>::__Cr_dtor_bce84(__loc);
}

#[inline]
pub unsafe fn __destroy_at_18e0(__loc: *mut pair_const_string_fc4f) { pair_const_string_fc4f::__Cr_dtor_b2f4d(__loc); }

#[inline]
pub unsafe fn __destroy_at_35c5(__loc: *mut pair_const_vector_u16_Global_Module) {
    pair_const_vector_u16_Global_Module::__Cr_dtor_a75d0(__loc);
}

#[inline]
pub unsafe fn __destroy_at_95b4(__loc: *mut pair<WasmOpcode, map_i32_u32>) {
    pair::<WasmOpcode, map_i32_u32>::__Cr_dtor_1b013(__loc);
}

#[inline]
pub unsafe fn __destroy_at_234b(__loc: *mut pair<*const rt::c_void, MockObjectState>) {
    pair::<*const rt::c_void, MockObjectState>::__Cr_dtor_122d3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_SetupGlobalTask(__loc: *mut unique_ptr_SetupGlobalTask) {
    unique_ptr_SetupGlobalTask::__Cr_dtor_d7570(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Expectation(__loc: *mut Expectation) { Expectation::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TestPartResult(__loc: *mut TestPartResult) { TestPartResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TestProperty(__loc: *mut TestProperty) { TestProperty::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TraceInfo(__loc: *mut TraceInfo) { TraceInfo::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_FrontendChannelImpl(__loc: *mut FrontendChannelImpl) {
    ((**(__loc as *const *const FrontendChannelImpl_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FuncData(__loc: *mut FuncData) { FuncData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ManagedData(__loc: *mut ManagedData) { ManagedData::dtor(__loc); }

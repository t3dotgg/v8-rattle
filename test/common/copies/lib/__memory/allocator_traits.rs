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

use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::__hash_node_06fd;
use crate::lib::__memory::allocator::{
    allocator, allocator___tree_node_Expectation_void_ptr, allocator_a564, allocator_ce09,
    allocator_pair_WasmValue_WasmValue,
};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::lib::__tree::{__tree_node_050a, __tree_node_4bde, __tree_node_505a, __tree_node_ae30};
use crate::lib::__utility::pair::{pair, pair_const_i32_deb7, pair_const_vector_u16_Global_Module};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Global_Context, vector_u16};
use crate::lib::map::map_i32_u32;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_22b8, __construct_at_35d2, __construct_at_3662, __construct_at_3a37, __construct_at_48a7,
    __construct_at_599b, __construct_at_Expectation_cad3, __construct_at_FuncData_823f,
    __construct_at_LabelInfo_usize_9715, __construct_at_ManagedData_3668, __construct_at_TestPartResult_0f31,
    __construct_at_TestPartResult_c6e1, __construct_at_TestProperty_241f, __construct_at_TestProperty_fc1f,
    __construct_at_TraceInfo_14a5, __construct_at_TraceInfo_1fc8, __construct_at_afa4, __construct_at_f64_f64_ptr,
    __construct_at_fd26, __construct_at_path_path_path_ptr, __construct_at_path_path_ref_path_ptr, __destroy_at_18e0,
    __destroy_at_234b, __destroy_at_35c5, __destroy_at_59ea, __destroy_at_7c1d, __destroy_at_95b4,
    __destroy_at_Expectation, __destroy_at_FrontendChannelImpl, __destroy_at_FuncData, __destroy_at_ManagedData,
    __destroy_at_TestPartResult, __destroy_at_TestProperty, __destroy_at_TraceInfo, __destroy_at_path,
    __destroy_at_unique_ptr_SetupGlobalTask,
};
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::third_party::wasm_api::wasm::{FuncType, Store};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl allocator_traits<allocator<f64>> {
    #[inline]
    pub unsafe fn construct_f64_0(p1: allocator<f64>, __p: *mut f64) { __construct_at_f64_f64_ptr(__p); }
}

impl allocator_traits<allocator<__hash_node_06fd>> {
    #[inline]
    pub unsafe fn construct_8ab4(
        p1: allocator<__hash_node_06fd>,
        __p: *mut pair<WasmOpcode, InstructionStatistics_Entry>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_afa4(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_ae30>> {
    #[inline]
    pub unsafe fn construct_e6d1(
        p1: allocator<__tree_node_ae30>,
        __p: *mut pair<*const rt::c_void, MockObjectState>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const rt::c_void>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_48a7(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_58ea(p1: allocator<__tree_node_ae30>, __p: *mut pair<*const rt::c_void, MockObjectState>) {
        __destroy_at_234b(__p);
    }
}

impl allocator_traits<allocator_a564> {
    #[inline]
    pub unsafe fn construct_4cb6(
        p1: allocator_a564,
        __p: *mut pair_const_i32_deb7,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_22b8(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_ae03(p1: allocator_a564, __p: *mut pair_const_i32_deb7) { __destroy_at_59ea(__p); }
}

impl allocator_traits<allocator<__tree_node_050a>> {
    #[inline]
    pub unsafe fn construct_1b89(
        p1: allocator<__tree_node_050a>,
        __p: *mut pair<string, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>,
        __args: *mut string,
        __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        __construct_at_3662(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_3169(
        p1: allocator<__tree_node_050a>,
        __p: *mut pair<string, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo>,
    ) {
        __destroy_at_18e0(__p);
    }
}

impl allocator_traits<allocator_ce09> {
    #[inline]
    pub unsafe fn construct_1ca1(
        p1: allocator_ce09,
        __p: *mut pair_const_vector_u16_Global_Module,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const vector_u16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_599b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c332(
        p1: allocator_ce09,
        __p: *mut pair_const_vector_u16_Global_Module,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut vector_u16>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_3a37(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_1c1c(p1: allocator_ce09, __p: *mut pair_const_vector_u16_Global_Module) {
        __destroy_at_35c5(__p);
    }
}

impl allocator_traits<allocator___tree_node_Expectation_void_ptr> {
    #[inline]
    pub unsafe fn construct_Expectation_Expectation_ref_0(
        p1: allocator___tree_node_Expectation_void_ptr,
        __p: *mut Expectation,
        __args: *const Expectation,
    ) {
        __construct_at_Expectation_cad3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Expectation_0(p1: allocator___tree_node_Expectation_void_ptr, __p: *mut Expectation) {
        __destroy_at_Expectation(__p);
    }
}

impl allocator_traits<allocator<path>> {
    #[inline]
    pub unsafe fn construct_path_path_ref_0(p1: allocator<path>, __p: *mut path, __args: *const path) {
        __construct_at_path_path_ref_path_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_path_path_0(p1: allocator<path>, __p: *mut path, __args: *mut path) {
        __construct_at_path_path_path_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_path_0(p1: allocator<path>, __p: *mut path) { __destroy_at_path(__p); }
}

impl allocator_traits<allocator_pair_WasmValue_WasmValue> {
    #[inline]
    pub unsafe fn construct_f56b(
        p1: allocator_pair_WasmValue_WasmValue,
        __p: *mut pair<WasmValue, WasmValue>,
        __args: *mut WasmValue,
        __args_4: *mut WasmValue,
    ) {
        __construct_at_35d2(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<TestPartResult>> {
    #[inline]
    pub unsafe fn construct_TestPartResult_042b(
        p1: allocator<TestPartResult>,
        __p: *mut TestPartResult,
        __args: *const TestPartResult,
    ) {
        __construct_at_TestPartResult_c6e1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TestPartResult_TestPartResult_0(
        p1: allocator<TestPartResult>,
        __p: *mut TestPartResult,
        __args: *mut TestPartResult,
    ) {
        __construct_at_TestPartResult_0f31(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TestPartResult_0(p1: allocator<TestPartResult>, __p: *mut TestPartResult) {
        __destroy_at_TestPartResult(__p);
    }
}

impl allocator_traits<allocator<TestProperty>> {
    #[inline]
    pub unsafe fn construct_TestProperty_TestProperty_ref_0(
        p1: allocator<TestProperty>,
        __p: *mut TestProperty,
        __args: *const TestProperty,
    ) {
        __construct_at_TestProperty_241f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TestProperty_TestProperty_0(
        p1: allocator<TestProperty>,
        __p: *mut TestProperty,
        __args: *mut TestProperty,
    ) {
        __construct_at_TestProperty_fc1f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TestProperty_0(p1: allocator<TestProperty>, __p: *mut TestProperty) {
        __destroy_at_TestProperty(__p);
    }
}

impl allocator_traits<allocator<TraceInfo>> {
    #[inline]
    pub unsafe fn construct_TraceInfo_TraceInfo_ref_0(
        p1: allocator<TraceInfo>,
        __p: *mut TraceInfo,
        __args: *const TraceInfo,
    ) {
        __construct_at_TraceInfo_14a5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TraceInfo_TraceInfo_0(
        p1: allocator<TraceInfo>,
        __p: *mut TraceInfo,
        __args: *mut TraceInfo,
    ) {
        __construct_at_TraceInfo_1fc8(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TraceInfo_0(p1: allocator<TraceInfo>, __p: *mut TraceInfo) { __destroy_at_TraceInfo(__p); }
}

impl allocator_traits<allocator<FrontendChannelImpl>> {
    #[inline]
    pub unsafe fn construct_d74e(
        p1: allocator<FrontendChannelImpl>,
        __p: *mut FrontendChannelImpl,
        __args: *mut TaskRunner,
        __args_4: i32,
        __args_5: *mut Isolate,
        __args_6: Local<Function>,
    ) {
        __construct_at_fd26(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_FrontendChannelImpl_0(p1: allocator<FrontendChannelImpl>, __p: *mut FrontendChannelImpl) {
        __destroy_at_FrontendChannelImpl(__p);
    }
}

impl allocator_traits<allocator<LabelInfo>> {
    #[inline]
    pub unsafe fn construct_LabelInfo_usize_usize_u32_0(
        p1: allocator<LabelInfo>,
        __p: *mut LabelInfo,
        __args: usize,
        __args_4: usize,
        __args_5: u32,
    ) {
        __construct_at_LabelInfo_usize_9715(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<FuncData>> {
    #[inline]
    pub unsafe fn construct_FuncData_6498(
        p1: allocator<FuncData>,
        __p: *mut FuncData,
        __args: *mut Store,
        __args_4: *const FuncType,
        __args_5: FuncData_Kind,
    ) {
        __construct_at_FuncData_823f(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_FuncData_0(p1: allocator<FuncData>, __p: *mut FuncData) { __destroy_at_FuncData(__p); }
}

impl allocator_traits<allocator<ManagedData>> {
    #[inline]
    pub unsafe fn construct_ManagedData_c52d(
        p1: allocator<ManagedData>,
        __p: *mut ManagedData,
        __args: *mut rt::c_void,
        __args_4: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        __construct_at_ManagedData_3668(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_ManagedData_0(p1: allocator<ManagedData>, __p: *mut ManagedData) {
        __destroy_at_ManagedData(__p);
    }
}

impl allocator_traits<allocator<__tree_node_505a>> {
    #[inline]
    pub unsafe fn destroy_e4e8(p1: allocator<__tree_node_505a>, __p: *mut pair<i32, vector_Global_Context>) {
        __destroy_at_7c1d(__p);
    }
}

impl allocator_traits<allocator<__tree_node_4bde>> {
    #[inline]
    pub unsafe fn destroy_9af5(p1: allocator<__tree_node_4bde>, __p: *mut pair<WasmOpcode, map_i32_u32>) {
        __destroy_at_95b4(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_SetupGlobalTask>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_SetupGlobalTask_0(
        p1: allocator<unique_ptr_SetupGlobalTask>,
        __p: *mut unique_ptr_SetupGlobalTask,
    ) {
        __destroy_at_unique_ptr_SetupGlobalTask(__p);
    }
}

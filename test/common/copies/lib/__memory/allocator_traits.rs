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

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Function};
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66, __hash_node_string_void_ptr};
use crate::lib::__memory::allocator::{
    allocator_9476, allocator___hash_node_string_void_ptr, allocator_adf1, allocator_string, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_5957, allocator_traits_7034, allocator_traits_77e5, allocator_traits_allocator_string,
    allocator_traits_allocator_usize,
};
use crate::lib::__memory::construct_at::__construct_at_string_string_string_ptr;
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{tuple, tuple_usize_ref};
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::__memory::allocator::{
    allocator_LabelInfo, allocator_TypeDefinition, allocator_V8URLBreakpoint, allocator_WasmDataSegment,
    allocator_WasmTag, allocator_cae8, allocator_f64, allocator_pair_u32_u32, allocator_u8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_6868, allocator_traits_allocator_LabelInfo, allocator_traits_allocator_TypeDefinition,
    allocator_traits_allocator_V8URLBreakpoint, allocator_traits_allocator_WasmDataSegment,
    allocator_traits_allocator_WasmTag, allocator_traits_allocator_f64, allocator_traits_allocator_pair_u32_u32,
    allocator_traits_allocator_u8,
};
use crate::src::copies::lib::__memory::construct_at::{
    __destroy_at_pair_const_string_usize, __destroy_at_string, __destroy_at_vector_u16,
};
use crate::src::copies::lib::__utility::pair::{pair_const_u32_u32, pair_u32_u32};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_f64};
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_usize_ref_70780};
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmDataSegment, WasmTag};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__hash_table::{
    __hash_node_06fd, __hash_node_b3e6, __hash_node_base_0a3e, __hash_node_base_1805, __hash_node_base_d262,
    __hash_node_e3c2,
};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_14c0, allocator_1d31, allocator_1f49, allocator_3366, allocator_357c, allocator_467f, allocator_5014,
    allocator_628b, allocator_634c, allocator_6714, allocator_7bf0, allocator_8e76, allocator_9645,
    allocator_AsyncFuzzerResolver, allocator_EditType, allocator_Entry, allocator_Environment_ptr,
    allocator_ExpectationBase_ptr, allocator_FrontendChannelImpl, allocator_FuncData, allocator_Global_Context,
    allocator_ManagedData, allocator_TaskRunner_ptr, allocator_TestEventListener_ptr, allocator_TestInfo_ptr,
    allocator_TestPartResult, allocator_TestProperty, allocator_TestResolver, allocator_TestSuite_ptr,
    allocator_TraceInfo, allocator___list_node_vector_u16_void_ptr, allocator___tree_node_Expectation_void_ptr,
    allocator_a1d9, allocator_a564, allocator_a902, allocator_c02a, allocator_ce09,
    allocator_const_ExpectationBase_ptr, allocator_const_void_ptr, allocator_dd98, allocator_eb02, allocator_f4e8,
    allocator_pair_WasmValue_WasmValue, allocator_path, allocator_shared_ptr_ExpectationBase,
    allocator_unique_ptr_SetupGlobalTask, allocator_variant_WasmValue_PrintSymbol, allocator_variant_i32_string,
    allocator_vector_EditType, allocator_vector_f64,
};
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_0141, __construct_at_10e6, __construct_at_2236, __construct_at_22b8, __construct_at_24c1,
    __construct_at_2d12, __construct_at_35d2, __construct_at_3662, __construct_at_3a37, __construct_at_3d11,
    __construct_at_42b5, __construct_at_4400, __construct_at_47a5, __construct_at_47b9, __construct_at_48a7,
    __construct_at_4f16, __construct_at_5016, __construct_at_5573, __construct_at_599b, __construct_at_5ae6,
    __construct_at_60f1, __construct_at_6ffc, __construct_at_7c05, __construct_at_83c1, __construct_at_936a,
    __construct_at_EditType_621e, __construct_at_EditType_EditType_ptr, __construct_at_Entry_Entry_ref_Entry_ptr,
    __construct_at_Environment_ptr_a9e1, __construct_at_Expectation_cad3, __construct_at_FuncData_823f,
    __construct_at_Global_Context_5af8, __construct_at_Global_Context_6721, __construct_at_LabelInfo_usize_9715,
    __construct_at_ManagedData_3668, __construct_at_TestInfo_ptr_95b7, __construct_at_TestPartResult_0f31,
    __construct_at_TestPartResult_c6e1, __construct_at_TestProperty_241f, __construct_at_TestProperty_fc1f,
    __construct_at_TestResolver_b075, __construct_at_TestSuite_ptr_2b24, __construct_at_TestSuite_ptr_4231,
    __construct_at_TraceInfo_14a5, __construct_at_TraceInfo_1fc8, __construct_at_TypeDefinition_c3cb,
    __construct_at_V8URLBreakpoint_92b3, __construct_at_WasmDataSegment_f848, __construct_at_WasmTag_cf7d,
    __construct_at_a273, __construct_at_a42b, __construct_at_afa4, __construct_at_b665, __construct_at_c3b4,
    __construct_at_f64_f64_ptr, __construct_at_f72d, __construct_at_fd26, __construct_at_pair_u32_u32_87ee,
    __construct_at_path_path_path_ptr, __construct_at_path_path_ref_path_ptr,
    __construct_at_string_i8_ptr_ref_string_ptr, __construct_at_u8_i8_u8_ptr, __construct_at_vector_EditType_cd0e,
    __construct_at_vector_f64_591e, __construct_at_vector_u16_a8dc, __destroy_at_18e0, __destroy_at_234b,
    __destroy_at_35c5, __destroy_at_59ea, __destroy_at_7c1d, __destroy_at_95b4, __destroy_at_AsyncFuzzerResolver,
    __destroy_at_Expectation, __destroy_at_FrontendChannelImpl, __destroy_at_FuncData, __destroy_at_Global_Context,
    __destroy_at_ManagedData, __destroy_at_TestPartResult, __destroy_at_TestProperty, __destroy_at_TestResolver,
    __destroy_at_TraceInfo, __destroy_at_pair_const_string_TestSuite_ptr, __destroy_at_path,
    __destroy_at_shared_ptr_ExpectationBase, __destroy_at_unique_ptr_SetupGlobalTask, __destroy_at_variant_i32_string,
    __destroy_at_vector_EditType, __destroy_at_vector_f64,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_FuncData_allocator_FuncData, __shared_ptr_emplace_ManagedData_b81a,
    __shared_ptr_emplace_TestResolver_7f9d, __shared_ptr_emplace_ddb2, __shared_ptr_emplace_f0f1,
    shared_ptr_ExpectationBase,
};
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
use crate::test_::common::copies::lib::list::{__list_node_pair_i8_const_i8_ptr_void_ptr, __list_node_vector_u16_void_ptr};
use crate::test_::common::copies::lib::tuple::{
    __Cr_tuple_vector_u16_ref_0ae57, __Cr_tuple_vector_u16_ref_1bb5f, tuple_WasmOpcode_ref, tuple_void_ptr_ref,
};
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
use crate::test_::fuzzer::wasm::streaming::TestResolver;
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::inspector_test::{
    ConsoleExtension, GlobalToStringTagExtension, InspectorExtension, UtilsExtension,
};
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
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfoBase, TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::third_party::wasm_api::wasm::{FuncType, Store};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_dcf4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_874a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_760f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6506 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_64ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e249 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b487 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7fbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7cab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a4d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e0e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f9c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_db7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cea6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c5f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fee0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7bf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_19bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2794 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4a70 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4285 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4d0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_path {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1adb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d4f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5655 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_variant_i32_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_49ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_EditType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Environment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestEventListener_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestPartResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestSuite_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ExpectationBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fe66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TraceInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EditType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Global_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FrontendChannelImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TaskRunner_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AsyncFuzzerResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FuncData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ManagedData {
    pub _empty: u8,
}

impl allocator_traits_874a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9645, __n: usize) -> *mut __hash_node_b3e6 {
        allocator_9645::allocate(__a, __n)
    }
}

impl allocator_traits_760f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_634c, __n: usize) -> *mut __hash_node_e3c2 {
        allocator_634c::allocate(__a, __n)
    }
}

impl allocator_traits_6506 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_14c0, __n: usize) -> *mut __hash_node_06fd {
        allocator_14c0::allocate(__a, __n)
    }
}

impl allocator_traits_64ec {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_dd98, __n: usize) -> *mut *mut __hash_node_base_1805 {
        allocator_dd98::allocate(__a, __n)
    }
}

impl allocator_traits_e249 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_467f, __n: usize) -> *mut *mut __hash_node_base_0a3e {
        allocator_467f::allocate(__a, __n)
    }
}

impl allocator_traits_b487 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_628b, __n: usize) -> *mut *mut __hash_node_base_d262 {
        allocator_628b::allocate(__a, __n)
    }
}

impl allocator_traits_7fbd {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c02a, __n: usize) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        allocator_c02a::allocate(__a, __n)
    }
}

impl allocator_traits_7cab {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___list_node_vector_u16_void_ptr,
        __n: usize,
    ) -> *mut __list_node_vector_u16_void_ptr {
        allocator___list_node_vector_u16_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_a4d0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a1d9, __n: usize) -> *mut __shared_ptr_emplace_ddb2 {
        allocator_a1d9::allocate(__a, __n)
    }
}

impl allocator_traits_e0e0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f4e8, __n: usize) -> *mut __shared_ptr_emplace_f0f1 {
        allocator_f4e8::allocate(__a, __n)
    }
}

impl allocator_traits_f9c6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1f49, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
        allocator_1f49::allocate(__a, __n)
    }
}

impl allocator_traits_db7a {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_5014,
        __n: usize,
    ) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
        allocator_5014::allocate(__a, __n)
    }
}

impl allocator_traits_cea6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7bf0, __n: usize) -> *mut __shared_ptr_emplace_ManagedData_b81a {
        allocator_7bf0::allocate(__a, __n)
    }
}

impl allocator_traits_c5f1 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3366, __n: usize) -> *mut __tree_node_ae30 {
        allocator_3366::allocate(__a, __n)
    }
}

impl allocator_traits_1ee9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a564, __n: usize) -> *mut __tree_node_1b90 {
        allocator_a564::allocate(__a, __n)
    }
}

impl allocator_traits_fee0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a902, __n: usize) -> *mut __tree_node_505a {
        allocator_a902::allocate(__a, __n)
    }
}

impl allocator_traits_7bf8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8e76, __n: usize) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        allocator_8e76::allocate(__a, __n)
    }
}

impl allocator_traits_19bc {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6714, __n: usize) -> *mut __tree_node_050a {
        allocator_6714::allocate(__a, __n)
    }
}

impl allocator_traits_2794 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ce09, __n: usize) -> *mut __tree_node_6795 {
        allocator_ce09::allocate(__a, __n)
    }
}

impl allocator_traits_4a70 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_357c, __n: usize) -> *mut __tree_node_4bde {
        allocator_357c::allocate(__a, __n)
    }
}

impl allocator_traits_4285 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_Expectation_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_Expectation_void_ptr {
        allocator___tree_node_Expectation_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_4d0f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1d31, __n: usize) -> *mut __tree_node_a95f {
        allocator_1d31::allocate(__a, __n)
    }
}

impl allocator_traits_dcf4 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_const_ExpectationBase_ptr,
        __p: *mut *const ExpectationBase,
        __n: usize,
    ) {
        allocator_const_ExpectationBase_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_void_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_void_ptr, __p: *mut *const rt::c_void, __n: usize) {
        allocator_const_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_874a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9645, __p: *mut __hash_node_b3e6, __n: usize) {
        allocator_9645::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_9476_ref___hash_node_5ff8_ptr_usize_1756b(
        __a: *mut allocator_9476,
        __p: *mut __hash_node_5ff8,
        __n: usize,
    ) {
        allocator_9476::__Cr_deallocate___hash_node_5ff8_ptr_usize_b3b5f(__a, __p, __n);
    }
}

impl allocator_traits_760f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_634c, __p: *mut __hash_node_e3c2, __n: usize) {
        allocator_634c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6506 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_14c0, __p: *mut __hash_node_06fd, __n: usize) {
        allocator_14c0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator___hash_node_string_void_ptr_ref___has_366ce(
        __a: *mut allocator___hash_node_string_void_ptr,
        __p: *mut __hash_node_string_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_string_void_ptr::__Cr_deallocate___hash_node_string_void_ptr_ptr_usize_310e0(
            __a, __p, __n,
        );
    }
}

impl allocator_traits_64ec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_dd98, __p: *mut *mut __hash_node_base_1805, __n: usize) {
        allocator_dd98::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_adf1_ref___hash_node_base_5e66_ptr_pt_8389f(
        __a: *mut allocator_adf1,
        __p: *mut *mut __hash_node_base_5e66,
        __n: usize,
    ) {
        allocator_adf1::__Cr_deallocate___hash_node_base_5e66_ptr_ptr_usize_8621d(__a, __p, __n);
    }
}

impl allocator_traits_e249 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_467f, __p: *mut *mut __hash_node_base_0a3e, __n: usize) {
        allocator_467f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b487 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_628b, __p: *mut *mut __hash_node_base_d262, __n: usize) {
        allocator_628b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7fbd {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_c02a,
        __p: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
        __n: usize,
    ) {
        allocator_c02a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7cab {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_vector_u16_void_ptr,
        __p: *mut __list_node_vector_u16_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_vector_u16_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a4d0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a1d9, __p: *mut __shared_ptr_emplace_ddb2, __n: usize) {
        allocator_a1d9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e0e0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f4e8, __p: *mut __shared_ptr_emplace_f0f1, __n: usize) {
        allocator_f4e8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f9c6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1f49, __p: *mut __shared_ptr_emplace_TestResolver_7f9d, __n: usize) {
        allocator_1f49::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_db7a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_5014,
        __p: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
        __n: usize,
    ) {
        allocator_5014::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cea6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7bf0, __p: *mut __shared_ptr_emplace_ManagedData_b81a, __n: usize) {
        allocator_7bf0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c5f1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3366, __p: *mut __tree_node_ae30, __n: usize) {
        allocator_3366::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1ee9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a564, __p: *mut __tree_node_1b90, __n: usize) {
        allocator_a564::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fee0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a902, __p: *mut __tree_node_505a, __n: usize) {
        allocator_a902::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7bf8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_8e76,
        __p: *mut __tree_node___value_type_i32_u32_void_ptr,
        __n: usize,
    ) {
        allocator_8e76::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_19bc {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6714, __p: *mut __tree_node_050a, __n: usize) {
        allocator_6714::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2794 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ce09, __p: *mut __tree_node_6795, __n: usize) {
        allocator_ce09::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4a70 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_357c, __p: *mut __tree_node_4bde, __n: usize) {
        allocator_357c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4285 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_Expectation_void_ptr,
        __p: *mut __tree_node_Expectation_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_Expectation_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4d0f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1d31, __p: *mut __tree_node_a95f, __n: usize) {
        allocator_1d31::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_path {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_path, __p: *mut path, __n: usize) {
        allocator_path::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1adb {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_WasmValue_WasmValue,
        __p: *mut pair_WasmValue_WasmValue,
        __n: usize,
    ) {
        allocator_pair_WasmValue_WasmValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d4f3 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_shared_ptr_ExpectationBase,
        __p: *mut shared_ptr_ExpectationBase,
        __n: usize,
    ) {
        allocator_shared_ptr_ExpectationBase::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5655 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __n: usize,
    ) {
        allocator_unique_ptr_SetupGlobalTask::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_variant_i32_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_variant_i32_string, __p: *mut variant_i32_string, __n: usize) {
        allocator_variant_i32_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_49ff {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_variant_WasmValue_PrintSymbol,
        __p: *mut variant_WasmValue_PrintSymbol,
        __n: usize,
    ) {
        allocator_variant_WasmValue_PrintSymbol::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_f64 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_f64, __p: *mut vector_f64, __n: usize) {
        allocator_vector_f64::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_EditType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_EditType, __p: *mut vector_EditType, __n: usize) {
        allocator_vector_EditType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Environment_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Environment_ptr, __p: *mut *mut Environment, __n: usize) {
        allocator_Environment_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestEventListener_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestEventListener_ptr, __p: *mut *mut TestEventListener, __n: usize) {
        allocator_TestEventListener_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestInfo_ptr, __p: *mut *mut TestInfo, __n: usize) {
        allocator_TestInfo_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestPartResult {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestPartResult, __p: *mut TestPartResult, __n: usize) {
        allocator_TestPartResult::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestProperty {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestProperty, __p: *mut TestProperty, __n: usize) {
        allocator_TestProperty::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestSuite_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestSuite_ptr, __p: *mut *mut TestSuite, __n: usize) {
        allocator_TestSuite_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ExpectationBase_ptr, __p: *mut *mut ExpectationBase, __n: usize) {
        allocator_ExpectationBase_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fe66 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_eb02, __p: *mut *mut ParameterizedTestSuiteInfoBase, __n: usize) {
        allocator_eb02::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TraceInfo {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TraceInfo, __p: *mut TraceInfo, __n: usize) {
        allocator_TraceInfo::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EditType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EditType, __p: *mut EditType, __n: usize) {
        allocator_EditType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Global_Context {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Global_Context, __p: *mut Global_Context, __n: usize) {
        allocator_Global_Context::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Entry, __p: *mut InstructionStatistics_Entry, __n: usize) {
        allocator_Entry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_dcf4 {
    #[inline]
    pub unsafe fn construct_3681(
        p1: allocator_const_ExpectationBase_ptr,
        __p: *mut *const ExpectationBase,
        __args: *const ExpectationBase,
    ) {
        __construct_at_5016(__p, __args);
    }
}

impl allocator_traits_allocator_f64 {
    #[inline]
    pub unsafe fn construct_f64_0(p1: allocator_f64, __p: *mut f64) { __construct_at_f64_f64_ptr(__p); }
}

impl allocator_traits_874a {
    #[inline]
    pub unsafe fn construct_5647(
        p1: allocator_9645,
        __p: *mut pair_const_string_TestSuite_ptr,
        __args: *const string,
        __args_4: *const *mut TestSuite,
    ) {
        __construct_at_5ae6(__p, __args, __args_4);
    }
}

impl allocator_traits_760f {
    #[inline]
    pub unsafe fn construct_895e(
        p1: allocator_634c,
        __p: *mut pair_const_usize_CallReaction,
        __args: piecewise_construct_t,
        __args_4: tuple_usize_ref,
        __args_5: tuple,
    ) {
        __construct_at_0141(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_77bb(
        p1: allocator_634c,
        __p: *mut pair_const_usize_CallReaction,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_usize_ref_70780,
        __args_5: tuple,
    ) {
        __construct_at_6ffc(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_6506 {
    #[inline]
    pub unsafe fn construct_8ab4(
        p1: allocator_14c0,
        __p: *mut pair_const_WasmOpcode_Entry,
        __args: piecewise_construct_t,
        __args_4: tuple_WasmOpcode_ref,
        __args_5: tuple,
    ) {
        __construct_at_afa4(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn construct_string_string_0(
        p1: allocator___hash_node_string_void_ptr,
        __p: *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_string_string_ptr(__p, __args);
    }
}

impl allocator_traits_7fbd {
    #[inline]
    pub unsafe fn construct_54e6(p1: allocator_c02a, __p: *mut pair_i8_const_i8_ptr, __args: pair_i8_const_i8_ptr) {
        __construct_at_b665(__p, __args);
    }
}

impl allocator_traits_7cab {
    #[inline]
    pub unsafe fn construct_vector_u16_vector_u16_0(
        p1: allocator___list_node_vector_u16_void_ptr,
        __p: *mut __Cr_vector_u16_afb8d,
        __args: *mut __Cr_vector_u16_afb8d,
    ) {
        __construct_at_vector_u16_a8dc(__p, __args);
    }
}

impl allocator_traits_c5f1 {
    #[inline]
    pub unsafe fn construct_e6d1(
        p1: allocator_3366,
        __p: *mut pair_const_void_ptr_MockObjectState,
        __args: piecewise_construct_t,
        __args_4: tuple_void_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_48a7(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_1ee9 {
    #[inline]
    pub unsafe fn construct_4cb6(
        p1: allocator_a564,
        __p: *mut pair_const_i32_deb7,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: tuple,
    ) {
        __construct_at_22b8(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_fee0 {
    #[inline]
    pub unsafe fn construct_6619(
        p1: allocator_a902,
        __p: *mut pair_const_i32_vector_Global_Context,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_3d11(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_7bf8 {
    #[inline]
    pub unsafe fn construct_2564(
        p1: allocator_8e76,
        __p: *mut pair_const_i32_u32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_936a(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_19bc {
    #[inline]
    pub unsafe fn construct_1b89(
        p1: allocator_6714,
        __p: *mut pair_const_string_fc4f,
        __args: *mut string,
        __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        __construct_at_3662(__p, __args, __args_4);
    }
}

impl allocator_traits_2794 {
    #[inline]
    pub unsafe fn construct_1ca1(
        p1: allocator_ce09,
        __p: *mut pair_const_vector_u16_Global_Module,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_vector_u16_ref_1bb5f,
        __args_5: tuple,
    ) {
        __construct_at_599b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c332(
        p1: allocator_ce09,
        __p: *mut pair_const_vector_u16_Global_Module,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_vector_u16_ref_0ae57,
        __args_5: tuple,
    ) {
        __construct_at_3a37(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_6868 {
    #[inline]
    pub unsafe fn construct_1bbb(p1: allocator_cae8, __p: *mut pair_const_u32_u32, __args: pair_const_u32_u32) {
        __construct_at_f72d(__p, __args);
    }
}

impl allocator_traits_4a70 {
    #[inline]
    pub unsafe fn construct_ec7d(
        p1: allocator_357c,
        __p: *mut pair_const_WasmOpcode_map_i32_u32,
        __args: piecewise_construct_t,
        __args_4: tuple_WasmOpcode_ref,
        __args_5: tuple,
    ) {
        __construct_at_a42b(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_4285 {
    #[inline]
    pub unsafe fn construct_Expectation_Expectation_ref_0(
        p1: allocator___tree_node_Expectation_void_ptr,
        __p: *mut Expectation,
        __args: *const Expectation,
    ) {
        __construct_at_Expectation_cad3(__p, __args);
    }
}

impl allocator_traits_4d0f {
    #[inline]
    pub unsafe fn construct_f6d8(
        p1: allocator_1d31,
        __p: *mut *mut UntypedFunctionMockerBase,
        __args: *mut UntypedFunctionMockerBase,
    ) {
        __construct_at_83c1(__p, __args);
    }
}

impl allocator_traits_allocator_path {
    #[inline]
    pub unsafe fn construct_path_path_ref_0(p1: allocator_path, __p: *mut path, __args: *const path) {
        __construct_at_path_path_ref_path_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_path_path_0(p1: allocator_path, __p: *mut path, __args: *mut path) {
        __construct_at_path_path_path_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_pair_u32_u32 {
    #[inline]
    pub unsafe fn construct_pair_u32_u32_e98c(
        p1: allocator_pair_u32_u32,
        __p: *mut pair_u32_u32,
        __args: pair_const_u32_u32,
    ) {
        __construct_at_pair_u32_u32_87ee(__p, __args);
    }
}

impl allocator_traits_1adb {
    #[inline]
    pub unsafe fn construct_85ef(
        p1: allocator_pair_WasmValue_WasmValue,
        __p: *mut pair_WasmValue_WasmValue,
        __args: *const pair_WasmValue_WasmValue,
    ) {
        __construct_at_42b5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f56b(
        p1: allocator_pair_WasmValue_WasmValue,
        __p: *mut pair_WasmValue_WasmValue,
        __args: *mut WasmValue,
        __args_4: *mut WasmValue,
    ) {
        __construct_at_35d2(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_i8_ptr_ref_0_allocator_string_ref_string_ptr_i8_ptr_ref_361_0a6f8(
        p1: allocator_string,
        __p: *mut string,
        __args: *const i8,
    ) {
        __construct_at_string_i8_ptr_ref_string_ptr(__p, __args);
    }
}

impl allocator_traits_5655 {
    #[inline]
    pub unsafe fn construct_3dca(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut ConsoleExtension,
    ) {
        __construct_at_a273(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_808b(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut GlobalToStringTagExtension,
    ) {
        __construct_at_c3b4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ad1b(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut InspectorExtension,
    ) {
        __construct_at_7c05(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0199(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    ) {
        __construct_at_4400(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_17ae(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut UtilsExtension,
    ) {
        __construct_at_24c1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1efb(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    ) {
        __construct_at_2236(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_eff7(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
        __args: *mut SetTimeoutExtension,
    ) {
        __construct_at_5573(__p, __args);
    }
}

impl allocator_traits_allocator_variant_i32_string {
    #[inline]
    pub unsafe fn construct_8124(p1: allocator_variant_i32_string, __p: *mut variant_i32_string, __args: *const i8) {
        __construct_at_10e6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_variant_i32_string_i32_ref_0(
        p1: allocator_variant_i32_string,
        __p: *mut variant_i32_string,
        __args: i32,
    ) {
        __construct_at_4f16(__p, __args);
    }
}

impl allocator_traits_49ff {
    #[inline]
    pub unsafe fn construct_56a2(
        p1: allocator_variant_WasmValue_PrintSymbol,
        __p: *mut variant_WasmValue_PrintSymbol,
        __args: *mut variant_WasmValue_PrintSymbol,
    ) {
        __construct_at_2d12(__p, __args);
    }
}

impl allocator_traits_allocator_vector_f64 {
    #[inline]
    pub unsafe fn construct_vector_f64_vector_f64_ref_0(
        p1: allocator_vector_f64,
        __p: *mut vector_f64,
        __args: *const vector_f64,
    ) {
        __construct_at_vector_f64_591e(__p, __args);
    }
}

impl allocator_traits_allocator_vector_EditType {
    #[inline]
    pub unsafe fn construct_vector_EditType_9c78(
        p1: allocator_vector_EditType,
        __p: *mut vector_EditType,
        __args: *const vector_EditType,
    ) {
        __construct_at_vector_EditType_cd0e(__p, __args);
    }
}

impl allocator_traits_allocator_Environment_ptr {
    #[inline]
    pub unsafe fn construct_Environment_ptr_6b25(
        p1: allocator_Environment_ptr,
        __p: *mut *mut Environment,
        __args: *mut Environment,
    ) {
        __construct_at_Environment_ptr_a9e1(__p, __args);
    }
}

impl allocator_traits_allocator_TestEventListener_ptr {
    #[inline]
    pub unsafe fn construct_ce0f(
        p1: allocator_TestEventListener_ptr,
        __p: *mut *mut TestEventListener,
        __args: *mut TestEventListener,
    ) {
        __construct_at_47b9(__p, __args);
    }
}

impl allocator_traits_allocator_TestInfo_ptr {
    #[inline]
    pub unsafe fn construct_TestInfo_ptr_TestInfo_ptr_ref_0(
        p1: allocator_TestInfo_ptr,
        __p: *mut *mut TestInfo,
        __args: *mut TestInfo,
    ) {
        __construct_at_TestInfo_ptr_95b7(__p, __args);
    }
}

impl allocator_traits_allocator_TestPartResult {
    #[inline]
    pub unsafe fn construct_TestPartResult_042b(
        p1: allocator_TestPartResult,
        __p: *mut TestPartResult,
        __args: *const TestPartResult,
    ) {
        __construct_at_TestPartResult_c6e1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TestPartResult_TestPartResult_0(
        p1: allocator_TestPartResult,
        __p: *mut TestPartResult,
        __args: *mut TestPartResult,
    ) {
        __construct_at_TestPartResult_0f31(__p, __args);
    }
}

impl allocator_traits_allocator_TestProperty {
    #[inline]
    pub unsafe fn construct_TestProperty_TestProperty_ref_0(
        p1: allocator_TestProperty,
        __p: *mut TestProperty,
        __args: *const TestProperty,
    ) {
        __construct_at_TestProperty_241f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TestProperty_TestProperty_0(
        p1: allocator_TestProperty,
        __p: *mut TestProperty,
        __args: *mut TestProperty,
    ) {
        __construct_at_TestProperty_fc1f(__p, __args);
    }
}

impl allocator_traits_allocator_TestSuite_ptr {
    #[inline]
    pub unsafe fn construct_TestSuite_ptr_TestSuite_ptr_0(
        p1: allocator_TestSuite_ptr,
        __p: *mut *mut TestSuite,
        __args: *mut TestSuite,
    ) {
        __construct_at_TestSuite_ptr_4231(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TestSuite_ptr_7a11(
        p1: allocator_TestSuite_ptr,
        __p: *mut *mut TestSuite,
        __args: *mut TestSuite,
    ) {
        __construct_at_TestSuite_ptr_2b24(__p, __args);
    }
}

impl allocator_traits_allocator_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn construct_0124(
        p1: allocator_ExpectationBase_ptr,
        __p: *mut *mut ExpectationBase,
        __args: *mut ExpectationBase,
    ) {
        __construct_at_60f1(__p, __args);
    }
}

impl allocator_traits_allocator_TraceInfo {
    #[inline]
    pub unsafe fn construct_TraceInfo_TraceInfo_ref_0(
        p1: allocator_TraceInfo,
        __p: *mut TraceInfo,
        __args: *const TraceInfo,
    ) {
        __construct_at_TraceInfo_14a5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TraceInfo_TraceInfo_0(
        p1: allocator_TraceInfo,
        __p: *mut TraceInfo,
        __args: *mut TraceInfo,
    ) {
        __construct_at_TraceInfo_1fc8(__p, __args);
    }
}

impl allocator_traits_allocator_EditType {
    #[inline]
    pub unsafe fn construct_EditType_0(p1: allocator_EditType, __p: *mut EditType) {
        __construct_at_EditType_EditType_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_EditType_EditType_ref_0(p1: allocator_EditType, __p: *mut EditType, __args: EditType) {
        __construct_at_EditType_621e(__p, __args);
    }
}

impl allocator_traits_allocator_u8 {
    #[inline]
    pub unsafe fn construct_u8_i8_0(p1: allocator_u8, __p: *mut u8, __args: i8) {
        __construct_at_u8_i8_u8_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Global_Context {
    #[inline]
    pub unsafe fn construct_Global_Context_Global_Context_0(
        p1: allocator_Global_Context,
        __p: *mut Global_Context,
        __args: *mut Global_Context,
    ) {
        __construct_at_Global_Context_5af8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Global_Context_75ba(
        p1: allocator_Global_Context,
        __p: *mut Global_Context,
        __args: *mut Isolate,
        __args_4: Local_Context,
    ) {
        __construct_at_Global_Context_6721(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_FrontendChannelImpl {
    #[inline]
    pub unsafe fn construct_d74e(
        p1: allocator_FrontendChannelImpl,
        __p: *mut FrontendChannelImpl,
        __args: *mut TaskRunner,
        __args_4: i32,
        __args_5: *mut Isolate,
        __args_6: Local_Function,
    ) {
        __construct_at_fd26(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn construct_Entry_Entry_ref_0(
        p1: allocator_Entry,
        __p: *mut InstructionStatistics_Entry,
        __args: InstructionStatistics_Entry,
    ) {
        __construct_at_Entry_Entry_ref_Entry_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_LabelInfo {
    #[inline]
    pub unsafe fn construct_LabelInfo_usize_usize_u32_0(
        p1: allocator_LabelInfo,
        __p: *mut LabelInfo,
        __args: usize,
        __args_4: usize,
        __args_5: u32,
    ) {
        __construct_at_LabelInfo_usize_9715(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_TypeDefinition {
    #[inline]
    pub unsafe fn construct_TypeDefinition_6365(
        p1: allocator_TypeDefinition,
        __p: *mut TypeDefinition,
        __args: *const TypeDefinition,
    ) {
        __construct_at_TypeDefinition_c3cb(__p, __args);
    }
}

impl allocator_traits_allocator_WasmDataSegment {
    #[inline]
    pub unsafe fn construct_WasmDataSegment_31cd(
        p1: allocator_WasmDataSegment,
        __p: *mut WasmDataSegment,
        __args: *mut WasmDataSegment,
    ) {
        __construct_at_WasmDataSegment_f848(__p, __args);
    }
}

impl allocator_traits_allocator_WasmTag {
    #[inline]
    pub unsafe fn construct_WasmTag_7db4(
        p1: allocator_WasmTag,
        __p: *mut WasmTag,
        __args: *const FunctionSig,
        __args_4: ModuleTypeIndex,
    ) {
        __construct_at_WasmTag_cf7d(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn construct_51a3(
        p1: allocator_AsyncFuzzerResolver,
        __p: *mut AsyncFuzzerResolver,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_4: *mut bool,
    ) {
        __construct_at_47a5(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_TestResolver {
    #[inline]
    pub unsafe fn construct_TestResolver_Isolate_ptr_ref_0(
        p1: allocator_TestResolver,
        __p: *mut TestResolver,
        __args: *mut crate::src::execution::isolate::Isolate,
    ) {
        __construct_at_TestResolver_b075(__p, __args);
    }
}

impl allocator_traits_allocator_V8URLBreakpoint {
    #[inline]
    pub unsafe fn construct_V8URLBreakpoint_d6d4(
        p1: allocator_V8URLBreakpoint,
        __p: *mut V8URLBreakpoint,
        __args: *const V8URLBreakpoint,
    ) {
        __construct_at_V8URLBreakpoint_92b3(__p, __args);
    }
}

impl allocator_traits_allocator_FuncData {
    #[inline]
    pub unsafe fn construct_FuncData_6498(
        p1: allocator_FuncData,
        __p: *mut FuncData,
        __args: *mut Store,
        __args_4: *const FuncType,
        __args_5: FuncData_Kind,
    ) {
        __construct_at_FuncData_823f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_ManagedData {
    #[inline]
    pub unsafe fn construct_ManagedData_c52d(
        p1: allocator_ManagedData,
        __p: *mut ManagedData,
        __args: *mut rt::c_void,
        __args_4: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        __construct_at_ManagedData_3668(__p, __args, __args_4);
    }
}

impl allocator_traits_874a {
    #[inline]
    pub unsafe fn destroy_58c4(p1: allocator_9645, __p: *mut pair_const_string_TestSuite_ptr) {
        __destroy_at_pair_const_string_TestSuite_ptr(__p);
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_usize_0_allocator_9476_ref_pair_const_string_usize_ptr__8604c(
        p1: allocator_9476,
        __p: *mut pair_const_string_usize,
    ) {
        __destroy_at_pair_const_string_usize(__p);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_destroy_string_0_allocator___hash_node_string_void_ptr_ref_strin_87192(
        p1: allocator___hash_node_string_void_ptr,
        __p: *mut string,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits_7cab {
    #[inline]
    pub unsafe fn destroy_vector_u16_0(p1: allocator___list_node_vector_u16_void_ptr, __p: *mut __Cr_vector_u16_afb8d) {
        __destroy_at_vector_u16(__p);
    }
}

impl allocator_traits_c5f1 {
    #[inline]
    pub unsafe fn destroy_58ea(p1: allocator_3366, __p: *mut pair_const_void_ptr_MockObjectState) {
        __destroy_at_234b(__p);
    }
}

impl allocator_traits_1ee9 {
    #[inline]
    pub unsafe fn destroy_ae03(p1: allocator_a564, __p: *mut pair_const_i32_deb7) { __destroy_at_59ea(__p); }
}

impl allocator_traits_fee0 {
    #[inline]
    pub unsafe fn destroy_e4e8(p1: allocator_a902, __p: *mut pair_const_i32_vector_Global_Context) {
        __destroy_at_7c1d(__p);
    }
}

impl allocator_traits_19bc {
    #[inline]
    pub unsafe fn destroy_3169(p1: allocator_6714, __p: *mut pair_const_string_fc4f) { __destroy_at_18e0(__p); }
}

impl allocator_traits_2794 {
    #[inline]
    pub unsafe fn destroy_1c1c(p1: allocator_ce09, __p: *mut pair_const_vector_u16_Global_Module) {
        __destroy_at_35c5(__p);
    }
}

impl allocator_traits_4a70 {
    #[inline]
    pub unsafe fn destroy_9af5(p1: allocator_357c, __p: *mut pair_const_WasmOpcode_map_i32_u32) {
        __destroy_at_95b4(__p);
    }
}

impl allocator_traits_4285 {
    #[inline]
    pub unsafe fn destroy_Expectation_0(p1: allocator___tree_node_Expectation_void_ptr, __p: *mut Expectation) {
        __destroy_at_Expectation(__p);
    }
}

impl allocator_traits_allocator_path {
    #[inline]
    pub unsafe fn destroy_path_0(p1: allocator_path, __p: *mut path) { __destroy_at_path(__p); }
}

impl allocator_traits_d4f3 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_ExpectationBase_0(
        p1: allocator_shared_ptr_ExpectationBase,
        __p: *mut shared_ptr_ExpectationBase,
    ) {
        __destroy_at_shared_ptr_ExpectationBase(__p);
    }
}

impl allocator_traits_5655 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_SetupGlobalTask_0(
        p1: allocator_unique_ptr_SetupGlobalTask,
        __p: *mut unique_ptr_SetupGlobalTask,
    ) {
        __destroy_at_unique_ptr_SetupGlobalTask(__p);
    }
}

impl allocator_traits_allocator_variant_i32_string {
    #[inline]
    pub unsafe fn destroy_variant_i32_string_0(p1: allocator_variant_i32_string, __p: *mut variant_i32_string) {
        __destroy_at_variant_i32_string(__p);
    }
}

impl allocator_traits_allocator_vector_f64 {
    #[inline]
    pub unsafe fn destroy_vector_f64_0(p1: allocator_vector_f64, __p: *mut vector_f64) { __destroy_at_vector_f64(__p); }
}

impl allocator_traits_allocator_vector_EditType {
    #[inline]
    pub unsafe fn destroy_vector_EditType_0(p1: allocator_vector_EditType, __p: *mut vector_EditType) {
        __destroy_at_vector_EditType(__p);
    }
}

impl allocator_traits_allocator_TestPartResult {
    #[inline]
    pub unsafe fn destroy_TestPartResult_0(p1: allocator_TestPartResult, __p: *mut TestPartResult) {
        __destroy_at_TestPartResult(__p);
    }
}

impl allocator_traits_allocator_TestProperty {
    #[inline]
    pub unsafe fn destroy_TestProperty_0(p1: allocator_TestProperty, __p: *mut TestProperty) {
        __destroy_at_TestProperty(__p);
    }
}

impl allocator_traits_allocator_TraceInfo {
    #[inline]
    pub unsafe fn destroy_TraceInfo_0(p1: allocator_TraceInfo, __p: *mut TraceInfo) { __destroy_at_TraceInfo(__p); }
}

impl allocator_traits_allocator_Global_Context {
    #[inline]
    pub unsafe fn destroy_Global_Context_0(p1: allocator_Global_Context, __p: *mut Global_Context) {
        __destroy_at_Global_Context(__p);
    }
}

impl allocator_traits_allocator_FrontendChannelImpl {
    #[inline]
    pub unsafe fn destroy_FrontendChannelImpl_0(p1: allocator_FrontendChannelImpl, __p: *mut FrontendChannelImpl) {
        __destroy_at_FrontendChannelImpl(__p);
    }
}

impl allocator_traits_allocator_AsyncFuzzerResolver {
    #[inline]
    pub unsafe fn destroy_AsyncFuzzerResolver_0(p1: allocator_AsyncFuzzerResolver, __p: *mut AsyncFuzzerResolver) {
        __destroy_at_AsyncFuzzerResolver(__p);
    }
}

impl allocator_traits_allocator_TestResolver {
    #[inline]
    pub unsafe fn destroy_TestResolver_0(p1: allocator_TestResolver, __p: *mut TestResolver) {
        __destroy_at_TestResolver(__p);
    }
}

impl allocator_traits_allocator_FuncData {
    #[inline]
    pub unsafe fn destroy_FuncData_0(p1: allocator_FuncData, __p: *mut FuncData) { __destroy_at_FuncData(__p); }
}

impl allocator_traits_allocator_ManagedData {
    #[inline]
    pub unsafe fn destroy_ManagedData_0(p1: allocator_ManagedData, __p: *mut ManagedData) {
        __destroy_at_ManagedData(__p);
    }
}

impl allocator_traits_dcf4 {
    #[inline]
    pub unsafe fn max_size_4521(p1: allocator_const_ExpectationBase_ptr) -> usize {
        usize::MAX / size_of::<*const ExpectationBase>()
    }
}

impl allocator_traits_874a {
    #[inline]
    pub unsafe fn max_size_1df7(p1: allocator_9645) -> usize { usize::MAX / size_of::<__hash_node_b3e6>() }
}

impl allocator_traits_760f {
    #[inline]
    pub unsafe fn max_size_578a(p1: allocator_634c) -> usize { usize::MAX / size_of::<__hash_node_e3c2>() }
}

impl allocator_traits_6506 {
    #[inline]
    pub unsafe fn max_size_0a0b(p1: allocator_14c0) -> usize { usize::MAX / size_of::<__hash_node_06fd>() }
}

impl allocator_traits_64ec {
    #[inline]
    pub unsafe fn max_size_861a(p1: allocator_dd98) -> usize { usize::MAX / size_of::<*mut __hash_node_base_1805>() }
}

impl allocator_traits_e249 {
    #[inline]
    pub unsafe fn max_size_0879(p1: allocator_467f) -> usize { usize::MAX / size_of::<*mut __hash_node_base_0a3e>() }
}

impl allocator_traits_b487 {
    #[inline]
    pub unsafe fn max_size_541d(p1: allocator_628b) -> usize { usize::MAX / size_of::<*mut __hash_node_base_d262>() }
}

impl allocator_traits_7fbd {
    #[inline]
    pub unsafe fn max_size_94fc(p1: allocator_c02a) -> usize {
        usize::MAX / size_of::<__list_node_pair_i8_const_i8_ptr_void_ptr>()
    }
}

impl allocator_traits_7cab {
    #[inline]
    pub unsafe fn max_size_69be(p1: allocator___list_node_vector_u16_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_vector_u16_void_ptr>()
    }
}

impl allocator_traits_a4d0 {
    #[inline]
    pub unsafe fn max_size_7b77(p1: allocator_a1d9) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_ddb2>() }
}

impl allocator_traits_e0e0 {
    #[inline]
    pub unsafe fn max_size_06d2(p1: allocator_f4e8) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_f0f1>() }
}

impl allocator_traits_f9c6 {
    #[inline]
    pub unsafe fn max_size_528f(p1: allocator_1f49) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_TestResolver_7f9d>()
    }
}

impl allocator_traits_db7a {
    #[inline]
    pub unsafe fn max_size_3d57(p1: allocator_5014) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_FuncData_allocator_FuncData>()
    }
}

impl allocator_traits_cea6 {
    #[inline]
    pub unsafe fn max_size_3cbd(p1: allocator_7bf0) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_ManagedData_b81a>()
    }
}

impl allocator_traits_c5f1 {
    #[inline]
    pub unsafe fn max_size_4bf0(p1: allocator_3366) -> usize { usize::MAX / size_of::<__tree_node_ae30>() }
}

impl allocator_traits_1ee9 {
    #[inline]
    pub unsafe fn max_size_5709(p1: allocator_a564) -> usize { usize::MAX / size_of::<__tree_node_1b90>() }
}

impl allocator_traits_fee0 {
    #[inline]
    pub unsafe fn max_size_74b6(p1: allocator_a902) -> usize { usize::MAX / size_of::<__tree_node_505a>() }
}

impl allocator_traits_7bf8 {
    #[inline]
    pub unsafe fn max_size_8e13(p1: allocator_8e76) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_i32_u32_void_ptr>()
    }
}

impl allocator_traits_19bc {
    #[inline]
    pub unsafe fn max_size_4cc4(p1: allocator_6714) -> usize { usize::MAX / size_of::<__tree_node_050a>() }
}

impl allocator_traits_2794 {
    #[inline]
    pub unsafe fn max_size_37bb(p1: allocator_ce09) -> usize { usize::MAX / size_of::<__tree_node_6795>() }
}

impl allocator_traits_4a70 {
    #[inline]
    pub unsafe fn max_size_223e(p1: allocator_357c) -> usize { usize::MAX / size_of::<__tree_node_4bde>() }
}

impl allocator_traits_4285 {
    #[inline]
    pub unsafe fn max_size_99c5(p1: allocator___tree_node_Expectation_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_Expectation_void_ptr>()
    }
}

impl allocator_traits_4d0f {
    #[inline]
    pub unsafe fn max_size_5d40(p1: allocator_1d31) -> usize { usize::MAX / size_of::<__tree_node_a95f>() }
}

impl allocator_traits_allocator_path {
    #[inline]
    pub unsafe fn max_size_allocator_path_0(p1: allocator_path) -> usize { usize::MAX / size_of::<path>() }
}

impl allocator_traits_1adb {
    #[inline]
    pub unsafe fn max_size_bb5e(p1: allocator_pair_WasmValue_WasmValue) -> usize {
        usize::MAX / size_of::<pair_WasmValue_WasmValue>()
    }
}

impl allocator_traits_5655 {
    #[inline]
    pub unsafe fn max_size_82b1(p1: allocator_unique_ptr_SetupGlobalTask) -> usize {
        usize::MAX / size_of::<unique_ptr_SetupGlobalTask>()
    }
}

impl allocator_traits_allocator_variant_i32_string {
    #[inline]
    pub unsafe fn max_size_allocator_variant_i32_string_0(p1: allocator_variant_i32_string) -> usize {
        usize::MAX / size_of::<variant_i32_string>()
    }
}

impl allocator_traits_49ff {
    #[inline]
    pub unsafe fn max_size_6552(p1: allocator_variant_WasmValue_PrintSymbol) -> usize {
        usize::MAX / size_of::<variant_WasmValue_PrintSymbol>()
    }
}

impl allocator_traits_allocator_vector_f64 {
    #[inline]
    pub unsafe fn max_size_allocator_vector_f64_0(p1: allocator_vector_f64) -> usize {
        usize::MAX / size_of::<vector_f64>()
    }
}

impl allocator_traits_allocator_vector_EditType {
    #[inline]
    pub unsafe fn max_size_allocator_vector_EditType_0(p1: allocator_vector_EditType) -> usize {
        usize::MAX / size_of::<vector_EditType>()
    }
}

impl allocator_traits_allocator_Environment_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Environment_ptr_0(p1: allocator_Environment_ptr) -> usize {
        usize::MAX / size_of::<*mut Environment>()
    }
}

impl allocator_traits_allocator_TestEventListener_ptr {
    #[inline]
    pub unsafe fn max_size_05bc(p1: allocator_TestEventListener_ptr) -> usize {
        usize::MAX / size_of::<*mut TestEventListener>()
    }
}

impl allocator_traits_allocator_TestInfo_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TestInfo_ptr_0(p1: allocator_TestInfo_ptr) -> usize {
        usize::MAX / size_of::<*mut TestInfo>()
    }
}

impl allocator_traits_allocator_TestPartResult {
    #[inline]
    pub unsafe fn max_size_allocator_TestPartResult_0(p1: allocator_TestPartResult) -> usize {
        usize::MAX / size_of::<TestPartResult>()
    }
}

impl allocator_traits_allocator_TestProperty {
    #[inline]
    pub unsafe fn max_size_allocator_TestProperty_0(p1: allocator_TestProperty) -> usize {
        usize::MAX / size_of::<TestProperty>()
    }
}

impl allocator_traits_allocator_TestSuite_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TestSuite_ptr_0(p1: allocator_TestSuite_ptr) -> usize {
        usize::MAX / size_of::<*mut TestSuite>()
    }
}

impl allocator_traits_allocator_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_ExpectationBase_ptr_0(p1: allocator_ExpectationBase_ptr) -> usize {
        usize::MAX / size_of::<*mut ExpectationBase>()
    }
}

impl allocator_traits_allocator_TraceInfo {
    #[inline]
    pub unsafe fn max_size_allocator_TraceInfo_0(p1: allocator_TraceInfo) -> usize {
        usize::MAX / size_of::<TraceInfo>()
    }
}

impl allocator_traits_allocator_EditType {
    #[inline]
    pub unsafe fn max_size_allocator_EditType_0(p1: allocator_EditType) -> usize { usize::MAX / size_of::<EditType>() }
}

impl allocator_traits_allocator_Global_Context {
    #[inline]
    pub unsafe fn max_size_allocator_Global_Context_0(p1: allocator_Global_Context) -> usize {
        usize::MAX / size_of::<Global_Context>()
    }
}

impl allocator_traits_allocator_TaskRunner_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TaskRunner_ptr_0(p1: allocator_TaskRunner_ptr) -> usize {
        usize::MAX / size_of::<*mut TaskRunner>()
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn max_size_allocator_Entry_0(p1: allocator_Entry) -> usize {
        usize::MAX / size_of::<InstructionStatistics_Entry>()
    }
}

impl allocator_traits_allocator_V8URLBreakpoint {
    #[inline]
    pub unsafe fn max_size_allocator_V8URLBreakpoint_0(p1: allocator_V8URLBreakpoint) -> usize {
        usize::MAX / size_of::<V8URLBreakpoint>()
    }
}

impl allocator_traits_allocator_f64 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_f64_0(__a: allocator_f64) -> allocator_f64 { __a }
}

impl allocator_traits_6868 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_0121(__a: allocator_cae8) -> allocator_cae8 { __a }
}

impl allocator_traits_allocator_path {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_path_0(__a: allocator_path) -> allocator_path { __a }
}

impl allocator_traits_allocator_EditType {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_EditType_0(
        __a: allocator_EditType,
    ) -> allocator_EditType {
        __a
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_usize_0(__a: allocator_usize) -> allocator_usize {
        __a
    }
}

impl allocator_traits_allocator_V8URLBreakpoint {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_V8URLBreakpoint_0(
        __a: allocator_V8URLBreakpoint,
    ) -> allocator_V8URLBreakpoint {
        __a
    }
}

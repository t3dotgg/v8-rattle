// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66, __hash_node_string_void_ptr};
use crate::lib::__memory::allocator::{
    allocator_9476, allocator___hash_node_string_void_ptr, allocator_adf1, allocator_string,
};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::copies::lib::__memory::allocator::allocator_V8URLBreakpoint;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_V8URLBreakpoint;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::test_::common::copies::lib::__hash_table::{
    __hash_node_06fd, __hash_node_b3e6, __hash_node_base_0a3e, __hash_node_base_1805, __hash_node_base_d262,
    __hash_node_e3c2,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_19bc, allocator_traits_1adb, allocator_traits_1ee9, allocator_traits_2794, allocator_traits_4285,
    allocator_traits_49ff, allocator_traits_4a70, allocator_traits_4d0f, allocator_traits_5655, allocator_traits_64ec,
    allocator_traits_6506, allocator_traits_760f, allocator_traits_7bf8, allocator_traits_7cab, allocator_traits_7fbd,
    allocator_traits_874a, allocator_traits_a4d0, allocator_traits_allocator_EditType,
    allocator_traits_allocator_Entry, allocator_traits_allocator_Environment_ptr,
    allocator_traits_allocator_ExpectationBase_ptr, allocator_traits_allocator_Global_Context,
    allocator_traits_allocator_TaskRunner_ptr, allocator_traits_allocator_TestEventListener_ptr,
    allocator_traits_allocator_TestInfo_ptr, allocator_traits_allocator_TestPartResult,
    allocator_traits_allocator_TestProperty, allocator_traits_allocator_TestSuite_ptr,
    allocator_traits_allocator_TraceInfo, allocator_traits_allocator_path,
    allocator_traits_allocator_variant_i32_string, allocator_traits_allocator_vector_EditType,
    allocator_traits_allocator_vector_f64, allocator_traits_b487, allocator_traits_c5f1, allocator_traits_cea6,
    allocator_traits_db7a, allocator_traits_dcf4, allocator_traits_e0e0, allocator_traits_e249, allocator_traits_f9c6,
    allocator_traits_fee0,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_FuncData_allocator_FuncData, __shared_ptr_emplace_ManagedData_b81a,
    __shared_ptr_emplace_TestResolver_7f9d, __shared_ptr_emplace_ddb2, __shared_ptr_emplace_f0f1,
    __shared_ptr_pointer_Expectation_ptr_f419, __shared_ptr_pointer_f09c, shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__new::allocate::{
    __libcpp_allocate_066f, __libcpp_allocate_1310, __libcpp_allocate_18ae, __libcpp_allocate_1f0d,
    __libcpp_allocate_4cfb, __libcpp_allocate_4db2, __libcpp_allocate_4ddf, __libcpp_allocate_5ce6,
    __libcpp_allocate_5d03, __libcpp_allocate_5ec3, __libcpp_allocate_618a, __libcpp_allocate_6254,
    __libcpp_allocate_67a2, __libcpp_allocate_7745, __libcpp_allocate_8786, __libcpp_allocate_94de,
    __libcpp_allocate_9ff7, __libcpp_allocate_EditType, __libcpp_allocate_Entry, __libcpp_allocate_Environment_ptr,
    __libcpp_allocate_ExpectationBase_ptr, __libcpp_allocate_Global_Context, __libcpp_allocate_TaskRunner_ptr,
    __libcpp_allocate_TestEventListener_ptr, __libcpp_allocate_TestInfo_ptr, __libcpp_allocate_TestPartResult,
    __libcpp_allocate_TestProperty, __libcpp_allocate_TestSuite_ptr, __libcpp_allocate_TraceInfo,
    __libcpp_allocate_V8URLBreakpoint, __libcpp_allocate___list_node_vector_u16_void_ptr,
    __libcpp_allocate___tree_node_Expectation_void_ptr, __libcpp_allocate_b98c,
    __libcpp_allocate_const_ExpectationBase_ptr, __libcpp_allocate_e23a, __libcpp_allocate_eb56,
    __libcpp_allocate_pair_WasmValue_WasmValue, __libcpp_allocate_path, __libcpp_allocate_unique_ptr_SetupGlobalTask,
    __libcpp_allocate_variant_WasmValue_PrintSymbol, __libcpp_allocate_variant_i32_string,
    __libcpp_allocate_vector_EditType, __libcpp_allocate_vector_f64, __libcpp_deallocate_08d6,
    __libcpp_deallocate_0bde, __libcpp_deallocate_0e44, __libcpp_deallocate_11b7, __libcpp_deallocate_1b0f,
    __libcpp_deallocate_33f6, __libcpp_deallocate_4090, __libcpp_deallocate_58a2, __libcpp_deallocate_5cc0,
    __libcpp_deallocate_6050, __libcpp_deallocate_6d42, __libcpp_deallocate_6efb, __libcpp_deallocate_7bf0,
    __libcpp_deallocate_8246, __libcpp_deallocate_834f, __libcpp_deallocate_851e, __libcpp_deallocate_85df,
    __libcpp_deallocate_8b74, __libcpp_deallocate_8cbb, __libcpp_deallocate_8e83, __libcpp_deallocate_9462,
    __libcpp_deallocate_EditType, __libcpp_deallocate_Entry, __libcpp_deallocate_Environment_ptr,
    __libcpp_deallocate_ExpectationBase_ptr, __libcpp_deallocate_Global_Context, __libcpp_deallocate_TaskRunner_ptr,
    __libcpp_deallocate_TestEventListener_ptr, __libcpp_deallocate_TestInfo_ptr, __libcpp_deallocate_TestPartResult,
    __libcpp_deallocate_TestProperty, __libcpp_deallocate_TestSuite_ptr, __libcpp_deallocate_TraceInfo,
    __libcpp_deallocate___hash_node_string_void_ptr, __libcpp_deallocate___list_node_vector_u16_void_ptr,
    __libcpp_deallocate___tree_node_Expectation_void_ptr, __libcpp_deallocate_bb61, __libcpp_deallocate_c0d0,
    __libcpp_deallocate_const_ExpectationBase_ptr, __libcpp_deallocate_const_void_ptr, __libcpp_deallocate_d67c,
    __libcpp_deallocate_d778, __libcpp_deallocate_pair_WasmValue_WasmValue, __libcpp_deallocate_path,
    __libcpp_deallocate_shared_ptr_ExpectationBase, __libcpp_deallocate_unique_ptr_SetupGlobalTask,
    __libcpp_deallocate_variant_WasmValue_PrintSymbol, __libcpp_deallocate_variant_i32_string,
    __libcpp_deallocate_vector_EditType, __libcpp_deallocate_vector_f64,
};
use crate::test_::common::copies::lib::__tree::{
    __tree_node_050a, __tree_node_1b90, __tree_node_4bde, __tree_node_505a, __tree_node_6795,
    __tree_node_Expectation_void_ptr, __tree_node___value_type_i32_u32_void_ptr, __tree_node_a95f, __tree_node_ae30,
};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::__vector::vector::vector_EditType;
use crate::test_::common::copies::lib::list::{__list_node_pair_i8_const_i8_ptr_void_ptr, __list_node_vector_u16_void_ptr};
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_ExpectationBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9645 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_634c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_14c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_dd98 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_467f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_628b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c02a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_vector_u16_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a1d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f4e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1f49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5014 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_7bf0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cb97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8cef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3366 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a564 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a902 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8e76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6714 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ce09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_357c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Expectation_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1d31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_path {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_WasmValue_WasmValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_shared_ptr_ExpectationBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_SetupGlobalTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_variant_i32_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_variant_WasmValue_PrintSymbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_EditType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CardinalityInterface {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Environment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Expectation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestEventListener_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestPartResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestSuite_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ExpectationBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_eb02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TraceInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EditType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Global_Context {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FrontendChannelImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TaskRunner_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AsyncFuzzerResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_FuncData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ManagedData {
    pub _empty: u8,
}

impl allocator_a1d9 {
    #[inline]
    pub unsafe fn new_FrontendChannelImpl(p1: allocator_FrontendChannelImpl) -> Self { Self { _empty: 0 } }
}

impl allocator_f4e8 {
    #[inline]
    pub unsafe fn new_AsyncFuzzerResolver(p1: allocator_AsyncFuzzerResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_1f49 {
    #[inline]
    pub unsafe fn new_TestResolver(p1: allocator_TestResolver) -> Self { Self { _empty: 0 } }
}

impl allocator_5014 {
    #[inline]
    pub unsafe fn new_FuncData(p1: allocator_FuncData) -> Self { Self { _empty: 0 } }
}

impl allocator_7bf0 {
    #[inline]
    pub unsafe fn new_ManagedData(p1: allocator_ManagedData) -> Self { Self { _empty: 0 } }
}

impl allocator_cb97 {
    #[inline]
    pub unsafe fn new_CardinalityInterface(p1: allocator_CardinalityInterface) -> Self { Self { _empty: 0 } }
}

impl allocator_8cef {
    #[inline]
    pub unsafe fn new_Expectation(p1: allocator_Expectation) -> Self { Self { _empty: 0 } }
}

impl allocator_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const ExpectationBase {
        if __n > allocator_traits_dcf4::max_size_4521(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_const_ExpectationBase_ptr(__n, align_of::<*const ExpectationBase>())
    }
}

impl allocator_9645 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_b3e6 {
        if __n > allocator_traits_874a::max_size_1df7(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1f0d(__n, align_of::<__hash_node_b3e6>())
    }
}

impl allocator_634c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e3c2 {
        if __n > allocator_traits_760f::max_size_578a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b98c(__n, align_of::<__hash_node_e3c2>())
    }
}

impl allocator_14c0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_06fd {
        if __n > allocator_traits_6506::max_size_0a0b(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5ec3(__n, align_of::<__hash_node_06fd>())
    }
}

impl allocator_dd98 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1805 {
        if __n > allocator_traits_64ec::max_size_861a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_67a2(__n, align_of::<*mut __hash_node_base_1805>())
    }
}

impl allocator_467f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0a3e {
        if __n > allocator_traits_e249::max_size_0879(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_066f(__n, align_of::<*mut __hash_node_base_0a3e>())
    }
}

impl allocator_628b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d262 {
        if __n > allocator_traits_b487::max_size_541d(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4ddf(__n, align_of::<*mut __hash_node_base_d262>())
    }
}

impl allocator_c02a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        if __n > allocator_traits_7fbd::max_size_94fc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4db2(__n, align_of::<__list_node_pair_i8_const_i8_ptr_void_ptr>())
    }
}

impl allocator___list_node_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_vector_u16_void_ptr {
        if __n > allocator_traits_7cab::max_size_69be(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_vector_u16_void_ptr(__n, align_of::<__list_node_vector_u16_void_ptr>())
    }
}

impl allocator_a1d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_ddb2 {
        if __n > allocator_traits_a4d0::max_size_7b77(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_618a(__n, align_of::<__shared_ptr_emplace_ddb2>())
    }
}

impl allocator_f4e8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_f0f1 {
        if __n > allocator_traits_e0e0::max_size_06d2(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_1310(__n, align_of::<__shared_ptr_emplace_f0f1>())
    }
}

impl allocator_1f49 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
        if __n > allocator_traits_f9c6::max_size_528f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_4cfb(__n, align_of::<__shared_ptr_emplace_TestResolver_7f9d>())
    }
}

impl allocator_5014 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
        if __n > allocator_traits_db7a::max_size_3d57(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7745(__n, align_of::<__shared_ptr_emplace_FuncData_allocator_FuncData>())
    }
}

impl allocator_7bf0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_ManagedData_b81a {
        if __n > allocator_traits_cea6::max_size_3cbd(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5ce6(__n, align_of::<__shared_ptr_emplace_ManagedData_b81a>())
    }
}

impl allocator_3366 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_ae30 {
        if __n > allocator_traits_c5f1::max_size_4bf0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_94de(__n, align_of::<__tree_node_ae30>())
    }
}

impl allocator_a564 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_1b90 {
        if __n > allocator_traits_1ee9::max_size_5709(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_8786(__n, align_of::<__tree_node_1b90>())
    }
}

impl allocator_a902 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_505a {
        if __n > allocator_traits_fee0::max_size_74b6(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_6254(__n, align_of::<__tree_node_505a>())
    }
}

impl allocator_8e76 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        if __n > allocator_traits_7bf8::max_size_8e13(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_5d03(__n, align_of::<__tree_node___value_type_i32_u32_void_ptr>())
    }
}

impl allocator_6714 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_050a {
        if __n > allocator_traits_19bc::max_size_4cc4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_e23a(__n, align_of::<__tree_node_050a>())
    }
}

impl allocator_ce09 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6795 {
        if __n > allocator_traits_2794::max_size_37bb(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_eb56(__n, align_of::<__tree_node_6795>())
    }
}

impl allocator_357c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_4bde {
        if __n > allocator_traits_4a70::max_size_223e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_9ff7(__n, align_of::<__tree_node_4bde>())
    }
}

impl allocator___tree_node_Expectation_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Expectation_void_ptr {
        if __n > allocator_traits_4285::max_size_99c5(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Expectation_void_ptr(__n, align_of::<__tree_node_Expectation_void_ptr>())
    }
}

impl allocator_1d31 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_a95f {
        if __n > allocator_traits_4d0f::max_size_5d40(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_18ae(__n, align_of::<__tree_node_a95f>())
    }
}

impl allocator_path {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut path {
        if __n > allocator_traits_allocator_path::max_size_allocator_path_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_path(__n, align_of::<path>())
    }
}

impl allocator_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_WasmValue_WasmValue {
        if __n > allocator_traits_1adb::max_size_bb5e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_pair_WasmValue_WasmValue(__n, align_of::<pair_WasmValue_WasmValue>())
    }
}

impl allocator_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_SetupGlobalTask {
        if __n > allocator_traits_5655::max_size_82b1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_SetupGlobalTask(__n, align_of::<unique_ptr_SetupGlobalTask>())
    }
}

impl allocator_variant_i32_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_i32_string {
        if __n > allocator_traits_allocator_variant_i32_string::max_size_allocator_variant_i32_string_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_variant_i32_string(__n, align_of::<variant_i32_string>())
    }
}

impl allocator_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut variant_WasmValue_PrintSymbol {
        if __n > allocator_traits_49ff::max_size_6552(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_variant_WasmValue_PrintSymbol(__n, align_of::<variant_WasmValue_PrintSymbol>())
    }
}

impl allocator_vector_f64 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_f64 {
        if __n > allocator_traits_allocator_vector_f64::max_size_allocator_vector_f64_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_f64(__n, align_of::<vector_f64>())
    }
}

impl allocator_vector_EditType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_EditType {
        if __n > allocator_traits_allocator_vector_EditType::max_size_allocator_vector_EditType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_EditType(__n, align_of::<vector_EditType>())
    }
}

impl allocator_Environment_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Environment {
        if __n > allocator_traits_allocator_Environment_ptr::max_size_allocator_Environment_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Environment_ptr(__n, align_of::<*mut Environment>())
    }
}

impl allocator_TestEventListener_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TestEventListener {
        if __n > allocator_traits_allocator_TestEventListener_ptr::max_size_05bc(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestEventListener_ptr(__n, align_of::<*mut TestEventListener>())
    }
}

impl allocator_TestInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TestInfo {
        if __n > allocator_traits_allocator_TestInfo_ptr::max_size_allocator_TestInfo_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestInfo_ptr(__n, align_of::<*mut TestInfo>())
    }
}

impl allocator_TestPartResult {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TestPartResult {
        if __n > allocator_traits_allocator_TestPartResult::max_size_allocator_TestPartResult_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestPartResult(__n, align_of::<TestPartResult>())
    }
}

impl allocator_TestProperty {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TestProperty {
        if __n > allocator_traits_allocator_TestProperty::max_size_allocator_TestProperty_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestProperty(__n, align_of::<TestProperty>())
    }
}

impl allocator_TestSuite_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TestSuite {
        if __n > allocator_traits_allocator_TestSuite_ptr::max_size_allocator_TestSuite_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TestSuite_ptr(__n, align_of::<*mut TestSuite>())
    }
}

impl allocator_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ExpectationBase {
        if __n > allocator_traits_allocator_ExpectationBase_ptr::max_size_allocator_ExpectationBase_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ExpectationBase_ptr(__n, align_of::<*mut ExpectationBase>())
    }
}

impl allocator_TraceInfo {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TraceInfo {
        if __n > allocator_traits_allocator_TraceInfo::max_size_allocator_TraceInfo_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TraceInfo(__n, align_of::<TraceInfo>())
    }
}

impl allocator_EditType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EditType {
        if __n > allocator_traits_allocator_EditType::max_size_allocator_EditType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_EditType(__n, align_of::<EditType>())
    }
}

impl allocator_Global_Context {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Global_Context {
        if __n > allocator_traits_allocator_Global_Context::max_size_allocator_Global_Context_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Global_Context(__n, align_of::<Global_Context>())
    }
}

impl allocator_TaskRunner_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TaskRunner {
        if __n > allocator_traits_allocator_TaskRunner_ptr::max_size_allocator_TaskRunner_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TaskRunner_ptr(__n, align_of::<*mut TaskRunner>())
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstructionStatistics_Entry {
        if __n > allocator_traits_allocator_Entry::max_size_allocator_Entry_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Entry(__n, align_of::<InstructionStatistics_Entry>())
    }
}

impl allocator_V8URLBreakpoint {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut V8URLBreakpoint {
        if __n > allocator_traits_allocator_V8URLBreakpoint::max_size_allocator_V8URLBreakpoint_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_V8URLBreakpoint(__n, align_of::<V8URLBreakpoint>())
    }
}

impl allocator_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const ExpectationBase, __n: usize) {
        __libcpp_deallocate_const_ExpectationBase_ptr(__p, __n, align_of::<*const ExpectationBase>());
    }
}

impl allocator_const_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const rt::c_void, __n: usize) {
        __libcpp_deallocate_const_void_ptr(__p, __n, align_of::<*const rt::c_void>());
    }
}

impl allocator_9645 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_b3e6, __n: usize) {
        __libcpp_deallocate_58a2(__p, __n, align_of::<__hash_node_b3e6>());
    }
}

impl allocator_9476 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_5ff8_ptr_usize_b3b5f(
        this: *mut Self,
        __p: *mut __hash_node_5ff8,
        __n: usize,
    ) {
        __libcpp_deallocate_bb61(__p, __n, align_of::<__hash_node_5ff8>());
    }
}

impl allocator_634c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e3c2, __n: usize) {
        __libcpp_deallocate_9462(__p, __n, align_of::<__hash_node_e3c2>());
    }
}

impl allocator_14c0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_06fd, __n: usize) {
        __libcpp_deallocate_851e(__p, __n, align_of::<__hash_node_06fd>());
    }
}

impl allocator___hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_string_void_ptr_ptr_usize_310e0(
        this: *mut Self,
        __p: *mut __hash_node_string_void_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate___hash_node_string_void_ptr(__p, __n, align_of::<__hash_node_string_void_ptr>());
    }
}

impl allocator_dd98 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1805, __n: usize) {
        __libcpp_deallocate_834f(__p, __n, align_of::<*mut __hash_node_base_1805>());
    }
}

impl allocator_adf1 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_5e66_ptr_ptr_usize_8621d(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_5e66,
        __n: usize,
    ) {
        __libcpp_deallocate_85df(__p, __n, align_of::<*mut __hash_node_base_5e66>());
    }
}

impl allocator_467f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0a3e, __n: usize) {
        __libcpp_deallocate_6efb(__p, __n, align_of::<*mut __hash_node_base_0a3e>());
    }
}

impl allocator_628b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d262, __n: usize) {
        __libcpp_deallocate_8cbb(__p, __n, align_of::<*mut __hash_node_base_d262>());
    }
}

impl allocator_c02a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_pair_i8_const_i8_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_7bf0(__p, __n, align_of::<__list_node_pair_i8_const_i8_ptr_void_ptr>());
    }
}

impl allocator___list_node_vector_u16_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_vector_u16_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_vector_u16_void_ptr(__p, __n, align_of::<__list_node_vector_u16_void_ptr>());
    }
}

impl allocator_a1d9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_ddb2, __n: usize) {
        __libcpp_deallocate_6050(__p, __n, align_of::<__shared_ptr_emplace_ddb2>());
    }
}

impl allocator_f4e8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_f0f1, __n: usize) {
        __libcpp_deallocate_0bde(__p, __n, align_of::<__shared_ptr_emplace_f0f1>());
    }
}

impl allocator_1f49 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_TestResolver_7f9d, __n: usize) {
        __libcpp_deallocate_08d6(__p, __n, align_of::<__shared_ptr_emplace_TestResolver_7f9d>());
    }
}

impl allocator_5014 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_FuncData_allocator_FuncData, __n: usize) {
        __libcpp_deallocate_8246(__p, __n, align_of::<__shared_ptr_emplace_FuncData_allocator_FuncData>());
    }
}

impl allocator_7bf0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_ManagedData_b81a, __n: usize) {
        __libcpp_deallocate_5cc0(__p, __n, align_of::<__shared_ptr_emplace_ManagedData_b81a>());
    }
}

impl allocator_cb97 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_f09c, __n: usize) {
        __libcpp_deallocate_33f6(__p, __n, align_of::<__shared_ptr_pointer_f09c>());
    }
}

impl allocator_8cef {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_pointer_Expectation_ptr_f419, __n: usize) {
        __libcpp_deallocate_8b74(__p, __n, align_of::<__shared_ptr_pointer_Expectation_ptr_f419>());
    }
}

impl allocator_3366 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_ae30, __n: usize) {
        __libcpp_deallocate_0e44(__p, __n, align_of::<__tree_node_ae30>());
    }
}

impl allocator_a564 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_1b90, __n: usize) {
        __libcpp_deallocate_c0d0(__p, __n, align_of::<__tree_node_1b90>());
    }
}

impl allocator_a902 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_505a, __n: usize) {
        __libcpp_deallocate_d67c(__p, __n, align_of::<__tree_node_505a>());
    }
}

impl allocator_8e76 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_i32_u32_void_ptr, __n: usize) {
        __libcpp_deallocate_6d42(__p, __n, align_of::<__tree_node___value_type_i32_u32_void_ptr>());
    }
}

impl allocator_6714 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_050a, __n: usize) {
        __libcpp_deallocate_1b0f(__p, __n, align_of::<__tree_node_050a>());
    }
}

impl allocator_ce09 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6795, __n: usize) {
        __libcpp_deallocate_11b7(__p, __n, align_of::<__tree_node_6795>());
    }
}

impl allocator_357c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_4bde, __n: usize) {
        __libcpp_deallocate_4090(__p, __n, align_of::<__tree_node_4bde>());
    }
}

impl allocator___tree_node_Expectation_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Expectation_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Expectation_void_ptr(__p, __n, align_of::<__tree_node_Expectation_void_ptr>());
    }
}

impl allocator_1d31 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_a95f, __n: usize) {
        __libcpp_deallocate_8e83(__p, __n, align_of::<__tree_node_a95f>());
    }
}

impl allocator_path {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut path, __n: usize) {
        __libcpp_deallocate_path(__p, __n, align_of::<path>());
    }
}

impl allocator_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_WasmValue_WasmValue, __n: usize) {
        __libcpp_deallocate_pair_WasmValue_WasmValue(__p, __n, align_of::<pair_WasmValue_WasmValue>());
    }
}

impl allocator_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut shared_ptr_ExpectationBase, __n: usize) {
        __libcpp_deallocate_shared_ptr_ExpectationBase(__p, __n, align_of::<shared_ptr_ExpectationBase>());
    }
}

impl allocator_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_SetupGlobalTask, __n: usize) {
        __libcpp_deallocate_unique_ptr_SetupGlobalTask(__p, __n, align_of::<unique_ptr_SetupGlobalTask>());
    }
}

impl allocator_variant_i32_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_i32_string, __n: usize) {
        __libcpp_deallocate_variant_i32_string(__p, __n, align_of::<variant_i32_string>());
    }
}

impl allocator_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut variant_WasmValue_PrintSymbol, __n: usize) {
        __libcpp_deallocate_variant_WasmValue_PrintSymbol(__p, __n, align_of::<variant_WasmValue_PrintSymbol>());
    }
}

impl allocator_vector_f64 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_f64, __n: usize) {
        __libcpp_deallocate_vector_f64(__p, __n, align_of::<vector_f64>());
    }
}

impl allocator_vector_EditType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_EditType, __n: usize) {
        __libcpp_deallocate_vector_EditType(__p, __n, align_of::<vector_EditType>());
    }
}

impl allocator_Environment_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Environment, __n: usize) {
        __libcpp_deallocate_Environment_ptr(__p, __n, align_of::<*mut Environment>());
    }
}

impl allocator_TestEventListener_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TestEventListener, __n: usize) {
        __libcpp_deallocate_TestEventListener_ptr(__p, __n, align_of::<*mut TestEventListener>());
    }
}

impl allocator_TestInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TestInfo, __n: usize) {
        __libcpp_deallocate_TestInfo_ptr(__p, __n, align_of::<*mut TestInfo>());
    }
}

impl allocator_TestPartResult {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TestPartResult, __n: usize) {
        __libcpp_deallocate_TestPartResult(__p, __n, align_of::<TestPartResult>());
    }
}

impl allocator_TestProperty {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TestProperty, __n: usize) {
        __libcpp_deallocate_TestProperty(__p, __n, align_of::<TestProperty>());
    }
}

impl allocator_TestSuite_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TestSuite, __n: usize) {
        __libcpp_deallocate_TestSuite_ptr(__p, __n, align_of::<*mut TestSuite>());
    }
}

impl allocator_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ExpectationBase, __n: usize) {
        __libcpp_deallocate_ExpectationBase_ptr(__p, __n, align_of::<*mut ExpectationBase>());
    }
}

impl allocator_eb02 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ParameterizedTestSuiteInfoBase, __n: usize) {
        __libcpp_deallocate_d778(__p, __n, align_of::<*mut ParameterizedTestSuiteInfoBase>());
    }
}

impl allocator_TraceInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TraceInfo, __n: usize) {
        __libcpp_deallocate_TraceInfo(__p, __n, align_of::<TraceInfo>());
    }
}

impl allocator_EditType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EditType, __n: usize) {
        __libcpp_deallocate_EditType(__p, __n, align_of::<EditType>());
    }
}

impl allocator_Global_Context {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Global_Context, __n: usize) {
        __libcpp_deallocate_Global_Context(__p, __n, align_of::<Global_Context>());
    }
}

impl allocator_TaskRunner_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TaskRunner, __n: usize) {
        __libcpp_deallocate_TaskRunner_ptr(__p, __n, align_of::<*mut TaskRunner>());
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstructionStatistics_Entry, __n: usize) {
        __libcpp_deallocate_Entry(__p, __n, align_of::<InstructionStatistics_Entry>());
    }
}

#[inline]
pub unsafe fn op_eq_b580(p1: allocator_shared_ptr_ExpectationBase, p2: allocator_shared_ptr_ExpectationBase) -> bool {
    true
}

#[inline]
pub unsafe fn op_eq_string_string(p1: allocator_string, p2: allocator_string) -> bool { true }

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66, __hash_node_string_void_ptr};
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::test_::common::copies::lib::__hash_table::{
    __hash_node_06fd, __hash_node_b3e6, __hash_node_base_0a3e, __hash_node_base_1805, __hash_node_base_d262,
    __hash_node_e3c2,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_FuncData_allocator_FuncData, __shared_ptr_emplace_ManagedData_b81a,
    __shared_ptr_emplace_TestResolver_7f9d, __shared_ptr_emplace_ddb2, __shared_ptr_emplace_f0f1,
    __shared_ptr_pointer_Expectation_ptr_f419, __shared_ptr_pointer_f09c, shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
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

#[inline]
pub unsafe fn __libcpp_allocate_const_ExpectationBase_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const ExpectationBase {
    let size: usize = __n.wrapping_mul(size_of::<*const ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const ExpectationBase;
    }
    rt::operator_new(size) as *mut *const ExpectationBase
}

#[inline]
pub unsafe fn __libcpp_allocate_1f0d(__n: __element_count, __align: usize) -> *mut __hash_node_b3e6 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b3e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_b3e6;
    }
    rt::operator_new(size) as *mut __hash_node_b3e6
}

#[inline]
pub unsafe fn __libcpp_allocate_b98c(__n: __element_count, __align: usize) -> *mut __hash_node_e3c2 {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e3c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_e3c2;
    }
    rt::operator_new(size) as *mut __hash_node_e3c2
}

#[inline]
pub unsafe fn __libcpp_allocate_5ec3(__n: __element_count, __align: usize) -> *mut __hash_node_06fd {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_06fd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_06fd;
    }
    rt::operator_new(size) as *mut __hash_node_06fd
}

#[inline]
pub unsafe fn __libcpp_allocate_67a2(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_1805 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1805>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_1805;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_1805
}

#[inline]
pub unsafe fn __libcpp_allocate_066f(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_0a3e {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0a3e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_0a3e;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_0a3e
}

#[inline]
pub unsafe fn __libcpp_allocate_4ddf(__n: __element_count, __align: usize) -> *mut *mut __hash_node_base_d262 {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d262>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base_d262;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base_d262
}

#[inline]
pub unsafe fn __libcpp_allocate_4db2(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_pair_i8_const_i8_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_pair_i8_const_i8_ptr_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_pair_i8_const_i8_ptr_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate___list_node_vector_u16_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __list_node_vector_u16_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_vector_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __list_node_vector_u16_void_ptr;
    }
    rt::operator_new(size) as *mut __list_node_vector_u16_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_618a(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_ddb2 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ddb2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_ddb2;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_ddb2
}

#[inline]
pub unsafe fn __libcpp_allocate_1310(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_f0f1 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_f0f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_f0f1;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_f0f1
}

#[inline]
pub unsafe fn __libcpp_allocate_4cfb(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_7f9d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_TestResolver_7f9d;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_TestResolver_7f9d
}

#[inline]
pub unsafe fn __libcpp_allocate_7745(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_FuncData_allocator_FuncData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_FuncData_allocator_FuncData;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_FuncData_allocator_FuncData
}

#[inline]
pub unsafe fn __libcpp_allocate_5ce6(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_ManagedData_b81a {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ManagedData_b81a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_ManagedData_b81a;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_ManagedData_b81a
}

#[inline]
pub unsafe fn __libcpp_allocate_94de(__n: __element_count, __align: usize) -> *mut __tree_node_ae30 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ae30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_ae30;
    }
    rt::operator_new(size) as *mut __tree_node_ae30
}

#[inline]
pub unsafe fn __libcpp_allocate_8786(__n: __element_count, __align: usize) -> *mut __tree_node_1b90 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1b90>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_1b90;
    }
    rt::operator_new(size) as *mut __tree_node_1b90
}

#[inline]
pub unsafe fn __libcpp_allocate_6254(__n: __element_count, __align: usize) -> *mut __tree_node_505a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_505a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_505a;
    }
    rt::operator_new(size) as *mut __tree_node_505a
}

#[inline]
pub unsafe fn __libcpp_allocate_5d03(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_i32_u32_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_i32_u32_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_e23a(__n: __element_count, __align: usize) -> *mut __tree_node_050a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_050a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_050a;
    }
    rt::operator_new(size) as *mut __tree_node_050a
}

#[inline]
pub unsafe fn __libcpp_allocate_eb56(__n: __element_count, __align: usize) -> *mut __tree_node_6795 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6795>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_6795;
    }
    rt::operator_new(size) as *mut __tree_node_6795
}

#[inline]
pub unsafe fn __libcpp_allocate_9ff7(__n: __element_count, __align: usize) -> *mut __tree_node_4bde {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4bde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_4bde;
    }
    rt::operator_new(size) as *mut __tree_node_4bde
}

#[inline]
pub unsafe fn __libcpp_allocate___tree_node_Expectation_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node_Expectation_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Expectation_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_Expectation_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node_Expectation_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_18ae(__n: __element_count, __align: usize) -> *mut __tree_node_a95f {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a95f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_a95f;
    }
    rt::operator_new(size) as *mut __tree_node_a95f
}

#[inline]
pub unsafe fn __libcpp_allocate_path(__n: __element_count, __align: usize) -> *mut path {
    let size: usize = __n.wrapping_mul(size_of::<path>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut path;
    }
    rt::operator_new(size) as *mut path
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_WasmValue_WasmValue(
    __n: __element_count,
    __align: usize,
) -> *mut pair_WasmValue_WasmValue {
    let size: usize = __n.wrapping_mul(size_of::<pair_WasmValue_WasmValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_WasmValue_WasmValue;
    }
    rt::operator_new(size) as *mut pair_WasmValue_WasmValue
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_SetupGlobalTask(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_SetupGlobalTask {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SetupGlobalTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_SetupGlobalTask;
    }
    rt::operator_new(size) as *mut unique_ptr_SetupGlobalTask
}

#[inline]
pub unsafe fn __libcpp_allocate_variant_i32_string(__n: __element_count, __align: usize) -> *mut variant_i32_string {
    let size: usize = __n.wrapping_mul(size_of::<variant_i32_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_i32_string;
    }
    rt::operator_new(size) as *mut variant_i32_string
}

#[inline]
pub unsafe fn __libcpp_allocate_variant_WasmValue_PrintSymbol(
    __n: __element_count,
    __align: usize,
) -> *mut variant_WasmValue_PrintSymbol {
    let size: usize = __n.wrapping_mul(size_of::<variant_WasmValue_PrintSymbol>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut variant_WasmValue_PrintSymbol;
    }
    rt::operator_new(size) as *mut variant_WasmValue_PrintSymbol
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_f64(__n: __element_count, __align: usize) -> *mut vector_f64 {
    let size: usize = __n.wrapping_mul(size_of::<vector_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_f64;
    }
    rt::operator_new(size) as *mut vector_f64
}

#[inline]
pub unsafe fn __libcpp_allocate_vector_EditType(__n: __element_count, __align: usize) -> *mut vector_EditType {
    let size: usize = __n.wrapping_mul(size_of::<vector_EditType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut vector_EditType;
    }
    rt::operator_new(size) as *mut vector_EditType
}

#[inline]
pub unsafe fn __libcpp_allocate_Environment_ptr(__n: __element_count, __align: usize) -> *mut *mut Environment {
    let size: usize = __n.wrapping_mul(size_of::<*mut Environment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut Environment;
    }
    rt::operator_new(size) as *mut *mut Environment
}

#[inline]
pub unsafe fn __libcpp_allocate_TestEventListener_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *mut TestEventListener {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestEventListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TestEventListener;
    }
    rt::operator_new(size) as *mut *mut TestEventListener
}

#[inline]
pub unsafe fn __libcpp_allocate_TestInfo_ptr(__n: __element_count, __align: usize) -> *mut *mut TestInfo {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TestInfo;
    }
    rt::operator_new(size) as *mut *mut TestInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_TestPartResult(__n: __element_count, __align: usize) -> *mut TestPartResult {
    let size: usize = __n.wrapping_mul(size_of::<TestPartResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TestPartResult;
    }
    rt::operator_new(size) as *mut TestPartResult
}

#[inline]
pub unsafe fn __libcpp_allocate_TestProperty(__n: __element_count, __align: usize) -> *mut TestProperty {
    let size: usize = __n.wrapping_mul(size_of::<TestProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TestProperty;
    }
    rt::operator_new(size) as *mut TestProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_TestSuite_ptr(__n: __element_count, __align: usize) -> *mut *mut TestSuite {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestSuite>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TestSuite;
    }
    rt::operator_new(size) as *mut *mut TestSuite
}

#[inline]
pub unsafe fn __libcpp_allocate_ExpectationBase_ptr(__n: __element_count, __align: usize) -> *mut *mut ExpectationBase {
    let size: usize = __n.wrapping_mul(size_of::<*mut ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ExpectationBase;
    }
    rt::operator_new(size) as *mut *mut ExpectationBase
}

#[inline]
pub unsafe fn __libcpp_allocate_TraceInfo(__n: __element_count, __align: usize) -> *mut TraceInfo {
    let size: usize = __n.wrapping_mul(size_of::<TraceInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TraceInfo;
    }
    rt::operator_new(size) as *mut TraceInfo
}

#[inline]
pub unsafe fn __libcpp_allocate_EditType(__n: __element_count, __align: usize) -> *mut EditType {
    let size: usize = __n.wrapping_mul(size_of::<EditType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut EditType;
    }
    rt::operator_new(size) as *mut EditType
}

#[inline]
pub unsafe fn __libcpp_allocate_Global_Context(__n: __element_count, __align: usize) -> *mut Global_Context {
    let size: usize = __n.wrapping_mul(size_of::<Global_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Global_Context;
    }
    rt::operator_new(size) as *mut Global_Context
}

#[inline]
pub unsafe fn __libcpp_allocate_TaskRunner_ptr(__n: __element_count, __align: usize) -> *mut *mut TaskRunner {
    let size: usize = __n.wrapping_mul(size_of::<*mut TaskRunner>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut TaskRunner;
    }
    rt::operator_new(size) as *mut *mut TaskRunner
}

#[inline]
pub unsafe fn __libcpp_allocate_Entry(__n: __element_count, __align: usize) -> *mut InstructionStatistics_Entry {
    let size: usize = __n.wrapping_mul(size_of::<InstructionStatistics_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstructionStatistics_Entry;
    }
    rt::operator_new(size) as *mut InstructionStatistics_Entry
}

#[inline]
pub unsafe fn __libcpp_allocate_V8URLBreakpoint(__n: __element_count, __align: usize) -> *mut V8URLBreakpoint {
    let size: usize = __n.wrapping_mul(size_of::<V8URLBreakpoint>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut V8URLBreakpoint;
    }
    rt::operator_new(size) as *mut V8URLBreakpoint
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_ExpectationBase_ptr(
    __ptr: *mut *const ExpectationBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_void_ptr(__ptr: *mut *const rt::c_void, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*const rt::c_void>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_58a2(__ptr: *mut __hash_node_b3e6, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_b3e6>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bb61(__ptr: *mut __hash_node_5ff8, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_5ff8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_9462(__ptr: *mut __hash_node_e3c2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_e3c2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_851e(__ptr: *mut __hash_node_06fd, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_06fd>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_string_void_ptr(
    __ptr: *mut __hash_node_string_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_string_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_834f(__ptr: *mut *mut __hash_node_base_1805, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_1805>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_85df(__ptr: *mut *mut __hash_node_base_5e66, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_5e66>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6efb(__ptr: *mut *mut __hash_node_base_0a3e, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_0a3e>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8cbb(__ptr: *mut *mut __hash_node_base_d262, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base_d262>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_7bf0(
    __ptr: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_pair_i8_const_i8_ptr_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___list_node_vector_u16_void_ptr(
    __ptr: *mut __list_node_vector_u16_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__list_node_vector_u16_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6050(__ptr: *mut __shared_ptr_emplace_ddb2, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ddb2>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0bde(__ptr: *mut __shared_ptr_emplace_f0f1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_f0f1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_08d6(
    __ptr: *mut __shared_ptr_emplace_TestResolver_7f9d,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_TestResolver_7f9d>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8246(
    __ptr: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_FuncData_allocator_FuncData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_5cc0(
    __ptr: *mut __shared_ptr_emplace_ManagedData_b81a,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_ManagedData_b81a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_33f6(__ptr: *mut __shared_ptr_pointer_f09c, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_f09c>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8b74(
    __ptr: *mut __shared_ptr_pointer_Expectation_ptr_f419,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_Expectation_ptr_f419>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0e44(__ptr: *mut __tree_node_ae30, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_ae30>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_c0d0(__ptr: *mut __tree_node_1b90, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_1b90>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d67c(__ptr: *mut __tree_node_505a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_505a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_6d42(
    __ptr: *mut __tree_node___value_type_i32_u32_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_u32_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_1b0f(__ptr: *mut __tree_node_050a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_050a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_11b7(__ptr: *mut __tree_node_6795, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_6795>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4090(__ptr: *mut __tree_node_4bde, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_4bde>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___tree_node_Expectation_void_ptr(
    __ptr: *mut __tree_node_Expectation_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_Expectation_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_8e83(__ptr: *mut __tree_node_a95f, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_a95f>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_path(__ptr: *mut path, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<path>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_WasmValue_WasmValue(
    __ptr: *mut pair_WasmValue_WasmValue,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<pair_WasmValue_WasmValue>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_shared_ptr_ExpectationBase(
    __ptr: *mut shared_ptr_ExpectationBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<shared_ptr_ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_SetupGlobalTask(
    __ptr: *mut unique_ptr_SetupGlobalTask,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_SetupGlobalTask>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_variant_i32_string(
    __ptr: *mut variant_i32_string,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_i32_string>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_variant_WasmValue_PrintSymbol(
    __ptr: *mut variant_WasmValue_PrintSymbol,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<variant_WasmValue_PrintSymbol>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_f64(__ptr: *mut vector_f64, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_f64>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_vector_EditType(__ptr: *mut vector_EditType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<vector_EditType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Environment_ptr(__ptr: *mut *mut Environment, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut Environment>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestEventListener_ptr(
    __ptr: *mut *mut TestEventListener,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestEventListener>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestInfo_ptr(__ptr: *mut *mut TestInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestPartResult(__ptr: *mut TestPartResult, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TestPartResult>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestProperty(__ptr: *mut TestProperty, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TestProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TestSuite_ptr(__ptr: *mut *mut TestSuite, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TestSuite>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ExpectationBase_ptr(
    __ptr: *mut *mut ExpectationBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ExpectationBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d778(
    __ptr: *mut *mut ParameterizedTestSuiteInfoBase,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ParameterizedTestSuiteInfoBase>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TraceInfo(__ptr: *mut TraceInfo, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TraceInfo>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_EditType(__ptr: *mut EditType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<EditType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Global_Context(__ptr: *mut Global_Context, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Global_Context>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TaskRunner_ptr(__ptr: *mut *mut TaskRunner, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<*mut TaskRunner>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_Entry(__ptr: *mut InstructionStatistics_Entry, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<InstructionStatistics_Entry>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unsized_TestInfo_ptr(__ptr: *mut *mut TestInfo, __align: usize) {
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

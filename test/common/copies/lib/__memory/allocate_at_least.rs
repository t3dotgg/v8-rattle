//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::src::copies::lib::__memory::allocator::allocator_V8URLBreakpoint;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_EditType, allocator_Entry, allocator_Environment_ptr, allocator_ExpectationBase_ptr,
    allocator_Global_Context, allocator_TestEventListener_ptr, allocator_TestInfo_ptr, allocator_TestPartResult,
    allocator_TestProperty, allocator_TestSuite_ptr, allocator_TraceInfo, allocator_const_ExpectationBase_ptr,
    allocator_pair_WasmValue_WasmValue, allocator_path, allocator_unique_ptr_SetupGlobalTask,
    allocator_variant_WasmValue_PrintSymbol, allocator_variant_i32_string, allocator_vector_EditType,
    allocator_vector_f64,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::__vector::vector::vector_EditType;
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_ExpectationBase_ptr_ptr_2c2b6 {
    pub ptr: *mut *const ExpectationBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_path_ptr {
    pub ptr: *mut path,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_WasmValue_WasmValue_ptr {
    pub ptr: *mut pair_WasmValue_WasmValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_SetupGlobalTask_ptr {
    pub ptr: *mut unique_ptr_SetupGlobalTask,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_variant_i32_string_ptr {
    pub ptr: *mut variant_i32_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_66c7 {
    pub ptr: *mut variant_WasmValue_PrintSymbol,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_f64_ptr {
    pub ptr: *mut vector_f64,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_EditType_ptr {
    pub ptr: *mut vector_EditType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Environment_ptr_ptr {
    pub ptr: *mut *mut Environment,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestEventListener_ptr_ptr {
    pub ptr: *mut *mut TestEventListener,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestInfo_ptr_ptr {
    pub ptr: *mut *mut TestInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestPartResult_ptr {
    pub ptr: *mut TestPartResult,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestProperty_ptr {
    pub ptr: *mut TestProperty,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TestSuite_ptr_ptr {
    pub ptr: *mut *mut TestSuite,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___allocation_result_ExpectationBase_ptr_ptr_396dd {
    pub ptr: *mut *mut ExpectationBase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TraceInfo_ptr {
    pub ptr: *mut TraceInfo,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EditType_ptr {
    pub ptr: *mut EditType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Global_Context_ptr {
    pub ptr: *mut Global_Context,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Entry_ptr {
    pub ptr: *mut InstructionStatistics_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_V8URLBreakpoint_ptr {
    pub ptr: *mut V8URLBreakpoint,
    pub count: usize,
}

impl __Cr___allocation_result_ExpectationBase_ptr_ptr_2c2b6 {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const ExpectationBase, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_path_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut path, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_pair_WasmValue_WasmValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_WasmValue_WasmValue, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_SetupGlobalTask_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_SetupGlobalTask, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_variant_i32_string_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_i32_string, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_66c7 {
    #[inline]
    pub unsafe fn new(__ptr: *mut variant_WasmValue_PrintSymbol, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_f64_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_f64, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_EditType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_EditType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Environment, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestEventListener_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TestEventListener, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TestInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestPartResult_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TestPartResult, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestProperty_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TestProperty, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TestSuite, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __Cr___allocation_result_ExpectationBase_ptr_ptr_396dd {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ExpectationBase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TraceInfo_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TraceInfo, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EditType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EditType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Global_Context_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Global_Context, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Entry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InstructionStatistics_Entry, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_V8URLBreakpoint_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut V8URLBreakpoint, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_7f03(
    __alloc: *mut allocator_const_ExpectationBase_ptr,
    __n: usize,
) -> __Cr___allocation_result_ExpectationBase_ptr_ptr_2c2b6 {
    __Cr___allocation_result_ExpectationBase_ptr_ptr_2c2b6::new(
        allocator_const_ExpectationBase_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_path_bee5(
    __alloc: *mut allocator_path,
    __n: usize,
) -> __allocation_result_path_ptr {
    __allocation_result_path_ptr::new(allocator_path::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_78fe(
    __alloc: *mut allocator_pair_WasmValue_WasmValue,
    __n: usize,
) -> __allocation_result_pair_WasmValue_WasmValue_ptr {
    __allocation_result_pair_WasmValue_WasmValue_ptr::new(
        allocator_pair_WasmValue_WasmValue::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e08b(
    __alloc: *mut allocator_unique_ptr_SetupGlobalTask,
    __n: usize,
) -> __allocation_result_unique_ptr_SetupGlobalTask_ptr {
    __allocation_result_unique_ptr_SetupGlobalTask_ptr::new(
        allocator_unique_ptr_SetupGlobalTask::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_dd38(
    __alloc: *mut allocator_variant_i32_string,
    __n: usize,
) -> __allocation_result_variant_i32_string_ptr {
    __allocation_result_variant_i32_string_ptr::new(allocator_variant_i32_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e995(
    __alloc: *mut allocator_variant_WasmValue_PrintSymbol,
    __n: usize,
) -> __allocation_result_66c7 {
    __allocation_result_66c7::new(allocator_variant_WasmValue_PrintSymbol::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1b95(
    __alloc: *mut allocator_vector_f64,
    __n: usize,
) -> __allocation_result_vector_f64_ptr {
    __allocation_result_vector_f64_ptr::new(allocator_vector_f64::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a4bd(
    __alloc: *mut allocator_vector_EditType,
    __n: usize,
) -> __allocation_result_vector_EditType_ptr {
    __allocation_result_vector_EditType_ptr::new(allocator_vector_EditType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b70b(
    __alloc: *mut allocator_Environment_ptr,
    __n: usize,
) -> __allocation_result_Environment_ptr_ptr {
    __allocation_result_Environment_ptr_ptr::new(allocator_Environment_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5990(
    __alloc: *mut allocator_TestEventListener_ptr,
    __n: usize,
) -> __allocation_result_TestEventListener_ptr_ptr {
    __allocation_result_TestEventListener_ptr_ptr::new(allocator_TestEventListener_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_baa9(
    __alloc: *mut allocator_TestInfo_ptr,
    __n: usize,
) -> __allocation_result_TestInfo_ptr_ptr {
    __allocation_result_TestInfo_ptr_ptr::new(allocator_TestInfo_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1dcc(
    __alloc: *mut allocator_TestPartResult,
    __n: usize,
) -> __allocation_result_TestPartResult_ptr {
    __allocation_result_TestPartResult_ptr::new(allocator_TestPartResult::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f8b3(
    __alloc: *mut allocator_TestProperty,
    __n: usize,
) -> __allocation_result_TestProperty_ptr {
    __allocation_result_TestProperty_ptr::new(allocator_TestProperty::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a1d8(
    __alloc: *mut allocator_TestSuite_ptr,
    __n: usize,
) -> __allocation_result_TestSuite_ptr_ptr {
    __allocation_result_TestSuite_ptr_ptr::new(allocator_TestSuite_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7e04(
    __alloc: *mut allocator_ExpectationBase_ptr,
    __n: usize,
) -> __Cr___allocation_result_ExpectationBase_ptr_ptr_396dd {
    __Cr___allocation_result_ExpectationBase_ptr_ptr_396dd::new(
        allocator_ExpectationBase_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e22a(
    __alloc: *mut allocator_TraceInfo,
    __n: usize,
) -> __allocation_result_TraceInfo_ptr {
    __allocation_result_TraceInfo_ptr::new(allocator_TraceInfo::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6619(
    __alloc: *mut allocator_EditType,
    __n: usize,
) -> __allocation_result_EditType_ptr {
    __allocation_result_EditType_ptr::new(allocator_EditType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4d08(
    __alloc: *mut allocator_Global_Context,
    __n: usize,
) -> __allocation_result_Global_Context_ptr {
    __allocation_result_Global_Context_ptr::new(allocator_Global_Context::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_1add(
    __alloc: *mut allocator_Entry,
    __n: usize,
) -> __allocation_result_Entry_ptr {
    __allocation_result_Entry_ptr::new(allocator_Entry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1735(
    __alloc: *mut allocator_V8URLBreakpoint,
    __n: usize,
) -> __allocation_result_V8URLBreakpoint_ptr {
    __allocation_result_V8URLBreakpoint_ptr::new(allocator_V8URLBreakpoint::allocate(__alloc, __n), __n)
}

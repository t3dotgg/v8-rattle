//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::allocator::allocator_usize;
use crate::lib::__utility::exchange::__exchange_usize_i32;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__utility::swap::swap_usize;
use crate::lib::__vector::layout::{__vector_layout_string_allocator_string, __vector_layout_usize_allocator_usize};
use crate::src::copies::lib::__memory::allocator::{allocator_V8URLBreakpoint, allocator_f64};
use crate::src::copies::lib::__utility::swap::swap_string_ptr;
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_u16_allocator_u16_7021b, __vector_layout_GlobalTraceEntry_813c,
    __vector_layout_MemoryTraceEntry_2cb3, __vector_layout_TypeDefinition_c199, __vector_layout_V8URLBreakpoint_7452,
    __vector_layout_f64_allocator_f64, __vector_layout_i32_allocator_i32, __vector_layout_i8_allocator_i8,
    __vector_layout_pair_usize_usize_8f97,
};
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::src::wasm::wasm_module::TypeDefinition;
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_EditType, allocator_Entry, allocator_Environment_ptr, allocator_ExpectationBase_ptr,
    allocator_Global_Context, allocator_TestEventListener_ptr, allocator_TestInfo_ptr, allocator_TestPartResult,
    allocator_TestProperty, allocator_TestSuite_ptr, allocator_TraceInfo, allocator_const_ExpectationBase_ptr,
    allocator_const_void_ptr, allocator_eb02, allocator_pair_WasmValue_WasmValue, allocator_path,
    allocator_shared_ptr_ExpectationBase, allocator_unique_ptr_SetupGlobalTask,
    allocator_variant_WasmValue_PrintSymbol, allocator_variant_i32_string, allocator_vector_EditType,
    allocator_vector_f64,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::{unique_ptr_SetupGlobalTask, unique_ptr_WasmFunctionCompiler};
use crate::test_::common::copies::lib::__split_buffer::{
    __split_buffer_0811, __split_buffer_12d3, __split_buffer_76a6, __split_buffer_9f40, __split_buffer_EditType_5ba2,
    __split_buffer_Entry_2b20, __split_buffer_Environment_ptr_971a, __split_buffer_Global_Context_4c27,
    __split_buffer_TestInfo_ptr_630a, __split_buffer_TestPartResult_3a62, __split_buffer_TestProperty_77d8,
    __split_buffer_TestSuite_ptr_357c, __split_buffer_TraceInfo_ef8f, __split_buffer_V8URLBreakpoint_eb6d,
    __split_buffer_b02f, __split_buffer_b10f, __split_buffer_ea67, __split_buffer_path_62d1,
    __split_buffer_size_layout_123a, __split_buffer_size_layout_1cef, __split_buffer_size_layout_21e4,
    __split_buffer_size_layout_3311, __split_buffer_size_layout_4e20, __split_buffer_size_layout_5d90,
    __split_buffer_size_layout_61b9, __split_buffer_size_layout_6d6d, __split_buffer_size_layout_7588,
    __split_buffer_size_layout_7e8f, __split_buffer_size_layout_8155, __split_buffer_size_layout_8acc,
    __split_buffer_size_layout_a9dd, __split_buffer_size_layout_ac8c, __split_buffer_size_layout_b65a,
    __split_buffer_size_layout_d2d1, __split_buffer_size_layout_f5c7, __split_buffer_size_layout_fbce,
};
use crate::test_::common::copies::lib::__utility::exchange::{
    __exchange_1827, __exchange_5a10, __exchange_GlobalTraceEntry_ptr_mutrtcvoid,
    __exchange_MemoryTraceEntry_ptr_mutrtcvoid, __exchange_u16_ptr_mutrtcvoid,
};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::__utility::swap::swap_shared_ptr_ExpectationBase_ptr;
use crate::test_::common::copies::lib::__vector::vector::vector_EditType;
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherDescriberInterface;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
// layout.
//
// `std::vector` can be represented in a variety of ways. Each representation strongly influences
// the codegen when calling vector operations, which can significantly impact runtime performance
// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
// one can be active for an entire binary:
//
//   * pointer-based layout (stable ABI default)
//   * size-based layout (unstable ABI alternative)
//
// We describe these layouts below. All vector representations have a pointer that points to where
// the memory is allocated (called `__begin_`).
//
// **Pointer-based layout**
//
// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
// use the pointer-based layout, by default, in order to maintain binary compatibility with
// existing software.
//
// The `__end_` pointer has three primary use-cases:
//   * to compute the size of the vector; and
//   * to construct the past-the-end iterator; and
//   * to indicate where the next element should be appended.
//
// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
// many elements can be added to the vector before a reallocation is necessary.
//
//    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
//                 0xE4FD0                             0xE4FF0           0xE5000
//                    v                                   v                 v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^                                   ^                 ^
//                __begin_                             __end_          __capacity_
//
//    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
//    four elements, with the capacity to store six. Boxes with numbers are valid elements within
//    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
//    now.
//
// This is the default layout for libc++.
//
// **Size-based layout**
//
// The size-based layout uses integers to track its size and capacity, and computes pointers to
// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
// the size-based layout have been measured to yield improved compute and memory performance over
// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
// recommend preferring the size-based layout in the absence of such ABI constraints.
//
//    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
//                 0xE4FD0
//                    v
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
//    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
//                    ^
//                __begin_
//
//    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
//    of the vector's allocated buffer.
//
// **Class design**
//
// __vector_layout was designed with the following goals:
//    1. to abstractly represent the buffer's boundaries; and
//    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
//    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
//
// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
// their vector's layout when libc++ is being configured, so there is no need to manage multiple
// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_9320 {
    pub __begin_: *mut *const MatcherDescriberInterface,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_3f63 {
    pub __begin_: *mut *const ExpectationBase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_const_void_ptr_6d95 {
    pub __begin_: *mut *const rt::c_void,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_path_allocator_path {
    pub __begin_: *mut path,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_67a1 {
    pub __begin_: *mut pair_WasmValue_WasmValue,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_71b6 {
    pub __begin_: *mut shared_ptr_ExpectationBase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_0ef9 {
    pub __begin_: *mut unique_ptr_SetupGlobalTask,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_dcd4 {
    pub __begin_: *mut unique_ptr_WasmFunctionCompiler,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_fd13 {
    pub __begin_: *mut variant_i32_string,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_10d5 {
    pub __begin_: *mut variant_WasmValue_PrintSymbol,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_f64_allocator_vector_f64 {
    pub __begin_: *mut vector_f64,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_vector_EditType_b2d1 {
    pub __begin_: *mut vector_EditType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Environment_ptr_8859 {
    pub __begin_: *mut *mut Environment,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4809 {
    pub __begin_: *mut *mut TestEventListener,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TestInfo_ptr_7931 {
    pub __begin_: *mut *mut TestInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TestPartResult_2622 {
    pub __begin_: *mut TestPartResult,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TestProperty_a912 {
    pub __begin_: *mut TestProperty,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TestSuite_ptr_2896 {
    pub __begin_: *mut *mut TestSuite,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_1546 {
    pub __begin_: *mut *mut ExpectationBase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_db6b {
    pub __begin_: *mut *mut ParameterizedTestSuiteInfoBase,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_TraceInfo_allocator_TraceInfo {
    pub __begin_: *mut TraceInfo,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_EditType_allocator_EditType {
    pub __begin_: *mut EditType,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Global_Context_b81b {
    pub __begin_: *mut Global_Context,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_1e46 {
    pub __begin_: *mut DirectHandleUnchecked_JSFunction,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_Entry_allocator_Entry {
    pub __begin_: *mut InstructionStatistics_Entry,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const ExpectationBase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*const rt::c_void>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<path>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<pair_WasmValue_WasmValue>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<shared_ptr_ExpectationBase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_SetupGlobalTask>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<variant_i32_string>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<variant_WasmValue_PrintSymbol>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<vector_f64>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<vector_EditType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut Environment>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TestEventListener>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<*mut TestInfo>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<TestPartResult>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<TestProperty>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut TestSuite>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut ExpectationBase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut ParameterizedTestSuiteInfoBase>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<TraceInfo>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<EditType>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Global_Context>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<InstructionStatistics_Entry>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_f64_allocator_f64 {
    #[inline]
    pub unsafe fn new_allocator_f64_ref(__a: allocator_f64) -> Self {
        Self { __begin_: std::ptr::null_mut::<f64>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn new_allocator_path_ref(__a: allocator_path) -> Self {
        Self { __begin_: std::ptr::null_mut::<path>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn new_allocator_EditType_ref(__a: allocator_EditType) -> Self {
        Self { __begin_: std::ptr::null_mut::<EditType>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_usize_allocator_usize {
    #[inline]
    pub unsafe fn new_allocator_usize_ref(__a: allocator_usize) -> Self {
        Self { __begin_: std::ptr::null_mut::<usize>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn new_allocator_V8URLBreakpoint_ref(__a: allocator_V8URLBreakpoint) -> Self {
        Self { __begin_: std::ptr::null_mut::<V8URLBreakpoint>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_3f63 {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_ExpectationBase_ptr {
        this as *mut allocator_const_ExpectationBase_ptr
    }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_void_ptr { this as *mut allocator_const_void_ptr }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_path { this as *mut allocator_path }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_WasmValue_WasmValue {
        this as *mut allocator_pair_WasmValue_WasmValue
    }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_shared_ptr_ExpectationBase {
        this as *mut allocator_shared_ptr_ExpectationBase
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_SetupGlobalTask {
        this as *mut allocator_unique_ptr_SetupGlobalTask
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_variant_i32_string {
        this as *mut allocator_variant_i32_string
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_variant_WasmValue_PrintSymbol {
        this as *mut allocator_variant_WasmValue_PrintSymbol
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_f64 { this as *mut allocator_vector_f64 }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_vector_EditType { this as *mut allocator_vector_EditType }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Environment_ptr { this as *mut allocator_Environment_ptr }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TestEventListener_ptr {
        this as *mut allocator_TestEventListener_ptr
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TestInfo_ptr { this as *mut allocator_TestInfo_ptr }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TestPartResult { this as *mut allocator_TestPartResult }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TestProperty { this as *mut allocator_TestProperty }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TestSuite_ptr { this as *mut allocator_TestSuite_ptr }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ExpectationBase_ptr {
        this as *mut allocator_ExpectationBase_ptr
    }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_eb02 { this as *mut allocator_eb02 }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_TraceInfo { this as *mut allocator_TraceInfo }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_EditType { this as *mut allocator_EditType }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Global_Context { this as *mut allocator_Global_Context }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_ExpectationBase_ptr {
        this as *const allocator_const_ExpectationBase_ptr
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_path { this as *const allocator_path }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_WasmValue_WasmValue {
        this as *const allocator_pair_WasmValue_WasmValue
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_SetupGlobalTask {
        this as *const allocator_unique_ptr_SetupGlobalTask
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_variant_i32_string {
        this as *const allocator_variant_i32_string
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_variant_WasmValue_PrintSymbol {
        this as *const allocator_variant_WasmValue_PrintSymbol
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_f64 {
        this as *const allocator_vector_f64
    }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_vector_EditType {
        this as *const allocator_vector_EditType
    }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Environment_ptr {
        this as *const allocator_Environment_ptr
    }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TestEventListener_ptr {
        this as *const allocator_TestEventListener_ptr
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TestInfo_ptr {
        this as *const allocator_TestInfo_ptr
    }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TestPartResult {
        this as *const allocator_TestPartResult
    }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TestProperty {
        this as *const allocator_TestProperty
    }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TestSuite_ptr {
        this as *const allocator_TestSuite_ptr
    }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ExpectationBase_ptr {
        this as *const allocator_ExpectationBase_ptr
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_TraceInfo { this as *const allocator_TraceInfo }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_EditType { this as *const allocator_EditType }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Global_Context {
        this as *const allocator_Global_Context
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_Entry { this as *const allocator_Entry }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_V8URLBreakpoint {
        this as *const allocator_V8URLBreakpoint
    }
}

impl __vector_layout_3f63 {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const ExpectationBase { (*this).__begin_ }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const rt::c_void { (*this).__begin_ }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut path { (*this).__begin_ }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_WasmValue_WasmValue { (*this).__begin_ }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut shared_ptr_ExpectationBase { (*this).__begin_ }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask { (*this).__begin_ }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut variant_i32_string { (*this).__begin_ }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol { (*this).__begin_ }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_f64 { (*this).__begin_ }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut vector_EditType { (*this).__begin_ }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut Environment { (*this).__begin_ }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TestEventListener { (*this).__begin_ }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TestInfo { (*this).__begin_ }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TestPartResult { (*this).__begin_ }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TestProperty { (*this).__begin_ }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut TestSuite { (*this).__begin_ }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut ExpectationBase { (*this).__begin_ }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut ParameterizedTestSuiteInfoBase { (*this).__begin_ }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut TraceInfo { (*this).__begin_ }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut EditType { (*this).__begin_ }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Global_Context { (*this).__begin_ }
}

impl __vector_layout_GlobalTraceEntry_813c {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut GlobalTraceEntry { (*this).__begin_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut InstructionStatistics_Entry { (*this).__begin_ }
}

impl __vector_layout_MemoryTraceEntry_2cb3 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut MemoryTraceEntry { (*this).__begin_ }
}

impl __vector_layout_9320 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *const MatcherDescriberInterface { (*this).__begin_ }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const path { (*this).__begin_ }
}

impl __vector_layout_pair_usize_usize_8f97 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_usize_usize { (*this).__begin_ }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut Environment { (*this).__begin_ }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TestEventListener { (*this).__begin_ }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TestInfo { (*this).__begin_ }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const TestPartResult { (*this).__begin_ }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const TestProperty { (*this).__begin_ }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut TestSuite { (*this).__begin_ }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const EditType { (*this).__begin_ }
}

impl __vector_layout_GlobalTraceEntry_813c {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const GlobalTraceEntry { (*this).__begin_ }
}

impl __vector_layout_MemoryTraceEntry_2cb3 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const MemoryTraceEntry { (*this).__begin_ }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const V8URLBreakpoint { (*this).__begin_ }
}

impl __Cr___vector_layout_u16_allocator_u16_7021b {
    #[inline]
    pub unsafe fn __data_const(this: *const Self) -> *const u16 { (*this).__begin_ }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn new___vector_layout_0ef9_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_1827(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn new___vector_layout_fd13_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_5a10(&raw mut (*__other).__begin_, &mut std::ptr::null_mut::<rt::c_void>()),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __Cr___vector_layout_u16_allocator_u16_7021b {
    #[inline]
    pub unsafe fn new___vector_layout_u16_allocator_u16_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_u16_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_GlobalTraceEntry_813c {
    #[inline]
    pub unsafe fn new___vector_layout_GlobalTraceEntry_813c_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_GlobalTraceEntry_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_MemoryTraceEntry_2cb3 {
    #[inline]
    pub unsafe fn new___vector_layout_MemoryTraceEntry_2cb3_ref(__other: *mut Self) -> Self {
        Self {
            __begin_: __exchange_MemoryTraceEntry_ptr_mutrtcvoid(
                &raw mut (*__other).__begin_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size_: __exchange_usize_i32(&raw mut (*__other).__size_, 0),
            __capacity_: __exchange_usize_i32(&raw mut (*__other).__capacity_, 0),
        }
    }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *const ExpectationBase,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut path, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_WasmValue_WasmValue,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut variant_WasmValue_PrintSymbol,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut vector_f64,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut vector_EditType,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut ExpectationBase,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __set_layout(this: *mut Self, __new_begin: *mut EditType, __new_size: usize, __new_capacity: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut V8URLBreakpoint,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const ExpectationBase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const rt::c_void) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut path) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_WasmValue_WasmValue) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut shared_ptr_ExpectationBase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_SetupGlobalTask) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut variant_i32_string) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut variant_WasmValue_PrintSymbol) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_f64) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut vector_EditType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut Environment) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TestEventListener) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TestInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TestPartResult) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TestProperty) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut TestSuite) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut ExpectationBase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut ParameterizedTestSuiteInfoBase) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut TraceInfo) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut EditType) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Global_Context) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut InstructionStatistics_Entry) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_i8_allocator_i8 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<i8>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<i32>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<path>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __Cr___vector_layout_u16_allocator_u16_7021b {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<u16>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_shared_ptr_ExpectationBase_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        swap_usize(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }
}

impl __vector_layout_string_allocator_string {
    #[inline]
    pub unsafe fn __swap(this: *mut Self, __other: *mut Self) {
        swap_string_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
        swap_usize(&raw mut (*this).__capacity_, &raw mut (*__other).__capacity_);
    }
}

impl __vector_layout_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __Cr___vector_layout_u16_allocator_u16_7021b {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_0811) {
        __split_buffer_size_layout_3311::__relocate(
            __buffer as *mut __split_buffer_size_layout_3311,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_path_62d1) {
        __split_buffer_size_layout_61b9::__relocate(
            __buffer as *mut __split_buffer_size_layout_61b9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b02f) {
        __split_buffer_size_layout_4e20::__relocate(
            __buffer as *mut __split_buffer_size_layout_4e20,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_12d3) {
        __split_buffer_size_layout_1cef::__relocate(
            __buffer as *mut __split_buffer_size_layout_1cef,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_9f40) {
        __split_buffer_size_layout_5d90::__relocate(
            __buffer as *mut __split_buffer_size_layout_5d90,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_76a6) {
        __split_buffer_size_layout_6d6d::__relocate(
            __buffer as *mut __split_buffer_size_layout_6d6d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Environment_ptr_971a) {
        __split_buffer_size_layout_7588::__relocate(
            __buffer as *mut __split_buffer_size_layout_7588,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ea67) {
        __split_buffer_size_layout_8acc::__relocate(
            __buffer as *mut __split_buffer_size_layout_8acc,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TestInfo_ptr_630a) {
        __split_buffer_size_layout_7e8f::__relocate(
            __buffer as *mut __split_buffer_size_layout_7e8f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TestPartResult_3a62) {
        __split_buffer_size_layout_b65a::__relocate(
            __buffer as *mut __split_buffer_size_layout_b65a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TestProperty_77d8) {
        __split_buffer_size_layout_8155::__relocate(
            __buffer as *mut __split_buffer_size_layout_8155,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TestSuite_ptr_357c) {
        __split_buffer_size_layout_21e4::__relocate(
            __buffer as *mut __split_buffer_size_layout_21e4,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b10f) {
        __split_buffer_size_layout_ac8c::__relocate(
            __buffer as *mut __split_buffer_size_layout_ac8c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_TraceInfo_ef8f) {
        __split_buffer_size_layout_d2d1::__relocate(
            __buffer as *mut __split_buffer_size_layout_d2d1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_EditType_5ba2) {
        __split_buffer_size_layout_fbce::__relocate(
            __buffer as *mut __split_buffer_size_layout_fbce,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Global_Context_4c27) {
        __split_buffer_size_layout_f5c7::__relocate(
            __buffer as *mut __split_buffer_size_layout_f5c7,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_Entry_2b20) {
        __split_buffer_size_layout_a9dd::__relocate(
            __buffer as *mut __split_buffer_size_layout_a9dd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_V8URLBreakpoint_eb6d) {
        __split_buffer_size_layout_123a::__relocate(
            __buffer as *mut __split_buffer_size_layout_123a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_TestSuite_ptr_357c,
        __pivot: *mut *mut TestSuite,
    ) -> *mut *mut TestSuite {
        let result = __split_buffer_size_layout_21e4::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_21e4,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_9320 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_9320 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_TypeDefinition_c199 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_3f63 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const ExpectationBase { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_const_void_ptr_6d95 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const rt::c_void { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut path { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_67a1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_WasmValue_WasmValue { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_71b6 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut shared_ptr_ExpectationBase {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_0ef9 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_fd13 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut variant_i32_string { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_10d5 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_vector_f64_allocator_vector_f64 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_f64 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_vector_EditType_b2d1 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut vector_EditType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut Environment { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TestEventListener { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TestInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TestPartResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestProperty_a912 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TestProperty { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut TestSuite { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_1546 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut ExpectationBase { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_db6b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut ParameterizedTestSuiteInfoBase {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_TraceInfo_allocator_TraceInfo {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut TraceInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut EditType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Global_Context_b81b {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Global_Context { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_Entry_allocator_Entry {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut InstructionStatistics_Entry {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_path_allocator_path {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const path { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_pair_usize_usize_8f97 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_usize_usize {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_Environment_ptr_8859 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut Environment {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_4809 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut TestEventListener {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_TestInfo_ptr_7931 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut TestInfo { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestPartResult_2622 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const TestPartResult { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TestSuite_ptr_2896 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut TestSuite { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_EditType_allocator_EditType {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const EditType { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_TypeDefinition_c199 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const TypeDefinition { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_V8URLBreakpoint_7452 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const V8URLBreakpoint { (*this).__begin_.add((*this).__size_) }
}

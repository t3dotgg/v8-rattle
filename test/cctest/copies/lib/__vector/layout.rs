//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_profiler::{AllocationProfile_Node, CpuProfileDeoptFrame};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Node_ptr_1afdd, allocator_CpuProfileDeoptFrame, allocator_LocalUnchecked_Object,
};
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_ScriptData, __to_address_ScriptIdAndContext};
use crate::src::copies::lib::__split_buffer::{__split_buffer_Node_ptr_9a6d, __split_buffer_size_layout_c29b};
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166, __vector_layout_13d1, __vector_layout_7dac,
    __vector_layout_CodeEntry_ptr_4619, __vector_layout_ProfileNode_ptr_0432, __vector_layout_aedd,
    __vector_layout_b074,
};
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, ProfileNode};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_ContextId, allocator_DirectHandleUnchecked_FixedArray, allocator_DynamicScriptCompiledEvent,
    allocator_JoinableThread_ptr, allocator_PersistentScriptData, allocator_ScriptData, allocator_ScriptIdAndContext,
    allocator_SymbolVectorElem, allocator_const_RegisterThreadedTest_ptr, allocator_def3, allocator_pair_u32_i32,
    allocator_unique_ptr_ApiTestFuzzer, allocator_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__split_buffer::{
    __split_buffer_1e7e, __split_buffer_2169, __split_buffer_4450, __split_buffer_6716, __split_buffer_ContextId_9cb7,
    __split_buffer_SymbolVectorElem_bf79, __split_buffer_b938, __split_buffer_d084, __split_buffer_fa51,
    __split_buffer_fd9b, __split_buffer_size_layout_04b5, __split_buffer_size_layout_0711,
    __split_buffer_size_layout_0c3b, __split_buffer_size_layout_4536, __split_buffer_size_layout_71aa,
    __split_buffer_size_layout_8108, __split_buffer_size_layout_9ff2, __split_buffer_size_layout_aca2,
    __split_buffer_size_layout_c3e0, __split_buffer_size_layout_ccc5,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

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
pub struct __vector_layout_1010 {
    pub __begin_: *mut DefineNamedOwnICInterceptorConfig,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_f4aa {
    pub __begin_: *mut DynamicScriptCompiledEvent,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_b097 {
    pub __begin_: *mut PersistentScriptData,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_8646 {
    pub __begin_: *mut *const RegisterThreadedTest,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_pair_u32_i32_3cb9 {
    pub __begin_: *mut pair_u32_i32,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4b69 {
    pub __begin_: *mut unique_ptr_MockTraceObject,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_28da {
    pub __begin_: *mut unique_ptr_ApiTestFuzzer,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ScriptData_allocator_ScriptData {
    pub __begin_: *mut StackTrace_ScriptData,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_4c18 {
    pub __begin_: *mut StackTrace_ScriptIdAndContext,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_e3ad {
    pub __begin_: *mut DirectHandleUnchecked_FixedArray,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_SymbolVectorElem_3c05 {
    pub __begin_: *mut RegexParser_SymbolVectorElem,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ca6a {
    pub __begin_: *mut *mut JoinableThread,
    pub __size_: usize,
    pub __capacity_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __vector_layout_ContextId_allocator_ContextId {
    pub __begin_: *mut Recorder_ContextId,
    pub __size_: usize,
    pub __capacity_: usize,
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<DefineNamedOwnICInterceptorConfig>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null_mut::<pair_u32_i32>(), __size_: 0, __capacity_: 0 } }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<unique_ptr_MockTraceObject>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<StackTrace_ScriptData>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<StackTrace_ScriptIdAndContext>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<RegexParser_SymbolVectorElem>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut JoinableThread>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin_: std::ptr::null_mut::<Recorder_ContextId>(), __size_: 0, __capacity_: 0 }
    }
}

impl __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166 {
    #[inline]
    pub unsafe fn new_allocator_Node_ptr_ref(__a: __Cr_allocator_Node_ptr_1afdd) -> Self {
        Self { __begin_: std::ptr::null_mut::<*mut AllocationProfile_Node>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_aedd {
    #[inline]
    pub unsafe fn new_allocator_CpuProfileDeoptFrame_ref(__a: allocator_CpuProfileDeoptFrame) -> Self {
        Self { __begin_: std::ptr::null_mut::<CpuProfileDeoptFrame>(), __size_: 0, __capacity_: 0 }
    }
}

impl __vector_layout_1010 {
    // Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_def3 { this as *mut allocator_def3 }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DynamicScriptCompiledEvent {
        this as *mut allocator_DynamicScriptCompiledEvent
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_PersistentScriptData {
        this as *mut allocator_PersistentScriptData
    }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_const_RegisterThreadedTest_ptr {
        this as *mut allocator_const_RegisterThreadedTest_ptr
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_pair_u32_i32 { this as *mut allocator_pair_u32_i32 }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_MockTraceObject {
        this as *mut allocator_unique_ptr_MockTraceObject
    }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_unique_ptr_ApiTestFuzzer {
        this as *mut allocator_unique_ptr_ApiTestFuzzer
    }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ScriptData { this as *mut allocator_ScriptData }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ScriptIdAndContext {
        this as *mut allocator_ScriptIdAndContext
    }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_DirectHandleUnchecked_FixedArray {
        this as *mut allocator_DirectHandleUnchecked_FixedArray
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_SymbolVectorElem {
        this as *mut allocator_SymbolVectorElem
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_JoinableThread_ptr {
        this as *mut allocator_JoinableThread_ptr
    }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ContextId { this as *mut allocator_ContextId }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_def3 { this as *const allocator_def3 }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DynamicScriptCompiledEvent {
        this as *const allocator_DynamicScriptCompiledEvent
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_PersistentScriptData {
        this as *const allocator_PersistentScriptData
    }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_const_RegisterThreadedTest_ptr {
        this as *const allocator_const_RegisterThreadedTest_ptr
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_pair_u32_i32 {
        this as *const allocator_pair_u32_i32
    }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_MockTraceObject {
        this as *const allocator_unique_ptr_MockTraceObject
    }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_unique_ptr_ApiTestFuzzer {
        this as *const allocator_unique_ptr_ApiTestFuzzer
    }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ScriptData {
        this as *const allocator_ScriptData
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ScriptIdAndContext {
        this as *const allocator_ScriptIdAndContext
    }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_DirectHandleUnchecked_FixedArray {
        this as *const allocator_DirectHandleUnchecked_FixedArray
    }
}

impl __vector_layout_13d1 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_LocalUnchecked_Object {
        this as *const allocator_LocalUnchecked_Object
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_SymbolVectorElem {
        this as *const allocator_SymbolVectorElem
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_JoinableThread_ptr {
        this as *const allocator_JoinableThread_ptr
    }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator_ContextId { this as *const allocator_ContextId }
}

impl __vector_layout_1010 {
    // Returns a pointer to the beginning of the buffer.
    //
    // `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    // is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DefineNamedOwnICInterceptorConfig { (*this).__begin_ }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut DynamicScriptCompiledEvent { (*this).__begin_ }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut PersistentScriptData { (*this).__begin_ }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *const RegisterThreadedTest { (*this).__begin_ }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut pair_u32_i32 { (*this).__begin_ }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_MockTraceObject { (*this).__begin_ }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer { (*this).__begin_ }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut StackTrace_ScriptData { (*this).__begin_ }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut StackTrace_ScriptIdAndContext { (*this).__begin_ }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut RegexParser_SymbolVectorElem { (*this).__begin_ }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut *mut JoinableThread { (*this).__begin_ }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut Recorder_ContextId { (*this).__begin_ }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const pair_u32_i32 { (*this).__begin_ }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const unique_ptr_MockTraceObject { (*this).__begin_ }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const RegexParser_SymbolVectorElem { (*this).__begin_ }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const *mut JoinableThread { (*this).__begin_ }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    // Returns a built-in pointer to the beginning of the buffer.
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut StackTrace_ScriptData { __to_address_ScriptData((*this).__begin_) }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut StackTrace_ScriptIdAndContext {
        __to_address_ScriptIdAndContext((*this).__begin_)
    }
}

impl __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166 {
    #[inline]
    pub unsafe fn __remaining_capacity(this: *const Self) -> usize { (*this).__capacity_.wrapping_sub((*this).__size_) }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut DefineNamedOwnICInterceptorConfig,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut pair_u32_i32,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut AllocationProfile_Node,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut StackTrace_ScriptData,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut StackTrace_ScriptIdAndContext,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_CodeEntry_ptr_4619 {
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut *mut CodeEntry,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__size_ = __new_size;
        (*this).__capacity_ = __new_capacity;
    }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DefineNamedOwnICInterceptorConfig) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DynamicScriptCompiledEvent) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut PersistentScriptData) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *const RegisterThreadedTest) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut pair_u32_i32) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_MockTraceObject) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut unique_ptr_ApiTestFuzzer) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut StackTrace_ScriptData) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut StackTrace_ScriptIdAndContext) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut DirectHandleUnchecked_FixedArray) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut RegexParser_SymbolVectorElem) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut *mut JoinableThread) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut Recorder_ContextId) {
        (*this).__size_ = rt::ptr_diff(__ptr, (*this).__begin_) as usize;
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<StackTrace_ScriptIdAndContext>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_7dac {
    #[inline]
    pub unsafe fn __reset_without_allocator(this: *mut Self) {
        (*this).__begin_ = std::ptr::null_mut::<CodeEntryAndPosition>();
        (*this).__size_ = 0;
        (*this).__capacity_ = 0;
    }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_7dac {
    #[inline]
    pub unsafe fn __move_assign_without_allocator(this: *mut Self, __other: *mut Self) {
        (*this).__begin_ = (*__other).__begin_;
        (*this).__size_ = (*__other).__size_;
        (*this).__capacity_ = (*__other).__capacity_;
        Self::__reset_without_allocator(__other);
    }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_2169) {
        __split_buffer_size_layout_71aa::__relocate(
            __buffer as *mut __split_buffer_size_layout_71aa,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_1e7e) {
        __split_buffer_size_layout_ccc5::__relocate(
            __buffer as *mut __split_buffer_size_layout_ccc5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_b938) {
        __split_buffer_size_layout_8108::__relocate(
            __buffer as *mut __split_buffer_size_layout_8108,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_6716) {
        __split_buffer_size_layout_04b5::__relocate(
            __buffer as *mut __split_buffer_size_layout_04b5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_d084) {
        __split_buffer_size_layout_c3e0::__relocate(
            __buffer as *mut __split_buffer_size_layout_c3e0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_4450) {
        __split_buffer_size_layout_0711::__relocate(
            __buffer as *mut __split_buffer_size_layout_0711,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_13d1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_fa51) {
        __split_buffer_size_layout_aca2::__relocate(
            __buffer as *mut __split_buffer_size_layout_aca2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_SymbolVectorElem_bf79) {
        __split_buffer_size_layout_9ff2::__relocate(
            __buffer as *mut __split_buffer_size_layout_9ff2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_fd9b) {
        __split_buffer_size_layout_0c3b::__relocate(
            __buffer as *mut __split_buffer_size_layout_0c3b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut __split_buffer_ContextId_9cb7) {
        __split_buffer_size_layout_4536::__relocate(
            __buffer as *mut __split_buffer_size_layout_4536,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __buffer: *mut __split_buffer_Node_ptr_9a6d,
        __pivot: *mut *mut AllocationProfile_Node,
    ) -> *mut *mut AllocationProfile_Node {
        let result = __split_buffer_size_layout_c29b::__relocate_with_pivot(
            __buffer as *mut __split_buffer_size_layout_c29b,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size_ }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity_ }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_13d1 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}

impl __vector_layout_1010 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DefineNamedOwnICInterceptorConfig {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_f4aa {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DynamicScriptCompiledEvent {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_b097 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut PersistentScriptData { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_8646 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *const RegisterThreadedTest {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut pair_u32_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4b69 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_MockTraceObject {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_28da {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ScriptData_allocator_ScriptData {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut StackTrace_ScriptData { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_4c18 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut StackTrace_ScriptIdAndContext {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_e3ad {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut DirectHandleUnchecked_FixedArray {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_SymbolVectorElem_3c05 {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut RegexParser_SymbolVectorElem {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut *mut JoinableThread { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_ContextId_allocator_ContextId {
    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut Recorder_ContextId { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_pair_u32_i32_3cb9 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const pair_u32_i32 { (*this).__begin_.add((*this).__size_) }
}

impl __vector_layout_b074 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const EntrySourceLocation {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ProfileNode_ptr_0432 {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut ProfileNode {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __vector_layout_ca6a {
    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const *mut JoinableThread {
        (*this).__begin_.add((*this).__size_)
    }
}

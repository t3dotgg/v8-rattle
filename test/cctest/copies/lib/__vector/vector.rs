//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{LocalUnchecked_Context, LocalUnchecked_Object, Local_ArrayBuffer, Local_Object};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object};
use crate::include::v8_profiler::{AllocationProfile_Node, CpuProfileDeoptFrame, CpuProfileDeoptInfo, CpuProfileNode};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::copy::__copy_1205;
use crate::src::copies::lib::__algorithm::move_backward::move_backward_Node_ptr_ptr_Node_ptr_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Node_ptr_ptr_5c006, __Cr___wrap_iter_const_Node_ptr_ptr_e16e5, __wrap_iter_Allocation_ptr,
    __wrap_iter_Sample_ptr,
};
use crate::src::copies::lib::__memory::allocate_at_least::{__allocate_at_least_4722, __allocate_at_least_c357};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Node_ptr_39c0b, allocator_traits_2343,
    allocator_traits_allocator_CodeEntryAndPosition, allocator_traits_allocator_CpuProfileDeoptFrame,
    allocator_traits_allocator_Global_ArrayBuffer, allocator_traits_allocator_Global_Object,
    allocator_traits_allocator_Handle_JSObject, allocator_traits_allocator_LocalUnchecked_Object,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b, __to_address_Global_ArrayBuffer, __to_address_Global_Object,
    __to_address_Handle_JSObject, __to_address_ScriptData, __to_address_ScriptIdAndContext,
    __to_address_const_CpuProfileNode_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_64a1, __split_buffer_97bf, __split_buffer_Global_Object_db72, __split_buffer_Handle_JSObject_5c26,
    __split_buffer_Node_ptr_9a6d, __split_buffer_size_layout_7102, __split_buffer_size_layout_86cf,
    __split_buffer_size_layout_ca5e, __split_buffer_size_layout_f782,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_ca28a,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_69de9,
};
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166, __vector_layout_13d1, __vector_layout_7dac,
    __vector_layout_8254, __vector_layout_9116, __vector_layout_Allocation_allocator_Allocation,
    __vector_layout_CodeEntry_ptr_4619, __vector_layout_Global_Object_2e10, __vector_layout_Handle_JSObject_ae24,
    __vector_layout_ProfileNode_ptr_0432, __vector_layout_Sample_allocator_Sample, __vector_layout_aedd,
    __vector_layout_b074, __vector_layout_b2b2, __vector_layout_fd44,
};
use crate::src::copies::lib::__vector::vector::{
    ProfileStackTrace, __Cr_vector_Node_ptr_71f02, __Cr_vector_Node_ptr__ConstructTransaction_5d2b7,
    __Cr_vector_Node_ptr___destroy_vector_42e7e, vector_Allocation, vector_CodeEntry_ptr,
    vector_CodeEntry_ptr__ConstructTransaction, vector_CodeEntry_ptr___destroy_vector, vector_CpuProfileDeoptFrame,
    vector_CpuProfileDeoptFrame___destroy_vector, vector_CpuProfileDeoptInfo, vector_EntrySourceLocation,
    vector_Global_ArrayBuffer, vector_Global_ArrayBuffer__ConstructTransaction, vector_Global_Object,
    vector_Global_Object__ConstructTransaction, vector_Handle_JSObject, vector_Handle_JSObject__ConstructTransaction,
    vector_LocalUnchecked_Context, vector_LocalUnchecked_Object, vector_ProfileNode_ptr, vector_Sample,
    vector_const_CpuProfileNode_ptr, vector_const_CpuProfileNode_ptr__ConstructTransaction, vector_unique_ptr_Task,
};
use crate::src::handles::handles::{Handle_JSObject, Handle_Name};
use crate::src::profiler::heap_snapshot_generator::{EntrySourceLocation, HeapEntry};
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition, ProfileNode};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__algorithm::copy::__copy_36e3;
use crate::test_::cctest::copies::lib::__algorithm::copy_n::{__copy_n_589a, __copy_n_c277, __copy_n_fc9e};
use crate::test_::cctest::copies::lib::__iterator::distance::{
    distance_CodeEntry_ptr_ptr, distance___wrap_iter_Node_ptr_ptr, distance_const_CodeEntryAndPosition_ptr,
    distance_const_ScriptIdAndContext_ptr,
};
use crate::test_::cctest::copies::lib::__iterator::next::next___wrap_iter_Node_ptr_ptr_0;
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_2bec, __wrap_iter_39cc, __wrap_iter_ContextId_ptr, __wrap_iter_DynamicScriptCompiledEvent_ptr,
    __wrap_iter_JoinableThread_ptr_ptr, __wrap_iter_PersistentScriptData_ptr, __wrap_iter_RegisterThreadedTest_ptr_ptr,
    __wrap_iter_SymbolVectorElem_ptr, __wrap_iter_const_EntrySourceLocation_ptr,
    __wrap_iter_const_JoinableThread_ptr_ptr, __wrap_iter_const_ProfileNode_ptr_ptr,
    __wrap_iter_const_pair_u32_i32_ptr, __wrap_iter_unique_ptr_ApiTestFuzzer_ptr,
    __wrap_iter_unique_ptr_MockTraceObject_ptr, op_sub_Node_ptr_ptr___wrap_iter_const_Node_ptr_ptr_ref,
};
use crate::test_::cctest::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_2cf0, __allocate_at_least_3ffa, __allocate_at_least_474f, __allocate_at_least_9dd7,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_0258, allocator_traits_0d32, allocator_traits_6866, allocator_traits_79f1, allocator_traits_97ac,
    allocator_traits_allocator_ContextId, allocator_traits_allocator_JoinableThread_ptr,
    allocator_traits_allocator_PersistentScriptData, allocator_traits_allocator_ScriptData,
    allocator_traits_allocator_ScriptIdAndContext, allocator_traits_allocator_SymbolVectorElem,
    allocator_traits_allocator_pair_u32_i32, allocator_traits_b0ba,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __to_address_977c, __to_address_ContextId, __to_address_DirectHandleUnchecked_FixedArray,
    __to_address_DynamicScriptCompiledEvent, __to_address_JoinableThread_ptr, __to_address_LocalUnchecked_Object,
    __to_address_PersistentScriptData, __to_address_SymbolVectorElem, __to_address_const_RegisterThreadedTest_ptr,
    __to_address_unique_ptr_ApiTestFuzzer, __to_address_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_4384, __uninitialized_allocator_copy_6f6d, __uninitialized_allocator_copy_7563,
    __uninitialized_allocator_copy_a1bd, __uninitialized_allocator_copy_a4ca, __uninitialized_allocator_copy_a5ba,
    __uninitialized_allocator_copy_f89c,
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
use crate::test_::cctest::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_043f6,
    __Cr___exception_guard_noexceptions___destroy_vector_75609,
    __Cr___exception_guard_noexceptions___destroy_vector_a0ef4,
    __Cr___exception_guard_noexceptions___destroy_vector_a70e9,
    __Cr___exception_guard_noexceptions___destroy_vector_e7da2,
    __Cr___exception_guard_noexceptions___destroy_vector_eae9c,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_11dfc,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_429b2,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53a23,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6f435,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_99216,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ff5ee,
};
use crate::test_::cctest::copies::lib::__vector::layout::{
    __vector_layout_1010, __vector_layout_28da, __vector_layout_4b69, __vector_layout_4c18, __vector_layout_8646,
    __vector_layout_ContextId_allocator_ContextId, __vector_layout_ScriptData_allocator_ScriptData,
    __vector_layout_SymbolVectorElem_3c05, __vector_layout_b097, __vector_layout_ca6a, __vector_layout_e3ad,
    __vector_layout_f4aa, __vector_layout_pair_u32_i32_3cb9,
};
use crate::test_::cctest::copies::lib::initializer_list::{
    initializer_list_CodeEntryAndPosition, initializer_list_CodeEntry_ptr, initializer_list_ScriptIdAndContext,
    initializer_list_e826, initializer_list_pair_u32_i32,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;
use crate::test_::shared::copies::lib::__iterator::wrap_iter::__wrap_iter_Chunk_ptr;
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Handle_Name;
use crate::test_::shared::copies::lib::__memory::pointer_traits::__to_address_Handle_Name;
use crate::test_::shared::copies::lib::__split_buffer::{__split_buffer_Handle_Name_3a6a, __split_buffer_size_layout_beca};
use crate::test_::shared::copies::lib::__vector::layout::{
    __vector_layout_Chunk_allocator_Chunk, __vector_layout_Handle_Name_fedb, __vector_layout_HeapEntry_ptr_2de6,
};
use crate::test_::shared::copies::lib::__vector::vector::{
    vector_Chunk, vector_Handle_Name, vector_Handle_Name__ConstructTransaction, vector_HeapEntry_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_4d61 {
    pub __layout_: __vector_layout_1010,
}

impl rt::Destroy for vector_4d61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4d61) { vector_4d61::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DynamicScriptCompiledEvent {
    pub __layout_: __vector_layout_f4aa,
}

impl rt::Destroy for vector_DynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DynamicScriptCompiledEvent) { vector_DynamicScriptCompiledEvent::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_PersistentScriptData {
    pub __layout_: __vector_layout_b097,
}

impl rt::Destroy for vector_PersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PersistentScriptData) { vector_PersistentScriptData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_RegisterThreadedTest_ptr {
    pub __layout_: __vector_layout_8646,
}

impl rt::Destroy for vector_const_RegisterThreadedTest_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_RegisterThreadedTest_ptr) {
        vector_const_RegisterThreadedTest_ptr::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_u32_i32 {
    pub __layout_: __vector_layout_pair_u32_i32_3cb9,
}

impl rt::Destroy for vector_pair_u32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_i32) { vector_pair_u32_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_MockTraceObject {
    pub __layout_: __vector_layout_4b69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ApiTestFuzzer {
    pub __layout_: __vector_layout_28da,
}

impl rt::Destroy for vector_unique_ptr_ApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ApiTestFuzzer) { vector_unique_ptr_ApiTestFuzzer::dtor(this) }
}

impl rt::Destroy for __Cr_vector_Node_ptr_71f02 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Node_ptr_71f02) { __Cr_vector_Node_ptr_71f02::dtor(this) }
}

impl rt::Destroy for vector_Global_ArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_ArrayBuffer) { vector_Global_ArrayBuffer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptData {
    pub __layout_: __vector_layout_ScriptData_allocator_ScriptData,
}

impl rt::Destroy for vector_ScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptData) { vector_ScriptData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptIdAndContext {
    pub __layout_: __vector_layout_4c18,
}

impl rt::Destroy for vector_ScriptIdAndContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptIdAndContext) { vector_ScriptIdAndContext::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_FixedArray {
    pub __layout_: __vector_layout_e3ad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SymbolVectorElem {
    pub __layout_: __vector_layout_SymbolVectorElem_3c05,
}

impl rt::Destroy for vector_SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SymbolVectorElem) { vector_SymbolVectorElem::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_JoinableThread_ptr {
    pub __layout_: __vector_layout_ca6a,
}

impl rt::Destroy for vector_JoinableThread_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JoinableThread_ptr) { vector_JoinableThread_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ContextId {
    pub __layout_: __vector_layout_ContextId_allocator_ContextId,
}

impl rt::Destroy for vector_ContextId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ContextId) { vector_ContextId::dtor(this) }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_4b69::new() } }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_SymbolVectorElem_3c05::new() } }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_ca6a::new() } }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_ContextId_allocator_ContextId::new() } }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_ScriptData_allocator_ScriptData::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_e7da2);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6f435(
            &raw mut guard,
            vector_ScriptData___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_e7da2::__complete(&raw mut guard);
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_4c18::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_75609);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_11dfc(
            &raw mut guard,
            vector_ScriptIdAndContext___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_75609::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn ctor_ScriptIdAndContext_ref(this: *mut Self, __n: usize, __x: *const StackTrace_ScriptIdAndContext) {
        (*this).__layout_ = __vector_layout_4c18::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_75609);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_11dfc(
            &raw mut guard,
            vector_ScriptIdAndContext___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_ScriptIdAndContext_ref(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_75609::__complete(&raw mut guard);
    }
}

impl vector_CodeEntry_ptr {
    #[inline]
    pub unsafe fn ctor_CodeEntry_ptr_ptr_0(this: *mut Self, __first: *mut *mut CodeEntry, __last: *mut *mut CodeEntry) {
        (*this).__layout_ = __vector_layout_CodeEntry_ptr_4619::new();
        let n = distance_CodeEntry_ptr_ptr(__first, __last) as usize;
        Self::__init_with_size_099b(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_4d61___destroy_vector {
    pub __vec_: *mut vector_4d61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DynamicScriptCompiledEvent___destroy_vector {
    pub __vec_: *mut vector_DynamicScriptCompiledEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_PersistentScriptData___destroy_vector {
    pub __vec_: *mut vector_PersistentScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_RegisterThreadedTest_ptr___destroy_vector {
    pub __vec_: *mut vector_const_RegisterThreadedTest_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_u32_i32___destroy_vector {
    pub __vec_: *mut vector_pair_u32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_MockTraceObject___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_MockTraceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ApiTestFuzzer___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_ApiTestFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptData___destroy_vector {
    pub __vec_: *mut vector_ScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptIdAndContext___destroy_vector {
    pub __vec_: *mut vector_ScriptIdAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SymbolVectorElem___destroy_vector {
    pub __vec_: *mut vector_SymbolVectorElem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_JoinableThread_ptr___destroy_vector {
    pub __vec_: *mut vector_JoinableThread_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ContextId___destroy_vector {
    pub __vec_: *mut vector_ContextId,
}

impl vector_4d61___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_4d61) -> Self { Self { __vec_: __vec } }
}

impl vector_DynamicScriptCompiledEvent___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_DynamicScriptCompiledEvent) -> Self { Self { __vec_: __vec } }
}

impl vector_PersistentScriptData___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_PersistentScriptData) -> Self { Self { __vec_: __vec } }
}

impl vector_const_RegisterThreadedTest_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_const_RegisterThreadedTest_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_pair_u32_i32___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_pair_u32_i32) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_MockTraceObject___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_MockTraceObject) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_ApiTestFuzzer___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_ApiTestFuzzer) -> Self { Self { __vec_: __vec } }
}

impl vector_ScriptData___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ScriptData) -> Self { Self { __vec_: __vec } }
}

impl vector_ScriptIdAndContext___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ScriptIdAndContext) -> Self { Self { __vec_: __vec } }
}

impl vector_SymbolVectorElem___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_SymbolVectorElem) -> Self { Self { __vec_: __vec } }
}

impl vector_JoinableThread_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_JoinableThread_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_ContextId___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ContextId) -> Self { Self { __vec_: __vec } }
}

impl vector_4d61___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_1010::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_4d61::clear((*this).__vec_);
            allocator_traits_b0ba::deallocate(
                __vector_layout_1010::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1010::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_4d61::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_DynamicScriptCompiledEvent___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_f4aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_DynamicScriptCompiledEvent::clear((*this).__vec_);
            allocator_traits_6866::deallocate(
                __vector_layout_f4aa::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f4aa::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_DynamicScriptCompiledEvent::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_PersistentScriptData___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_b097::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_PersistentScriptData::clear((*this).__vec_);
            allocator_traits_allocator_PersistentScriptData::deallocate(
                __vector_layout_b097::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_b097::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_PersistentScriptData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_const_RegisterThreadedTest_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_8646::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_const_RegisterThreadedTest_ptr::clear((*this).__vec_);
            allocator_traits_79f1::deallocate(
                __vector_layout_8646::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_8646::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_const_RegisterThreadedTest_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_u32_i32___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_pair_u32_i32_3cb9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_u32_i32::clear((*this).__vec_);
            allocator_traits_allocator_pair_u32_i32::deallocate(
                __vector_layout_pair_u32_i32_3cb9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_pair_u32_i32_3cb9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_u32_i32::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_MockTraceObject___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_4b69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_MockTraceObject::clear((*this).__vec_);
            allocator_traits_0d32::deallocate(
                __vector_layout_4b69::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4b69::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_MockTraceObject::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_ApiTestFuzzer___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_28da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_ApiTestFuzzer::clear((*this).__vec_);
            allocator_traits_0258::deallocate(
                __vector_layout_28da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_28da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_ApiTestFuzzer::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ScriptData___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_ScriptData_allocator_ScriptData::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_ScriptData::clear((*this).__vec_);
            allocator_traits_allocator_ScriptData::deallocate(
                __vector_layout_ScriptData_allocator_ScriptData::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ScriptData_allocator_ScriptData::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ScriptData::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ScriptIdAndContext___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_4c18::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ScriptIdAndContext::clear((*this).__vec_);
            allocator_traits_allocator_ScriptIdAndContext::deallocate(
                __vector_layout_4c18::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4c18::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ScriptIdAndContext::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_SymbolVectorElem___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_SymbolVectorElem::clear((*this).__vec_);
            allocator_traits_allocator_SymbolVectorElem::deallocate(
                __vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_SymbolVectorElem::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_JoinableThread_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_ca6a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_JoinableThread_ptr::clear((*this).__vec_);
            allocator_traits_allocator_JoinableThread_ptr::deallocate(
                __vector_layout_ca6a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ca6a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_JoinableThread_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ContextId___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_ContextId_allocator_ContextId::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ContextId::clear((*this).__vec_);
            allocator_traits_allocator_ContextId::deallocate(
                __vector_layout_ContextId_allocator_ContextId::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ContextId_allocator_ContextId::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ContextId::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_4d61___destroy_vector::call(&mut vector_4d61___destroy_vector::new(this));
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DynamicScriptCompiledEvent___destroy_vector::call(
            &mut vector_DynamicScriptCompiledEvent___destroy_vector::new(this),
        );
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_PersistentScriptData___destroy_vector::call(&mut vector_PersistentScriptData___destroy_vector::new(
            this,
        ));
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_RegisterThreadedTest_ptr___destroy_vector::call(
            &mut vector_const_RegisterThreadedTest_ptr___destroy_vector::new(this),
        );
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_u32_i32___destroy_vector::call(&mut vector_pair_u32_i32___destroy_vector::new(this));
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_MockTraceObject___destroy_vector::call(
            &mut vector_unique_ptr_MockTraceObject___destroy_vector::new(this),
        );
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_ApiTestFuzzer___destroy_vector::call(
            &mut vector_unique_ptr_ApiTestFuzzer___destroy_vector::new(this),
        );
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ScriptData___destroy_vector::call(&mut vector_ScriptData___destroy_vector::new(this));
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ScriptIdAndContext___destroy_vector::call(&mut vector_ScriptIdAndContext___destroy_vector::new(this));
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SymbolVectorElem___destroy_vector::call(&mut vector_SymbolVectorElem___destroy_vector::new(this));
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JoinableThread_ptr___destroy_vector::call(&mut vector_JoinableThread_ptr___destroy_vector::new(this));
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ContextId___destroy_vector::call(&mut vector_ContextId___destroy_vector::new(this));
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::new_allocator_Node_ptr_ref(
            __Cr_allocator_traits_allocator_Node_ptr_39c0b::select_on_container_copy_construction_allocator_Node_ptr_0(
                *__Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_b2ed(
            this,
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__begin_ptr_const(&raw const (*__x).__layout_),
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_CpuProfileDeoptFrame {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_aedd::new_allocator_CpuProfileDeoptFrame_ref(allocator_traits_allocator_CpuProfileDeoptFrame::select_on_container_copy_construction_allocator_CpuProfileDeoptFrame_0(*__vector_layout_aedd::__alloc_const(&raw const (*__x).__layout_)));
        Self::__init_with_size_e7c8(
            this,
            __vector_layout_aedd::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_aedd::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_e826) {
        (*this).__layout_ = __vector_layout_1010::new();
        Self::__init_with_size_c248(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_pair_u32_i32) {
        (*this).__layout_ = __vector_layout_pair_u32_i32_3cb9::new();
        Self::__init_with_size_e79a(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_CodeEntry_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_CodeEntry_ptr) {
        (*this).__layout_ = __vector_layout_CodeEntry_ptr_4619::new();
        Self::__init_with_size_5b19(this, __il.begin(), __il.end(), __il.size());
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn ctor_initializer_list_CodeEntryAndPosition(
        this: *mut Self,
        __il: initializer_list_CodeEntryAndPosition,
    ) {
        (*this).__layout_ = __vector_layout_7dac::new();
        Self::__init_with_size_285d(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn op_assign_initializer_list_ScriptIdAndContext(
        this: *mut Self,
        __il: initializer_list_ScriptIdAndContext,
    ) -> *mut Self {
        Self::assign_const_ScriptIdAndContext_ptr_0(this, __il.begin(), __il.end());
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __Cr_op_assign_ProfileStackTrace_ref_2e0d5(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn assign_const_ScriptIdAndContext_ptr_0(
        this: *mut Self,
        __first: *const StackTrace_ScriptIdAndContext,
        __last: *const StackTrace_ScriptIdAndContext,
    ) {
        Self::__assign_with_size_d522(this, __first, __last, distance_const_ScriptIdAndContext_ptr(__first, __last));
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn assign_const_CodeEntryAndPosition_ptr_0(
        this: *mut Self,
        __first: *const CodeEntryAndPosition,
        __last: *const CodeEntryAndPosition,
    ) {
        Self::__assign_with_size_57c7(this, __first, __last, distance_const_CodeEntryAndPosition_ptr(__first, __last));
    }
}

impl vector_4d61 {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_39cc {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_9197(__vector_layout_1010::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_ApiTestFuzzer_ptr_0(__vector_layout_28da::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Allocation {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Allocation_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Allocation_ptr_0(
                __vector_layout_Allocation_allocator_Allocation::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Node_ptr_ptr_0(
                __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_Sample {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Sample_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Sample_ptr_0(__vector_layout_Sample_allocator_Sample::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Chunk {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Chunk_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Chunk_ptr_0(__vector_layout_Chunk_allocator_Chunk::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_SymbolVectorElem_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_SymbolVectorElem_ptr_0(
                __vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_ContextId_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ContextId_ptr_0(
                __vector_layout_ContextId_allocator_ContextId::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_pair_u32_i32_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_const_pair_u32_i32_ptr_0(
                __vector_layout_pair_u32_i32_3cb9::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_EntrySourceLocation {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_EntrySourceLocation_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_EntrySourceLocation_ptr_0(__vector_layout_b074::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_ProfileNode_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_ProfileNode_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_ProfileNode_ptr_ptr_0(
                __vector_layout_ProfileNode_ptr_0432::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_JoinableThread_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_JoinableThread_ptr_ptr_0(__vector_layout_ca6a::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_39cc {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_9197(__vector_layout_1010::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_DynamicScriptCompiledEvent_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_DynamicScriptCompiledEvent_ptr_0(__vector_layout_f4aa::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_PersistentScriptData_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_PersistentScriptData_ptr_0(__vector_layout_b097::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_RegisterThreadedTest_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_RegisterThreadedTest_ptr_ptr_0(__vector_layout_8646::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_MockTraceObject_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_MockTraceObject_ptr_0(__vector_layout_4b69::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_ApiTestFuzzer_ptr_0(__vector_layout_28da::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_2bec {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_86b7(__vector_layout_e3ad::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_SymbolVectorElem_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_SymbolVectorElem_ptr_0(__vector_layout_SymbolVectorElem_3c05::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_JoinableThread_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_JoinableThread_ptr_ptr_0(__vector_layout_ca6a::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_ContextId_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ContextId_ptr_0(__vector_layout_ContextId_allocator_ContextId::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter_const_pair_u32_i32_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_const_pair_u32_i32_ptr_0(
                __vector_layout_pair_u32_i32_3cb9::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_EntrySourceLocation {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_EntrySourceLocation_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_EntrySourceLocation_ptr_0(__vector_layout_b074::__end_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_ProfileNode_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_ProfileNode_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_ProfileNode_ptr_ptr_0(
                __vector_layout_ProfileNode_ptr_0432::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_JoinableThread_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_JoinableThread_ptr_ptr_0(__vector_layout_ca6a::__end_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_4d61 {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_1010::__size(&raw const (*this).__layout_) }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_f4aa::__size(&raw const (*this).__layout_) }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_b097::__size(&raw const (*this).__layout_) }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_8646::__size(&raw const (*this).__layout_) }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_pair_u32_i32_3cb9::__size(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_4b69::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_28da::__size(&raw const (*this).__layout_) }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_ScriptData_allocator_ScriptData::__size(&raw const (*this).__layout_)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_4c18::__size(&raw const (*this).__layout_) }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_e3ad::__size(&raw const (*this).__layout_) }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_SymbolVectorElem_3c05::__size(&raw const (*this).__layout_)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_ca6a::__size(&raw const (*this).__layout_) }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_ContextId_allocator_ContextId::__size(&raw const (*this).__layout_)
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_1010::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_f4aa::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_b097::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_8646::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_pair_u32_i32_3cb9::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_4b69::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_28da::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_ScriptData_allocator_ScriptData::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_4c18::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_e3ad::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_SymbolVectorElem_3c05::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_ca6a::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_ContextId_allocator_ContextId::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_f4aa::__empty(&raw const (*this).__layout_) }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_b097::__empty(&raw const (*this).__layout_) }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_8646::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_4b69::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_28da::__empty(&raw const (*this).__layout_) }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_e3ad::__empty(&raw const (*this).__layout_) }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_13d1::__empty(&raw const (*this).__layout_) }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_SymbolVectorElem_3c05::__empty(&raw const (*this).__layout_)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_ca6a::__empty(&raw const (*this).__layout_) }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_ContextId_allocator_ContextId::__empty(&raw const (*this).__layout_)
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_b0ba::max_size_de5c(*__vector_layout_1010::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_6866::max_size_ea0b(*__vector_layout_f4aa::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_PersistentScriptData::max_size_allocator_PersistentScriptData_0(
            *__vector_layout_b097::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_79f1::max_size_70f6(*__vector_layout_8646::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_pair_u32_i32::max_size_allocator_pair_u32_i32_0(
            *__vector_layout_pair_u32_i32_3cb9::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_0d32::max_size_3dc9(*__vector_layout_4b69::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_0258::max_size_d228(*__vector_layout_28da::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ScriptData::max_size_allocator_ScriptData_0(
            *__vector_layout_ScriptData_allocator_ScriptData::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ScriptIdAndContext::max_size_allocator_ScriptIdAndContext_0(
            *__vector_layout_4c18::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_97ac::max_size_43e2(*__vector_layout_e3ad::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_LocalUnchecked_Object::max_size_1eab(*__vector_layout_13d1::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_SymbolVectorElem::max_size_allocator_SymbolVectorElem_0(
            *__vector_layout_SymbolVectorElem_3c05::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_JoinableThread_ptr::max_size_allocator_JoinableThread_ptr_0(
            *__vector_layout_ca6a::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ContextId::max_size_allocator_ContextId_0(
            *__vector_layout_ContextId_allocator_ContextId::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_DynamicScriptCompiledEvent {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut DynamicScriptCompiledEvent {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_f4aa::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut PersistentScriptData {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_b097::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *const RegisterThreadedTest {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_8646::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut unique_ptr_ApiTestFuzzer {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_28da::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut StackTrace_ScriptIdAndContext {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_LocalUnchecked_Context {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut LocalUnchecked_Context {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_b2b2::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const CpuProfileDeoptInfo {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_8254::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const RegexParser_SymbolVectorElem {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_SymbolVectorElem_3c05::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const unique_ptr_MockTraceObject {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_4b69::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut DynamicScriptCompiledEvent {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut PersistentScriptData {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *const RegisterThreadedTest {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_MockTraceObject {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_ApiTestFuzzer {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut DirectHandleUnchecked_FixedArray {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut LocalUnchecked_Object {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut RegexParser_SymbolVectorElem {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut JoinableThread {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Recorder_ContextId {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_ProfileNode_ptr {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const *mut ProfileNode {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_const(this).op_index(-1)
    }
}

impl vector_ScriptData {
    //
    // [vector.data], data access
    //
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut StackTrace_ScriptData {
        __vector_layout_ScriptData_allocator_ScriptData::__data(&raw mut (*this).__layout_)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut StackTrace_ScriptIdAndContext {
        __vector_layout_4c18::__data(&raw mut (*this).__layout_)
    }
}

impl vector_Handle_JSObject {
    #[inline]
    pub unsafe fn __Cr_push_back_Handle_JSObject_ref_366b1(this: *mut Self, __x: *const Handle_JSObject) {
        Self::emplace_back_Handle_JSObject_ref(this, __x);
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __Cr_push_back_Handle_Name_ref_937fe(this: *mut Self, __x: *const Handle_Name) {
        Self::emplace_back_Handle_Name_ref(this, __x);
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut DynamicScriptCompiledEvent) {
        Self::emplace_back_DynamicScriptCompiledEvent(this, __x);
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut PersistentScriptData) {
        Self::emplace_back_PersistentScriptData(this, __x);
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *const RegisterThreadedTest) {
        Self::emplace_back_const_RegisterThreadedTest_ptr(this, __x);
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *const CpuProfileNode) {
        Self::emplace_back_const_CpuProfileNode_ptr(this, __x);
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_MockTraceObject) {
        Self::emplace_back_unique_ptr_MockTraceObject(this, __x);
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_ApiTestFuzzer) {
        Self::emplace_back_unique_ptr_ApiTestFuzzer(this, __x);
    }
}

impl vector_unique_ptr_Task {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut __Cr_unique_ptr_Task_abff1) {
        Self::emplace_back_unique_ptr_Task(this, __x);
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut DirectHandleUnchecked_FixedArray) {
        Self::emplace_back_DirectHandleUnchecked_FixedArray(this, __x);
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut LocalUnchecked_Object) {
        Self::emplace_back_LocalUnchecked_Object(this, __x);
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *mut JoinableThread) {
        Self::emplace_back_JoinableThread_ptr(this, __x);
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut Recorder_ContextId) { Self::emplace_back_ContextId(this, __x); }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_DynamicScriptCompiledEvent(
        this: *mut Self,
        __args: *mut DynamicScriptCompiledEvent,
    ) {
        let mut tx = vector_DynamicScriptCompiledEvent__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_6866::construct_ecf2(
            *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
            __to_address_DynamicScriptCompiledEvent(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_PersistentScriptData(
        this: *mut Self,
        __args: *mut PersistentScriptData,
    ) {
        let mut tx = vector_PersistentScriptData__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_PersistentScriptData::construct_2897(
            *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
            __to_address_PersistentScriptData(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_const_RegisterThreadedTest_ptr(
        this: *mut Self,
        __args: *mut *const RegisterThreadedTest,
    ) {
        let mut tx = vector_const_RegisterThreadedTest_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_79f1::construct_e20b(
            *__vector_layout_8646::__alloc(&raw mut (*this).__layout_),
            __to_address_const_RegisterThreadedTest_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_const_CpuProfileNode_ptr(
        this: *mut Self,
        __args: *mut *const CpuProfileNode,
    ) {
        let mut tx = vector_const_CpuProfileNode_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_2343::construct_bc0a(
            *__vector_layout_9116::__alloc(&raw mut (*this).__layout_),
            __to_address_const_CpuProfileNode_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_MockTraceObject(
        this: *mut Self,
        __args: *mut unique_ptr_MockTraceObject,
    ) {
        let mut tx = vector_unique_ptr_MockTraceObject__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_0d32::construct_90c5(
            *__vector_layout_4b69::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_MockTraceObject(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_ApiTestFuzzer(
        this: *mut Self,
        __args: *mut unique_ptr_ApiTestFuzzer,
    ) {
        let mut tx = vector_unique_ptr_ApiTestFuzzer__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_0258::construct_a2a1(
            *__vector_layout_28da::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_ApiTestFuzzer(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_7a7a(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) {
        let mut tx = vector_Global_ArrayBuffer__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Global_ArrayBuffer::construct_3077(
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_ArrayBuffer(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_Object {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Global_Object(this: *mut Self, __args: *mut Global_Object) {
        let mut tx = vector_Global_Object__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Global_Object::construct_Global_Object_Global_Object_0(
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_Object(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_ref_Local_Object_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Object,
    ) {
        let mut tx = vector_Global_Object__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Global_Object::construct_Global_Object_49e1(
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_Object(tx.__pos_),
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_DirectHandleUnchecked_FixedArray(
        this: *mut Self,
        __args: *mut DirectHandleUnchecked_FixedArray,
    ) {
        let mut tx = vector_DirectHandleUnchecked_FixedArray__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_97ac::construct_4199(
            *__vector_layout_e3ad::__alloc(&raw mut (*this).__layout_),
            __to_address_DirectHandleUnchecked_FixedArray(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Handle_JSObject {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Handle_JSObject_ref(this: *mut Self, __args: *const Handle_JSObject) {
        let mut tx = vector_Handle_JSObject__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Handle_JSObject::construct_Handle_JSObject_eb56(
            *__vector_layout_Handle_JSObject_ae24::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_JSObject(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Handle_Name_ref(this: *mut Self, __args: *const Handle_Name) {
        let mut tx = vector_Handle_Name__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Handle_Name::construct_Handle_Name_Handle_Name_ref_0(
            *__vector_layout_Handle_Name_fedb::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_Name(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_LocalUnchecked_Object(
        this: *mut Self,
        __args: *mut LocalUnchecked_Object,
    ) {
        let mut tx = vector_LocalUnchecked_Object__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_LocalUnchecked_Object::construct_ecf7(
            *__vector_layout_13d1::__alloc(&raw mut (*this).__layout_),
            __to_address_LocalUnchecked_Object(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_bool_string_ref(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const string,
    ) {
        let mut tx = vector_SymbolVectorElem__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_SymbolVectorElem::construct_SymbolVectorElem_0ed8(
            *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
            __to_address_SymbolVectorElem(tx.__pos_),
            *__args,
            __args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_JoinableThread_ptr(this: *mut Self, __args: *mut *mut JoinableThread) {
        let mut tx = vector_JoinableThread_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_JoinableThread_ptr::construct_d5ad(
            *__vector_layout_ca6a::__alloc(&raw mut (*this).__layout_),
            __to_address_JoinableThread_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ContextId(this: *mut Self, __args: *mut Recorder_ContextId) {
        let mut tx = vector_ContextId__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_ContextId::construct_ContextId_ContextId_0(
            *__vector_layout_ContextId_allocator_ContextId::__alloc(&raw mut (*this).__layout_),
            __to_address_ContextId(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_9116::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(
            this,
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_HeapEntry_ptr_2de6::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn insert___wrap_iter_Node_ptr_ptr_0(
        this: *mut Self,
        __position: __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
        __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    ) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
        Self::__insert_with_size_6e6d(
            this,
            __position,
            __first,
            __last,
            distance___wrap_iter_Node_ptr_ptr(__first, __last),
        )
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_1010::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_f4aa::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_b097::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_8646::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_pair_u32_i32_3cb9::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_4b69::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_28da::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_ScriptData_allocator_ScriptData::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_SymbolVectorElem_3c05::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_ca6a::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_ContextId_allocator_ContextId::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_3ffa(__vector_layout_1010::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_1010::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_2cf0(__vector_layout_pair_u32_i32_3cb9::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_pair_u32_i32_3cb9::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_c357(
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_474f(
            __vector_layout_ScriptData_allocator_ScriptData::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_ScriptData_allocator_ScriptData::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_9dd7(__vector_layout_4c18::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_4c18::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_CodeEntry_ptr {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_4722(__vector_layout_CodeEntry_ptr_4619::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_CodeEntry_ptr_4619::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __init_with_size_c248(
        this: *mut Self,
        __first: *const DefineNamedOwnICInterceptorConfig,
        __last: *const DefineNamedOwnICInterceptorConfig,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_eae9c);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53a23(
            &raw mut guard,
            vector_4d61___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_3edf(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_eae9c::__complete(&raw mut guard);
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __init_with_size_e79a(
        this: *mut Self,
        __first: *const pair_u32_i32,
        __last: *const pair_u32_i32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_a0ef4);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_99216(
            &raw mut guard,
            vector_pair_u32_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_4555(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_a0ef4::__complete(&raw mut guard);
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __init_with_size_b2ed(
        this: *mut Self,
        __first: *const *mut AllocationProfile_Node,
        __last: *const *mut AllocationProfile_Node,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_043f6);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_429b2(
            &raw mut guard,
            __Cr_vector_Node_ptr___destroy_vector_42e7e::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_792b(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_043f6::__complete(&raw mut guard);
    }
}

impl vector_CpuProfileDeoptFrame {
    #[inline]
    pub unsafe fn __init_with_size_e7c8(
        this: *mut Self,
        __first: *const CpuProfileDeoptFrame,
        __last: *const CpuProfileDeoptFrame,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_ca28a);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_69de9(
            &raw mut guard,
            vector_CpuProfileDeoptFrame___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_1089(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_ca28a::__complete(&raw mut guard);
    }
}

impl vector_CodeEntry_ptr {
    #[inline]
    pub unsafe fn __init_with_size_099b(
        this: *mut Self,
        __first: *mut *mut CodeEntry,
        __last: *mut *mut CodeEntry,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_a70e9);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ff5ee(
            &raw mut guard,
            vector_CodeEntry_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_7363(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_a70e9::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_5b19(
        this: *mut Self,
        __first: *const *mut CodeEntry,
        __last: *const *mut CodeEntry,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_a70e9);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_ff5ee(
            &raw mut guard,
            vector_CodeEntry_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_155d(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_a70e9::__complete(&raw mut guard);
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_0703(
        this: *mut Self,
        __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __n: isize,
        __position: *mut *mut AllocationProfile_Node,
    ) {
        __copy_n_fc9e(__first, __n, __position);
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut DefineNamedOwnICInterceptorConfig) -> __wrap_iter_39cc {
        __wrap_iter_39cc::new(__p)
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut DynamicScriptCompiledEvent,
    ) -> __wrap_iter_DynamicScriptCompiledEvent_ptr {
        __wrap_iter_DynamicScriptCompiledEvent_ptr::new(__p)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut PersistentScriptData) -> __wrap_iter_PersistentScriptData_ptr {
        __wrap_iter_PersistentScriptData_ptr::new(__p)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut *const RegisterThreadedTest,
    ) -> __wrap_iter_RegisterThreadedTest_ptr_ptr {
        __wrap_iter_RegisterThreadedTest_ptr_ptr::new(__p)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_MockTraceObject,
    ) -> __wrap_iter_unique_ptr_MockTraceObject_ptr {
        __wrap_iter_unique_ptr_MockTraceObject_ptr::new(__p)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_ApiTestFuzzer,
    ) -> __wrap_iter_unique_ptr_ApiTestFuzzer_ptr {
        __wrap_iter_unique_ptr_ApiTestFuzzer_ptr::new(__p)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut DirectHandleUnchecked_FixedArray) -> __wrap_iter_2bec {
        __wrap_iter_2bec::new(__p)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut RegexParser_SymbolVectorElem,
    ) -> __wrap_iter_SymbolVectorElem_ptr {
        __wrap_iter_SymbolVectorElem_ptr::new(__p)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut JoinableThread) -> __wrap_iter_JoinableThread_ptr_ptr {
        __wrap_iter_JoinableThread_ptr_ptr::new(__p)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Recorder_ContextId) -> __wrap_iter_ContextId_ptr {
        __wrap_iter_ContextId_ptr::new(__p)
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __p: *const pair_u32_i32) -> __wrap_iter_const_pair_u32_i32_ptr {
        __wrap_iter_const_pair_u32_i32_ptr::new(__p)
    }
}

impl vector_EntrySourceLocation {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const EntrySourceLocation,
    ) -> __wrap_iter_const_EntrySourceLocation_ptr {
        __wrap_iter_const_EntrySourceLocation_ptr::new(__p)
    }
}

impl vector_ProfileNode_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut ProfileNode,
    ) -> __wrap_iter_const_ProfileNode_ptr_ptr {
        __wrap_iter_const_ProfileNode_ptr_ptr::new(__p)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut JoinableThread,
    ) -> __wrap_iter_const_JoinableThread_ptr_ptr {
        __wrap_iter_const_JoinableThread_ptr_ptr::new(__p)
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const CpuProfileNode) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut AllocationProfile_Node) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut StackTrace_ScriptIdAndContext) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut CodeEntryAndPosition) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_HeapEntry_ptr {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut HeapEntry) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_4d61__ConstructTransaction {
    pub __v_: *mut vector_4d61,
    pub __pos_: *mut DefineNamedOwnICInterceptorConfig,
    pub __new_end_: *const DefineNamedOwnICInterceptorConfig,
}

impl rt::Destroy for vector_4d61__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_4d61__ConstructTransaction) { vector_4d61__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DynamicScriptCompiledEvent__ConstructTransaction {
    pub __v_: *mut vector_DynamicScriptCompiledEvent,
    pub __pos_: *mut DynamicScriptCompiledEvent,
    pub __new_end_: *const DynamicScriptCompiledEvent,
}

impl rt::Destroy for vector_DynamicScriptCompiledEvent__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DynamicScriptCompiledEvent__ConstructTransaction) {
        vector_DynamicScriptCompiledEvent__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_PersistentScriptData__ConstructTransaction {
    pub __v_: *mut vector_PersistentScriptData,
    pub __pos_: *mut PersistentScriptData,
    pub __new_end_: *const PersistentScriptData,
}

impl rt::Destroy for vector_PersistentScriptData__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_PersistentScriptData__ConstructTransaction) {
        vector_PersistentScriptData__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_RegisterThreadedTest_ptr__ConstructTransaction {
    pub __v_: *mut vector_const_RegisterThreadedTest_ptr,
    pub __pos_: *mut *const RegisterThreadedTest,
    pub __new_end_: *const *const RegisterThreadedTest,
}

impl rt::Destroy for vector_const_RegisterThreadedTest_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_RegisterThreadedTest_ptr__ConstructTransaction) {
        vector_const_RegisterThreadedTest_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_u32_i32__ConstructTransaction {
    pub __v_: *mut vector_pair_u32_i32,
    pub __pos_: *mut pair_u32_i32,
    pub __new_end_: *const pair_u32_i32,
}

impl rt::Destroy for vector_pair_u32_i32__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_u32_i32__ConstructTransaction) {
        vector_pair_u32_i32__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_MockTraceObject__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_MockTraceObject,
    pub __pos_: *mut unique_ptr_MockTraceObject,
    pub __new_end_: *const unique_ptr_MockTraceObject,
}

impl rt::Destroy for vector_unique_ptr_MockTraceObject__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_MockTraceObject__ConstructTransaction) {
        vector_unique_ptr_MockTraceObject__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ApiTestFuzzer__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_ApiTestFuzzer,
    pub __pos_: *mut unique_ptr_ApiTestFuzzer,
    pub __new_end_: *const unique_ptr_ApiTestFuzzer,
}

impl rt::Destroy for vector_unique_ptr_ApiTestFuzzer__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_ApiTestFuzzer__ConstructTransaction) {
        vector_unique_ptr_ApiTestFuzzer__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptData__ConstructTransaction {
    pub __v_: *mut vector_ScriptData,
    pub __pos_: *mut StackTrace_ScriptData,
    pub __new_end_: *const StackTrace_ScriptData,
}

impl rt::Destroy for vector_ScriptData__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptData__ConstructTransaction) {
        vector_ScriptData__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ScriptIdAndContext__ConstructTransaction {
    pub __v_: *mut vector_ScriptIdAndContext,
    pub __pos_: *mut StackTrace_ScriptIdAndContext,
    pub __new_end_: *const StackTrace_ScriptIdAndContext,
}

impl rt::Destroy for vector_ScriptIdAndContext__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ScriptIdAndContext__ConstructTransaction) {
        vector_ScriptIdAndContext__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_FixedArray__ConstructTransaction {
    pub __v_: *mut vector_DirectHandleUnchecked_FixedArray,
    pub __pos_: *mut DirectHandleUnchecked_FixedArray,
    pub __new_end_: *const DirectHandleUnchecked_FixedArray,
}

impl rt::Destroy for vector_DirectHandleUnchecked_FixedArray__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DirectHandleUnchecked_FixedArray__ConstructTransaction) {
        vector_DirectHandleUnchecked_FixedArray__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LocalUnchecked_Object__ConstructTransaction {
    pub __v_: *mut vector_LocalUnchecked_Object,
    pub __pos_: *mut LocalUnchecked_Object,
    pub __new_end_: *const LocalUnchecked_Object,
}

impl rt::Destroy for vector_LocalUnchecked_Object__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_LocalUnchecked_Object__ConstructTransaction) {
        vector_LocalUnchecked_Object__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SymbolVectorElem__ConstructTransaction {
    pub __v_: *mut vector_SymbolVectorElem,
    pub __pos_: *mut RegexParser_SymbolVectorElem,
    pub __new_end_: *const RegexParser_SymbolVectorElem,
}

impl rt::Destroy for vector_SymbolVectorElem__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SymbolVectorElem__ConstructTransaction) {
        vector_SymbolVectorElem__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_JoinableThread_ptr__ConstructTransaction {
    pub __v_: *mut vector_JoinableThread_ptr,
    pub __pos_: *mut *mut JoinableThread,
    pub __new_end_: *const *mut JoinableThread,
}

impl rt::Destroy for vector_JoinableThread_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_JoinableThread_ptr__ConstructTransaction) {
        vector_JoinableThread_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ContextId__ConstructTransaction {
    pub __v_: *mut vector_ContextId,
    pub __pos_: *mut Recorder_ContextId,
    pub __new_end_: *const Recorder_ContextId,
}

impl rt::Destroy for vector_ContextId__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ContextId__ConstructTransaction) {
        vector_ContextId__ConstructTransaction::dtor(this)
    }
}

impl vector_4d61__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_4d61, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_1010::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<DefineNamedOwnICInterceptorConfig>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_DynamicScriptCompiledEvent__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_DynamicScriptCompiledEvent, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_f4aa::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<DynamicScriptCompiledEvent>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_PersistentScriptData__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_PersistentScriptData, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_b097::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<PersistentScriptData>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_const_RegisterThreadedTest_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_const_RegisterThreadedTest_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_8646::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*const RegisterThreadedTest>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_pair_u32_i32__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_pair_u32_i32, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_pair_u32_i32_3cb9::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<pair_u32_i32>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_MockTraceObject__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_MockTraceObject, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_4b69::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_MockTraceObject>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_ApiTestFuzzer__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_ApiTestFuzzer, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_28da::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_ApiTestFuzzer>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ScriptData__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ScriptData, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_ScriptData_allocator_ScriptData::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<StackTrace_ScriptData>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ScriptIdAndContext__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ScriptIdAndContext, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_4c18::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<StackTrace_ScriptIdAndContext>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_DirectHandleUnchecked_FixedArray__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_DirectHandleUnchecked_FixedArray, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_e3ad::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<DirectHandleUnchecked_FixedArray>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_LocalUnchecked_Object__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_LocalUnchecked_Object, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_13d1::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<LocalUnchecked_Object>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_SymbolVectorElem__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_SymbolVectorElem, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<RegexParser_SymbolVectorElem>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_JoinableThread_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_JoinableThread_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_ca6a::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut JoinableThread>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ContextId__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ContextId, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_ContextId_allocator_ContextId::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Recorder_ContextId>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_4d61__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_1010::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const DefineNamedOwnICInterceptorConfig != (*this).__new_end_ {}
    }
}

impl vector_DynamicScriptCompiledEvent__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_f4aa::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const DynamicScriptCompiledEvent != (*this).__new_end_ {}
    }
}

impl vector_PersistentScriptData__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_b097::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const PersistentScriptData != (*this).__new_end_ {}
    }
}

impl vector_const_RegisterThreadedTest_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_8646::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *const RegisterThreadedTest != (*this).__new_end_ {}
    }
}

impl vector_pair_u32_i32__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_pair_u32_i32_3cb9::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const pair_u32_i32 != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_MockTraceObject__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_4b69::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_MockTraceObject != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_ApiTestFuzzer__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_28da::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_ApiTestFuzzer != (*this).__new_end_ {}
    }
}

impl vector_ScriptData__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_ScriptData_allocator_ScriptData::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const StackTrace_ScriptData != (*this).__new_end_ {}
    }
}

impl vector_ScriptIdAndContext__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_4c18::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const StackTrace_ScriptIdAndContext != (*this).__new_end_ {}
    }
}

impl vector_DirectHandleUnchecked_FixedArray__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_e3ad::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const DirectHandleUnchecked_FixedArray != (*this).__new_end_ {}
    }
}

impl vector_LocalUnchecked_Object__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_13d1::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const LocalUnchecked_Object != (*this).__new_end_ {}
    }
}

impl vector_SymbolVectorElem__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_SymbolVectorElem_3c05::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const RegexParser_SymbolVectorElem != (*this).__new_end_ {}
    }
}

impl vector_JoinableThread_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_ca6a::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut JoinableThread != (*this).__new_end_ {}
    }
}

impl vector_ContextId__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_ContextId_allocator_ContextId::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const Recorder_ContextId != (*this).__new_end_ {}
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut DefineNamedOwnICInterceptorConfig) {
        let mut soon_to_be_end = __vector_layout_1010::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_b0ba::destroy_d16c(
                *__vector_layout_1010::__alloc(&raw mut (*this).__layout_),
                __to_address_977c(soon_to_be_end),
            );
        }
        __vector_layout_1010::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut DynamicScriptCompiledEvent) {
        let mut soon_to_be_end = __vector_layout_f4aa::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_6866::destroy_DynamicScriptCompiledEvent_0(
                *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
                __to_address_DynamicScriptCompiledEvent(soon_to_be_end),
            );
        }
        __vector_layout_f4aa::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut PersistentScriptData) {
        let mut soon_to_be_end = __vector_layout_b097::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_PersistentScriptData::destroy_PersistentScriptData_0(
                *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
                __to_address_PersistentScriptData(soon_to_be_end),
            );
        }
        __vector_layout_b097::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *const RegisterThreadedTest) {
        let mut soon_to_be_end = __vector_layout_8646::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_8646::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut pair_u32_i32) {
        let mut soon_to_be_end = __vector_layout_pair_u32_i32_3cb9::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_pair_u32_i32_3cb9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_MockTraceObject) {
        let mut soon_to_be_end = __vector_layout_4b69::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_0d32::destroy_unique_ptr_MockTraceObject_0(
                *__vector_layout_4b69::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_MockTraceObject(soon_to_be_end),
            );
        }
        __vector_layout_4b69::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_ApiTestFuzzer) {
        let mut soon_to_be_end = __vector_layout_28da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_0258::destroy_unique_ptr_ApiTestFuzzer_0(
                *__vector_layout_28da::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_ApiTestFuzzer(soon_to_be_end),
            );
        }
        __vector_layout_28da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut StackTrace_ScriptData) {
        let mut soon_to_be_end = __vector_layout_ScriptData_allocator_ScriptData::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_ScriptData_allocator_ScriptData::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut StackTrace_ScriptIdAndContext) {
        let mut soon_to_be_end = __vector_layout_4c18::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_4c18::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut RegexParser_SymbolVectorElem) {
        let mut soon_to_be_end = __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_SymbolVectorElem::destroy_SymbolVectorElem_0(
                *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
                __to_address_SymbolVectorElem(soon_to_be_end),
            );
        }
        __vector_layout_SymbolVectorElem_3c05::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut JoinableThread) {
        let mut soon_to_be_end = __vector_layout_ca6a::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_ca6a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Recorder_ContextId) {
        let mut soon_to_be_end = __vector_layout_ContextId_allocator_ContextId::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_ContextId_allocator_ContextId::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_ScriptData {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_9197(
        __p: *mut DefineNamedOwnICInterceptorConfig,
    ) -> *mut DefineNamedOwnICInterceptorConfig {
        __p
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __add_alignment_assumption_DynamicScriptCompiledEvent_ptr_0(
        __p: *mut DynamicScriptCompiledEvent,
    ) -> *mut DynamicScriptCompiledEvent {
        __p
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __add_alignment_assumption_PersistentScriptData_ptr_0(
        __p: *mut PersistentScriptData,
    ) -> *mut PersistentScriptData {
        __p
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_RegisterThreadedTest_ptr_ptr_0(
        __p: *mut *const RegisterThreadedTest,
    ) -> *mut *const RegisterThreadedTest {
        __p
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_pair_u32_i32_ptr_0(__p: *const pair_u32_i32) -> *const pair_u32_i32 {
        __p
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_MockTraceObject_ptr_0(
        __p: *mut unique_ptr_MockTraceObject,
    ) -> *mut unique_ptr_MockTraceObject {
        __p
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_ApiTestFuzzer_ptr_0(
        __p: *mut unique_ptr_ApiTestFuzzer,
    ) -> *mut unique_ptr_ApiTestFuzzer {
        __p
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __add_alignment_assumption_86b7(
        __p: *mut DirectHandleUnchecked_FixedArray,
    ) -> *mut DirectHandleUnchecked_FixedArray {
        __p
    }
}

impl vector_EntrySourceLocation {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_EntrySourceLocation_ptr_0(
        __p: *const EntrySourceLocation,
    ) -> *const EntrySourceLocation {
        __p
    }
}

impl vector_ProfileNode_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_ProfileNode_ptr_ptr_0(
        __p: *const *mut ProfileNode,
    ) -> *const *mut ProfileNode {
        __p
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __add_alignment_assumption_SymbolVectorElem_ptr_0(
        __p: *mut RegexParser_SymbolVectorElem,
    ) -> *mut RegexParser_SymbolVectorElem {
        __p
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_JoinableThread_ptr_ptr_0(
        __p: *mut *mut JoinableThread,
    ) -> *mut *mut JoinableThread {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_JoinableThread_ptr_ptr_0(
        __p: *const *mut JoinableThread,
    ) -> *const *mut JoinableThread {
        __p
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __add_alignment_assumption_ContextId_ptr_0(__p: *mut Recorder_ContextId) -> *mut Recorder_ContextId {
        __p
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_ScriptIdAndContext::deallocate(
                __vector_layout_4c18::__alloc(&raw mut (*this).__layout_),
                __vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_4c18::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_7dac::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_CodeEntryAndPosition::deallocate(
                __vector_layout_7dac::__alloc(&raw mut (*this).__layout_),
                __vector_layout_7dac::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_7dac::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_DynamicScriptCompiledEvent {
    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_ScriptData {
    //  Default constructs __n objects starting at __layout_.__end_ptr()
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_ScriptData__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const StackTrace_ScriptData != new_end {
            allocator_traits_allocator_ScriptData::construct_ScriptData_0(
                *__vector_layout_ScriptData_allocator_ScriptData::__alloc(&raw mut (*this).__layout_),
                __to_address_ScriptData(pos),
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_ScriptIdAndContext__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const StackTrace_ScriptIdAndContext != new_end {
            allocator_traits_allocator_ScriptIdAndContext::construct_ScriptIdAndContext_0(
                *__vector_layout_4c18::__alloc(&raw mut (*this).__layout_),
                __to_address_ScriptIdAndContext(pos),
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    //  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == old size() + __n
    //  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_ScriptIdAndContext_ref(
        this: *mut Self,
        __n: usize,
        __x: *const StackTrace_ScriptIdAndContext,
    ) {
        let mut tx = vector_ScriptIdAndContext__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const StackTrace_ScriptIdAndContext != new_end {
            allocator_traits_allocator_ScriptIdAndContext::construct_7f5d(
                *__vector_layout_4c18::__alloc(&raw mut (*this).__layout_),
                __to_address_ScriptIdAndContext(pos),
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_4d61 {
    #[inline]
    pub unsafe fn __construct_at_end_3edf(
        this: *mut Self,
        __first: *const DefineNamedOwnICInterceptorConfig,
        __last: *const DefineNamedOwnICInterceptorConfig,
        __n: usize,
    ) {
        let mut tx = vector_4d61__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_a4ca(
            __vector_layout_1010::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_pair_u32_i32 {
    #[inline]
    pub unsafe fn __construct_at_end_4555(
        this: *mut Self,
        __first: *const pair_u32_i32,
        __last: *const pair_u32_i32,
        __n: usize,
    ) {
        let mut tx = vector_pair_u32_i32__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_4384(
            __vector_layout_pair_u32_i32_3cb9::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __construct_at_end_c76f(
        this: *mut Self,
        __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_Node_ptr__ConstructTransaction_5d2b7::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7563(
            *__Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_792b(
        this: *mut Self,
        __first: *const *mut AllocationProfile_Node,
        __last: *const *mut AllocationProfile_Node,
        __n: usize,
    ) {
        let mut tx = __Cr_vector_Node_ptr__ConstructTransaction_5d2b7::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_a1bd(
            *__Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __construct_at_end_4141(
        this: *mut Self,
        __first: *const StackTrace_ScriptIdAndContext,
        __last: *const StackTrace_ScriptIdAndContext,
        __n: usize,
    ) {
        let mut tx = vector_ScriptIdAndContext__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_f89c(
            *__vector_layout_4c18::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_CodeEntry_ptr {
    #[inline]
    pub unsafe fn __construct_at_end_7363(
        this: *mut Self,
        __first: *mut *mut CodeEntry,
        __last: *mut *mut CodeEntry,
        __n: usize,
    ) {
        let mut tx = vector_CodeEntry_ptr__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6f6d(
            *__vector_layout_CodeEntry_ptr_4619::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_155d(
        this: *mut Self,
        __first: *const *mut CodeEntry,
        __last: *const *mut CodeEntry,
        __n: usize,
    ) {
        let mut tx = vector_CodeEntry_ptr__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_a5ba(
            *__vector_layout_CodeEntry_ptr_4619::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_4c18::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_7dac::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_ProfileStackTrace_ref_aa7a0(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_CodeEntryAndPosition_ptr_0(
                this,
                __vector_layout_7dac::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_7dac::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }
}

impl vector_ScriptIdAndContext {
    #[inline]
    pub unsafe fn __assign_with_size_d522(
        this: *mut Self,
        __first: *const StackTrace_ScriptIdAndContext,
        __last: *const StackTrace_ScriptIdAndContext,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_589a(
                    __first,
                    size as isize,
                    __vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_4141(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_36e3(__first, __last, __vector_layout_4c18::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_4141(this, __first, __last, new_size);
        }
    }
}

impl ProfileStackTrace {
    #[inline]
    pub unsafe fn __assign_with_size_57c7(
        this: *mut Self,
        __first: *const CodeEntryAndPosition,
        __last: *const CodeEntryAndPosition,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n_c277(
                    __first,
                    size as isize,
                    __vector_layout_7dac::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_55f0(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_1205(__first, __last, __vector_layout_7dac::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end(this, m);
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_55f0(this, __first, __last, new_size);
        }
    }
}

impl vector_Global_Object {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = rt::room!(__split_buffer_Global_Object_db72);
            __split_buffer_Global_Object_db72::ctor(
                &raw mut v,
                __n,
                Self::size(this),
                *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_Global_Object_2e10::__relocate(&raw mut (*this).__layout_, &raw mut v);
        }
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            let mut v = rt::room!(__split_buffer_fd9b);
            __split_buffer_fd9b::ctor(
                &raw mut v,
                __n,
                Self::size(this),
                *__vector_layout_ca6a::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(&raw mut v);
            __vector_layout_ca6a::__relocate(&raw mut (*this).__layout_, &raw mut v);
        }
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_DynamicScriptCompiledEvent(
        this: *mut Self,
        __args: *mut DynamicScriptCompiledEvent,
    ) -> *mut DynamicScriptCompiledEvent {
        let mut v = rt::room!(__split_buffer_2169);
        __split_buffer_2169::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_71aa::end(&raw mut v.base);
        allocator_traits_6866::construct_ecf2(
            *__vector_layout_f4aa::__alloc(&raw mut (*this).__layout_),
            __to_address_DynamicScriptCompiledEvent(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_71aa::__set_sentinel(&raw mut v.base, end);
        __vector_layout_f4aa::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_PersistentScriptData(
        this: *mut Self,
        __args: *mut PersistentScriptData,
    ) -> *mut PersistentScriptData {
        let mut v = rt::room!(__split_buffer_1e7e);
        __split_buffer_1e7e::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ccc5::end(&raw mut v.base);
        allocator_traits_allocator_PersistentScriptData::construct_2897(
            *__vector_layout_b097::__alloc(&raw mut (*this).__layout_),
            __to_address_PersistentScriptData(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ccc5::__set_sentinel(&raw mut v.base, end);
        __vector_layout_b097::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_const_RegisterThreadedTest_ptr(
        this: *mut Self,
        __args: *mut *const RegisterThreadedTest,
    ) -> *mut *const RegisterThreadedTest {
        let mut v = rt::room!(__split_buffer_b938);
        __split_buffer_b938::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_8646::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8108::end(&raw mut v.base);
        allocator_traits_79f1::construct_e20b(
            *__vector_layout_8646::__alloc(&raw mut (*this).__layout_),
            __to_address_const_RegisterThreadedTest_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8108::__set_sentinel(&raw mut v.base, end);
        __vector_layout_8646::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_const_CpuProfileNode_ptr(
        this: *mut Self,
        __args: *mut *const CpuProfileNode,
    ) -> *mut *const CpuProfileNode {
        let mut v = rt::room!(__split_buffer_64a1);
        __split_buffer_64a1::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9116::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7102::end(&raw mut v.base);
        allocator_traits_2343::construct_bc0a(
            *__vector_layout_9116::__alloc(&raw mut (*this).__layout_),
            __to_address_const_CpuProfileNode_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7102::__set_sentinel(&raw mut v.base, end);
        __vector_layout_9116::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_MockTraceObject(
        this: *mut Self,
        __args: *mut unique_ptr_MockTraceObject,
    ) -> *mut unique_ptr_MockTraceObject {
        let mut v = rt::room!(__split_buffer_6716);
        __split_buffer_6716::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4b69::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_04b5::end(&raw mut v.base);
        allocator_traits_0d32::construct_90c5(
            *__vector_layout_4b69::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_MockTraceObject(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_04b5::__set_sentinel(&raw mut v.base, end);
        __vector_layout_4b69::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_ApiTestFuzzer(
        this: *mut Self,
        __args: *mut unique_ptr_ApiTestFuzzer,
    ) -> *mut unique_ptr_ApiTestFuzzer {
        let mut v = rt::room!(__split_buffer_d084);
        __split_buffer_d084::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_28da::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c3e0::end(&raw mut v.base);
        allocator_traits_0258::construct_a2a1(
            *__vector_layout_28da::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_ApiTestFuzzer(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_c3e0::__set_sentinel(&raw mut v.base, end);
        __vector_layout_28da::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_5c32(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) -> *mut Global_ArrayBuffer {
        let mut v = rt::room!(__split_buffer_97bf);
        __split_buffer_97bf::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_86cf::end(&raw mut v.base);
        allocator_traits_allocator_Global_ArrayBuffer::construct_3077(
            *__vector_layout_fd44::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_ArrayBuffer(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_86cf::__set_sentinel(&raw mut v.base, end);
        __vector_layout_fd44::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Global_Object {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Global_Object(
        this: *mut Self,
        __args: *mut Global_Object,
    ) -> *mut Global_Object {
        let mut v = rt::room!(__split_buffer_Global_Object_db72);
        __split_buffer_Global_Object_db72::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f782::end(&raw mut v.base);
        allocator_traits_allocator_Global_Object::construct_Global_Object_Global_Object_0(
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_Object(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_f782::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Global_Object_2e10::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_ref_Local_Object_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Object,
    ) -> *mut Global_Object {
        let mut v = rt::room!(__split_buffer_Global_Object_db72);
        __split_buffer_Global_Object_db72::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f782::end(&raw mut v.base);
        allocator_traits_allocator_Global_Object::construct_Global_Object_49e1(
            *__vector_layout_Global_Object_2e10::__alloc(&raw mut (*this).__layout_),
            __to_address_Global_Object(end),
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_f782::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Global_Object_2e10::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_DirectHandleUnchecked_FixedArray(
        this: *mut Self,
        __args: *mut DirectHandleUnchecked_FixedArray,
    ) -> *mut DirectHandleUnchecked_FixedArray {
        let mut v = rt::room!(__split_buffer_4450);
        __split_buffer_4450::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e3ad::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0711::end(&raw mut v.base);
        allocator_traits_97ac::construct_4199(
            *__vector_layout_e3ad::__alloc(&raw mut (*this).__layout_),
            __to_address_DirectHandleUnchecked_FixedArray(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0711::__set_sentinel(&raw mut v.base, end);
        __vector_layout_e3ad::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Handle_JSObject {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Handle_JSObject_ref(
        this: *mut Self,
        __args: *const Handle_JSObject,
    ) -> *mut Handle_JSObject {
        let mut v = rt::room!(__split_buffer_Handle_JSObject_5c26);
        __split_buffer_Handle_JSObject_5c26::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Handle_JSObject_ae24::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ca5e::end(&raw mut v.base);
        allocator_traits_allocator_Handle_JSObject::construct_Handle_JSObject_eb56(
            *__vector_layout_Handle_JSObject_ae24::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_JSObject(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ca5e::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Handle_JSObject_ae24::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Handle_Name_ref(
        this: *mut Self,
        __args: *const Handle_Name,
    ) -> *mut Handle_Name {
        let mut v = rt::room!(__split_buffer_Handle_Name_3a6a);
        __split_buffer_Handle_Name_3a6a::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Handle_Name_fedb::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_beca::end(&raw mut v.base);
        allocator_traits_allocator_Handle_Name::construct_Handle_Name_Handle_Name_ref_0(
            *__vector_layout_Handle_Name_fedb::__alloc(&raw mut (*this).__layout_),
            __to_address_Handle_Name(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_beca::__set_sentinel(&raw mut v.base, end);
        __vector_layout_Handle_Name_fedb::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_LocalUnchecked_Object(
        this: *mut Self,
        __args: *mut LocalUnchecked_Object,
    ) -> *mut LocalUnchecked_Object {
        let mut v = rt::room!(__split_buffer_fa51);
        __split_buffer_fa51::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_13d1::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_aca2::end(&raw mut v.base);
        allocator_traits_allocator_LocalUnchecked_Object::construct_ecf7(
            *__vector_layout_13d1::__alloc(&raw mut (*this).__layout_),
            __to_address_LocalUnchecked_Object(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_aca2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_13d1::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_bool_string_ref(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const string,
    ) -> *mut RegexParser_SymbolVectorElem {
        let mut v = rt::room!(__split_buffer_SymbolVectorElem_bf79);
        __split_buffer_SymbolVectorElem_bf79::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_9ff2::end(&raw mut v.base);
        allocator_traits_allocator_SymbolVectorElem::construct_SymbolVectorElem_0ed8(
            *__vector_layout_SymbolVectorElem_3c05::__alloc(&raw mut (*this).__layout_),
            __to_address_SymbolVectorElem(end),
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_9ff2::__set_sentinel(&raw mut v.base, end);
        __vector_layout_SymbolVectorElem_3c05::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_JoinableThread_ptr(
        this: *mut Self,
        __args: *mut *mut JoinableThread,
    ) -> *mut *mut JoinableThread {
        let mut v = rt::room!(__split_buffer_fd9b);
        __split_buffer_fd9b::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ca6a::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0c3b::end(&raw mut v.base);
        allocator_traits_allocator_JoinableThread_ptr::construct_d5ad(
            *__vector_layout_ca6a::__alloc(&raw mut (*this).__layout_),
            __to_address_JoinableThread_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0c3b::__set_sentinel(&raw mut v.base, end);
        __vector_layout_ca6a::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ContextId(
        this: *mut Self,
        __args: *mut Recorder_ContextId,
    ) -> *mut Recorder_ContextId {
        let mut v = rt::room!(__split_buffer_ContextId_9cb7);
        __split_buffer_ContextId_9cb7::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ContextId_allocator_ContextId::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4536::end(&raw mut v.base);
        allocator_traits_allocator_ContextId::construct_ContextId_ContextId_0(
            *__vector_layout_ContextId_allocator_ContextId::__alloc(&raw mut (*this).__layout_),
            __to_address_ContextId(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_4536::__set_sentinel(&raw mut v.base, end);
        __vector_layout_ContextId_allocator_ContextId::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_560a4(
    __cond: bool,
    __if: vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1088,
    __else: vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1092,
) {
    if __cond {
        vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f3ba5(
    __cond: bool,
    __if: vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1088,
    __else: vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1092,
) {
    if __cond {
        vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1088::call(&raw const __if);
    } else {
        vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_383f5(
    __cond: bool,
    __if: vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1088,
    __else: vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1092,
) {
    if __cond {
        vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5f82e(
    __cond: bool,
    __if: vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1088,
    __else: vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1092,
) {
    if __cond {
        vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a354d(
    __cond: bool,
    __if: vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1088,
    __else: vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1092,
) {
    if __cond {
        vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1088::call(&raw const __if);
    } else {
        vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_49913(
    __cond: bool,
    __if: vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1088,
    __else: vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2455d(
    __cond: bool,
    __if: vector_ContextId_emplace_back_ContextId_Lambda_1088,
    __else: vector_ContextId_emplace_back_ContextId_Lambda_1092,
) {
    if __cond {
        vector_ContextId_emplace_back_ContextId_Lambda_1088::call(&raw const __if);
    } else {
        vector_ContextId_emplace_back_ContextId_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_40dec(
    __cond: bool,
    __if: vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1088,
    __else: vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1092,
) {
    if __cond {
        vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f2a22(
    __cond: bool,
    __if: vector_Global_Object_emplace_back_Global_Object_Lambda_1088,
    __else: vector_Global_Object_emplace_back_Global_Object_Lambda_1092,
) {
    if __cond {
        vector_Global_Object_emplace_back_Global_Object_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_Object_emplace_back_Global_Object_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_364fe(
    __cond: bool,
    __if: vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1088,
    __else: vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1092,
) {
    if __cond {
        vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_94035(
    __cond: bool,
    __if: vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1088,
    __else: vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1092,
) {
    if __cond {
        vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_6a5b0(
    __cond: bool,
    __if: vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1088,
    __else: vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1092,
) {
    if __cond {
        vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c437e(
    __cond: bool,
    __if: vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1088,
    __else: vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1092,
) {
    if __cond {
        vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_499cd(
    __cond: bool,
    __if: vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1088,
    __else: vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1092,
) {
    if __cond {
        vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_bcf74(
    __cond: bool,
    __if: vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1088,
    __else: vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_69647(
    __cond: bool,
    __if: vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1088,
    __else: vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1092,
) {
    if __cond {
        vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1088::call(&raw const __if);
    } else {
        vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1092::call(&raw const __else);
    }
}

impl vector_DynamicScriptCompiledEvent {
    #[inline]
    pub unsafe fn emplace_back_DynamicScriptCompiledEvent(
        this: *mut Self,
        __args: *mut DynamicScriptCompiledEvent,
    ) -> *mut DynamicScriptCompiledEvent {
        let mut end = __vector_layout_f4aa::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a354d(
            Self::size(this) != Self::capacity(this),
            vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_f4aa::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_PersistentScriptData {
    #[inline]
    pub unsafe fn emplace_back_PersistentScriptData(
        this: *mut Self,
        __args: *mut PersistentScriptData,
    ) -> *mut PersistentScriptData {
        let mut end = __vector_layout_b097::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f3ba5(
            Self::size(this) != Self::capacity(this),
            vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_b097::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_const_RegisterThreadedTest_ptr {
    #[inline]
    pub unsafe fn emplace_back_const_RegisterThreadedTest_ptr(
        this: *mut Self,
        __args: *mut *const RegisterThreadedTest,
    ) -> *mut *const RegisterThreadedTest {
        let mut end = __vector_layout_8646::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_94035(
            Self::size(this) != Self::capacity(this),
            vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_8646::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_const_CpuProfileNode_ptr {
    #[inline]
    pub unsafe fn emplace_back_const_CpuProfileNode_ptr(
        this: *mut Self,
        __args: *mut *const CpuProfileNode,
    ) -> *mut *const CpuProfileNode {
        let mut end = __vector_layout_9116::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_40dec(
            Self::size(this) != Self::capacity(this),
            vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_9116::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_MockTraceObject {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_MockTraceObject(
        this: *mut Self,
        __args: *mut unique_ptr_MockTraceObject,
    ) -> *mut unique_ptr_MockTraceObject {
        let mut end = __vector_layout_4b69::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_49913(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_4b69::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_ApiTestFuzzer {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_ApiTestFuzzer(
        this: *mut Self,
        __args: *mut unique_ptr_ApiTestFuzzer,
    ) -> *mut unique_ptr_ApiTestFuzzer {
        let mut end = __vector_layout_28da::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_bcf74(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_28da::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_ddba(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_ArrayBuffer,
    ) -> *mut Global_ArrayBuffer {
        let mut end = __vector_layout_fd44::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c437e(
            Self::size(this) != Self::capacity(this),
            vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_fd44::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_Object {
    #[inline]
    pub unsafe fn emplace_back_Global_Object(this: *mut Self, __args: *mut Global_Object) -> *mut Global_Object {
        let mut end = __vector_layout_Global_Object_2e10::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f2a22(
            Self::size(this) != Self::capacity(this),
            vector_Global_Object_emplace_back_Global_Object_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Global_Object_emplace_back_Global_Object_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Global_Object_2e10::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_ref_Local_Object_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Object,
    ) -> *mut Global_Object {
        let mut end = __vector_layout_Global_Object_2e10::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_383f5(
            Self::size(this) != Self::capacity(this),
            vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_Global_Object_2e10::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_DirectHandleUnchecked_FixedArray {
    #[inline]
    pub unsafe fn emplace_back_DirectHandleUnchecked_FixedArray(
        this: *mut Self,
        __args: *mut DirectHandleUnchecked_FixedArray,
    ) -> *mut DirectHandleUnchecked_FixedArray {
        let mut end = __vector_layout_e3ad::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_364fe(
            Self::size(this) != Self::capacity(this),
            vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_e3ad::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Handle_JSObject {
    #[inline]
    pub unsafe fn emplace_back_Handle_JSObject_ref(
        this: *mut Self,
        __args: *const Handle_JSObject,
    ) -> *mut Handle_JSObject {
        let mut end = __vector_layout_Handle_JSObject_ae24::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_6a5b0(
            Self::size(this) != Self::capacity(this),
            vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_Handle_JSObject_ae24::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Handle_Name {
    #[inline]
    pub unsafe fn emplace_back_Handle_Name_ref(this: *mut Self, __args: *const Handle_Name) -> *mut Handle_Name {
        let mut end = __vector_layout_Handle_Name_fedb::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_560a4(
            Self::size(this) != Self::capacity(this),
            vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Handle_Name_fedb::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn emplace_back_LocalUnchecked_Object(
        this: *mut Self,
        __args: *mut LocalUnchecked_Object,
    ) -> *mut LocalUnchecked_Object {
        let mut end = __vector_layout_13d1::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_69647(
            Self::size(this) != Self::capacity(this),
            vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_13d1::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_SymbolVectorElem {
    #[inline]
    pub unsafe fn emplace_back_bool_string_ref(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const string,
    ) -> *mut RegexParser_SymbolVectorElem {
        let mut end = __vector_layout_SymbolVectorElem_3c05::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5f82e(
            Self::size(this) != Self::capacity(this),
            vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_SymbolVectorElem_3c05::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_JoinableThread_ptr {
    #[inline]
    pub unsafe fn emplace_back_JoinableThread_ptr(
        this: *mut Self,
        __args: *mut *mut JoinableThread,
    ) -> *mut *mut JoinableThread {
        let mut end = __vector_layout_ca6a::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_499cd(
            Self::size(this) != Self::capacity(this),
            vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_ca6a::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_ContextId {
    #[inline]
    pub unsafe fn emplace_back_ContextId(this: *mut Self, __args: *mut Recorder_ContextId) -> *mut Recorder_ContextId {
        let mut end = __vector_layout_ContextId_allocator_ContextId::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2455d(
            Self::size(this) != Self::capacity(this),
            vector_ContextId_emplace_back_ContextId_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_ContextId_emplace_back_ContextId_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_ContextId_allocator_ContextId::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1088 {
    pub __args: *const Handle_JSObject,
    pub this_: *mut vector_Handle_JSObject,
    pub __end: *mut *mut Handle_JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1088 {
    pub __args: *const Handle_Name,
    pub this_: *mut vector_Handle_Name,
    pub __end: *mut *mut Handle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1088 {
    pub __args: *mut PersistentScriptData,
    pub this_: *mut vector_PersistentScriptData,
    pub __end: *mut *mut PersistentScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1088 {
    pub __args: *mut DynamicScriptCompiledEvent,
    pub this_: *mut vector_DynamicScriptCompiledEvent,
    pub __end: *mut *mut DynamicScriptCompiledEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1088 {
    pub __args: *mut unique_ptr_MockTraceObject,
    pub this_: *mut vector_unique_ptr_MockTraceObject,
    pub __end: *mut *mut unique_ptr_MockTraceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ContextId_emplace_back_ContextId_Lambda_1088 {
    pub __args: *mut Recorder_ContextId,
    pub this_: *mut vector_ContextId,
    pub __end: *mut *mut Recorder_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1088 {
    pub __args: *mut DirectHandleUnchecked_FixedArray,
    pub this_: *mut vector_DirectHandleUnchecked_FixedArray,
    pub __end: *mut *mut DirectHandleUnchecked_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1088 {
    pub __args: *mut unique_ptr_ApiTestFuzzer,
    pub this_: *mut vector_unique_ptr_ApiTestFuzzer,
    pub __end: *mut *mut unique_ptr_ApiTestFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1088 {
    pub __args: *mut LocalUnchecked_Object,
    pub this_: *mut vector_LocalUnchecked_Object,
    pub __end: *mut *mut LocalUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Object_emplace_back_Global_Object_Lambda_1088 {
    pub __args: *mut Global_Object,
    pub this_: *mut vector_Global_Object,
    pub __end: *mut *mut Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1088 {
    pub __args: *mut *const RegisterThreadedTest,
    pub this_: *mut vector_const_RegisterThreadedTest_ptr,
    pub __end: *mut *mut *const RegisterThreadedTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1088 {
    pub __args: *mut *const CpuProfileNode,
    pub this_: *mut vector_const_CpuProfileNode_ptr,
    pub __end: *mut *mut *const CpuProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1088 {
    pub __args: *mut *mut JoinableThread,
    pub this_: *mut vector_JoinableThread_ptr,
    pub __end: *mut *mut *mut JoinableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_ArrayBuffer,
    pub this_: *mut vector_Global_ArrayBuffer,
    pub __end: *mut *mut Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_Object,
    pub this_: *mut vector_Global_Object,
    pub __end: *mut *mut Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1088 {
    pub __args_0: *mut bool,
    pub __args_1: *const string,
    pub this_: *mut vector_SymbolVectorElem,
    pub __end: *mut *mut RegexParser_SymbolVectorElem,
}

impl vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_DynamicScriptCompiledEvent::__emplace_back_assume_capacity_DynamicScriptCompiledEvent(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_PersistentScriptData::__emplace_back_assume_capacity_PersistentScriptData((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_const_RegisterThreadedTest_ptr::__emplace_back_assume_capacity_const_RegisterThreadedTest_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_const_CpuProfileNode_ptr::__emplace_back_assume_capacity_const_CpuProfileNode_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_MockTraceObject::__emplace_back_assume_capacity_unique_ptr_MockTraceObject(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_ApiTestFuzzer::__emplace_back_assume_capacity_unique_ptr_ApiTestFuzzer(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_ArrayBuffer::__emplace_back_assume_capacity_Isolate_ptr_ref_7a7a(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_Object_emplace_back_Global_Object_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_Object::__emplace_back_assume_capacity_Global_Object((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_Object::__emplace_back_assume_capacity_Isolate_ptr_ref_Local_Object_ref(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_DirectHandleUnchecked_FixedArray::__emplace_back_assume_capacity_DirectHandleUnchecked_FixedArray(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Handle_JSObject::__emplace_back_assume_capacity_Handle_JSObject_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Handle_Name::__emplace_back_assume_capacity_Handle_Name_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_LocalUnchecked_Object::__emplace_back_assume_capacity_LocalUnchecked_Object(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_SymbolVectorElem::__emplace_back_assume_capacity_bool_string_ref(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_JoinableThread_ptr::__emplace_back_assume_capacity_JoinableThread_ptr((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_ContextId_emplace_back_ContextId_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_ContextId::__emplace_back_assume_capacity_ContextId((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1092 {
    pub __end: *mut *mut PersistentScriptData,
    pub __args: *mut PersistentScriptData,
    pub this_: *mut vector_PersistentScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1092 {
    pub __end: *mut *mut DynamicScriptCompiledEvent,
    pub __args: *mut DynamicScriptCompiledEvent,
    pub this_: *mut vector_DynamicScriptCompiledEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1092 {
    pub __end: *mut *mut Handle_JSObject,
    pub __args: *const Handle_JSObject,
    pub this_: *mut vector_Handle_JSObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_MockTraceObject,
    pub __args: *mut unique_ptr_MockTraceObject,
    pub this_: *mut vector_unique_ptr_MockTraceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ContextId_emplace_back_ContextId_Lambda_1092 {
    pub __end: *mut *mut Recorder_ContextId,
    pub __args: *mut Recorder_ContextId,
    pub this_: *mut vector_ContextId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1092 {
    pub __end: *mut *mut DirectHandleUnchecked_FixedArray,
    pub __args: *mut DirectHandleUnchecked_FixedArray,
    pub this_: *mut vector_DirectHandleUnchecked_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_ApiTestFuzzer,
    pub __args: *mut unique_ptr_ApiTestFuzzer,
    pub this_: *mut vector_unique_ptr_ApiTestFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1092 {
    pub __end: *mut *mut RegexParser_SymbolVectorElem,
    pub __args_1: *mut bool,
    pub __args_2: *const string,
    pub this_: *mut vector_SymbolVectorElem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1092 {
    pub __end: *mut *mut LocalUnchecked_Object,
    pub __args: *mut LocalUnchecked_Object,
    pub this_: *mut vector_LocalUnchecked_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Object_emplace_back_Global_Object_Lambda_1092 {
    pub __end: *mut *mut Global_Object,
    pub __args: *mut Global_Object,
    pub this_: *mut vector_Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1092 {
    pub __end: *mut *mut Global_Object,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_Object,
    pub this_: *mut vector_Global_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1092 {
    pub __end: *mut *mut Handle_Name,
    pub __args: *const Handle_Name,
    pub this_: *mut vector_Handle_Name,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1092 {
    pub __end: *mut *mut Global_ArrayBuffer,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_ArrayBuffer,
    pub this_: *mut vector_Global_ArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1092 {
    pub __end: *mut *mut *const RegisterThreadedTest,
    pub __args: *mut *const RegisterThreadedTest,
    pub this_: *mut vector_const_RegisterThreadedTest_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1092 {
    pub __end: *mut *mut *const CpuProfileNode,
    pub __args: *mut *const CpuProfileNode,
    pub this_: *mut vector_const_CpuProfileNode_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1092 {
    pub __end: *mut *mut *mut JoinableThread,
    pub __args: *mut *mut JoinableThread,
    pub this_: *mut vector_JoinableThread_ptr,
}

impl vector_DynamicScriptCompiledEvent_emplace_back_DynamicScriptCompiledEvent_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_DynamicScriptCompiledEvent::__emplace_back_slow_path_DynamicScriptCompiledEvent(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_PersistentScriptData_emplace_back_PersistentScriptData_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_PersistentScriptData::__emplace_back_slow_path_PersistentScriptData((*this).this_, (*this).__args);
    }
}

impl vector_const_RegisterThreadedTest_ptr_emplace_back_const_RegisterThreadedTest_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_const_RegisterThreadedTest_ptr::__emplace_back_slow_path_const_RegisterThreadedTest_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_const_CpuProfileNode_ptr_emplace_back_const_CpuProfileNode_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_const_CpuProfileNode_ptr::__emplace_back_slow_path_const_CpuProfileNode_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_unique_ptr_MockTraceObject_emplace_back_unique_ptr_MockTraceObject_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_MockTraceObject::__emplace_back_slow_path_unique_ptr_MockTraceObject(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_unique_ptr_ApiTestFuzzer_emplace_back_unique_ptr_ApiTestFuzzer_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_ApiTestFuzzer::__emplace_back_slow_path_unique_ptr_ApiTestFuzzer(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_Global_ArrayBuffer_emplace_back_Isolate_ptr_ref_ddba_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_ArrayBuffer::__emplace_back_slow_path_Isolate_ptr_ref_5c32(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Global_Object_emplace_back_Global_Object_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_Object::__emplace_back_slow_path_Global_Object((*this).this_, (*this).__args);
    }
}

impl vector_Global_Object_emplace_back_Isolate_ptr_ref_Local_Object_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_Object::__emplace_back_slow_path_Isolate_ptr_ref_Local_Object_ref(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_DirectHandleUnchecked_FixedArray_emplace_back_DirectHandleUnchecked_FixedArray_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_DirectHandleUnchecked_FixedArray::__emplace_back_slow_path_DirectHandleUnchecked_FixedArray(
                (*this).this_,
                (*this).__args,
            );
    }
}

impl vector_Handle_JSObject_emplace_back_Handle_JSObject_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_Handle_JSObject::__emplace_back_slow_path_Handle_JSObject_ref((*this).this_, (*this).__args);
    }
}

impl vector_Handle_Name_emplace_back_Handle_Name_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Handle_Name::__emplace_back_slow_path_Handle_Name_ref((*this).this_, (*this).__args);
    }
}

impl vector_LocalUnchecked_Object_emplace_back_LocalUnchecked_Object_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_LocalUnchecked_Object::__emplace_back_slow_path_LocalUnchecked_Object((*this).this_, (*this).__args);
    }
}

impl vector_SymbolVectorElem_emplace_back_bool_string_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_SymbolVectorElem::__emplace_back_slow_path_bool_string_ref(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_JoinableThread_ptr_emplace_back_JoinableThread_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_JoinableThread_ptr::__emplace_back_slow_path_JoinableThread_ptr((*this).this_, (*this).__args);
    }
}

impl vector_ContextId_emplace_back_ContextId_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_ContextId::__emplace_back_slow_path_ContextId((*this).this_, (*this).__args);
    }
}

impl __Cr_vector_Node_ptr_71f02 {
    #[inline]
    pub unsafe fn __move_range(
        this: *mut Self,
        __from_s: *mut *mut AllocationProfile_Node,
        __from_e: *mut *mut AllocationProfile_Node,
        __to: *mut *mut AllocationProfile_Node,
    ) {
        let old_last = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i: *mut *mut AllocationProfile_Node = __from_s.offset(n);
            let mut tx =
                __Cr_vector_Node_ptr__ConstructTransaction_5d2b7::new(this, rt::ptr_diff(__from_e, i) as usize);
            let ___tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                __Cr_allocator_traits_allocator_Node_ptr_39c0b::construct_Node_ptr_Node_ptr_0(
                    *__Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc(&raw mut (*this).__layout_),
                    __Cr___to_address_Node_ptr_Node_ptr_ptr_141_3745b(pos),
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Node_ptr_ptr_Node_ptr_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_6e6d(
        this: *mut Self,
        __position: __Cr___wrap_iter_const_Node_ptr_ptr_e16e5,
        __first: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __last: __Cr___wrap_iter_Node_ptr_ptr_5c006,
        __n: isize,
    ) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
        let mut p: *mut *mut AllocationProfile_Node =
            __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__begin_ptr(&raw mut (*this).__layout_).offset({
                let a_2 = Self::begin(this);
                op_sub_Node_ptr_ptr___wrap_iter_const_Node_ptr_ptr_ref(__position, a_2)
            });
        if __n > 0 {
            if __n
                <= __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__remaining_capacity(
                    &raw const (*this).__layout_,
                ) as isize
            {
                let end = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next___wrap_iter_Node_ptr_ptr_0(__first, dx);
                    Self::__construct_at_end_c76f(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_0703(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_0703(this, __first, __n, p);
                }
            } else {
                let mut v = rt::room!(__split_buffer_Node_ptr_9a6d);
                __split_buffer_Node_ptr_9a6d::ctor(
                    &raw mut v,
                    Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(
                        p,
                        __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__begin_ptr(&raw mut (*this).__layout_),
                    ) as usize,
                    *__Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__alloc(&raw mut (*this).__layout_),
                );
                let ___v = rt::guard(&raw mut v);
                __split_buffer_Node_ptr_9a6d::__construct_at_end_with_size___wrap_iter_Node_ptr_ptr(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_71166::__relocate_with_pivot(
                    &raw mut (*this).__layout_,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

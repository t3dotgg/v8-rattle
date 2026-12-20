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

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::{LocalUnchecked_Object, Local_ArrayBuffer, Local_Object};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object};
use crate::include::v8_profiler::CpuProfileNode;
use crate::lib::__memory::allocator::{allocator_28b7, allocator_string};
use crate::lib::__memory::allocator_traits::{allocator_traits_a5a6, allocator_traits_allocator_string};
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Node_ptr_1afdd, allocator_CpuProfileDeoptFrame, allocator_Global_ArrayBuffer,
    allocator_Global_Object, allocator_Handle_JSObject, allocator_LocalUnchecked_Object,
    allocator___hash_node_u32_void_ptr, allocator_const_CpuProfileNode_ptr,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Node_ptr_39c0b, allocator_traits_0b94, allocator_traits_2343,
    allocator_traits_allocator_CpuProfileDeoptFrame, allocator_traits_allocator_Global_ArrayBuffer,
    allocator_traits_allocator_Global_Object, allocator_traits_allocator_Handle_JSObject,
    allocator_traits_allocator_LocalUnchecked_Object,
};
use crate::src::copies::lib::__memory::construct_at::{
    __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_74b99, __construct_at_isize_isize_isize_ptr,
};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_usize, pair_i32_usize, pair_u32_i32};
use crate::src::handles::handles::{Handle_JSObject, Handle_Name};
use crate::test_::cctest::cctest::{CcTest, RegisterThreadedTest};
use crate::test_::cctest::copies::lib::__hash_table::{
    __hash_node_base___hash_node_isize_void_ptr_ptr, __hash_node_isize_void_ptr,
};
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_0ea3, allocator_3a3d, allocator_62a5, allocator_7ea1, allocator_843a, allocator_9af6, allocator_9c56,
    allocator_ContextId, allocator_CustomInSandboxAllocator, allocator_DirectHandleUnchecked_FixedArray,
    allocator_DummyAllocator, allocator_DynamicScriptCompiledEvent, allocator_JoinableThread_ptr,
    allocator_MetricsRecorder, allocator_NullptrAllocator, allocator_PersistentScriptData, allocator_Resolver,
    allocator_ScriptData, allocator_ScriptIdAndContext, allocator_SymbolVectorElem,
    allocator___hash_node_isize_void_ptr, allocator_b803, allocator_ba38, allocator_cd3f,
    allocator_const_RegisterThreadedTest_ptr, allocator_db56, allocator_def3, allocator_pair_u32_i32,
    allocator_unique_ptr_ApiTestFuzzer, allocator_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_517ac,
    __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_7331d, __construct_at_12b4,
    __construct_at_3c20, __construct_at_3d4f, __construct_at_6b5b, __construct_at_70f6, __construct_at_728e,
    __construct_at_7a63, __construct_at_7e26, __construct_at_8a4a, __construct_at_ContextId_fc43,
    __construct_at_DummyAllocator_6c6e, __construct_at_Global_Object_845d, __construct_at_Handle_JSObject_7597,
    __construct_at_Handle_Name_c0d0, __construct_at_MetricsRecorder_5daf, __construct_at_NullptrAllocator_9f82,
    __construct_at_Resolver_Resolver_ptr, __construct_at_ScriptData_ScriptData_ptr,
    __construct_at_SymbolVectorElem_3624, __construct_at_SymbolVectorElem_3d22, __construct_at_a327,
    __construct_at_a969, __construct_at_b2c7, __construct_at_bd93, __construct_at_d573, __construct_at_dbfc,
    __construct_at_e1e2, __construct_at_e2f1, __construct_at_eb82, __construct_at_f790,
    __construct_at_pair_u32_i32_2b4a, __destroy_at_0dbe, __destroy_at_6aab, __destroy_at_CustomInSandboxAllocator,
    __destroy_at_DummyAllocator, __destroy_at_DynamicScriptCompiledEvent, __destroy_at_MetricsRecorder,
    __destroy_at_PersistentScriptData, __destroy_at_SymbolVectorElem, __destroy_at_pair_const_string_CcTest_ptr,
    __destroy_at_pair_const_string_SymbolInfo, __destroy_at_unique_ptr_ApiTestFuzzer,
    __destroy_at_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_DummyAllocator_319b, __shared_ptr_emplace_MetricsRecorder_fc58,
    __shared_ptr_emplace_NullptrAllocator_99a0, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_e341, __shared_ptr_emplace_usize_allocator_usize,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_node_0b6a, __tree_node_5fd7, __tree_node_98ed, __tree_node___value_type_i32_usize_void_ptr,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306, __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::{RegexParser_SymbolInfo, RegexParser_SymbolVectorElem};
use crate::test_::cctest::test_lockers::JoinableThread;
use crate::test_::shared::copies::lib::__memory::allocator::allocator_Handle_Name;
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Handle_Name;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b0ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MetricsRecorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6b7a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DummyAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6866 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NullptrAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PersistentScriptData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Resolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_79f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2de4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f14f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6125 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d444 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6389 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5254 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5296 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_47e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_33f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5f22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2295 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_u32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0d32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0258 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ScriptData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ScriptIdAndContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_97ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SymbolVectorElem {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_JoinableThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ContextId {
    pub _empty: u8,
}

impl allocator_traits_2de4 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_isize_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_isize_void_ptr {
        allocator___hash_node_isize_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_f14f {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_843a,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr {
        allocator_843a::allocate(__a, __n)
    }
}

impl allocator_traits_6125 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7ea1, __n: usize) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 {
        allocator_7ea1::allocate(__a, __n)
    }
}

impl allocator_traits_d444 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b803, __n: usize) -> *mut __shared_ptr_emplace_e341 {
        allocator_b803::allocate(__a, __n)
    }
}

impl allocator_traits_6389 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_cd3f, __n: usize) -> *mut __shared_ptr_emplace_DummyAllocator_319b {
        allocator_cd3f::allocate(__a, __n)
    }
}

impl allocator_traits_5254 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3a3d, __n: usize) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 {
        allocator_3a3d::allocate(__a, __n)
    }
}

impl allocator_traits_5296 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_62a5,
        __n: usize,
    ) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
        allocator_62a5::allocate(__a, __n)
    }
}

impl allocator_traits_47e2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_db56, __n: usize) -> *mut __shared_ptr_emplace_usize_allocator_usize {
        allocator_db56::allocate(__a, __n)
    }
}

impl allocator_traits_fffc {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9af6, __n: usize) -> *mut __tree_node_5fd7 {
        allocator_9af6::allocate(__a, __n)
    }
}

impl allocator_traits_33f8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9c56, __n: usize) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        allocator_9c56::allocate(__a, __n)
    }
}

impl allocator_traits_5f22 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0ea3, __n: usize) -> *mut __tree_node_0b6a {
        allocator_0ea3::allocate(__a, __n)
    }
}

impl allocator_traits_2295 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ba38, __n: usize) -> *mut __tree_node_98ed {
        allocator_ba38::allocate(__a, __n)
    }
}

impl allocator_traits_b0ba {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_def3, __p: *mut DefineNamedOwnICInterceptorConfig, __n: usize) {
        allocator_def3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6866 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DynamicScriptCompiledEvent,
        __p: *mut DynamicScriptCompiledEvent,
        __n: usize,
    ) {
        allocator_DynamicScriptCompiledEvent::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PersistentScriptData, __p: *mut PersistentScriptData, __n: usize) {
        allocator_PersistentScriptData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_79f1 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_const_RegisterThreadedTest_ptr,
        __p: *mut *const RegisterThreadedTest,
        __n: usize,
    ) {
        allocator_const_RegisterThreadedTest_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2de4 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_isize_void_ptr,
        __p: *mut __hash_node_isize_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_isize_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f14f {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_843a,
        __p: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
        __n: usize,
    ) {
        allocator_843a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6125 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_7ea1,
        __p: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
        __n: usize,
    ) {
        allocator_7ea1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d444 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b803, __p: *mut __shared_ptr_emplace_e341, __n: usize) {
        allocator_b803::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6389 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cd3f, __p: *mut __shared_ptr_emplace_DummyAllocator_319b, __n: usize) {
        allocator_cd3f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5254 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_3a3d,
        __p: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
        __n: usize,
    ) {
        allocator_3a3d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5296 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_62a5,
        __p: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
        __n: usize,
    ) {
        allocator_62a5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_47e2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_db56,
        __p: *mut __shared_ptr_emplace_usize_allocator_usize,
        __n: usize,
    ) {
        allocator_db56::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fffc {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9af6, __p: *mut __tree_node_5fd7, __n: usize) {
        allocator_9af6::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_33f8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_9c56,
        __p: *mut __tree_node___value_type_i32_usize_void_ptr,
        __n: usize,
    ) {
        allocator_9c56::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5f22 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0ea3, __p: *mut __tree_node_0b6a, __n: usize) {
        allocator_0ea3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2295 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ba38, __p: *mut __tree_node_98ed, __n: usize) {
        allocator_ba38::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_u32_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_u32_i32, __p: *mut pair_u32_i32, __n: usize) {
        allocator_pair_u32_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0d32 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_MockTraceObject,
        __p: *mut unique_ptr_MockTraceObject,
        __n: usize,
    ) {
        allocator_unique_ptr_MockTraceObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0258 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_ApiTestFuzzer,
        __p: *mut unique_ptr_ApiTestFuzzer,
        __n: usize,
    ) {
        allocator_unique_ptr_ApiTestFuzzer::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ScriptData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ScriptData, __p: *mut StackTrace_ScriptData, __n: usize) {
        allocator_ScriptData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ScriptIdAndContext {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_ScriptIdAndContext,
        __p: *mut StackTrace_ScriptIdAndContext,
        __n: usize,
    ) {
        allocator_ScriptIdAndContext::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_97ac {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DirectHandleUnchecked_FixedArray,
        __p: *mut DirectHandleUnchecked_FixedArray,
        __n: usize,
    ) {
        allocator_DirectHandleUnchecked_FixedArray::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SymbolVectorElem, __p: *mut RegexParser_SymbolVectorElem, __n: usize) {
        allocator_SymbolVectorElem::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_JoinableThread_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_JoinableThread_ptr, __p: *mut *mut JoinableThread, __n: usize) {
        allocator_JoinableThread_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ContextId {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ContextId, __p: *mut Recorder_ContextId, __n: usize) {
        allocator_ContextId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b0ba {
    #[inline]
    pub unsafe fn construct_fdb7(
        p1: allocator_def3,
        __p: *mut DefineNamedOwnICInterceptorConfig,
        __args: *const DefineNamedOwnICInterceptorConfig,
    ) {
        __construct_at_dbfc(__p, __args);
    }
}

impl allocator_traits_allocator_MetricsRecorder {
    #[inline]
    pub unsafe fn construct_MetricsRecorder_aecb(
        p1: allocator_MetricsRecorder,
        __p: *mut MetricsRecorder,
        __args: *mut Isolate,
    ) {
        __construct_at_MetricsRecorder_5daf(__p, __args);
    }
}

impl allocator_traits_6b7a {
    #[inline]
    pub unsafe fn construct_1f81(
        p1: allocator_CustomInSandboxAllocator,
        __p: *mut CustomInSandboxAllocator,
        __args: *mut IsolateGroup,
    ) {
        __construct_at_e1e2(__p, __args);
    }
}

impl allocator_traits_allocator_DummyAllocator {
    #[inline]
    pub unsafe fn construct_DummyAllocator_0(p1: allocator_DummyAllocator, __p: *mut DummyAllocator) {
        __construct_at_DummyAllocator_6c6e(__p);
    }
}

impl allocator_traits_6866 {
    #[inline]
    pub unsafe fn construct_ecf2(
        p1: allocator_DynamicScriptCompiledEvent,
        __p: *mut DynamicScriptCompiledEvent,
        __args: *mut DynamicScriptCompiledEvent,
    ) {
        __construct_at_8a4a(__p, __args);
    }
}

impl allocator_traits_allocator_NullptrAllocator {
    #[inline]
    pub unsafe fn construct_NullptrAllocator_0(p1: allocator_NullptrAllocator, __p: *mut NullptrAllocator) {
        __construct_at_NullptrAllocator_9f82(__p);
    }
}

impl allocator_traits_allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn construct_2897(
        p1: allocator_PersistentScriptData,
        __p: *mut PersistentScriptData,
        __args: *mut PersistentScriptData,
    ) {
        __construct_at_7e26(__p, __args);
    }
}

impl allocator_traits_allocator_Resolver {
    #[inline]
    pub unsafe fn construct_Resolver_0(
        p1: allocator_Resolver,
        __p: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
    ) {
        __construct_at_Resolver_Resolver_ptr(__p);
    }
}

impl allocator_traits_79f1 {
    #[inline]
    pub unsafe fn construct_e20b(
        p1: allocator_const_RegisterThreadedTest_ptr,
        __p: *mut *const RegisterThreadedTest,
        __args: *const RegisterThreadedTest,
    ) {
        __construct_at_eb82(__p, __args);
    }
}

impl allocator_traits_2343 {
    #[inline]
    pub unsafe fn construct_bc0a(
        p1: allocator_const_CpuProfileNode_ptr,
        __p: *mut *const CpuProfileNode,
        __args: *const CpuProfileNode,
    ) {
        __construct_at_7a63(__p, __args);
    }
}

impl allocator_traits_2de4 {
    #[inline]
    pub unsafe fn construct_isize_isize_0(p1: allocator___hash_node_isize_void_ptr, __p: *mut isize, __args: isize) {
        __construct_at_isize_isize_isize_ptr(__p, __args);
    }
}

impl allocator_traits_0b94 {
    #[inline]
    pub unsafe fn construct_u32_u32_ref_0(p1: allocator___hash_node_u32_void_ptr, __p: *mut u32, __args: u32) {
        __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_74b99(__p, __args);
    }
}

impl allocator_traits_fffc {
    #[inline]
    pub unsafe fn construct_f5f9(
        p1: allocator_9af6,
        __p: *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
        __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) {
        __construct_at_d573(__p, __args);
    }
}

impl allocator_traits_33f8 {
    #[inline]
    pub unsafe fn construct_6261(p1: allocator_9c56, __p: *mut pair_const_i32_usize, __args: pair_i32_usize) {
        __construct_at_3c20(__p, __args);
    }
}

impl allocator_traits_5f22 {
    #[inline]
    pub unsafe fn construct_9e75(
        p1: allocator_0ea3,
        __p: *mut pair_const_string_CcTest_ptr,
        __args: *mut string,
        __args_4: *mut *mut CcTest,
    ) {
        __construct_at_70f6(__p, __args, __args_4);
    }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn construct_6ed4(
        p1: allocator_28b7,
        __p: *mut pair_const_string_usize,
        __args: *mut pair_string_usize,
    ) {
        __construct_at_b2c7(__p, __args);
    }
}

impl allocator_traits_2295 {
    #[inline]
    pub unsafe fn construct_09ad(
        p1: allocator_ba38,
        __p: *mut pair_const_string_SymbolInfo,
        __args: *const string,
        __args_4: *mut RegexParser_SymbolInfo,
    ) {
        __construct_at_12b4(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_u32_i32 {
    #[inline]
    pub unsafe fn construct_pair_u32_i32_pair_u32_i32_ref_0(
        p1: allocator_pair_u32_i32,
        __p: *mut pair_u32_i32,
        __args: pair_u32_i32,
    ) {
        __construct_at_pair_u32_i32_2b4a(__p, __args);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_1b76e(
        p1: allocator_string,
        __p: *mut string,
        __args: *const [i8; 16],
    ) {
        __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_517ac(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_i8_array_ref_0_allocator_string_ref_string_ptr_i8_array_ref_36_97cb6(
        p1: allocator_string,
        __p: *mut string,
        __args: *const [i8; 22],
    ) {
        __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_7331d(__p, __args);
    }
}

impl allocator_traits_0d32 {
    #[inline]
    pub unsafe fn construct_90c5(
        p1: allocator_unique_ptr_MockTraceObject,
        __p: *mut unique_ptr_MockTraceObject,
        __args: *mut unique_ptr_MockTraceObject,
    ) {
        __construct_at_f790(__p, __args);
    }
}

impl allocator_traits_0258 {
    #[inline]
    pub unsafe fn construct_a2a1(
        p1: allocator_unique_ptr_ApiTestFuzzer,
        __p: *mut unique_ptr_ApiTestFuzzer,
        __args: *mut unique_ptr_ApiTestFuzzer,
    ) {
        __construct_at_728e(__p, __args);
    }
}

impl allocator_traits_allocator_Global_ArrayBuffer {
    #[inline]
    pub unsafe fn construct_3077(
        p1: allocator_Global_ArrayBuffer,
        __p: *mut Global_ArrayBuffer,
        __args: *mut Isolate,
        __args_4: Local_ArrayBuffer,
    ) {
        __construct_at_6b5b(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Global_Object {
    #[inline]
    pub unsafe fn construct_Global_Object_49e1(
        p1: allocator_Global_Object,
        __p: *mut Global_Object,
        __args: *mut Isolate,
        __args_4: Local_Object,
    ) {
        __construct_at_Global_Object_845d(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_ScriptData {
    #[inline]
    pub unsafe fn construct_ScriptData_0(p1: allocator_ScriptData, __p: *mut StackTrace_ScriptData) {
        __construct_at_ScriptData_ScriptData_ptr(__p);
    }
}

impl allocator_traits_allocator_ScriptIdAndContext {
    #[inline]
    pub unsafe fn construct_ScriptIdAndContext_0(
        p1: allocator_ScriptIdAndContext,
        __p: *mut StackTrace_ScriptIdAndContext,
    ) {
        __construct_at_bd93(__p);
    }

    #[inline]
    pub unsafe fn construct_7f5d(
        p1: allocator_ScriptIdAndContext,
        __p: *mut StackTrace_ScriptIdAndContext,
        __args: StackTrace_ScriptIdAndContext,
    ) {
        __construct_at_e2f1(__p, __args);
    }
}

impl allocator_traits_97ac {
    #[inline]
    pub unsafe fn construct_4199(
        p1: allocator_DirectHandleUnchecked_FixedArray,
        __p: *mut DirectHandleUnchecked_FixedArray,
        __args: DirectHandleUnchecked_FixedArray,
    ) {
        __construct_at_3d4f(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_JSObject {
    #[inline]
    pub unsafe fn construct_Handle_JSObject_eb56(
        p1: allocator_Handle_JSObject,
        __p: *mut Handle_JSObject,
        __args: Handle_JSObject,
    ) {
        __construct_at_Handle_JSObject_7597(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_Name {
    #[inline]
    pub unsafe fn construct_Handle_Name_Handle_Name_ref_0(
        p1: allocator_Handle_Name,
        __p: *mut Handle_Name,
        __args: Handle_Name,
    ) {
        __construct_at_Handle_Name_c0d0(__p, __args);
    }
}

impl allocator_traits_allocator_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn construct_ecf7(
        p1: allocator_LocalUnchecked_Object,
        __p: *mut LocalUnchecked_Object,
        __args: LocalUnchecked_Object,
    ) {
        __construct_at_a327(__p, __args);
    }
}

impl allocator_traits_allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn construct_SymbolVectorElem_0ed8(
        p1: allocator_SymbolVectorElem,
        __p: *mut RegexParser_SymbolVectorElem,
        __args: bool,
        __args_4: *const string,
    ) {
        __construct_at_SymbolVectorElem_3624(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_SymbolVectorElem_deb2(
        p1: allocator_SymbolVectorElem,
        __p: *mut RegexParser_SymbolVectorElem,
        __args: *mut RegexParser_SymbolVectorElem,
    ) {
        __construct_at_SymbolVectorElem_3d22(__p, __args);
    }
}

impl allocator_traits_allocator_JoinableThread_ptr {
    #[inline]
    pub unsafe fn construct_d5ad(
        p1: allocator_JoinableThread_ptr,
        __p: *mut *mut JoinableThread,
        __args: *mut JoinableThread,
    ) {
        __construct_at_a969(__p, __args);
    }
}

impl allocator_traits_allocator_ContextId {
    #[inline]
    pub unsafe fn construct_ContextId_ContextId_0(
        p1: allocator_ContextId,
        __p: *mut Recorder_ContextId,
        __args: Recorder_ContextId,
    ) {
        __construct_at_ContextId_fc43(__p, __args);
    }
}

impl allocator_traits_b0ba {
    #[inline]
    pub unsafe fn destroy_d16c(p1: allocator_def3, __p: *mut DefineNamedOwnICInterceptorConfig) {
        __destroy_at_0dbe(__p);
    }
}

impl allocator_traits_allocator_MetricsRecorder {
    #[inline]
    pub unsafe fn destroy_MetricsRecorder_0(p1: allocator_MetricsRecorder, __p: *mut MetricsRecorder) {
        __destroy_at_MetricsRecorder(__p);
    }
}

impl allocator_traits_6b7a {
    #[inline]
    pub unsafe fn destroy_CustomInSandboxAllocator_0(
        p1: allocator_CustomInSandboxAllocator,
        __p: *mut CustomInSandboxAllocator,
    ) {
        __destroy_at_CustomInSandboxAllocator(__p);
    }
}

impl allocator_traits_allocator_DummyAllocator {
    #[inline]
    pub unsafe fn destroy_DummyAllocator_0(p1: allocator_DummyAllocator, __p: *mut DummyAllocator) {
        __destroy_at_DummyAllocator(__p);
    }
}

impl allocator_traits_6866 {
    #[inline]
    pub unsafe fn destroy_DynamicScriptCompiledEvent_0(
        p1: allocator_DynamicScriptCompiledEvent,
        __p: *mut DynamicScriptCompiledEvent,
    ) {
        __destroy_at_DynamicScriptCompiledEvent(__p);
    }
}

impl allocator_traits_allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn destroy_PersistentScriptData_0(p1: allocator_PersistentScriptData, __p: *mut PersistentScriptData) {
        __destroy_at_PersistentScriptData(__p);
    }
}

impl allocator_traits_fffc {
    #[inline]
    pub unsafe fn destroy_3b33(p1: allocator_9af6, __p: *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306) {
        __destroy_at_6aab(__p);
    }
}

impl allocator_traits_5f22 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_CcTest_ptr_0(p1: allocator_0ea3, __p: *mut pair_const_string_CcTest_ptr) {
        __destroy_at_pair_const_string_CcTest_ptr(__p);
    }
}

impl allocator_traits_2295 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_SymbolInfo_0(p1: allocator_ba38, __p: *mut pair_const_string_SymbolInfo) {
        __destroy_at_pair_const_string_SymbolInfo(__p);
    }
}

impl allocator_traits_0d32 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MockTraceObject_0(
        p1: allocator_unique_ptr_MockTraceObject,
        __p: *mut unique_ptr_MockTraceObject,
    ) {
        __destroy_at_unique_ptr_MockTraceObject(__p);
    }
}

impl allocator_traits_0258 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ApiTestFuzzer_0(
        p1: allocator_unique_ptr_ApiTestFuzzer,
        __p: *mut unique_ptr_ApiTestFuzzer,
    ) {
        __destroy_at_unique_ptr_ApiTestFuzzer(__p);
    }
}

impl allocator_traits_allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn destroy_SymbolVectorElem_0(p1: allocator_SymbolVectorElem, __p: *mut RegexParser_SymbolVectorElem) {
        __destroy_at_SymbolVectorElem(__p);
    }
}

impl allocator_traits_b0ba {
    #[inline]
    pub unsafe fn max_size_de5c(p1: allocator_def3) -> usize {
        usize::MAX / size_of::<DefineNamedOwnICInterceptorConfig>()
    }
}

impl allocator_traits_6866 {
    #[inline]
    pub unsafe fn max_size_ea0b(p1: allocator_DynamicScriptCompiledEvent) -> usize {
        usize::MAX / size_of::<DynamicScriptCompiledEvent>()
    }
}

impl allocator_traits_allocator_PersistentScriptData {
    #[inline]
    pub unsafe fn max_size_allocator_PersistentScriptData_0(p1: allocator_PersistentScriptData) -> usize {
        usize::MAX / size_of::<PersistentScriptData>()
    }
}

impl allocator_traits_79f1 {
    #[inline]
    pub unsafe fn max_size_70f6(p1: allocator_const_RegisterThreadedTest_ptr) -> usize {
        usize::MAX / size_of::<*const RegisterThreadedTest>()
    }
}

impl allocator_traits_2de4 {
    #[inline]
    pub unsafe fn max_size_0479(p1: allocator___hash_node_isize_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_isize_void_ptr>()
    }
}

impl allocator_traits_f14f {
    #[inline]
    pub unsafe fn max_size_e273(p1: allocator_843a) -> usize {
        usize::MAX / size_of::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>()
    }
}

impl allocator_traits_6125 {
    #[inline]
    pub unsafe fn max_size_7be3(p1: allocator_7ea1) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MetricsRecorder_fc58>()
    }
}

impl allocator_traits_d444 {
    #[inline]
    pub unsafe fn max_size_f9e8(p1: allocator_b803) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_e341>() }
}

impl allocator_traits_6389 {
    #[inline]
    pub unsafe fn max_size_2bca(p1: allocator_cd3f) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_DummyAllocator_319b>()
    }
}

impl allocator_traits_5254 {
    #[inline]
    pub unsafe fn max_size_758e(p1: allocator_3a3d) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_NullptrAllocator_99a0>()
    }
}

impl allocator_traits_5296 {
    #[inline]
    pub unsafe fn max_size_af79(p1: allocator_62a5) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>()
    }
}

impl allocator_traits_47e2 {
    #[inline]
    pub unsafe fn max_size_c5a7(p1: allocator_db56) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_usize_allocator_usize>()
    }
}

impl allocator_traits_fffc {
    #[inline]
    pub unsafe fn max_size_bffb(p1: allocator_9af6) -> usize { usize::MAX / size_of::<__tree_node_5fd7>() }
}

impl allocator_traits_33f8 {
    #[inline]
    pub unsafe fn max_size_3216(p1: allocator_9c56) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_i32_usize_void_ptr>()
    }
}

impl allocator_traits_5f22 {
    #[inline]
    pub unsafe fn max_size_690f(p1: allocator_0ea3) -> usize { usize::MAX / size_of::<__tree_node_0b6a>() }
}

impl allocator_traits_2295 {
    #[inline]
    pub unsafe fn max_size_243a(p1: allocator_ba38) -> usize { usize::MAX / size_of::<__tree_node_98ed>() }
}

impl allocator_traits_allocator_pair_u32_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_pair_u32_i32_0(p1: allocator_pair_u32_i32) -> usize {
        usize::MAX / size_of::<pair_u32_i32>()
    }
}

impl allocator_traits_0d32 {
    #[inline]
    pub unsafe fn max_size_3dc9(p1: allocator_unique_ptr_MockTraceObject) -> usize {
        usize::MAX / size_of::<unique_ptr_MockTraceObject>()
    }
}

impl allocator_traits_0258 {
    #[inline]
    pub unsafe fn max_size_d228(p1: allocator_unique_ptr_ApiTestFuzzer) -> usize {
        usize::MAX / size_of::<unique_ptr_ApiTestFuzzer>()
    }
}

impl allocator_traits_allocator_ScriptData {
    #[inline]
    pub unsafe fn max_size_allocator_ScriptData_0(p1: allocator_ScriptData) -> usize {
        usize::MAX / size_of::<StackTrace_ScriptData>()
    }
}

impl allocator_traits_allocator_ScriptIdAndContext {
    #[inline]
    pub unsafe fn max_size_allocator_ScriptIdAndContext_0(p1: allocator_ScriptIdAndContext) -> usize {
        usize::MAX / size_of::<StackTrace_ScriptIdAndContext>()
    }
}

impl allocator_traits_97ac {
    #[inline]
    pub unsafe fn max_size_43e2(p1: allocator_DirectHandleUnchecked_FixedArray) -> usize {
        usize::MAX / size_of::<DirectHandleUnchecked_FixedArray>()
    }
}

impl allocator_traits_allocator_LocalUnchecked_Object {
    #[inline]
    pub unsafe fn max_size_1eab(p1: allocator_LocalUnchecked_Object) -> usize {
        usize::MAX / size_of::<LocalUnchecked_Object>()
    }
}

impl allocator_traits_allocator_SymbolVectorElem {
    #[inline]
    pub unsafe fn max_size_allocator_SymbolVectorElem_0(p1: allocator_SymbolVectorElem) -> usize {
        usize::MAX / size_of::<RegexParser_SymbolVectorElem>()
    }
}

impl allocator_traits_allocator_JoinableThread_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_JoinableThread_ptr_0(p1: allocator_JoinableThread_ptr) -> usize {
        usize::MAX / size_of::<*mut JoinableThread>()
    }
}

impl allocator_traits_allocator_ContextId {
    #[inline]
    pub unsafe fn max_size_allocator_ContextId_0(p1: allocator_ContextId) -> usize {
        usize::MAX / size_of::<Recorder_ContextId>()
    }
}

impl __Cr_allocator_traits_allocator_Node_ptr_39c0b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Node_ptr_0(
        __a: __Cr_allocator_Node_ptr_1afdd,
    ) -> __Cr_allocator_Node_ptr_1afdd {
        __a
    }
}

impl allocator_traits_allocator_CpuProfileDeoptFrame {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_CpuProfileDeoptFrame_0(
        __a: allocator_CpuProfileDeoptFrame,
    ) -> allocator_CpuProfileDeoptFrame {
        __a
    }
}

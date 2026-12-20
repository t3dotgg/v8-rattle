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

use crate::include::v8_context::Context_BackupIncumbentScope;
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::{LocalUnchecked_Object, Local_ArrayBuffer, Local_Context, Local_Object};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object};
use crate::include::v8_profiler::CpuProfileNode;
use crate::lib::__memory::allocator::{allocator_28b7, allocator_i8};
use crate::lib::__tree::__tree_node_2ade;
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__hash_table::__hash_node_u32_void_ptr;
use crate::src::copies::lib::__memory::allocator::allocator___hash_node_u32_void_ptr;
use crate::src::copies::lib::__utility::pair::{pair_const_i32_usize, pair_i32_usize, pair_u32_i32};
use crate::src::handles::handles::{Handle_JSObject, Handle_Name};
use crate::test_::cctest::cctest::{CcTest, RegisterThreadedTest};
use crate::test_::cctest::copies::lib::__hash_table::__hash_node_isize_void_ptr;
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_0ea3, allocator_9af6, allocator_9c56, allocator___hash_node_isize_void_ptr, allocator_ba38,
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
    CustomInSandboxAllocator, CustomInSandboxAllocator_vtable, MetricsRecorder, MetricsRecorder_vtable,
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::{RegexParser_SymbolInfo, RegexParser_SymbolVectorElem};
use crate::test_::cctest::test_lockers::JoinableThread;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

#[inline]
pub unsafe fn construct_at_3cca(
    __location: *mut DefineNamedOwnICInterceptorConfig,
    __args: *const DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    DefineNamedOwnICInterceptorConfig::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_MetricsRecorder_5dc9(
    __location: *mut MetricsRecorder,
    __args: *mut Isolate,
) -> *mut MetricsRecorder {
    rt::new_at(__location, MetricsRecorder::new(__args))
}

#[inline]
pub unsafe fn construct_at_b372(
    __location: *mut CustomInSandboxAllocator,
    __args: *mut IsolateGroup,
) -> *mut CustomInSandboxAllocator {
    rt::new_at(__location, CustomInSandboxAllocator::new(__args))
}

#[inline]
pub unsafe fn construct_at_DummyAllocator_cecf(__location: *mut DummyAllocator) -> *mut DummyAllocator {
    rt::new_at(__location, DummyAllocator::new())
}

#[inline]
pub unsafe fn construct_at_c914(
    __location: *mut DynamicScriptCompiledEvent,
    __args: *mut DynamicScriptCompiledEvent,
) -> *mut DynamicScriptCompiledEvent {
    DynamicScriptCompiledEvent::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_NullptrAllocator_a8eb(__location: *mut NullptrAllocator) -> *mut NullptrAllocator {
    rt::new_at(__location, NullptrAllocator::new())
}

#[inline]
pub unsafe fn construct_at_5542(
    __location: *mut PersistentScriptData,
    __args: *mut PersistentScriptData,
) -> *mut PersistentScriptData {
    PersistentScriptData::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Resolver_Resolver_ptr(
    __location: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
) -> *mut TestWasmAbortStreamingAfterContextDisposal_Resolver {
    rt::new_at(__location, TestWasmAbortStreamingAfterContextDisposal_Resolver::new())
}

#[inline]
pub unsafe fn construct_at_7c75(
    __location: *mut *const RegisterThreadedTest,
    __args: *const RegisterThreadedTest,
) -> *mut *const RegisterThreadedTest {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f322(
    __location: *mut *const CpuProfileNode,
    __args: *const CpuProfileNode,
) -> *mut *const CpuProfileNode {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f28a(
    __location: *mut __hash_node_isize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_isize_void_ptr,
    __args_4: isize,
) -> *mut __hash_node_isize_void_ptr {
    __hash_node_isize_void_ptr::ctor_676c(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_ef33(
    __location: *mut __hash_node_u32_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_u32_void_ptr,
    __args_4: u32,
) -> *mut __hash_node_u32_void_ptr {
    __hash_node_u32_void_ptr::ctor_16e0(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1909(
    __location: *mut __tree_node_5fd7,
    __args: allocator_9af6,
    __args_3: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> *mut __tree_node_5fd7 {
    __tree_node_5fd7::ctor_4989(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4544(
    __location: *mut __tree_node___value_type_i32_usize_void_ptr,
    __args: allocator_9c56,
    __args_3: pair_i32_usize,
) -> *mut __tree_node___value_type_i32_usize_void_ptr {
    __tree_node___value_type_i32_usize_void_ptr::ctor_6be0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_38ec(
    __location: *mut __tree_node_0b6a,
    __args: allocator_0ea3,
    __args_3: *mut string,
    __args_4: *mut *mut CcTest,
) -> *mut __tree_node_0b6a {
    __tree_node_0b6a::ctor_e768(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6033(
    __location: *mut __tree_node_2ade,
    __args: allocator_28b7,
    __args_3: *mut pair_string_usize,
) -> *mut __tree_node_2ade {
    __tree_node_2ade::ctor_b083(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c405(
    __location: *mut __tree_node_98ed,
    __args: allocator_ba38,
    __args_3: *const string,
    __args_4: *mut RegexParser_SymbolInfo,
) -> *mut __tree_node_98ed {
    __tree_node_98ed::ctor_80d3(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b007(
    __location: *mut pair_const_i32_usize,
    __args: pair_i32_usize,
) -> *mut pair_const_i32_usize {
    rt::new_at(__location, pair_const_i32_usize::new_i32_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_3278(
    __location: *mut pair_const_string_CcTest_ptr,
    __args: *mut string,
    __args_3: *mut *mut CcTest,
) -> *mut pair_const_string_CcTest_ptr {
    pair_const_string_CcTest_ptr::ctor_string_CcTest_ptr_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f291(
    __location: *mut pair_const_string_usize,
    __args: *mut pair_string_usize,
) -> *mut pair_const_string_usize {
    pair_const_string_usize::ctor_string_usize_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_de2a(
    __location: *mut pair_const_string_SymbolInfo,
    __args: *const string,
    __args_3: *mut RegexParser_SymbolInfo,
) -> *mut pair_const_string_SymbolInfo {
    pair_const_string_SymbolInfo::ctor_string_ref_SymbolInfo_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1640(
    __location: *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
    __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306::ctor_const_void_ptr_CodeEventEntry_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_u32_i32_3e26(__location: *mut pair_u32_i32, __args: pair_u32_i32) -> *mut pair_u32_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_7df58(
    __location: *mut string,
    __args: *const [i8; 16],
) -> *mut string {
    string::ctor_0(__location, __args as *const i8, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_c359d(
    __location: *mut string,
    __args: *const [i8; 22],
) -> *mut string {
    string::ctor_0(__location, __args as *const i8, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_0869(
    __location: *mut unique_ptr_MockTraceObject,
    __args: *mut unique_ptr_MockTraceObject,
) -> *mut unique_ptr_MockTraceObject {
    rt::new_at(__location, unique_ptr_MockTraceObject::new(__args))
}

#[inline]
pub unsafe fn construct_at_970c(
    __location: *mut unique_ptr_ApiTestFuzzer,
    __args: *mut unique_ptr_ApiTestFuzzer,
) -> *mut unique_ptr_ApiTestFuzzer {
    rt::new_at(__location, unique_ptr_ApiTestFuzzer::new(__args))
}

#[inline]
pub unsafe fn construct_at_e618(
    __location: *mut Context_BackupIncumbentScope,
    __args: Local_Context,
) -> *mut Context_BackupIncumbentScope {
    Context_BackupIncumbentScope::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e9c6(
    __location: *mut Global_ArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_ArrayBuffer,
) -> *mut Global_ArrayBuffer {
    rt::new_at(__location, Global_ArrayBuffer::new_ArrayBuffer(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Global_Object_f587(
    __location: *mut Global_Object,
    __args: *mut Isolate,
    __args_3: Local_Object,
) -> *mut Global_Object {
    rt::new_at(__location, Global_Object::new_Object(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ScriptData_ScriptData_ptr(
    __location: *mut StackTrace_ScriptData,
) -> *mut StackTrace_ScriptData {
    rt::new_at(__location, StackTrace_ScriptData::new())
}

#[inline]
pub unsafe fn construct_at_6b10(
    __location: *mut StackTrace_ScriptIdAndContext,
    __args: StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_989c(__location: *mut StackTrace_ScriptIdAndContext) -> *mut StackTrace_ScriptIdAndContext {
    rt::new_at(__location, StackTrace_ScriptIdAndContext::new())
}

#[inline]
pub unsafe fn construct_at_TryCatch_0d38(__location: *mut TryCatch, __args: *mut Isolate) -> *mut TryCatch {
    TryCatch::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ff5f(
    __location: *mut DirectHandleUnchecked_FixedArray,
    __args: DirectHandleUnchecked_FixedArray,
) -> *mut DirectHandleUnchecked_FixedArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_JSObject_b68d(
    __location: *mut Handle_JSObject,
    __args: Handle_JSObject,
) -> *mut Handle_JSObject {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_Name_f618(__location: *mut Handle_Name, __args: Handle_Name) -> *mut Handle_Name {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_bbcf(
    __location: *mut LocalUnchecked_Object,
    __args: LocalUnchecked_Object,
) -> *mut LocalUnchecked_Object {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SymbolVectorElem_adde(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: bool,
    __args_3: *const string,
) -> *mut RegexParser_SymbolVectorElem {
    RegexParser_SymbolVectorElem::ctor_bool(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_SymbolVectorElem_8c65(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: *mut RegexParser_SymbolVectorElem,
) -> *mut RegexParser_SymbolVectorElem {
    RegexParser_SymbolVectorElem::internal_ctor_SymbolVectorElem_ref_d6041(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6df1(
    __location: *mut *mut JoinableThread,
    __args: *mut JoinableThread,
) -> *mut *mut JoinableThread {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ContextId_5dba(
    __location: *mut Recorder_ContextId,
    __args: Recorder_ContextId,
) -> *mut Recorder_ContextId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dbfc(
    __location: *mut DefineNamedOwnICInterceptorConfig,
    __args: *const DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    construct_at_3cca(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MetricsRecorder_5daf(
    __location: *mut MetricsRecorder,
    __args: *mut Isolate,
) -> *mut MetricsRecorder {
    construct_at_MetricsRecorder_5dc9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e1e2(
    __location: *mut CustomInSandboxAllocator,
    __args: *mut IsolateGroup,
) -> *mut CustomInSandboxAllocator {
    construct_at_b372(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DummyAllocator_6c6e(__location: *mut DummyAllocator) -> *mut DummyAllocator {
    construct_at_DummyAllocator_cecf(__location)
}

#[inline]
pub unsafe fn __construct_at_8a4a(
    __location: *mut DynamicScriptCompiledEvent,
    __args: *mut DynamicScriptCompiledEvent,
) -> *mut DynamicScriptCompiledEvent {
    construct_at_c914(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_NullptrAllocator_9f82(__location: *mut NullptrAllocator) -> *mut NullptrAllocator {
    construct_at_NullptrAllocator_a8eb(__location)
}

#[inline]
pub unsafe fn __construct_at_7e26(
    __location: *mut PersistentScriptData,
    __args: *mut PersistentScriptData,
) -> *mut PersistentScriptData {
    construct_at_5542(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Resolver_Resolver_ptr(
    __location: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
) -> *mut TestWasmAbortStreamingAfterContextDisposal_Resolver {
    construct_at_Resolver_Resolver_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_eb82(
    __location: *mut *const RegisterThreadedTest,
    __args: *const RegisterThreadedTest,
) -> *mut *const RegisterThreadedTest {
    construct_at_7c75(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7a63(
    __location: *mut *const CpuProfileNode,
    __args: *const CpuProfileNode,
) -> *mut *const CpuProfileNode {
    construct_at_f322(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b6ee(
    __location: *mut __hash_node_isize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_isize_void_ptr,
    __args_4: isize,
) -> *mut __hash_node_isize_void_ptr {
    construct_at_f28a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4954(
    __location: *mut __hash_node_u32_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_u32_void_ptr,
    __args_4: u32,
) -> *mut __hash_node_u32_void_ptr {
    construct_at_ef33(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ea07(
    __location: *mut __tree_node_5fd7,
    __args: allocator_9af6,
    __args_3: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> *mut __tree_node_5fd7 {
    construct_at_1909(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0981(
    __location: *mut __tree_node___value_type_i32_usize_void_ptr,
    __args: allocator_9c56,
    __args_3: pair_i32_usize,
) -> *mut __tree_node___value_type_i32_usize_void_ptr {
    construct_at_4544(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1eba(
    __location: *mut __tree_node_0b6a,
    __args: allocator_0ea3,
    __args_3: *mut string,
    __args_4: *mut *mut CcTest,
) -> *mut __tree_node_0b6a {
    construct_at_38ec(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e0e3(
    __location: *mut __tree_node_2ade,
    __args: allocator_28b7,
    __args_3: *mut pair_string_usize,
) -> *mut __tree_node_2ade {
    construct_at_6033(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e47e(
    __location: *mut __tree_node_98ed,
    __args: allocator_ba38,
    __args_3: *const string,
    __args_4: *mut RegexParser_SymbolInfo,
) -> *mut __tree_node_98ed {
    construct_at_c405(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3c20(
    __location: *mut pair_const_i32_usize,
    __args: pair_i32_usize,
) -> *mut pair_const_i32_usize {
    construct_at_b007(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_70f6(
    __location: *mut pair_const_string_CcTest_ptr,
    __args: *mut string,
    __args_3: *mut *mut CcTest,
) -> *mut pair_const_string_CcTest_ptr {
    construct_at_3278(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b2c7(
    __location: *mut pair_const_string_usize,
    __args: *mut pair_string_usize,
) -> *mut pair_const_string_usize {
    construct_at_f291(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_12b4(
    __location: *mut pair_const_string_SymbolInfo,
    __args: *const string,
    __args_3: *mut RegexParser_SymbolInfo,
) -> *mut pair_const_string_SymbolInfo {
    construct_at_de2a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d573(
    __location: *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
    __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
) -> *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
    construct_at_1640(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_i32_2b4a(
    __location: *mut pair_u32_i32,
    __args: pair_u32_i32,
) -> *mut pair_u32_i32 {
    construct_at_pair_u32_i32_3e26(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_517ac(
    __location: *mut string,
    __args: *const [i8; 16],
) -> *mut string {
    __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_7df58(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_42_7331d(
    __location: *mut string,
    __args: *const [i8; 22],
) -> *mut string {
    __Cr_construct_at_string_i8_array_ref_string_ptr_string_ptr_i8_array_ref_35_c359d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f790(
    __location: *mut unique_ptr_MockTraceObject,
    __args: *mut unique_ptr_MockTraceObject,
) -> *mut unique_ptr_MockTraceObject {
    construct_at_0869(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_728e(
    __location: *mut unique_ptr_ApiTestFuzzer,
    __args: *mut unique_ptr_ApiTestFuzzer,
) -> *mut unique_ptr_ApiTestFuzzer {
    construct_at_970c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d029(
    __location: *mut Context_BackupIncumbentScope,
    __args: Local_Context,
) -> *mut Context_BackupIncumbentScope {
    construct_at_e618(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6b5b(
    __location: *mut Global_ArrayBuffer,
    __args: *mut Isolate,
    __args_3: Local_ArrayBuffer,
) -> *mut Global_ArrayBuffer {
    construct_at_e9c6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Global_Object_845d(
    __location: *mut Global_Object,
    __args: *mut Isolate,
    __args_3: Local_Object,
) -> *mut Global_Object {
    construct_at_Global_Object_f587(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ScriptData_ScriptData_ptr(
    __location: *mut StackTrace_ScriptData,
) -> *mut StackTrace_ScriptData {
    construct_at_ScriptData_ScriptData_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_e2f1(
    __location: *mut StackTrace_ScriptIdAndContext,
    __args: StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    construct_at_6b10(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bd93(
    __location: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    construct_at_989c(__location)
}

#[inline]
pub unsafe fn __construct_at_TryCatch_c52d(__location: *mut TryCatch, __args: *mut Isolate) -> *mut TryCatch {
    construct_at_TryCatch_0d38(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3d4f(
    __location: *mut DirectHandleUnchecked_FixedArray,
    __args: DirectHandleUnchecked_FixedArray,
) -> *mut DirectHandleUnchecked_FixedArray {
    construct_at_ff5f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_JSObject_7597(
    __location: *mut Handle_JSObject,
    __args: Handle_JSObject,
) -> *mut Handle_JSObject {
    construct_at_Handle_JSObject_b68d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_Name_c0d0(__location: *mut Handle_Name, __args: Handle_Name) -> *mut Handle_Name {
    construct_at_Handle_Name_f618(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a327(
    __location: *mut LocalUnchecked_Object,
    __args: LocalUnchecked_Object,
) -> *mut LocalUnchecked_Object {
    construct_at_bbcf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SymbolVectorElem_3624(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: bool,
    __args_3: *const string,
) -> *mut RegexParser_SymbolVectorElem {
    construct_at_SymbolVectorElem_adde(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_SymbolVectorElem_3d22(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: *mut RegexParser_SymbolVectorElem,
) -> *mut RegexParser_SymbolVectorElem {
    construct_at_SymbolVectorElem_8c65(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a969(
    __location: *mut *mut JoinableThread,
    __args: *mut JoinableThread,
) -> *mut *mut JoinableThread {
    construct_at_6df1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ContextId_fc43(
    __location: *mut Recorder_ContextId,
    __args: Recorder_ContextId,
) -> *mut Recorder_ContextId {
    construct_at_ContextId_5dba(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_0dbe(__loc: *mut DefineNamedOwnICInterceptorConfig) {
    DefineNamedOwnICInterceptorConfig::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_MetricsRecorder(__loc: *mut MetricsRecorder) {
    ((**(__loc as *const *const MetricsRecorder_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CustomInSandboxAllocator(__loc: *mut CustomInSandboxAllocator) {
    ((**(__loc as *const *const CustomInSandboxAllocator_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DummyAllocator(__loc: *mut DummyAllocator) { DummyAllocator::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DynamicScriptCompiledEvent(__loc: *mut DynamicScriptCompiledEvent) {
    DynamicScriptCompiledEvent::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_PersistentScriptData(__loc: *mut PersistentScriptData) { PersistentScriptData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_CcTest_ptr(__loc: *mut pair_const_string_CcTest_ptr) {
    pair_const_string_CcTest_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_SymbolInfo(__loc: *mut pair_const_string_SymbolInfo) {
    pair_const_string_SymbolInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6aab(__loc: *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306) {
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MockTraceObject(__loc: *mut unique_ptr_MockTraceObject) {
    unique_ptr_MockTraceObject::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ApiTestFuzzer(__loc: *mut unique_ptr_ApiTestFuzzer) {
    unique_ptr_ApiTestFuzzer::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SymbolVectorElem(__loc: *mut RegexParser_SymbolVectorElem) {
    RegexParser_SymbolVectorElem::dtor(__loc);
}

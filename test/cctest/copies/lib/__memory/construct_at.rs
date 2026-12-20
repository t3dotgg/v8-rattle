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

use crate::include::v8_context::{Context, Context_BackupIncumbentScope};
use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::Local;
use crate::lib::__memory::allocator::{allocator, allocator_0ea3, allocator_ba38};
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_5fd7};
use crate::lib::__utility::pair::{pair, pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo};
use crate::lib::string::basic_string;
use crate::opaque::{__value_type_string_CcTest_ptr, __value_type_string_SymbolInfo};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, CustomInSandboxAllocator_vtable, MetricsRecorder, MetricsRecorder_vtable,
    TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::{RegexParser_SymbolInfo, RegexParser_SymbolVectorElem};
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

// construct_at

#[inline]
pub unsafe fn construct_at_4859(
    __location: *mut DefineNamedOwnICInterceptorConfig,
    p1: *const DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    DefineNamedOwnICInterceptorConfig::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_b9ba(
    __location: *mut DynamicScriptCompiledEvent,
    p1: *mut DynamicScriptCompiledEvent,
) -> *mut DynamicScriptCompiledEvent {
    DynamicScriptCompiledEvent::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_1b67(
    __location: *mut PersistentScriptData,
    p1: *mut PersistentScriptData,
) -> *mut PersistentScriptData {
    PersistentScriptData::ctor(__location, p1);
    __location
}

#[inline]
pub unsafe fn construct_at_79e0(
    __location: *mut __tree_node_5fd7,
    __na: allocator<__tree_node_5fd7>,
    __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> *mut __tree_node_5fd7 {
    __tree_node_5fd7::ctor_4989(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1688(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
    __na: allocator_0ea3,
    __args: *mut basic_string<i8>,
    __args_2: *mut *mut CcTest,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr> {
    __Cr___tree_node_c55ed::<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>::ctor_e768(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ecd9(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    __na: allocator_ba38,
    __args: *const basic_string<i8>,
    __args_2: *mut RegexParser_SymbolInfo,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo> {
    __Cr___tree_node_c55ed::<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>::ctor_80d3(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_57ec(
    __location: *mut pair_const_string_SymbolInfo,
    __u1: *const basic_string<i8>,
    __u2: *mut RegexParser_SymbolInfo,
) -> *mut pair_const_string_SymbolInfo {
    pair_const_string_SymbolInfo::ctor_string_ref_SymbolInfo_0(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_b70d(
    __location: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __p: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry> {
    pair::<*const rt::c_void, SamplingTestHelper_CodeEventEntry>::ctor_const_void_ptr_CodeEventEntry_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_fcea(
    __location: *mut Context_BackupIncumbentScope,
    backup_incumbent_context: Local<Context>,
) -> *mut Context_BackupIncumbentScope {
    Context_BackupIncumbentScope::ctor(__location, backup_incumbent_context);
    __location
}

#[inline]
pub unsafe fn construct_at_TryCatch_TryCatch_ptr(__location: *mut TryCatch, isolate: *mut Isolate) -> *mut TryCatch {
    TryCatch::ctor(__location, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_SymbolVectorElem_a888(
    __location: *mut RegexParser_SymbolVectorElem,
    is_def: bool,
    symbol_name: *const basic_string<i8>,
) -> *mut RegexParser_SymbolVectorElem {
    RegexParser_SymbolVectorElem::ctor_bool(__location, is_def, symbol_name);
    __location
}

#[inline]
pub unsafe fn construct_at_SymbolVectorElem_b85c(
    __location: *mut RegexParser_SymbolVectorElem,
    p1: *mut RegexParser_SymbolVectorElem,
) -> *mut RegexParser_SymbolVectorElem {
    RegexParser_SymbolVectorElem::internal_ctor_SymbolVectorElem_ref_d6041(__location, p1);
    __location
}

#[inline]
pub unsafe fn __construct_at_dbfc(
    __location: *mut DefineNamedOwnICInterceptorConfig,
    __args: *const DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    construct_at_4859(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MetricsRecorder_5daf(
    __location: *mut MetricsRecorder,
    __args: *mut Isolate,
) -> *mut MetricsRecorder {
    __Cr_construct_at_T_T_35_d9053::<MetricsRecorder>(__location, MetricsRecorder::new(__args))
}

#[inline]
pub unsafe fn __construct_at_e1e2(
    __location: *mut CustomInSandboxAllocator,
    __args: *mut IsolateGroup,
) -> *mut CustomInSandboxAllocator {
    __Cr_construct_at_T_T_35_d9053::<CustomInSandboxAllocator>(__location, CustomInSandboxAllocator::new(__args))
}

#[inline]
pub unsafe fn __construct_at_DummyAllocator_6c6e(__location: *mut DummyAllocator) -> *mut DummyAllocator {
    __Cr_construct_at_T_T_35_d9053::<DummyAllocator>(__location, DummyAllocator::new())
}

#[inline]
pub unsafe fn __construct_at_8a4a(
    __location: *mut DynamicScriptCompiledEvent,
    __args: *mut DynamicScriptCompiledEvent,
) -> *mut DynamicScriptCompiledEvent {
    construct_at_b9ba(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_NullptrAllocator_9f82(__location: *mut NullptrAllocator) -> *mut NullptrAllocator {
    __Cr_construct_at_T_T_35_d9053::<NullptrAllocator>(__location, NullptrAllocator::new())
}

#[inline]
pub unsafe fn __construct_at_7e26(
    __location: *mut PersistentScriptData,
    __args: *mut PersistentScriptData,
) -> *mut PersistentScriptData {
    construct_at_1b67(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Resolver_Resolver_ptr(
    __location: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
) -> *mut TestWasmAbortStreamingAfterContextDisposal_Resolver {
    __Cr_construct_at_T_T_35_d9053::<TestWasmAbortStreamingAfterContextDisposal_Resolver>(
        __location,
        TestWasmAbortStreamingAfterContextDisposal_Resolver::new(),
    )
}

#[inline]
pub unsafe fn __construct_at_ea07(
    __location: *mut __tree_node_5fd7,
    __args: allocator<__tree_node_5fd7>,
    __args_3: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> *mut __tree_node_5fd7 {
    construct_at_79e0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1eba(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr>,
    __args: allocator_0ea3,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut *mut CcTest,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_CcTest_ptr, pair_const_string_CcTest_ptr> {
    construct_at_1688(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e47e(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    __args: allocator_ba38,
    __args_3: *const basic_string<i8>,
    __args_4: *mut RegexParser_SymbolInfo,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo> {
    construct_at_ecd9(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_12b4(
    __location: *mut pair_const_string_SymbolInfo,
    __args: *const basic_string<i8>,
    __args_3: *mut RegexParser_SymbolInfo,
) -> *mut pair_const_string_SymbolInfo {
    construct_at_57ec(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d573(
    __location: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
) -> *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry> {
    construct_at_b70d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d029(
    __location: *mut Context_BackupIncumbentScope,
    __args: Local<Context>,
) -> *mut Context_BackupIncumbentScope {
    construct_at_fcea(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ScriptData_ScriptData_ptr(
    __location: *mut StackTrace_ScriptData,
) -> *mut StackTrace_ScriptData {
    __Cr_construct_at_T_T_35_d9053::<StackTrace_ScriptData>(__location, StackTrace_ScriptData::new())
}

#[inline]
pub unsafe fn __construct_at_bd93(
    __location: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    __Cr_construct_at_T_T_35_d9053::<StackTrace_ScriptIdAndContext>(__location, StackTrace_ScriptIdAndContext::new())
}

#[inline]
pub unsafe fn __construct_at_TryCatch_c52d(__location: *mut TryCatch, __args: *mut Isolate) -> *mut TryCatch {
    construct_at_TryCatch_TryCatch_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SymbolVectorElem_3624(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: bool,
    __args_3: *const basic_string<i8>,
) -> *mut RegexParser_SymbolVectorElem {
    construct_at_SymbolVectorElem_a888(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_SymbolVectorElem_3d22(
    __location: *mut RegexParser_SymbolVectorElem,
    __args: *mut RegexParser_SymbolVectorElem,
) -> *mut RegexParser_SymbolVectorElem {
    construct_at_SymbolVectorElem_b85c(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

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
pub unsafe fn __destroy_at_pair_const_string_SymbolInfo(__loc: *mut pair_const_string_SymbolInfo) {
    pair_const_string_SymbolInfo::__Cr_dtor_03500(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6aab(__loc: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>) {
    pair::<*const rt::c_void, SamplingTestHelper_CodeEventEntry>::__Cr_dtor_40c4f(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MockTraceObject(__loc: *mut unique_ptr_MockTraceObject) {
    unique_ptr_MockTraceObject::__Cr_dtor_1a1c5(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ApiTestFuzzer(__loc: *mut unique_ptr_ApiTestFuzzer) {
    unique_ptr_ApiTestFuzzer::__Cr_dtor_94c67(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SymbolVectorElem(__loc: *mut RegexParser_SymbolVectorElem) {
    RegexParser_SymbolVectorElem::dtor(__loc);
}

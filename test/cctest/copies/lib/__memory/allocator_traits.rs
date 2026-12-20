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
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::lib::__tree::{__tree_node_5fd7, __tree_node_98ed};
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::test_::cctest::copies::lib::__memory::construct_at::{
    __construct_at_12b4, __construct_at_7e26, __construct_at_8a4a, __construct_at_DummyAllocator_6c6e,
    __construct_at_MetricsRecorder_5daf, __construct_at_NullptrAllocator_9f82, __construct_at_Resolver_Resolver_ptr,
    __construct_at_ScriptData_ScriptData_ptr, __construct_at_SymbolVectorElem_3624,
    __construct_at_SymbolVectorElem_3d22, __construct_at_bd93, __construct_at_d573, __construct_at_dbfc,
    __construct_at_e1e2, __destroy_at_0dbe, __destroy_at_6aab, __destroy_at_CustomInSandboxAllocator,
    __destroy_at_DummyAllocator, __destroy_at_DynamicScriptCompiledEvent, __destroy_at_MetricsRecorder,
    __destroy_at_PersistentScriptData, __destroy_at_SymbolVectorElem, __destroy_at_pair_const_string_SymbolInfo,
    __destroy_at_unique_ptr_ApiTestFuzzer, __destroy_at_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, MetricsRecorder, TestWasmAbortStreamingAfterContextDisposal_Resolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::{RegexParser_SymbolInfo, RegexParser_SymbolVectorElem};
use crate::test_::cctest::test_sampler_api::SamplingTestHelper_CodeEventEntry;

impl allocator_traits<allocator<DefineNamedOwnICInterceptorConfig>> {
    #[inline]
    pub unsafe fn construct_fdb7(
        p1: allocator<DefineNamedOwnICInterceptorConfig>,
        __p: *mut DefineNamedOwnICInterceptorConfig,
        __args: *const DefineNamedOwnICInterceptorConfig,
    ) {
        __construct_at_dbfc(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_d16c(
        p1: allocator<DefineNamedOwnICInterceptorConfig>,
        __p: *mut DefineNamedOwnICInterceptorConfig,
    ) {
        __destroy_at_0dbe(__p);
    }
}

impl allocator_traits<allocator<MetricsRecorder>> {
    #[inline]
    pub unsafe fn construct_MetricsRecorder_aecb(
        p1: allocator<MetricsRecorder>,
        __p: *mut MetricsRecorder,
        __args: *mut Isolate,
    ) {
        __construct_at_MetricsRecorder_5daf(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MetricsRecorder_0_allocator_MetricsRecorder_ref_MetricsRecorder_p_544af(
        p1: allocator<MetricsRecorder>,
        __p: *mut MetricsRecorder,
    ) {
        __destroy_at_MetricsRecorder(__p);
    }
}

impl allocator_traits<allocator<CustomInSandboxAllocator>> {
    #[inline]
    pub unsafe fn construct_1f81(
        p1: allocator<CustomInSandboxAllocator>,
        __p: *mut CustomInSandboxAllocator,
        __args: *mut IsolateGroup,
    ) {
        __construct_at_e1e2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CustomInSandboxAllocator_0(
        p1: allocator<CustomInSandboxAllocator>,
        __p: *mut CustomInSandboxAllocator,
    ) {
        __destroy_at_CustomInSandboxAllocator(__p);
    }
}

impl allocator_traits<allocator<DummyAllocator>> {
    #[inline]
    pub unsafe fn construct_DummyAllocator_0(p1: allocator<DummyAllocator>, __p: *mut DummyAllocator) {
        __construct_at_DummyAllocator_6c6e(__p);
    }

    #[inline]
    pub unsafe fn destroy_DummyAllocator_0(p1: allocator<DummyAllocator>, __p: *mut DummyAllocator) {
        __destroy_at_DummyAllocator(__p);
    }
}

impl allocator_traits<allocator<DynamicScriptCompiledEvent>> {
    #[inline]
    pub unsafe fn construct_ecf2(
        p1: allocator<DynamicScriptCompiledEvent>,
        __p: *mut DynamicScriptCompiledEvent,
        __args: *mut DynamicScriptCompiledEvent,
    ) {
        __construct_at_8a4a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DynamicScriptCompiledEvent_0(
        p1: allocator<DynamicScriptCompiledEvent>,
        __p: *mut DynamicScriptCompiledEvent,
    ) {
        __destroy_at_DynamicScriptCompiledEvent(__p);
    }
}

impl allocator_traits<allocator<NullptrAllocator>> {
    #[inline]
    pub unsafe fn construct_NullptrAllocator_0(p1: allocator<NullptrAllocator>, __p: *mut NullptrAllocator) {
        __construct_at_NullptrAllocator_9f82(__p);
    }
}

impl allocator_traits<allocator<PersistentScriptData>> {
    #[inline]
    pub unsafe fn construct_2897(
        p1: allocator<PersistentScriptData>,
        __p: *mut PersistentScriptData,
        __args: *mut PersistentScriptData,
    ) {
        __construct_at_7e26(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_PersistentScriptData_0(p1: allocator<PersistentScriptData>, __p: *mut PersistentScriptData) {
        __destroy_at_PersistentScriptData(__p);
    }
}

impl allocator_traits<allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>> {
    #[inline]
    pub unsafe fn __Cr_construct_Resolver_0_allocator_Resolver_ref_Resolver_ptr_361_35213(
        p1: allocator<TestWasmAbortStreamingAfterContextDisposal_Resolver>,
        __p: *mut TestWasmAbortStreamingAfterContextDisposal_Resolver,
    ) {
        __construct_at_Resolver_Resolver_ptr(__p);
    }
}

impl allocator_traits<allocator<__tree_node_5fd7>> {
    #[inline]
    pub unsafe fn construct_f5f9(
        p1: allocator<__tree_node_5fd7>,
        __p: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
        __args: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) {
        __construct_at_d573(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_3b33(
        p1: allocator<__tree_node_5fd7>,
        __p: *mut pair<*const rt::c_void, SamplingTestHelper_CodeEventEntry>,
    ) {
        __destroy_at_6aab(__p);
    }
}

impl allocator_traits<allocator<__tree_node_98ed>> {
    #[inline]
    pub unsafe fn construct_09ad(
        p1: allocator<__tree_node_98ed>,
        __p: *mut pair<string, RegexParser_SymbolInfo>,
        __args: *const string,
        __args_4: *mut RegexParser_SymbolInfo,
    ) {
        __construct_at_12b4(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_SymbolInfo_0(
        p1: allocator<__tree_node_98ed>,
        __p: *mut pair<string, RegexParser_SymbolInfo>,
    ) {
        __destroy_at_pair_const_string_SymbolInfo(__p);
    }
}

impl allocator_traits<allocator<StackTrace_ScriptData>> {
    #[inline]
    pub unsafe fn construct_ScriptData_0(p1: allocator<StackTrace_ScriptData>, __p: *mut StackTrace_ScriptData) {
        __construct_at_ScriptData_ScriptData_ptr(__p);
    }
}

impl allocator_traits<allocator<StackTrace_ScriptIdAndContext>> {
    #[inline]
    pub unsafe fn construct_ScriptIdAndContext_0(
        p1: allocator<StackTrace_ScriptIdAndContext>,
        __p: *mut StackTrace_ScriptIdAndContext,
    ) {
        __construct_at_bd93(__p);
    }
}

impl allocator_traits<allocator<RegexParser_SymbolVectorElem>> {
    #[inline]
    pub unsafe fn construct_SymbolVectorElem_0ed8(
        p1: allocator<RegexParser_SymbolVectorElem>,
        __p: *mut RegexParser_SymbolVectorElem,
        __args: bool,
        __args_4: *const string,
    ) {
        __construct_at_SymbolVectorElem_3624(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_SymbolVectorElem_deb2(
        p1: allocator<RegexParser_SymbolVectorElem>,
        __p: *mut RegexParser_SymbolVectorElem,
        __args: *mut RegexParser_SymbolVectorElem,
    ) {
        __construct_at_SymbolVectorElem_3d22(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SymbolVectorElem_0(
        p1: allocator<RegexParser_SymbolVectorElem>,
        __p: *mut RegexParser_SymbolVectorElem,
    ) {
        __destroy_at_SymbolVectorElem(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_MockTraceObject>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MockTraceObject_0(
        p1: allocator<unique_ptr_MockTraceObject>,
        __p: *mut unique_ptr_MockTraceObject,
    ) {
        __destroy_at_unique_ptr_MockTraceObject(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ApiTestFuzzer>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ApiTestFuzzer_0(
        p1: allocator<unique_ptr_ApiTestFuzzer>,
        __p: *mut unique_ptr_ApiTestFuzzer,
    ) {
        __destroy_at_unique_ptr_ApiTestFuzzer(__p);
    }
}

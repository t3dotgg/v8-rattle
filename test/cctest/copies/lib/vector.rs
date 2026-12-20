//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::include::v8_debug::{ScriptIdAndContext, StackTraceScriptData};
use crate::include::v8_metrics::RecorderContextId;
use crate::include::v8_profiler::AllocationProfileNode;
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::split_buffer::{__split_buffer, __split_buffer_size_layout};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorApiTestFuzzer, VectorArrayBuffer, VectorConstructTransactionAllocationProfileNode,
    VectorConstructTransactionCodeEntry, VectorConstructTransactionDefineNamedOwnICInterceptorConfig,
    VectorConstructTransactionScriptData, VectorConstructTransactionScriptIdAndContext,
    VectorConstructTransactionU32PairI32, VectorU32PairI32, __vector_layout, vector,
};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

impl rt::Destroy for VectorConstructTransactionDefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefineNamedOwnICInterceptorConfig) {
        VectorConstructTransactionDefineNamedOwnICInterceptorConfig::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairI32) {
        VectorConstructTransactionU32PairI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileNode) {
        VectorConstructTransactionAllocationProfileNode::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScriptData) {
        VectorConstructTransactionScriptData::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionScriptIdAndContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScriptIdAndContext) {
        VectorConstructTransactionScriptIdAndContext::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCodeEntry) {
        VectorConstructTransactionCodeEntry::destroy(this)
    }
}

impl rt::Destroy for vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>,
    ) {
        vector::destroy_2(this)
    }
}

impl rt::Destroy for vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>) {
        vector::destroy_2(this)
    }
}

impl rt::Destroy for vector<PersistentScriptData, allocator<PersistentScriptData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PersistentScriptData, allocator<PersistentScriptData>>) {
        vector::destroy_2(this)
    }
}

impl rt::Destroy for vector<*const RegisterThreadedTest, allocator<*const RegisterThreadedTest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const RegisterThreadedTest, allocator<*const RegisterThreadedTest>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for VectorU32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairI32) { VectorU32PairI32::destroy(this) }
}

impl rt::Destroy for VectorApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorApiTestFuzzer) { VectorApiTestFuzzer::destroy_2(this) }
}

impl rt::Destroy for vector<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut AllocationProfileNode, allocator<*mut AllocationProfileNode>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for VectorArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorArrayBuffer) { VectorArrayBuffer::destroy_2(this) }
}

impl rt::Destroy for vector<StackTraceScriptData, allocator<StackTraceScriptData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StackTraceScriptData, allocator<StackTraceScriptData>>) {
        vector::destroy(this)
    }
}

impl rt::Destroy for vector<ScriptIdAndContext, allocator<ScriptIdAndContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<SymbolVectorElem, allocator<SymbolVectorElem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SymbolVectorElem, allocator<SymbolVectorElem>>) { vector::destroy_2(this) }
}

impl rt::Destroy for vector<*mut JoinableThread, allocator<*mut JoinableThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut JoinableThread, allocator<*mut JoinableThread>>) { vector::destroy(this) }
}

impl rt::Destroy for vector<RecorderContextId, allocator<RecorderContextId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RecorderContextId, allocator<RecorderContextId>>) { vector::destroy(this) }
}

impl vector<SymbolVectorElem, allocator<SymbolVectorElem>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_bool(
        this: *mut Self,
        __args: *mut bool,
        __args_2: *const string,
    ) -> *mut SymbolVectorElem {
        rt::scoped!(
            __split_buffer<SymbolVectorElem>,
            v = __split_buffer::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<SymbolVectorElem>>::construct_with_2_args::<
            SymbolVectorElem,
            bool,
            *const string,
            allocator<SymbolVectorElem>,
            bool,
            *const string,
        >(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end, *__args, __args_2);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer(&raw mut (*this).__layout, &raw mut v);
        end
    }
}

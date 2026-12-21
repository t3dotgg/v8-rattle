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
use crate::lib::memory::allocator;
use crate::lib::vector::{
    VectorApiTestFuzzer, VectorArrayBuffer, VectorConstructTransactionAllocationProfileNode,
    VectorConstructTransactionCodeEntry, VectorConstructTransactionDefineNamedOwnICInterceptorConfig,
    VectorConstructTransactionScriptData, VectorConstructTransactionScriptIdAndContext,
    VectorConstructTransactionU32PairI32, VectorU32PairI32, vector,
};
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for VectorConstructTransactionDefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefineNamedOwnICInterceptorConfig) {
        VectorConstructTransactionDefineNamedOwnICInterceptorConfig::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairI32) {
        VectorConstructTransactionU32PairI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocationProfileNode) {
        VectorConstructTransactionAllocationProfileNode::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScriptData) {
        VectorConstructTransactionScriptData::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionScriptIdAndContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScriptIdAndContext) {
        VectorConstructTransactionScriptIdAndContext::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCodeEntry) {
        VectorConstructTransactionCodeEntry::destroy(&*this)
    }
}

impl rt::Destroy for vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>,
    ) {
        vector::<DefineNamedOwnICInterceptorConfig, allocator<DefineNamedOwnICInterceptorConfig>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>) {
        vector::<DynamicScriptCompiledEvent, allocator<DynamicScriptCompiledEvent>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<PersistentScriptData, allocator<PersistentScriptData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PersistentScriptData, allocator<PersistentScriptData>>) {
        vector::<PersistentScriptData, allocator<PersistentScriptData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<RegisterThreadedTest>, allocator<Ptr<RegisterThreadedTest>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<RegisterThreadedTest>, allocator<Ptr<RegisterThreadedTest>>>) {
        vector::<Ptr<RegisterThreadedTest>, allocator<Ptr<RegisterThreadedTest>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorU32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairI32) { VectorU32PairI32::destroy(&*this) }
}

impl rt::Destroy for VectorApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorApiTestFuzzer) { VectorApiTestFuzzer::destroy_2(&*this) }
}

impl rt::Destroy for vector<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>) {
        vector::<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorArrayBuffer) { VectorArrayBuffer::destroy_2(&*this) }
}

impl rt::Destroy for vector<StackTraceScriptData, allocator<StackTraceScriptData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StackTraceScriptData, allocator<StackTraceScriptData>>) {
        vector::<StackTraceScriptData, allocator<StackTraceScriptData>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ScriptIdAndContext, allocator<ScriptIdAndContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ScriptIdAndContext, allocator<ScriptIdAndContext>>) {
        vector::<ScriptIdAndContext, allocator<ScriptIdAndContext>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SymbolVectorElem, allocator<SymbolVectorElem>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SymbolVectorElem, allocator<SymbolVectorElem>>) {
        vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>) {
        vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<RecorderContextId, allocator<RecorderContextId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RecorderContextId, allocator<RecorderContextId>>) {
        vector::<RecorderContextId, allocator<RecorderContextId>>::destroy(&*this)
    }
}

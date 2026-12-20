//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::lib::vector::{
    VectorAllocationProfileNode, VectorApiTestFuzzer, VectorArrayBuffer,
    VectorConstructTransactionAllocationProfileNode, VectorConstructTransactionCodeEntry,
    VectorConstructTransactionDefineNamedOwnICInterceptorConfig, VectorConstructTransactionScriptData,
    VectorConstructTransactionScriptIdAndContext, VectorConstructTransactionU32PairAllocatorI32, VectorContextId,
    VectorDefineNamedOwnICInterceptorConfig, VectorDynamicScriptCompiledEvent, VectorJoinableThread,
    VectorPersistentScriptData, VectorRegisterThreadedTest, VectorScriptData, VectorScriptIdAndContext,
    VectorSymbolVectorElem, VectorU32PairAllocatorI32,
};

impl rt::Destroy for VectorConstructTransactionDefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefineNamedOwnICInterceptorConfig) {
        VectorConstructTransactionDefineNamedOwnICInterceptorConfig::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32PairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32PairAllocatorI32) {
        VectorConstructTransactionU32PairAllocatorI32::destroy(this)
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

impl rt::Destroy for VectorDefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDefineNamedOwnICInterceptorConfig) {
        VectorDefineNamedOwnICInterceptorConfig::destroy_2(this)
    }
}

impl rt::Destroy for VectorDynamicScriptCompiledEvent {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDynamicScriptCompiledEvent) { VectorDynamicScriptCompiledEvent::destroy_2(this) }
}

impl rt::Destroy for VectorPersistentScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPersistentScriptData) { VectorPersistentScriptData::destroy_2(this) }
}

impl rt::Destroy for VectorRegisterThreadedTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRegisterThreadedTest) { VectorRegisterThreadedTest::destroy(this) }
}

impl rt::Destroy for VectorU32PairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32PairAllocatorI32) { VectorU32PairAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorApiTestFuzzer) { VectorApiTestFuzzer::destroy_2(this) }
}

impl rt::Destroy for VectorAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAllocationProfileNode) { VectorAllocationProfileNode::destroy(this) }
}

impl rt::Destroy for VectorArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorArrayBuffer) { VectorArrayBuffer::destroy_2(this) }
}

impl rt::Destroy for VectorScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptData) { VectorScriptData::destroy(this) }
}

impl rt::Destroy for VectorScriptIdAndContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScriptIdAndContext) { VectorScriptIdAndContext::destroy(this) }
}

impl rt::Destroy for VectorSymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSymbolVectorElem) { VectorSymbolVectorElem::destroy_2(this) }
}

impl rt::Destroy for VectorJoinableThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJoinableThread) { VectorJoinableThread::destroy(this) }
}

impl rt::Destroy for VectorContextId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorContextId) { VectorContextId::destroy(this) }
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer
// What libv8.so has in another form than src/copies/lib/split_buffer.rs, or alone.

use super::*;
use crate::lib::memory::__allocation_result;
use crate::lib::split_buffer::SplitBufferFnAllocator;
use crate::lib::tuple::TupleFlagPtr;
use crate::lib::utility::PairFn_3;

impl rt::Destroy for SplitBufferConstructTransactionFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFn) {
        SplitBufferConstructTransactionFn::destroy::<
            __split_buffer_pointer_layout<
                *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            >,
        >(this)
    }
}

impl rt::Destroy for __split_buffer<StackTraceDebugDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StackTraceDebugDetails>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PageStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PageStatistics>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<SpaceStatistics> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SpaceStatistics>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<SweptPageState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SweptPageState>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<WorklistLocal<TaggedHeapObject, 64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WorklistLocal<TaggedHeapObject, 64>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<__state> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<__state>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<pair<i32, String16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<i32, String16>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PairU8SpanDomainDispatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanDomainDispatcher>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<pair<u32, CallTargetVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, CallTargetVector>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy
    for SplitBufferAllocator<
        *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >,
    ) {
        SplitBufferAllocator::destroy(this)
    }
}

impl rt::Destroy
    for __split_buffer<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >,
    ) {
        __split_buffer::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<BackingStore>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<Global<Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<Global<Value>>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<backing_store::BackingStore>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<backing_store::BackingStore>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<NativeModule>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<SectionBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<SectionBuffer>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<AsyncStackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<AsyncStackTrace>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<V8DebuggerScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<V8DebuggerScript>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<TupleFlagPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleFlagPtr>) { __split_buffer::destroy(this) }
}

impl rt::Destroy for __split_buffer<UniquePtrArray_2<[i8; 0], *mut i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrArray_2<[i8; 0], *mut i8>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BaseSpace, default_delete<BaseSpace>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Task, default_delete<Task>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<UpdatingItem, default_delete<UpdatingItem>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CompilationEventCallback, default_delete<CompilationEventCallback>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<
            DefaultWorkerThreadsTaskRunnerWorkerThread,
            default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<
                DefaultWorkerThreadsTaskRunnerWorkerThread,
                default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread>,
            >,
        >,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BreakLocation, default_delete<BreakLocation>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallFrame, default_delete<CallFrame>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<DebugSymbols, default_delete<DebugSymbols>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Location, default_delete<Location>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Location, default_delete<Location>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<LocationRange, default_delete<LocationRange>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ResolvedBreakpoint, default_delete<ResolvedBreakpoint>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Scope, default_delete<Scope>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Scope, default_delete<Scope>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptPosition, default_delete<ScriptPosition>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CoverageRange, default_delete<CoverageRange>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<Profiler::ProfileNode, default_delete<Profiler::ProfileNode>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<ScriptCoverage, default_delete<ScriptCoverage>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CallArgument, default_delete<CallArgument>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Runtime::CallFrame, default_delete<Runtime::CallFrame>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EntryPreview, default_delete<EntryPreview>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>>,
    ) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PropertyPreview, default_delete<PropertyPreview>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<RemoteObject, default_delete<RemoteObject>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Domain, default_delete<Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Domain, default_delete<Domain>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Protocol::Value, default_delete<Protocol::Value>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<u8, allocator<u8>>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<vector<ValueType, allocator<ValueType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<ValueType, allocator<ValueType>>>) {
        __split_buffer::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<weak_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<weak_ptr<NativeModule>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CompiledWasmModule>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CpuProfileDeoptInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CpuProfileDeoptInfo>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Global<ArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<ArrayBuffer>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Global<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Object>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Global<v8_primitive::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<v8_primitive::String>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Global<Script>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Script>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<UniqueArray<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniqueArray<i8>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Part> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Part>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PatternData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternData>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PatternItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PatternItem>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u8>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ChunkedStreamChunk<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkedStreamChunk<u16>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CodeCommentEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CodeCommentEntry>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ContextWorklistPair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextWorklistPair>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CoverageFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageFunction>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CoverageScript> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CoverageScript>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ContextChainElement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ContextChainElement>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DeferredFinalizationJobData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeferredFinalizationJobData>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u8>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<JsonContinuation<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonContinuation<u16>>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PooledVirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledVirtualMemory>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PerClientSafepointData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PerClientSafepointData>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PooledPage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PooledPage>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<Utf8ExternalStreamingStreamChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Utf8ExternalStreamingStreamChunk>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<VirtualMemory> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VirtualMemory>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<LoopUsedNodes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LoopUsedNodes>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DebugSideTableBuilderEntryBuilder> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableBuilderEntryBuilder>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<WeakScriptHandle> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WeakScriptHandle>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<NameMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameMap>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CachedDebuggingCode>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableEntry>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DeserializationUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DeserializationUnit>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<UnpublishedWasmCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UnpublishedWasmCode>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<WasmCompilationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCompilationResult>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ExportData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ExportData>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DelayedEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DelayedEntry>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<EntryMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EntryMirror>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<DisassemblyChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DisassemblyChunk>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<InternalPropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InternalPropertyMirror>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PrivatePropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrivatePropertyMirror>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<PropertyMirror> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PropertyMirror>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<String16>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for __split_buffer<ProfileDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProfileDescriptor>) { __split_buffer::destroy_2(this) }
}

impl rt::Destroy for SplitBufferFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFnAllocator) { SplitBufferFnAllocator::destroy(this) }
}

impl __split_buffer_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: StrongRootAllocatorUsize) {
        *(this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>) =
            __split_buffer_size_layout_2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_mut::<_, __allocation_result<*mut usize>, _>(
                __split_buffer_size_layout_2::__get_allocator(
                    this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
                ),
                __cap,
            );
            __split_buffer_size_layout_2::__set_data(
                this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout_2::__front_cap(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
        )
        .add(__start);
        __split_buffer_size_layout_2::__set_valid_range(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
            begin,
            begin,
        );
        __split_buffer_size_layout_2::__set_capacity(
            this as *mut __split_buffer_size_layout_2<usize, StrongRootAllocatorUsize>,
            __cap,
        );
    }
}

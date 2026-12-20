// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::gen_::include::inspector::Debugger::{SearchMatch, SearchMatchVtable};
use crate::gen_::include::inspector::Schema::{Domain, DomainVtable};
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Console::{
    ConsoleMessage, ConsoleMessageVtable, DomainDispatcherImpl, DomainDispatcherImplVtable,
};
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocationVtable, CallFrame, CallFrameVtable, DebugSymbols, DebugSymbolsVtable, Location, LocationRange,
    LocationRangeVtable, LocationVtable, ResolvedBreakpoint, ResolvedBreakpointVtable, ScopeVtable, ScriptPosition,
    ScriptPositionVtable, WasmDisassemblyChunk, WasmDisassemblyChunkVtable,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    CollectGarbageCallback, CollectGarbageCallbackImpl, CollectGarbageCallbackImplVtable, CollectGarbageCallbackVtable,
    SamplingHeapProfile, SamplingHeapProfileNode, SamplingHeapProfileNodeVtable, SamplingHeapProfileSample,
    SamplingHeapProfileSampleVtable, SamplingHeapProfileVtable, TakeHeapSnapshotCallback, TakeHeapSnapshotCallbackImpl,
    TakeHeapSnapshotCallbackImplVtable, TakeHeapSnapshotCallbackVtable,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, CoverageRangeVtable, FunctionCoverage, FunctionCoverageVtable, PositionTickInfo,
    PositionTickInfoVtable, Profile, ProfileNode, ProfileNodeVtable, ProfileVtable, ScriptCoverage,
    ScriptCoverageVtable,
};
use crate::gen_::src::inspector::protocol::Protocol::{
    BinaryValue, BinaryValueVtable, DictionaryValue, DictionaryValueVtable, FundamentalValue, FundamentalValueVtable,
    ListValue, ListValueVtable, Object, ObjectVtable, StringValue, StringValueVtable, ValueVtable,
};
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallback, AwaitPromiseCallbackImpl, AwaitPromiseCallbackImplVtable, AwaitPromiseCallbackVtable,
    BackendEvaluateCallback, BackendEvaluateCallbackVtable, CallArgument, CallArgumentVtable, CallFunctionOnCallback,
    CallFunctionOnCallbackImpl, CallFunctionOnCallbackImplVtable, CallFunctionOnCallbackVtable, CustomPreview,
    CustomPreviewVtable, DeepSerializedValue, DeepSerializedValueVtable, EntryPreview, EntryPreviewVtable,
    EvaluateCallbackImpl, EvaluateCallbackImplVtable, ExceptionDetails, ExceptionDetailsVtable,
    ExecutionContextDescription, ExecutionContextDescriptionVtable, InternalPropertyDescriptor,
    InternalPropertyDescriptorVtable, ObjectPreview, ObjectPreviewVtable, PrivatePropertyDescriptor,
    PrivatePropertyDescriptorVtable, PropertyDescriptor, PropertyDescriptorVtable, PropertyPreview,
    PropertyPreviewVtable, RemoteObject, RemoteObjectVtable, RunScriptCallback, RunScriptCallbackImpl,
    RunScriptCallbackImplVtable, RunScriptCallbackVtable, SerializationOptions, SerializationOptionsVtable, StackTrace,
    StackTraceId, StackTraceIdVtable, StackTraceVtable, TerminateExecutionCallback, TerminateExecutionCallbackImpl,
    TerminateExecutionCallbackImplVtable, TerminateExecutionCallbackVtable,
};
use crate::imports::{
    __get_deleter, __get_sp_mut, construct_8, construct_copy, construct_copy_localized_number_formatter,
    construct_copy_unicode_string, construct_move, construct_move_localized_number_formatter,
    construct_move_unicode_string, construct_with_locale_and_nf_to_adopt, destroy_28, destroy_46, destroy_47, lock_3,
    unlock_2,
};
use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::cppgc::{heap, platform};
use crate::include::cppgc::common::{EmbedderStackState, StackStartScope};
use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceBaseVtable};
use crate::include::cppgc::heap::{
    HeapMarkingType, HeapOptions, HeapResourceConstraints, HeapSweepingType, HeapVtable, StackStartMarker, StackSupport,
};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::{Visitor, VisitorVtable};
use crate::include::libplatform::v8_tracing;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferVtable, TraceWriter, TraceWriterVtable};
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_callbacks::JitCodeEvent;
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::{CppHeap, CppHeapVtable, CustomSpaceStatisticsReceiver, CustomSpaceStatisticsReceiverVtable};
use crate::include::v8_extension::{Extension, ExtensionVtable};
use crate::include::v8_inspector::{
    StringBuffer, StringBufferVtable, V8Inspector, V8InspectorClient, V8InspectorSession,
    V8InspectorSessionInspectable, V8InspectorSessionInspectableVtable, V8InspectorSessionVtable, V8InspectorVtable,
    V8StackTrace, V8StackTraceVtable,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{
    ConvertableToTraceFormat, ConvertableToTraceFormatVtable, IdleTask, IdleTaskVtable, JobHandle, JobHandleVtable,
    JobTask, JobTaskVtable, PageAllocator, PageAllocatorVtable, Platform, PlatformVtable, ScopedBlockingCall,
    ScopedBlockingCallVtable, ScopedBoostablePriority, ScopedBoostablePriorityVtable, Task, TaskPriority, TaskRunner,
    TaskVtable, TracingController, TracingControllerVtable, VirtualAddressSpace,
};
use crate::include::v8_primitive::Primitive;
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileVtable, DiscardedSamplesDelegate, DiscardedSamplesDelegateVtable,
    EmbedderGraphNode, EmbedderGraphNodeVtable,
};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_script::{
    CompilationDetails, ExternalSourceStream, ExternalSourceStreamBase, ExternalSourceStreamBaseVtable,
    ExternalSourceStreamVtable, FlexibleExternalSourceStream, FlexibleExternalSourceStreamVtable,
    ScriptCompilerCompileOptions, ScriptType,
};
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegateVtable, MeasureMemoryMode};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::memory;
use crate::lib::algorithm::{
    __in_out_result, __rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range, __unwrap_range_2, copy_ptr_ptr_3,
};
use crate::lib::atomic::{AtomicBaseBool, AtomicBaseWasmDetectedFeatures, AtomicBaseWellKnownImport, AtomicUsize, atomic};
use crate::lib::functional::{__policy_storage, function, function_115, function_3, function_72, function_81, function_82};
use crate::lib::hash_table::{
    HashNodeCallProbabilities, HashNodeI32Map, HashNodeIsize, HashNodeString, HashNodeWeakScriptHandle, __hash_node,
    __hash_node_destructor,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::MapV8InspectorSessionImpl;
use crate::lib::memory::{
    AllocationGuardAstRawString, AllocationGuardAsyncCallbacks, AllocationGuardAsyncCompilationResolver,
    AllocationGuardAsyncInstantiateCompileResultResolver, AllocationGuardAsyncStackTrace,
    AllocationGuardBasicBlockProfilerData, AllocationGuardBoolSharedPtrEmplaceAllocator,
    AllocationGuardChunkedStreamChunk, AllocationGuardChunkedStreamChunk_2, AllocationGuardCodeCacheForTesting,
    AllocationGuardCounters, AllocationGuardCppgcPlatformAdapter, AllocationGuardDefaultForegroundTaskRunner,
    AllocationGuardDefaultInSandboxAllocator, AllocationGuardDefaultJobState,
    AllocationGuardDefaultWorkerThreadsTaskRunner, AllocationGuardEntryBuilder,
    AllocationGuardFlexibleExternalSourceStreamChunk, AllocationGuardFutexManagedObjectWaitList,
    AllocationGuardHeapNumberRequest, AllocationGuardIcuBreakIteratorWithText, AllocationGuardImplResolver,
    AllocationGuardInjectedScript, AllocationGuardLocalizedNumberFormatter, AllocationGuardMemoryMeasurementRequest,
    AllocationGuardMessageDetails, AllocationGuardNativeModuleWireBytesStorage, AllocationGuardOperationsBarrier,
    AllocationGuardOsrHelper, AllocationGuardRecorder, AllocationGuardRelativeDateTimeFormatter,
    AllocationGuardSectionBuffer, AllocationGuardStackFrame, AllocationGuardStringSharedPtrEmplaceAllocator,
    AllocationGuardU8UniqueArraySharedPtrEmplaceAllocator, AllocationGuardU8VectorSharedPtrEmplaceAllocator,
    AllocationGuardUtf8ExternalStreamingStreamChunk, AllocationGuardV8DebuggerBarrier, AllocationGuardValue,
    AllocationGuardWasmDispatchTableData, AllocationGuardWasmModule, AllocationGuardWasmModuleCoverageData,
    AllocationGuardWasmStreaming, AllocationGuardWasmWrapperHandle, AllocatorDestroyRangeReverseContextGlobalPair,
    AllocatorDestroyRangeReverseHeapObject, AllocatorDestroyRangeReverseI32, AllocatorDestroyRangeReverseI8UniqueArray,
    AllocatorDestroyRangeReverseLocale, AllocatorDestroyRangeReversePatternData,
    AllocatorDestroyRangeReversePatternItem, AllocatorDestroyRangeReverseString16Pair,
    AllocatorDestroyRangeReverseStringBasicString, AllocatorDestroyRangeReverseU16, AllocatorDestroyRangeReverseU8,
    AllocatorDestroyRangeReverseUnicodeString, AllocatorEphemeronHashTable, AllocatorI32HashValueTypeHashNodeI32,
    AllocatorIsolatePtrValueTypeTreeNode, AllocatorString16PairDictionaryValue,
    AllocatorStringHashValueTypeHashNodeI32, AllocatorStringHashValueTypeHashNodeInstanceType,
    AllocatorStringValueTypeTreeNodeMeasureUnit, AllocatorStringValueTypeTreeNodeUsize, AllocatorTraitsI8UniqueArray,
    AllocatorTraitsStringBasicString, AllocatorTraitsValueGlobal, AllocatorU32HashNode, AllocatorU8UniqueArray,
    AllocatorWasmCodePtrHashValueTypeHashNode, ConstUniquePtr, DefaultDeleteArray, SharedPtrEmplaceU8,
    SharedPtrEmplaceVtable, SharedPtrEmplaceVtableU8, SharedPtrEmplaceVtable_2, SharedPtrFastApiData, SharedPtrI8,
    SharedPtrPointerAsyncCompilationResolver, SharedPtrPointerAsyncStackTrace, SharedPtrPointerAwaitPromiseCallback,
    SharedPtrPointerBackingStore_2, SharedPtrPointerBreakIterator, SharedPtrPointerCallFunctionOnCallback,
    SharedPtrPointerCancelToken, SharedPtrPointerCollator, SharedPtrPointerCompilationStatistics,
    SharedPtrPointerCoverage, SharedPtrPointerDateIntervalFormat, SharedPtrPointerDisplayNamesInternal,
    SharedPtrPointerDuration, SharedPtrPointerEvaluateCallback, SharedPtrPointerFastApiData,
    SharedPtrPointerI8EmptyStatePtr, SharedPtrPointerI8Ptr, SharedPtrPointerIncrementalMarkingSchedule,
    SharedPtrPointerInspectedContext, SharedPtrPointerInstant, SharedPtrPointerJSHeapBroker,
    SharedPtrPointerListFormatter, SharedPtrPointerLocale, SharedPtrPointerNativeModule, SharedPtrPointerPlainDate,
    SharedPtrPointerPlainDateTime, SharedPtrPointerPlainMonthDay, SharedPtrPointerPlainTime,
    SharedPtrPointerPlainYearMonth, SharedPtrPointerPluralRulesInternal, SharedPtrPointerRunScriptCallback,
    SharedPtrPointerSimpleDateFormat, SharedPtrPointerStreamingDecoder, SharedPtrPointerU8,
    SharedPtrPointerV8DebuggerScript, SharedPtrPointerV8InspectorSessionImpl, SharedPtrPointerV8StackTraceImpl,
    SharedPtrPointerVirtualAddressSpacePageAllocator, SharedPtrPointerVtableAsyncCompilationResolver,
    SharedPtrPointerVtableAsyncStackTrace, SharedPtrPointerVtableAwaitPromiseCallback,
    SharedPtrPointerVtableBackingStore_2, SharedPtrPointerVtableBreakIterator,
    SharedPtrPointerVtableCallFunctionOnCallback, SharedPtrPointerVtableCancelToken, SharedPtrPointerVtableCollator,
    SharedPtrPointerVtableCompilationStatistics, SharedPtrPointerVtableCoverage,
    SharedPtrPointerVtableDateIntervalFormat, SharedPtrPointerVtableDisplayNamesInternal,
    SharedPtrPointerVtableDuration, SharedPtrPointerVtableEvaluateCallback, SharedPtrPointerVtableFastApiData,
    SharedPtrPointerVtableI8EmptyStatePtr, SharedPtrPointerVtableI8Ptr,
    SharedPtrPointerVtableIncrementalMarkingSchedule, SharedPtrPointerVtableInspectedContext,
    SharedPtrPointerVtableInstant, SharedPtrPointerVtableJSHeapBroker, SharedPtrPointerVtableListFormatter,
    SharedPtrPointerVtableLocale, SharedPtrPointerVtableNativeModule, SharedPtrPointerVtablePlainDate,
    SharedPtrPointerVtablePlainDateTime, SharedPtrPointerVtablePlainMonthDay, SharedPtrPointerVtablePlainTime,
    SharedPtrPointerVtablePlainYearMonth, SharedPtrPointerVtablePluralRulesInternal,
    SharedPtrPointerVtableRunScriptCallback, SharedPtrPointerVtableSimpleDateFormat,
    SharedPtrPointerVtableStreamingDecoder, SharedPtrPointerVtableU8, SharedPtrPointerVtableV8DebuggerScript,
    SharedPtrPointerVtableV8InspectorSessionImpl, SharedPtrPointerVtableV8StackTraceImpl,
    SharedPtrPointerVtableVirtualAddressSpacePageAllocator, SharedPtrPointerVtableZonedDateTime,
    SharedPtrPointerZonedDateTime, SharedPtrSharedPtrDefaultDeleteAwaitPromiseCallback,
    SharedPtrSharedPtrDefaultDeleteCallFunctionOnCallback, SharedPtrSharedPtrDefaultDeleteEvaluateCallback,
    SharedPtrSharedPtrDefaultDeleteRunScriptCallback, SharedPtrU8, UninitializedMoveClosure,
    UninitializedMoveClosurePtr, UninitializedValueConstructNClosure, UniquePtrAccessorPair,
    UniquePtrActivateMemoryReducerTask, UniquePtrActiveSystemPages, UniquePtrAddressRegion, UniquePtrAlignedCachedData,
    UniquePtrAllocationNode, UniquePtrAllocationObserver, UniquePtrAllocationObserverPtrHashNode,
    UniquePtrAllocationProfile, UniquePtrAllocationProfileNode, UniquePtrAllocationTrackerForDebugging,
    UniquePtrAllocatorPolicy, UniquePtrArray, UniquePtrArrayBufferAllocator, UniquePtrAssemblerBuffer,
    UniquePtrAssumptionsJournal, UniquePtrAstModuleRequest, UniquePtrAstRawStringAstRawString,
    UniquePtrAstRawStringSourceTextModuleDescriptorEntry, UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2,
    UniquePtrAsyncCompilationResolver, UniquePtrAsyncCompileJob, UniquePtrAsyncCompileJobPtrHashValueTypeHashNode,
    UniquePtrAsyncGC, UniquePtrAsyncStackTrace, UniquePtrAsyncState, UniquePtrAsyncStreamingProcessor,
    UniquePtrAsyncWaiterTimeoutTask, UniquePtrAwaitPromiseCallback,
    UniquePtrAwaitPromiseCallbackEvaluateCallbackWrapper, UniquePtrAwaitPromiseCallbackImpl,
    UniquePtrBackgroundCollectionInterruptTask, UniquePtrBackgroundCompileJob, UniquePtrBackgroundCompileTask,
    UniquePtrBackgroundDeserializeTask, UniquePtrBackingStoreBase, UniquePtrBackingStore_2,
    UniquePtrBasePagePtrHashValueTypeHashNode, UniquePtrBaseSpace, UniquePtrBaselineBatchCompilerJob,
    UniquePtrBasicBlockProfilerData, UniquePtrBasicBlockPtrHashNode,
    UniquePtrBasicBlockPtrHashValueTypeHashNodeBasicBlock, UniquePtrBasicBlockPtrHashValueTypeHashNodeBlock,
    UniquePtrBasicBlockPtrHashValueTypeHashNodeGeneratorSplitEdge, UniquePtrBasicBlockPtrHashValueTypeHashNodeNodeBase,
    UniquePtrBasicBlockPtrPtr, UniquePtrBasicBlockPtrTreeNode, UniquePtrBasicBlockPtrValueTypeTreeNode,
    UniquePtrBigIntMirror, UniquePtrBinaryValue, UniquePtrBlockPtrHashValueTypeHashNodeIterationCount,
    UniquePtrBlockPtrHashValueTypeHashNodeLoopInfo, UniquePtrBlockPtrTreeNodeBlock,
    UniquePtrBlockPtrTreeNodeTreeDeleter, UniquePtrBlockState, UniquePtrBlockState_2, UniquePtrBlockVector,
    UniquePtrBoolAtomicArray, UniquePtrBoolSnapshotTableEntryPtrNoKeyData, UniquePtrBoundedPageAllocator,
    UniquePtrBreakIterator, UniquePtrBreakLocation, UniquePtrBreakLocationUniquePtrVector,
    UniquePtrBuiltinHashValueTypeHashNodeCallProbabilities, UniquePtrBuiltinHashValueTypeHashNodeCallProbability,
    UniquePtrBuiltinHashValueTypeHashNodeCluster, UniquePtrBuiltinHashValueTypeHashNodeI32,
    UniquePtrBuiltinHashValueTypeHashNodeU32, UniquePtrBytecodeHashValueTypeHashNode, UniquePtrBytecodeOffsetIterator,
    UniquePtrBytecodeSequenceNode, UniquePtrCachedData, UniquePtrCachedScript,
    UniquePtrCachedStackFrameKeyHashValueTypeHashNode, UniquePtrCalendar, UniquePtrCallArgument,
    UniquePtrCallArgumentUniquePtrVector, UniquePtrCallFrame, UniquePtrCallFrameUniquePtrVector,
    UniquePtrCallFrameUniquePtrVector_2, UniquePtrCallFrame_2, UniquePtrCallFunctionOnCallback,
    UniquePtrCallFunctionOnCallbackEvaluateCallbackWrapper, UniquePtrCallFunctionOnCallbackImpl,
    UniquePtrCallMoreFunctionsCanBeSerializedCallback, UniquePtrCallSiteFeedback, UniquePtrCalleeSavedRegisters,
    UniquePtrCancelToken, UniquePtrCancelableFuncTask, UniquePtrCancelableIdleFuncTask, UniquePtrCancelableIdleTask,
    UniquePtrCancelableTask, UniquePtrCanonicalGroupHashNode, UniquePtrCanonicalHandlesMap,
    UniquePtrCanonicalSingletonGroupHashNode, UniquePtrCapture, UniquePtrCaseInfo, UniquePtrClearWeakScriptHandleTask,
    UniquePtrCodeAddressMap, UniquePtrCodeAssemblerExceptionHandlerLabel,
    UniquePtrCodeAssemblerTurboshaftCompilationJob, UniquePtrCodeAssemblerVariableImplPtrTreeNode,
    UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr,
    UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtrVector,
    UniquePtrCodeEntryAndPositionHashValueTypeHashNode, UniquePtrCodeEntryPtrHashNode, UniquePtrCodeGenerator,
    UniquePtrCodeLargeObjectSpace, UniquePtrCodeRange, UniquePtrCodeSpace, UniquePtrCollator,
    UniquePtrCollectCustomSpaceStatisticsAtLastGCTask, UniquePtrCollectGarbageCallback,
    UniquePtrCollectGarbageCallbackImpl, UniquePtrCompactionWorklists, UniquePtrCompilationDependencyPtrHashNode,
    UniquePtrCompilationEventCallback, UniquePtrCompilationState, UniquePtrCompilationStateCallback,
    UniquePtrCompilationStatistics, UniquePtrCompilationUnitBuilder, UniquePtrCompileStep, UniquePtrCompileTask_2,
    UniquePtrCompileTask_3, UniquePtrCompressedEntry, UniquePtrConcurrentBaselineCompiler,
    UniquePtrConcurrentMarkingTask, UniquePtrConcurrentMarkingVisitor, UniquePtrConcurrentSweepTask,
    UniquePtrConcurrentUnifiedHeapMarkingVisitor, UniquePtrConservativeTracedHandlesMarkingVisitor,
    UniquePtrConsoleMessage, UniquePtrConsumedPreparseData, UniquePtrContextCollectedCallbacks,
    UniquePtrConvertableToTraceFormat, UniquePtrCoverage, UniquePtrCoverageRange,
    UniquePtrCoverageRangeUniquePtrVector, UniquePtrCppHeap, UniquePtrCppHeap_2, UniquePtrCppMarkingState,
    UniquePtrCpuProfileMaxSamplesCallbackTask, UniquePtrCpuTraceMarkExtension, UniquePtrCustomPreview,
    UniquePtrCustomSpaceBase, UniquePtrCustomSpaceStatisticsReceiver, UniquePtrDFSStackEntry,
    UniquePtrDateIntervalFormat, UniquePtrDateTimePatternGenerator, UniquePtrDebugInfo, UniquePtrDebugInfoImpl,
    UniquePtrDebugPropertyIterator, UniquePtrDebugScopeIterator, UniquePtrDebugSideTable,
    UniquePtrDebugSideTableBuilder, UniquePtrDebugSymbols, UniquePtrDebugSymbolsUniquePtrVector,
    UniquePtrDebugWasmScopeIterator, UniquePtrDecodeFunctionBody, UniquePtrDecodeFunctionLength,
    UniquePtrDecodeNumberOfFunctions, UniquePtrDecodeSectionID, UniquePtrDecodeSectionLength,
    UniquePtrDecodeSectionPayload, UniquePtrDecodingState, UniquePtrDeepSerializationResult,
    UniquePtrDeepSerializedValue_2, UniquePtrDefaultAssemblerBuffer, UniquePtrDefaultForegroundTaskRunnerNestability,
    UniquePtrDefaultJobHandle, UniquePtrDefaultJobWorker, UniquePtrDefaultPlatform, UniquePtrDeferredMessage,
    UniquePtrDelayedEventBase, UniquePtrDelayedEventBaseUniquePtrPtr, UniquePtrDeoptFramePtrHashNode,
    UniquePtrDeoptFramePtrHashValueTypeHashNode, UniquePtrDeoptimizationExit, UniquePtrDeoptimizationLiteral,
    UniquePtrDeserializationUnit, UniquePtrDeserializeCodeTask, UniquePtrDictionaryValue,
    UniquePtrDisassemblyCollectorImpl, UniquePtrDiscardedSamplesDelegate, UniquePtrDisplayNamesInternal,
    UniquePtrDomain, UniquePtrDomainDispatcher, UniquePtrDomainDispatcherImpl, UniquePtrDomainDispatcherImpl_2,
    UniquePtrDomainDispatcherImpl_3, UniquePtrDomainDispatcherImpl_4, UniquePtrDomainDispatcherImpl_5,
    UniquePtrDomainDispatcherImpl_6, UniquePtrDomainUniquePtrVector, UniquePtrDomain_2, UniquePtrDuration,
    UniquePtrElementsKind, UniquePtrEmbedderGraphNode, UniquePtrEmbedderStackStateScope, UniquePtrEmptyStringBuffer,
    UniquePtrEmulatedVirtualAddressSubspace, UniquePtrEntryPreview, UniquePtrEntryPreviewUniquePtrVector,
    UniquePtrEntryValue, UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode,
    UniquePtrEphemeronHashTableTaggedWorklist, UniquePtrEvacuator, UniquePtrEvaluateCallback,
    UniquePtrEvaluateCallbackEvaluateCallbackWrapper, UniquePtrEvaluateCallbackImpl,
    UniquePtrEvaluateCallbackSharedPtrHashNode, UniquePtrExceptionDetails, UniquePtrExceptionHandler,
    UniquePtrExecutionContextDescription, UniquePtrExtension, UniquePtrExternalAssemblerBufferImpl,
    UniquePtrExternalSourceStream, UniquePtrExternalSourceStreamBase, UniquePtrExternalizeStringExtension,
    UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrFastApiData,
    UniquePtrFeedbackSourceHashValueTypeHashNode, UniquePtrFinalizationRegistryCleanupTask,
    UniquePtrFlexibleExternalSourceStream, UniquePtrFnPairPtr, UniquePtrFormatterState, UniquePtrFreeHandlerBase,
    UniquePtrFreeList, UniquePtrFunctionCoverage, UniquePtrFunctionCoverageUniquePtrVector, UniquePtrFunctionMirror,
    UniquePtrFunctionSig, UniquePtrFundamentalValue, UniquePtrGCExtension, UniquePtrGCInvokerImpl, UniquePtrGCTask,
    UniquePtrGCTask_2, UniquePtrGlobalSafepoint, UniquePtrGlobalSafepointInterruptTask, UniquePtrHandlerTableEntry,
    UniquePtrHeap, UniquePtrHeapEntriesAllocator, UniquePtrHeapEntryPtr, UniquePtrHeapGraphEdge,
    UniquePtrHeapGrowingImpl, UniquePtrHeapObjectHandleHashNode, UniquePtrHeapObjectHandleHashValueTypeHashNode,
    UniquePtrHeapObjectHeader, UniquePtrHeapObjectRefHeapConstant, UniquePtrHeapObjectRefTrustedConstant,
    UniquePtrHeapObjectTaggedHashNode, UniquePtrHeapObjectTaggedHashValueTypeHashNodeHeapObject,
    UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap,
    UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo,
    UniquePtrHeapObjectTaggedHashValueTypeHashNodeStr, UniquePtrHeapObjectTaggedUnorderedSet,
    UniquePtrHeapObjectsFilter, UniquePtrHeapProfiler, UniquePtrHeapProfilerNativeMoveListener, UniquePtrHeapSnapshot,
    UniquePtrHeapSnapshotProgress, UniquePtrHeapSnapshotTask, UniquePtrHeap_2, UniquePtrHeartbeatTask,
    UniquePtrI32ArrayI32, UniquePtrI32HashNode, UniquePtrI32HashValueTypeHashNodeAsyncStackTrace,
    UniquePtrI32HashValueTypeHashNodeBuiltin, UniquePtrI32HashValueTypeHashNodeConstant,
    UniquePtrI32HashValueTypeHashNodeI32, UniquePtrI32HashValueTypeHashNodeI32Map,
    UniquePtrI32HashValueTypeHashNodeI32SmallVector, UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr,
    UniquePtrI32HashValueTypeHashNodeI32Vector, UniquePtrI32HashValueTypeHashNodeInjectedScript,
    UniquePtrI32HashValueTypeHashNodeInspectedContext, UniquePtrI32HashValueTypeHashNodeNode,
    UniquePtrI32HashValueTypeHashNodeObject, UniquePtrI32HashValueTypeHashNodeOpIndex,
    UniquePtrI32HashValueTypeHashNodeProfileStackTrace, UniquePtrI32HashValueTypeHashNodeSampler,
    UniquePtrI32HashValueTypeHashNodeScheduleGraphNode, UniquePtrI32HashValueTypeHashNodeScopeInfoHandle,
    UniquePtrI32HashValueTypeHashNodeScopeInfoTagged, UniquePtrI32HashValueTypeHashNodeScriptData,
    UniquePtrI32HashValueTypeHashNodeString16, UniquePtrI32HashValueTypeHashNodeUsize,
    UniquePtrI32HashValueTypeHashNodeV8ConsoleMessageStorage, UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier,
    UniquePtrI32HashValueTypeHashNodeV8DebuggerId, UniquePtrI32HashValueTypeHashNodeValue,
    UniquePtrI32HashValueTypeHashNodeValueNode, UniquePtrI32HashValueTypeHashNodeVariable,
    UniquePtrI32HashValueTypeHashNodeWasmWrapperHandle, UniquePtrI32PairDestructN,
    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor,
    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor,
    UniquePtrI32PairI32, UniquePtrI32PairPtr, UniquePtrI32PairValueTypeTreeNodeF64,
    UniquePtrI32PairValueTypeTreeNodeI32, UniquePtrI32PtrHashNode, UniquePtrI32PtrI32AllocatorAllocatorDestructor,
    UniquePtrI32PtrI32RecyclingZoneAllocatorAllocatorDestructor,
    UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor,
    UniquePtrI32TreeNodeI32TreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrI32UnorderedMap,
    UniquePtrI32ValueTypeTreeNodeBasicBlock, UniquePtrI32ValueTypeTreeNodeBytecodeGraphBuilderEnvironment,
    UniquePtrI32ValueTypeTreeNodeCaseClause, UniquePtrI32ValueTypeTreeNodeContextScopeInfo,
    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor,
    UniquePtrI32ValueTypeTreeNodeI32UnorderedSet, UniquePtrI32ValueTypeTreeNodeI32ZoneMapPtr,
    UniquePtrI32ValueTypeTreeNodeInductionVariable, UniquePtrI32ValueTypeTreeNodeInt32Constant,
    UniquePtrI32ValueTypeTreeNodeJumpInfo, UniquePtrI32ValueTypeTreeNodeNodePtr,
    UniquePtrI32ValueTypeTreeNodeNodePtrPersistentMap, UniquePtrI32ValueTypeTreeNodeOsrScopeState,
    UniquePtrI32ValueTypeTreeNodePerContextData, UniquePtrI32ValueTypeTreeNodePhiMapValue,
    UniquePtrI32ValueTypeTreeNodeScript, UniquePtrI32ValueTypeTreeNodeSmiConstant,
    UniquePtrI32ValueTypeTreeNodeStackSegment, UniquePtrI32ValueTypeTreeNodeTaggedIndexConstant,
    UniquePtrI32ValueTypeTreeNodeV8InspectorSessionImpl, UniquePtrI32Vector, UniquePtrI8Array, UniquePtrI8ArrayConst,
    UniquePtrI8EmptyState, UniquePtrI8Loop, UniquePtrI8Node, UniquePtrI8PtrArray, UniquePtrI8StatePtr,
    UniquePtrICU4CPluralRulesBackend, UniquePtrIdleTask, UniquePtrIdleTaskUniquePtrPtr,
    UniquePtrImportWrapperCacheKeyHashValueTypeHashNode, UniquePtrIncomingDeferredMessage,
    UniquePtrIncrementalMarkingJobTask, UniquePtrIncrementalMarkingSchedule, UniquePtrIncrementalMarkingTask,
    UniquePtrIncrementalSweepTask, UniquePtrInlinedAllocationPtrHashNode,
    UniquePtrInlinedAllocationPtrHashValueTypeHashNode, UniquePtrInlinedAllocationPtrTreeNode,
    UniquePtrInlinedAllocationPtrValueTypeTreeNode, UniquePtrInspectableHeapObject, UniquePtrInspectedContext,
    UniquePtrInstanceTypeHashValueTypeHashNode, UniquePtrInstant, UniquePtrInstantiateBytesResultResolver,
    UniquePtrInstantiationResultResolver, UniquePtrInstructionOperandPtrValueTypeTreeNode,
    UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor,
    UniquePtrInstructionOperandValueTypeTreeNodeAssessment, UniquePtrInstructionOperandValueTypeTreeNodeI32,
    UniquePtrInternalPropertyDescriptor, UniquePtrInternalPropertyDescriptorUniquePtrVector,
    UniquePtrInterpreterCompilationJob, UniquePtrIsizeHashValueTypeHashNode, UniquePtrIsizePairHashValueTypeHashNode,
    UniquePtrIsizePairValueTypeTreeNode,
    UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrIsolateInfo,
    UniquePtrIsolatePtrHashNode, UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler,
    UniquePtrIsolatePtrHashValueTypeHashNodeIsolateInfo, UniquePtrIsolatePtrHashValueTypeHashNodePerIsolateDebugData,
    UniquePtrIsolatePtrHashValueTypeHashNodeWasmGCForegroundTask,
    UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner, UniquePtrIsolatePtrValueTypeTreeNodeHeadAndTail,
    UniquePtrIsolatePtrValueTypeTreeNodeWasmCompileControls, UniquePtrIteratorsStates, UniquePtrJSDispatchHandle,
    UniquePtrJSHeapBroker, UniquePtrJSInliningHeuristicCandidate, UniquePtrJitLogger, UniquePtrJobDispatcher,
    UniquePtrJobHandle, UniquePtrJobTask, UniquePtrJobTaskMajor, UniquePtrJobTaskMinor, UniquePtrJobTask_2,
    UniquePtrJobTask_3, UniquePtrJobTask_4, UniquePtrJsonTraceValue, UniquePtrLabelPtrArray,
    UniquePtrLabelPtrValueTypeTreeNode, UniquePtrLargePageSpace, UniquePtrLazyCompileDispatcher,
    UniquePtrLiftoffFrameDescriptionForDeopt, UniquePtrLimitBasedMemoryReducer, UniquePtrListFormatter,
    UniquePtrListValue, UniquePtrLiveRange, UniquePtrLoadOp, UniquePtrLocale, UniquePtrLocaleDisplayNames,
    UniquePtrLocation, UniquePtrLocationMirror, UniquePtrLocationRange, UniquePtrLocationRangeUniquePtrVector,
    UniquePtrLocationUniquePtrVector, UniquePtrLogCodesTask, UniquePtrLogFile, UniquePtrLoopEffects,
    UniquePtrLoopStackEntry, UniquePtrLowLevelLogger, UniquePtrMaglevCodeGenerator, UniquePtrMaglevCompilationInfo,
    UniquePtrMaglevCompilationJob, UniquePtrMainMarkingVisitor, UniquePtrMajorSweeperJob, UniquePtrMap,
    UniquePtrMapMaskAndOr, UniquePtrMapRef, UniquePtrMarker, UniquePtrMarkerBase, UniquePtrMarkingBarrier,
    UniquePtrMarkingStateBase, UniquePtrMarkingWorklists, UniquePtrMarkingWorklistsLocal,
    UniquePtrMeasureMemoryDelegate, UniquePtrMeasureMemoryDelegate_2, UniquePtrMemoryChunkPtrHashNode,
    UniquePtrMemoryChunkPtrHashValueTypeHashNode, UniquePtrMemoryChunkPtrTreeNode, UniquePtrMemoryMappedFile,
    UniquePtrMemoryPool, UniquePtrMemoryPressureInterruptTask, UniquePtrMemoryReducer, UniquePtrMemoryReducerBase,
    UniquePtrMessageBuilder, UniquePtrMetricRecorder, UniquePtrMetricRecorderAdapter, UniquePtrMinorGCHeapGrowing,
    UniquePtrMinorGCJobTask, UniquePtrMinorMarkingState, UniquePtrMinorSweeperJob, UniquePtrModuleDecoderImpl,
    UniquePtrModuleHandleHashNode, UniquePtrModuleHandleHashValueTypeHashNode, UniquePtrMoveKeyMigrateMovesDummy,
    UniquePtrMoveKeyUsize, UniquePtrMoveListenerImpl, UniquePtrMutablePageIsize, UniquePtrMutablePageTypedSlots,
    UniquePtrNamesProvider, UniquePtrNativeModule, UniquePtrNativeModuleCacheKey, UniquePtrNativeModuleInfo,
    UniquePtrNativeModulePtrHashNode, UniquePtrNativeModulePtrHashValueTypeHashNodeCodeToLogPerModule,
    UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo,
    UniquePtrNativeModulePtrHashValueTypeHashNodeWasmCode,
    UniquePtrNativeModulePtrHashValueTypeHashNodeWeakScriptHandle, UniquePtrNativeModuleSharedPtrTreeNode,
    UniquePtrNewLargeObjectSpace, UniquePtrNoValidationTagLiftoffCompiler,
    UniquePtrNoValidationTagTurboshaftGraphBuildingInterface,
    UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeAllocatorHashNodeDestructor,
    UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeZoneAllocatorHashNodeDestructor,
    UniquePtrNodePtrHashNodeNodePtrHashNodeAllocatorHashNodeDestructor,
    UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor, UniquePtrNodePtrHashValueTypeHashNodeBool,
    UniquePtrNodePtrHashValueTypeHashNodeI32, UniquePtrNodePtrHashValueTypeHashNodeNode,
    UniquePtrNodePtrPairValueTypeTreeNodeBranchCondition, UniquePtrNodePtrPairValueTypeTreeNodeNodeBranchCondition,
    UniquePtrNodePtrPairValueTypeTreeNodeNodeNodeWithType, UniquePtrNodePtrPairValueTypeTreeNodeNodeWithType,
    UniquePtrNodePtrPtrNodePtrAllocatorAllocatorDestructor,
    UniquePtrNodePtrPtrNodePtrRecyclingZoneAllocatorAllocatorDestructor,
    UniquePtrNodePtrTreeNodeNodePtrTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrNodePtrTreeNodeNodePtrTreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrNodePtrValueTypeTreeNodeFieldInfo,
    UniquePtrNodePtrValueTypeTreeNodeFieldInfo_2, UniquePtrNodePtrValueTypeTreeNodeFieldOrElementValue,
    UniquePtrNodePtrValueTypeTreeNodeMapRef, UniquePtrNodePtrValueTypeTreeNodeMapRefZoneCompactSet,
    UniquePtrNodePtrValueTypeTreeNodeNodePtr, UniquePtrNodePtrValueTypeTreeNodeNodePtrPersistentMap,
    UniquePtrNodePtrValueTypeTreeNodeNodePtrZoneVector, UniquePtrNodeState, UniquePtrNodeState_2, UniquePtrNodeState_3,
    UniquePtrNormalPageSpace, UniquePtrNotification, UniquePtrNumberMirror, UniquePtrNumberingSystem, UniquePtrObject,
    UniquePtrObjectIterator, UniquePtrObjectMirror, UniquePtrObjectPreview, UniquePtrObjectTaggedHashNode,
    UniquePtrOffsetsProvider, UniquePtrOldLargeObjectSpace, UniquePtrOldSpace, UniquePtrOnHeapConsumedPreparseData,
    UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor,
    UniquePtrOpIndexHashValueTypeHashNodeBaseData, UniquePtrOpIndexHashValueTypeHashNodePackNodePtr,
    UniquePtrOpIndexHashValueTypeHashNodePackNodePtrZoneVector, UniquePtrOpIndexHashValueTypeHashNodeShufflePackNode,
    UniquePtrOpIndexHashValueTypeHashNodeValueType, UniquePtrOpIndexPtr, UniquePtrOpIndexSnapshotTableEntryPtrKeyData,
    UniquePtrOpIndexSnapshotTableEntryPtrKeyData_2, UniquePtrOpIndexSnapshotTableEntryPtrVariableData,
    UniquePtrOpIndexTreeNodeOpIndexTreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrOpIndexValueTypeTreeNodeOpIndex,
    UniquePtrOpIndexValueTypeTreeNodeOpIndexMapSmallMap, UniquePtrOpIndexValueTypeTreeNodeUsize,
    UniquePtrOperationPtrHashNode, UniquePtrOptimizedCompilationJob, UniquePtrOptimizingCompileTaskExecutor,
    UniquePtrOptimizingCompileTaskState, UniquePtrOstream, UniquePtrOutgoingDeferredMessage, UniquePtrPageAllocator,
    UniquePtrPageAllocator_2, UniquePtrPageBackend, UniquePtrPageEvacuationJob, UniquePtrPageMemoryRegion,
    UniquePtrPageMemoryRegionPtrHashValueTypeHashNode, UniquePtrPagedNewSpace, UniquePtrPagedSpaceAllocatorPolicy,
    UniquePtrParallelClearingJob, UniquePtrParallelItem, UniquePtrParallelMove,
    UniquePtrParallelWeakHandlesProcessorJob, UniquePtrParallelWeakHandlesProcessorJob_2, UniquePtrParsedDate,
    UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime, UniquePtrParserHandler, UniquePtrPendingAssessment,
    UniquePtrPerfBasicLogger, UniquePtrPerfJitLogger, UniquePtrPersistentHandles, UniquePtrPersistentNode,
    UniquePtrPipelineCompilationJob, UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay,
    UniquePtrPlainTime, UniquePtrPlainYearMonth, UniquePtrPlatform, UniquePtrPlatform_2, UniquePtrPluralRules,
    UniquePtrPluralRulesInternal, UniquePtrPointersUpdatingJob, UniquePtrPositionTickInfo,
    UniquePtrPositionTickInfoUniquePtrVector, UniquePtrPreSerialized, UniquePtrPrimitiveValueMirror,
    UniquePtrPrivatePropertyDescriptor, UniquePtrPrivatePropertyDescriptorUniquePtrVector, UniquePtrProfile,
    UniquePtrProfileInformation, UniquePtrProfileNode, UniquePtrProfileNodeUniquePtrVector, UniquePtrProfiler,
    UniquePtrProfilerCodeObserver, UniquePtrProfilerEventsProcessor, UniquePtrProfilerListener,
    UniquePtrPropertyAccessTargetHashValueTypeHashNode, UniquePtrPropertyDescriptor,
    UniquePtrPropertyDescriptorUniquePtrVector, UniquePtrPropertyDescriptor_2, UniquePtrPropertyIterator,
    UniquePtrPropertyKey, UniquePtrPropertyPreview, UniquePtrPropertyPreviewUniquePtrVector, UniquePtrProtocolError,
    UniquePtrPrototypeAssignments, UniquePtrProvider, UniquePtrQueueImpl, UniquePtrReadOnlyArtifacts,
    UniquePtrReadOnlyHeap, UniquePtrRecorderTask, UniquePtrRecursionLevel, UniquePtrRegExpMacroAssembler,
    UniquePtrRegionAllocator, UniquePtrRegisterInfo, UniquePtrReleasePooledChunksTask,
    UniquePtrRememberedSetUpdatingItem, UniquePtrRemoteCallFrameId, UniquePtrRemoteObject, UniquePtrRemoteObjectId,
    UniquePtrRemoteObjectUniquePtrVector, UniquePtrRemoteObject_2, UniquePtrResolveAsyncWaiterPromisesTask,
    UniquePtrResolvedBreakpoint, UniquePtrResolvedBreakpointUniquePtrVector, UniquePtrResponse, UniquePtrRootIndex,
    UniquePtrRpoNumberHashValueTypeHashNode, UniquePtrRpoNumberPtr,
    UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeZoneAllocatorTreeNodeDestructor,
    UniquePtrRpoNumberValueTypeTreeNodeBlockAssessments, UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments,
    UniquePtrRunInterruptsTask, UniquePtrRunScriptCallback, UniquePtrRunScriptCallbackEvaluateCallbackWrapper,
    UniquePtrRunScriptCallbackImpl, UniquePtrSafepointScope, UniquePtrSampleInfo, UniquePtrSampler,
    UniquePtrSamplingHeapProfile, UniquePtrSamplingHeapProfileNode, UniquePtrSamplingHeapProfileNodeUniquePtrVector,
    UniquePtrSamplingHeapProfileSample, UniquePtrSamplingHeapProfileSampleUniquePtrVector,
    UniquePtrSamplingHeapProfilerSample, UniquePtrSamplingHeapProfilerSamplePtrHashValueTypeHashNode,
    UniquePtrSamplingThread, UniquePtrScavenger, UniquePtrScavengerJobTask, UniquePtrScope, UniquePtrScopeIterator,
    UniquePtrScopePtrHashValueTypeHashNode, UniquePtrScopeUniquePtrVector, UniquePtrScopedBlockingCall,
    UniquePtrScopedBoostablePriority, UniquePtrScript, UniquePtrScriptCoverage, UniquePtrScriptCoverageUniquePtrVector,
    UniquePtrScriptPosition, UniquePtrScriptPositionUniquePtrVector, UniquePtrScriptStreamingTask,
    UniquePtrSearchMatch, UniquePtrSearchMatchUniquePtrVector, UniquePtrSearchMatch_2, UniquePtrSegmentedTableSegment,
    UniquePtrSegmentedTableSegment_2, UniquePtrSegmentedTableSegment_3, UniquePtrSegmentedTableSegment_4,
    UniquePtrSemiSpaceNewSpace, UniquePtrSerializable, UniquePtrSerializationOptions, UniquePtrSharedFunctionInfo,
    UniquePtrSharedLargeObjectSpace, UniquePtrSharedReadOnlySpace, UniquePtrSharedSpace,
    UniquePtrSharedTrustedLargeObjectSpace, UniquePtrSharedTrustedSpace, UniquePtrSimd128ReplaceLaneOp,
    UniquePtrSimpleDateFormat, UniquePtrSlotKind, UniquePtrSmiTaggedValueTypeTreeNode, UniquePtrSnapshotData_10,
    UniquePtrSnapshotData_11, UniquePtrSnapshotData_12, UniquePtrSnapshotData_13, UniquePtrSnapshotData_14,
    UniquePtrSnapshotData_2, UniquePtrSnapshotData_3, UniquePtrSnapshotData_6, UniquePtrSnapshotData_7,
    UniquePtrSnapshotData_8, UniquePtrSnapshotData_9, UniquePtrSourcePositionTable, UniquePtrSourceStream,
    UniquePtrSourceTextModuleHandleTreeNode, UniquePtrSourceTextModuleInStateHandlePtr,
    UniquePtrSourceTextModuleTaggedHashNode, UniquePtrSpace, UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode,
    UniquePtrStackMemory, UniquePtrStackTrace, UniquePtrStackTraceId, UniquePtrStackTraceId_2,
    UniquePtrStackTraceIterator, UniquePtrStackTrace_2, UniquePtrState, UniquePtrStatisticsExtension,
    UniquePtrStickySpace, UniquePtrStoreObservability, UniquePtrStoreOp, UniquePtrStrArrayStr, UniquePtrStrArrayStr_2,
    UniquePtrStrValueTypeTreeNode, UniquePtrStreamingDecoder, UniquePtrStreamingProcessor,
    UniquePtrStressConcurrentAllocationTask, UniquePtrString16HashNode,
    UniquePtrString16HashValueTypeHashNodeI32PairVector, UniquePtrString16HashValueTypeHashNodeI32UnorderedSet,
    UniquePtrString16HashValueTypeHashNodeI32Vector, UniquePtrString16HashValueTypeHashNodePropertyPreview,
    UniquePtrString16HashValueTypeHashNodeScript, UniquePtrString16HashValueTypeHashNodeV8DebuggerScript,
    UniquePtrString16HashValueTypeHashNodeValue, UniquePtrString16TreeNode,
    UniquePtrString16ValueTypeTreeNodeBreakpointInfo, UniquePtrString16ValueTypeTreeNodeDisassemblyCollectorImpl,
    UniquePtrString16ValueTypeTreeNodeLocation, UniquePtrString16Vector, UniquePtrStringBuffer,
    UniquePtrStringBuffer16, UniquePtrStringBuffer8, UniquePtrStringEnumeration, UniquePtrStringForwardingTable,
    UniquePtrStringForwardingTableBlock, UniquePtrStringHandleHashNode, UniquePtrStringHandleHashValueTypeHashNode,
    UniquePtrStringHashValueTypeHashNodeFlag, UniquePtrStringHashValueTypeHashNodeI32,
    UniquePtrStringHashValueTypeHashNodeInstanceType, UniquePtrStringTable, UniquePtrStringTableData,
    UniquePtrStringTaggedPairPtr, UniquePtrStringValue, UniquePtrStringValueTypeTreeNodeCalendar,
    UniquePtrStringValueTypeTreeNodeDateTimePatternGenerator, UniquePtrStringValueTypeTreeNodeI8StringBasicStringConst,
    UniquePtrStringValueTypeTreeNodeMeasureUnit, UniquePtrStringValueTypeTreeNodeOrderedStats,
    UniquePtrStringValueTypeTreeNodePhaseStats, UniquePtrStringValueTypeTreeNodeSimpleDateFormat,
    UniquePtrStringValueTypeTreeNodeStringBasicStringConst, UniquePtrStringValueTypeTreeNodeUsizePair,
    UniquePtrStringViewTreeNode, UniquePtrSweepingJob, UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver,
    UniquePtrSweepingOnMutatorThreadObserver, UniquePtrSweepingState, UniquePtrSwitchOpCase, UniquePtrSymbolMirror,
    UniquePtrSymbolizer, UniquePtrTakeHeapSnapshotCallback, UniquePtrTakeHeapSnapshotCallbackImpl, UniquePtrTask,
    UniquePtrTaskOnContextDispose, UniquePtrTaskState, UniquePtrTaskUniquePtrPtr, UniquePtrTemporaryObjectsTracker,
    UniquePtrTerminateExecutionCallback, UniquePtrTerminateExecutionCallbackImpl, UniquePtrTerminateTask,
    UniquePtrThreadIdHashValueTypeHashNode, UniquePtrThreadStruct, UniquePtrTicker, UniquePtrTimeZone,
    UniquePtrTimerTask, UniquePtrTimerTask_2, UniquePtrTopLevelLiveRangeAllocatedOperand,
    UniquePtrTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy,
    UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote, UniquePtrTopLevelLiveRangeI32,
    UniquePtrTraceBuffer, UniquePtrTraceStateObserverPtrHashNode, UniquePtrTraceWriter, UniquePtrTracedValue,
    UniquePtrTracingController, UniquePtrTracingController_2, UniquePtrTracingCpuProfilerImpl, UniquePtrTreePtr,
    UniquePtrTriggerCodeCachingAfterTimeoutTask, UniquePtrTriggerFailureExtension, UniquePtrTrustedLargeObjectSpace,
    UniquePtrTrustedObject, UniquePtrTrustedSpace, UniquePtrTurbofanCompilationJob,
    UniquePtrTurbofanCompilationJobPtrPtr, UniquePtrTurbofanCompilationJobUniquePtrPtr,
    UniquePtrTurbofanPipelineStatistics, UniquePtrTurboshaftAssemblerBuiltinCompilationJob,
    UniquePtrTurboshaftCompilationJob, UniquePtrTypeSnapshotTableEntryPtr, UniquePtrTypedSlots, UniquePtrU16ArrayU16,
    UniquePtrU16TreeNodeTreeDeleter, UniquePtrU16TreeNodeU16, UniquePtrU32Array, UniquePtrU32AtomicArray,
    UniquePtrU32HashNode, UniquePtrU32HashValueTypeHashNodeBranchHint, UniquePtrU32HashValueTypeHashNodeBranchHintMap,
    UniquePtrU32HashValueTypeHashNodeCharacterRange, UniquePtrU32HashValueTypeHashNodeFixedUInt16Array,
    UniquePtrU32HashValueTypeHashNodeFunctionTypeFeedback, UniquePtrU32HashValueTypeHashNodeU32,
    UniquePtrU32HashValueTypeHashNodeU32Vector, UniquePtrU32HashValueTypeHashNodeUsizePtr,
    UniquePtrU32HashValueTypeHashNodeVariableTrackerState, UniquePtrU32HashValueTypeHashNodeVirtualObject,
    UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor,
    UniquePtrU32TreeNodeU32TreeNodeZoneAllocatorTreeNodeDestructor, UniquePtrU32ValueTypeTreeNodeBool,
    UniquePtrU32ValueTypeTreeNodeCompilationPriority, UniquePtrU32ValueTypeTreeNodeI32,
    UniquePtrU32ValueTypeTreeNodeI8, UniquePtrU32ValueTypeTreeNodeInliningTree,
    UniquePtrU32ValueTypeTreeNodeMovableLabel, UniquePtrU32ValueTypeTreeNodeNameMap,
    UniquePtrU32ValueTypeTreeNodeNodeObservation, UniquePtrU32ValueTypeTreeNodeNodePtr,
    UniquePtrU32ValueTypeTreeNodeNodePtrPersistentMap, UniquePtrU32ValueTypeTreeNodeString,
    UniquePtrU32ValueTypeTreeNodeU32, UniquePtrU32ValueTypeTreeNodeU32PairVectorCallTargetVector,
    UniquePtrU32ValueTypeTreeNodeU32PairVectorU8, UniquePtrU32ValueTypeTreeNodeUint32Constant,
    UniquePtrU32ValueTypeTreeNodeWireBytesRef, UniquePtrU32VectorValueTypeTreeNode, UniquePtrU8ArrayConst,
    UniquePtrU8ArrayU8, UniquePtrU8SpanPairDomainDispatcher, UniquePtrU8SpanPairU8, UniquePtrU8ValueTypeTreeNode,
    UniquePtrU8Vector, UniquePtrUnicodeString, UniquePtrUnifiedHeapMarker, UniquePtrUnifiedHeapVerificationVisitor,
    UniquePtrUnoptimizedCompilationJob, UniquePtrUnreachableObjectsFilter, UniquePtrUpdatingItem,
    UniquePtrUsizeHashValueTypeHashNodeAsyncStackTrace, UniquePtrUsizeHashValueTypeHashNodeCancelable,
    UniquePtrUsizeHashValueTypeHashNodeContext, UniquePtrUsizeHashValueTypeHashNodeI8,
    UniquePtrUsizeHashValueTypeHashNodeStr, UniquePtrUsizeHashValueTypeHashNodeU16,
    UniquePtrUsizeHashValueTypeHashNodeU32, UniquePtrUsizeHashValueTypeHashNodeUsizeVector,
    UniquePtrUsizeHashValueTypeHashNodeVoid, UniquePtrUsizePairPtr, UniquePtrUsizePairValueTypeTreeNodeU32,
    UniquePtrUsizePtrUsizePtrDefaultDelete, UniquePtrUsizePtrUsizeRecyclingZoneAllocatorAllocatorDestructor,
    UniquePtrUsizeTreeNodeTreeDeleter, UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrUsizeValueTypeTreeNodeAllocationNode, UniquePtrUsizeValueTypeTreeNodeCodeEntryMapInfo,
    UniquePtrUsizeValueTypeTreeNodeFloat64Constant, UniquePtrUsizeValueTypeTreeNodeHeapConstant,
    UniquePtrUsizeValueTypeTreeNodeHoleyFloat64Constant, UniquePtrUsizeValueTypeTreeNodeI32,
    UniquePtrUsizeValueTypeTreeNodeJitAllocation, UniquePtrUsizeValueTypeTreeNodeJitPage,
    UniquePtrUsizeValueTypeTreeNodeRangeStack, UniquePtrUsizeValueTypeTreeNodeU32,
    UniquePtrUsizeValueTypeTreeNodeUsize, UniquePtrUsizeValueTypeTreeNodeUsizePair,
    UniquePtrUsizeValueTypeTreeNodeWasmCodePointer, UniquePtrUsizeValueTypeTreeNodeWasmCodePtr,
    UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr, UniquePtrUsizeVector, UniquePtrUtf16CharacterStream,
    UniquePtrV8ConsoleAgentImpl, UniquePtrV8ConsoleMessage, UniquePtrV8ConsoleMessageStorage,
    UniquePtrV8ConsoleMessageUniquePtrPtr, UniquePtrV8Debugger, UniquePtrV8DebuggerAgentImpl,
    UniquePtrV8DebuggerAgentImplPtrHashValueTypeHashNode, UniquePtrV8DebuggerScript, UniquePtrV8HeapProfilerAgentImpl,
    UniquePtrV8Inspector, UniquePtrV8InspectorSession, UniquePtrV8InspectorSessionImpl,
    UniquePtrV8InspectorSessionInspectable, UniquePtrV8ProfilerAgentImpl, UniquePtrV8Regex,
    UniquePtrV8RuntimeAgentImpl, UniquePtrV8RuntimeAgentImplPtrHashValueTypeHashNode, UniquePtrV8SchemaAgentImpl,
    UniquePtrV8StackTrace, UniquePtrV8StackTraceImpl, UniquePtrValidateFunctionsStreamingJob,
    UniquePtrValidateFunctionsStreamingJobDataUnit, UniquePtrValidateFunctionsTask, UniquePtrValue,
    UniquePtrValueMirror, UniquePtrValueNodePtrHashValueTypeHashNode,
    UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData, UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData_2,
    UniquePtrValueNodePtrSnapshotTableEntryPtrObjectField, UniquePtrValueNodePtrTreeNode,
    UniquePtrValueNodePtrTupleHashValueTypeHashNode, UniquePtrValueNodePtrTupleTreeNode,
    UniquePtrValueNodePtrValueTypeTreeNodeBoundsCheckInfo, UniquePtrValueNodePtrValueTypeTreeNodeNodeUse,
    UniquePtrValueNodePtrValueTypeTreeNodeRange, UniquePtrValueTypeArray, UniquePtrValueTypeSnapshotTableEntryPtr,
    UniquePtrVariablePtrTreeNode, UniquePtrVariableValueTypeTreeNode, UniquePtrVerificationVisitor,
    UniquePtrVirtualAddressSpacePageAllocator, UniquePtrVirtualObjectPtrHashNode,
    UniquePtrVirtualObjectPtrHashValueTypeHashNode, UniquePtrVisitor, UniquePtrVoidPtrHashNode,
    UniquePtrVoidPtrHashValueTypeHashNodeAsyncStackTrace, UniquePtrVoidPtrHashValueTypeHashNodeBackingStore,
    UniquePtrVoidPtrHashValueTypeHashNodeSerializerReference, UniquePtrVoidPtrHashValueTypeHashNodeUsize,
    UniquePtrVoidPtrHashValueTypeHashNodeUsize_2, UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr,
    UniquePtrVoidPtrPtrValueTypeTreeNode, UniquePtrVoidPtrTreeNode, UniquePtrVoidPtrValueTypeTreeNodeHeadAndTail,
    UniquePtrWasmCode, UniquePtrWasmCodePointer, UniquePtrWasmCodePtrArray, UniquePtrWasmCodePtrHashNode,
    UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable, UniquePtrWasmCodePtrHashValueTypeHashNodeU8,
    UniquePtrWasmCodeRangeArray, UniquePtrWasmDeoptEntry, UniquePtrWasmDisassemblyChunk, UniquePtrWasmExport,
    UniquePtrWasmFunctionCoverageData, UniquePtrWasmFunctionCoverageDataUniquePtrArray, UniquePtrWasmGCForegroundTask,
    UniquePtrWasmMemoryAddressHashValueTypeHashNode, UniquePtrWasmModuleCompiled, UniquePtrWasmModuleInstantiated,
    UniquePtrWasmModuleSourceMap, UniquePtrWasmSourceInfoT, UniquePtrWasmStreamingImpl,
    UniquePtrWasmTurboshaftWrapperCompilationJob, UniquePtrWasmWrapperHandleSharedPtrHashNode,
    UniquePtrWeakCallbackItem, UniquePtrWeakCallbackJobTask, UniquePtrWeakObjectsLocal, UniquePtrWeakPtr,
    UniquePtrWeakPtrPtrHashNode, UniquePtrWellKnownImport, UniquePtrWorkerThread, UniquePtrWorklistLocal,
    UniquePtrWrapOptions, UniquePtrWriteOutPGOTask, UniquePtrYoungGenerationMarkingVisitor,
    UniquePtrYoungGenerationRememberedSetsMarkingWorklist, UniquePtrYoungPendingAllocations, UniquePtrZone,
    UniquePtrZoneConsumedPreparseData, UniquePtrZoneObject, UniquePtrZonePtrHashNode,
    UniquePtrZonePtrValueTypeTreeNode, UniquePtrZonedDateTime, __allocator_destroy, __allocator_destroy_pair_ptr,
    __always_false, __construct_at_4, __destruct_n, __shared_weak_count, __temp_value, allocator, allocator_traits,
    construct_at_5, construct_at_pair_tuple_tuple, construct_at_string_basic_string, default_delete,
    enable_shared_from_this, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::optional::{OptionalNativeModule, nullopt_t, optional};
use crate::lib::ostream::{BasicOstreamVtable, basic_ostream};
use crate::lib::regex::{EmptyStateVtable, LoopVtable, NodeVtable, __empty_state, __loop, __node};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::brkiter::{BreakIterator, BreakIteratorVtable};
use crate::lib::third_party::icu::source::common::unicode::locdspnm::{LocaleDisplayNames, LocaleDisplayNamesVtable};
use crate::lib::third_party::icu::source::common::unicode::locid::{Locale, LocaleVtable};
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
use crate::lib::third_party::icu::source::common::unicode::unistr::{UnicodeString, UnicodeStringVtable};
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::basictz::{BasicTimeZone, BasicTimeZoneVtable};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::{Calendar, CalendarVtable};
use crate::lib::third_party::icu::source::i18n::unicode::coll::{Collator, CollatorVtable};
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::{DateIntervalFormat, DateIntervalFormatVtable};
use crate::lib::third_party::icu::source::i18n::unicode::dtptngen::{
    DateTimePatternGenerator, DateTimePatternGeneratorVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::{ListFormatter, ListFormatterVtable};
use crate::lib::third_party::icu::source::i18n::unicode::measunit::{MeasureUnit, MeasureUnitVtable};
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::{
    LocalizedNumberFormatter, NumberFormatterSettings,
};
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::numsys::{NumberingSystem, NumberingSystemVtable};
use crate::lib::third_party::icu::source::i18n::unicode::plurrule::{PluralRules, PluralRulesVtable};
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::{
    RelativeDateTimeFormatter, RelativeDateTimeFormatterVtable,
};
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::{SimpleDateFormat, SimpleDateFormatVtable};
use crate::lib::third_party::icu::source::i18n::unicode::timezone::{TimeZone, TimeZoneVtable};
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::UDateRelativeDateTimeFormatterStyle;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitValue,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::thread::{__thread_struct, thread};
use crate::lib::tree::{
    TreeConstIteratorI32, TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeFieldInfo, TreeNodeFieldInfo_2,
    TreeNodeFieldOrElementValue, TreeNodeI32SlotKind, TreeNodeJumpInfo, TreeNodeNativeModule, TreeNodeNodePtrVariable,
    TreeNodePerContextData, TreeNodeU8, TreeTreeDeleterFieldInfo, TreeTreeDeleterFieldInfo_2,
    TreeTreeDeleterFieldOrElementValue, TreeTreeDeleterNodePtrVariable, TreeTreeDeleterStringBasicStringConst,
    TreeTreeDeleterUsizeUsizeAllocator, __tree_node, __tree_node_2, __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::tuple::{TupleI32Void, TupleIsolatePtrRef, TupleSlotType, tuple, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::lib::typeinfo::type_info;
use crate::lib::unordered_map::{UnorderedMapCallProbability, UnorderedMapI32String, UnorderedMapMap};
use crate::lib::utility::{
    ExceptionGuardNoexceptionsUninitializedMoveClosure_61, PairCapturePtrConst, PairContextGlobalStr,
    PairEphemeronHashTableTaggedConst, PairI32ConstI32SmallVector, PairIsolatePtr, PairStringBasicStringConstI32,
    PairStringBasicStringConstInstanceType, PairStringBasicStringConstMeasureUnit,
    PairStringBasicStringConstStringBasicStringConst, PairStringBasicStringConstUsize, PairStringHandleCell,
    PairStringHandleConst, PairTaskRunnerSharedPtr, PairU8SpanDomainDispatcher, PairU8SpanU8, PairWasmCodePtrConst,
    __exception_guard_noexceptions, __make_exception_guard, __private_constructor_tag, pair, piecewise_construct_t,
};
use crate::lib::vector::{
    VectorChunkedStreamChunk, VectorChunkedStreamChunk_2, VectorCustomSpaceBase, VectorCustomSpaceIndex,
    VectorDebugSideTableEntry_2, VectorEvacuator, VectorFlexibleExternalSourceStreamChunk, VectorFunctionLiteral,
    VectorParallelWorkItem, VectorPinnedObjectEntry, VectorRemoteObject, VectorScavenger, VectorU32Allocator,
    VectorUpdatingItem, VectorUtf8ExternalStreamingStreamChunk, VectorWasmType,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{
    GCEpochTag, HashValueTypeI32FlatHashSet, HashValueTypeI32SmallVector, HashValueTypeInstanceType,
    HashValueTypeObjectString, IsNewGenerationTag, ValueTypeDefaultForegroundTaskRunner, ValueTypeI32ZoneListPtr,
    ValueTypeMeasureUnit, ValueTypeStringBasicStringConst, ValueTypeUsize,
};
use crate::src::ast::ast::{Block, FunctionLiteral, HoleCheckMode, JumpStatement, Suspend, SwitchStatement, Throw};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::page_allocator;
use crate::src::base::bounded_page_allocator::{
    BoundedPageAllocator, BoundedPageAllocatorVtable, PageFreeingMode, PageInitializationMode,
};
use crate::src::base::emulated_virtual_address_subspace::{
    EmulatedVirtualAddressSubspace, EmulatedVirtualAddressSubspaceVtable,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{MemoryMappedFile, MemoryMappedFileVtable, StackSlot, ThreadPriority};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::region_allocator::RegionAllocator;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::ThreadedListBaseLessEqualConstraint;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::base::virtual_address_space_page_allocator::{
    VirtualAddressSpacePageAllocator, VirtualAddressSpacePageAllocatorVtable,
};
use crate::src::baseline::baseline_batch_compiler::{BaselineBatchCompilerJob, JobDispatcher, JobDispatcherVtable};
use crate::src::baseline::bytecode_offset_iterator::BytecodeOffsetIterator;
use crate::src::bigint::bigint;
use crate::src::bigint::bigint::PlatformDeleter;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_trace::{JsonTraceValue, JsonTraceValueVtable};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{
    AssemblerBuffer, AssemblerBufferVtable, AssemblerOptions, DefaultAssemblerBuffer, DefaultAssemblerBufferVtable,
    ExternalAssemblerBufferImpl, ExternalAssemblerBufferImplVtable, JumpInfo, JumpOptimizationInfo,
};
use crate::src::codegen::compiler::{
    BackgroundCompileTask, DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, OptimizedCompilationJob,
    OptimizedCompilationJobVtable, ScriptStreamingData, SourceStream, SourceStreamVtable, TurbofanCompilationJob,
    TurbofanCompilationJobVtable, UnoptimizedCompilationJob, UnoptimizedCompilationJobVtable,
};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_configuration::{RegisterConfiguration, RegisterConfigurationVtable};
use crate::src::common::globals::{AllocationSpace, AllocationType, CodeFlushMode, CompactionSpaceKind, Executability};
use crate::src::compiler::backend::code_generator::{CodeGenerator, CodeGeneratorVtable};
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{ComputeStateFromManyPredecessorsVote, TopLevelLiveRange};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::pipeline::{
    CodeAssemblerTurboshaftCompilationJob, CodeAssemblerTurboshaftCompilationJobVtable,
    NewBytecodeHandlerCompilationJobTSAClosure, PipelineCompilationJob, PipelineCompilationJobVtable,
    TFDataAndPipeline, TurboshaftAssemblerBuiltinCompilationJob, TurboshaftAssemblerBuiltinCompilationJobVtable,
    WasmTurboshaftWrapperCompilationJob, WasmTurboshaftWrapperCompilationJobVtable,
};
use crate::src::compiler::pipeline_statistics::TurbofanPipelineStatistics;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{AllocationFolding, MemoryAnalyzer};
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
use crate::src::compiler::turboshaft::phase::{GraphComponent, PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::{TurboshaftCompilationJob, TurboshaftCompilationJobVtable};
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{
    LazyCompileDispatcher, LazyCompileDispatcherJobTask, LazyCompileDispatcherJobTaskVtable,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutorCompileTask, OptimizingCompileTaskExecutorCompileTaskVtable,
    OptimizingCompileTaskState,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::debug::debug_interface;
use crate::src::debug::debug::{TemporaryObjectsTracker, TemporaryObjectsTrackerVtable};
use crate::src::debug::debug_coverage::{Coverage, CoverageBlock};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{
    PropertyIterator, PropertyIteratorVtable, ScopeIterator, ScopeIteratorVtable, StackTraceIterator,
    StackTraceIteratorVtable,
};
use crate::src::debug::debug_property_iterator::{DebugPropertyIterator, DebugPropertyIteratorVtable};
use crate::src::debug::debug_scope_iterator::{DebugScopeIterator, DebugScopeIteratorVtable};
use crate::src::debug::debug_wasm_objects::{DebugWasmScopeIterator, DebugWasmScopeIteratorVtable};
use crate::src::debug::interface_types::{BreakLocation, BreakLocationType};
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::diagnostics::perf_jit::{PerfJitLogger, PerfJitLoggerVtable};
use crate::src::execution::futex_emulation::{
    AsyncState, AsyncWaiterTimeoutTask, AsyncWaiterTimeoutTaskVtable, FutexManagedObjectWaitList, FutexWaitListNode,
    ResolveAsyncWaiterPromisesTask, ResolveAsyncWaiterPromisesTaskVtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::extensions::cputracemark_extension::{CpuTraceMarkExtension, CpuTraceMarkExtensionVtable};
use crate::src::extensions::externalize_string_extension::{ExternalizeStringExtension, ExternalizeStringExtensionVtable};
use crate::src::extensions::gc_extension::{AsyncGC, AsyncGCVtable, GCExtension, GCExtensionVtable, GCOptions};
use crate::src::extensions::statistics_extension::{StatisticsExtension, StatisticsExtensionVtable};
use crate::src::extensions::trigger_failure_extension::{TriggerFailureExtension, TriggerFailureExtensionVtable};
use crate::src::flags::flags::FlagValue;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::memory_measurement;
use crate::src::heap::allocation_observer::{AllocationObserver, AllocationObserverVtable};
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferList, ArrayBufferSweeperSweepingState, ArrayBufferSweeperSweepingType, SweepingJob, SweepingJobVtable,
    TreatAllYoungAsPromoted,
};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::worklist::{Worklist, WorklistEphemeronHashTable128, WorklistJSWeakRef, WorklistWeakCell};
use crate::src::heap::code_range::{CodeRange, CodeRangeVtable};
use crate::src::heap::collection_barrier::{BackgroundCollectionInterruptTask, BackgroundCollectionInterruptTaskVtable};
use crate::src::heap::concurrent_marking::{JobTaskMajor, JobTaskMajorVtable, JobTaskMinor, JobTaskMinorVtable};
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarkingTask, ConcurrentMarkingTaskVtable};
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::{GCInvokerImpl, GCInvokerImplGCTask, GCInvokerImplGCTaskVtable};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowingImpl;
use crate::src::heap::cppgc_internal::heap_page::SlotSetDeleter;
use crate::src::heap::cppgc_internal::heap_space::{
    BaseSpace, BaseSpaceVtable, LargePageSpace, LargePageSpaceVtable, NormalPageSpace, NormalPageSpaceVtable,
};
use crate::src::heap::cppgc_internal::marker::{
    IncrementalMarkingTask, IncrementalMarkingTaskVtable, Marker, MarkerBase, MarkerBaseVtable, MarkerVtable,
    WeakCallbackJobTask, WeakCallbackJobTaskVtable,
};
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, MarkingStateBase, MarkingStateBaseVtable};
use crate::src::heap::cppgc_internal::marking_verifier::{VerificationVisitor, VerificationVisitorVtable};
use crate::src::heap::cppgc_internal::marking_visitor::{ConcurrentMarkingVisitor, ConcurrentMarkingVisitorVtable};
use crate::src::heap::cppgc_internal::metric_recorder::{MetricRecorder, MetricRecorderVtable};
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::{
    ConcurrentSweepTask, ConcurrentSweepTaskVtable, FreeHandlerBase, FreeHandlerBaseVtable, IncrementalSweepTask,
    IncrementalSweepTaskVtable, SweepingOnMutatorThreadObserver, SweepingOnMutatorThreadObserverVtable,
};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CollectCustomSpaceStatisticsAtLastGCTaskVtable, CppgcPlatformAdapter,
    MetricRecorderAdapter, MetricRecorderAdapterVtable, MinorGCHeapGrowing, MinorGCHeapGrowingVtable, MoveListenerImpl,
    MoveListenerImplVtable, SweepingOnMutatorThreadForGlobalHandlesObserver,
    SweepingOnMutatorThreadForGlobalHandlesObserverVtable, UnifiedHeapMarker, UnifiedHeapMarkerVtable,
    WeakProcessingForGlobalHandlesScope,
};
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::{
    UnifiedHeapVerificationVisitor, UnifiedHeapVerificationVisitorVtable,
};
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, ConcurrentUnifiedHeapMarkingVisitorVtable,
};
use crate::src::heap::finalization_registry_cleanup_task::{
    FinalizationRegistryCleanupTask, FinalizationRegistryCleanupTaskVtable,
};
use crate::src::heap::free_list::{FreeList, SmallBlocksMode};
use crate::src::heap::heap::{
    ActivateMemoryReducerTask, ActivateMemoryReducerTaskVtable, AllocationTrackerForDebugging,
    AllocationTrackerForDebuggingVtable, EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, HeapObjectsFilter,
    HeapObjectsFilterVtable, MemoryPressureInterruptTask, MemoryPressureInterruptTaskVtable,
    StressConcurrentAllocationTask, StressConcurrentAllocationTaskVtable, TaskOnContextDispose,
    TaskOnContextDisposeVtable, UnreachableObjectsFilter, UnreachableObjectsFilterVtable,
};
use crate::src::heap::incremental_marking_job::{
    IncrementalMarkingJob, IncrementalMarkingJobTask, IncrementalMarkingJobTaskVtable,
};
use crate::src::heap::large_spaces::{
    CodeLargeObjectSpace, CodeLargeObjectSpaceVtable, NewLargeObjectSpace, NewLargeObjectSpaceVtable,
    OldLargeObjectSpace, OldLargeObjectSpaceVtable, SharedLargeObjectSpace, SharedLargeObjectSpaceVtable,
    SharedTrustedLargeObjectSpace, SharedTrustedLargeObjectSpaceVtable, TrustedLargeObjectSpace,
    TrustedLargeObjectSpaceVtable,
};
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{
    AllocatorPolicy, AllocatorPolicyVtable, InGCTag, MainAllocator, PagedSpaceAllocatorPolicy,
    PagedSpaceAllocatorPolicyVtable,
};
use crate::src::heap::mark_compact::{
    MainMarkingVisitor, MainMarkingVisitorVtable, MarkCompactCollector, PageEvacuationJob, PageEvacuationJobVtable,
    ParallelClearingJob, ParallelClearingJobVtable, ParallelItem, PointersUpdatingJob, PointersUpdatingJobVtable,
    RememberedSetUpdatingItem, RememberedSetUpdatingItemVtable, UpdatingItem, UpdatingItemVtable,
};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::memory_balancer::{HeartbeatTask, HeartbeatTaskVtable, MemoryBalancer};
use crate::src::heap::memory_pool::{MemoryPool, MemoryPoolConfig, ReleasePooledChunksTask, ReleasePooledChunksTaskVtable};
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, LimitBasedMemoryReducerTimerTask, LimitBasedMemoryReducerTimerTaskVtable,
    LimitBasedMemoryReducerVtable, MemoryReducer, MemoryReducerBase, MemoryReducerBaseVtable, MemoryReducerTimerTask,
    MemoryReducerTimerTaskVtable, MemoryReducerVtable,
};
use crate::src::heap::minor_gc_job::{MinorGCJob, MinorGCJobTask, MinorGCJobTaskVtable};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, PagedNewSpaceVtable, SemiSpaceNewSpace, SemiSpaceNewSpaceVtable};
use crate::src::heap::paged_spaces::{
    CodeSpace, CodeSpaceVtable, CompactionSpace, DestinationHeap, OldSpace, OldSpaceVtable, SharedSpace,
    SharedSpaceVtable, SharedTrustedSpace, SharedTrustedSpaceVtable, StickySpace, StickySpaceVtable, TrustedSpace,
    TrustedSpaceVtable,
};
use crate::src::heap::parked_scope::ParkedMutexGuard;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, SharedReadOnlySpace, SharedReadOnlySpaceVtable};
use crate::src::heap::safepoint::{
    GlobalSafepoint, GlobalSafepointForSharedSpaceIsolateTag, GlobalSafepointInterruptTask,
    GlobalSafepointInterruptTaskVtable, GlobalSafepointScope, IsolateSafepointScope, SafepointKind, SafepointScope,
};
use crate::src::heap::scavenger::{
    QuarantinedPageSweeperJobTask, QuarantinedPageSweeperJobTaskVtable, ScavengedObjectListEntry, Scavenger,
    ScavengerJobTask, ScavengerJobTaskVtable,
};
use crate::src::heap::slot_set::{SlotType, TypedSlots, TypedSlotsVtable};
use crate::src::heap::spaces::{ObjectIterator, ObjectIteratorVtable, Space, SpaceVtable, SpaceWithLinearArea};
use crate::src::heap::sweeper::{MajorSweeperJob, MajorSweeperJobVtable, MinorSweeperJob, MinorSweeperJobVtable};
use crate::src::heap::traced_handles_marking_visitor::{
    ConservativeTracedHandlesMarkingVisitor, ConservativeTracedHandlesMarkingVisitorVtable,
};
use crate::src::heap::weak_object_worklists::{WeakObjects, WeakObjectsLocal};
use crate::src::heap::young_generation_marking_visitor::{
    YoungGenerationMarkingVisitationMode, YoungGenerationMarkingVisitorVtable, YoungGenerationMarkingVisitorVtable_2,
};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
use crate::src::inspector::inspected_context::{
    ContextCollectedCallbacks, ContextCollectedCallbacksVtable, InspectedContext, WeakCallbackData,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    EmptyStringBuffer, EmptyStringBufferVtable, StringBuffer16, StringBuffer16Vtable, StringBuffer8,
    StringBuffer8Vtable,
};
use crate::src::inspector::v8_console_agent_impl::{V8ConsoleAgentImpl, V8ConsoleAgentImplVtable};
use crate::src::inspector::v8_debugger::{V8Debugger, V8DebuggerVtable};
use crate::src::inspector::v8_debugger_agent_impl::{V8DebuggerAgentImpl, V8DebuggerAgentImplVtable};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    AsyncCallbacks, HeapSnapshotProgress, HeapSnapshotProgressVtable, HeapSnapshotProtocolOptions, HeapSnapshotTask,
    HeapSnapshotTaskVtable, InspectableHeapObject, InspectableHeapObjectVtable, V8HeapProfilerAgentImpl,
    V8HeapProfilerAgentImplGCTask, V8HeapProfilerAgentImplGCTaskVtable, V8HeapProfilerAgentImplVtable,
};
use crate::src::inspector::v8_inspector_impl::{
    CancelToken, EvaluateScopeTerminateTask, EvaluateScopeTerminateTaskVtable, V8InspectorImpl,
};
use crate::src::inspector::v8_inspector_session_impl::{V8InspectorSessionImpl, V8InspectorSessionImplVtable};
use crate::src::inspector::v8_profiler_agent_impl::{V8ProfilerAgentImpl, V8ProfilerAgentImplVtable};
use crate::src::inspector::v8_regex::V8Regex;
use crate::src::inspector::v8_runtime_agent_impl::{
    EvaluateCallbackWrapperVtable, V8RuntimeAgentImpl, V8RuntimeAgentImplVtable,
};
use crate::src::inspector::v8_schema_agent_impl::{V8SchemaAgentImpl, V8SchemaAgentImplVtable};
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl, V8StackTraceImplVtable};
use crate::src::inspector::value_mirror::{
    BigIntMirror, BigIntMirrorVtable, FunctionMirror, FunctionMirrorVtable, LocationMirror, LocationMirrorVtable,
    NumberMirror, NumberMirrorVtable, ObjectMirror, ObjectMirrorVtable, PrimitiveValueMirror,
    PrimitiveValueMirrorVtable, SymbolMirror, SymbolMirrorVtable, ValueMirror, ValueMirrorVtable,
};
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGeneratorContextScope, PrototypeAssignments};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::interpreter::{
    BytecodeHandlerData, InterpreterCompilationJob, InterpreterCompilationJobVtable,
};
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunnerVtable,
};
use crate::src::libplatform::default_job::{
    DefaultJobHandle, DefaultJobHandleVtable, DefaultJobState, DefaultJobStateVtable, DefaultJobWorker,
    DefaultJobWorkerVtable,
};
use crate::src::libplatform::default_platform::{DefaultPlatform, DefaultPlatformVtable};
use crate::src::libplatform::default_worker_threads_task_runner::{
    DefaultWorkerThreadsTaskRunner, DefaultWorkerThreadsTaskRunnerVtable, DefaultWorkerThreadsTaskRunnerWorkerThread,
    DefaultWorkerThreadsTaskRunnerWorkerThreadVtable,
};
use crate::src::libsampler::sampler::{Sampler, SamplerVtable};
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::logging::log::{
    JitLogger, JitLoggerVtable, LowLevelLogger, LowLevelLoggerVtable, PerfBasicLogger, PerfBasicLoggerVtable, Profiler,
    ProfilerVtable, SamplingThread, SamplingThreadVtable, Ticker, TickerVtable,
};
use crate::src::logging::metrics::{DelayedEventBase, DelayedEventBaseVtable, Recorder, RecorderTask, RecorderTaskVtable};
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::maglev::maglev_graph;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_concurrent_dispatcher::{
    MaglevCompilationJob, MaglevCompilationJobVtable, MaglevConcurrentDispatcherJobTask,
    MaglevConcurrentDispatcherJobTaskVtable,
};
use crate::src::maglev::maglev_graph_builder::{MaglevGraphBuilder, MaglevSubGraphBuilder, OsrScopeState};
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, MaglevGraphLabellerScope};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::{NodeBase, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspectsDeleter, LoopInvariantPropertyFilter,
};
use crate::src::maglev::maglev_reducer::{LabelForTrackingInterpreterFrameState, SubgraphBaseLabel};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_date_time_format::{
    PatternData, PatternDataVtable, PatternItem, PatternItemVtable, PatternMap, PatternMapVtable,
};
use crate::src::objects::js_display_names::{DisplayNamesInternal, DisplayNamesInternalVtable};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_plural_rules_internal::{
    ICU4CPluralRulesBackend, ICU4CPluralRulesBackendVtable, PluralRulesInternal, PluralRulesInternalVtable,
};
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::string::String;
use crate::src::objects::string_forwarding_table::BlockVector;
use crate::src::objects::string_table::StringTableData;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype};
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::preparse_data::{ConsumedPreparseData, ConsumedPreparseDataVtable};
use crate::src::parsing::preparse_data_impl::{
    OnHeapConsumedPreparseData, OnHeapConsumedPreparseDataVtable, ZoneConsumedPreparseData,
    ZoneConsumedPreparseDataVtable, ZonePreparseData,
};
use crate::src::parsing::scanner::{Utf16CharacterStream, Utf16CharacterStreamVtable};
use crate::src::parsing::scanner_character_streams::{StreamPosition, Utf8ExternalStreamingStreamChunk};
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::cpu_profiler::{
    ProfilerCodeObserver, ProfilerCodeObserverVtable, ProfilerEventsProcessor, ProfilerEventsProcessorVtable,
};
use crate::src::profiler::heap_profiler::{
    HeapProfiler, HeapProfilerNativeMoveListener, HeapProfilerNativeMoveListenerVtable, HeapProfilerVtable,
};
use crate::src::profiler::heap_snapshot_generator::{
    EntryInfo, HeapEntriesAllocator, HeapEntriesAllocatorVtable, HeapEntry, HeapEntryType, HeapGraphEdge,
    HeapGraphEdgeType, HeapSnapshot, NativeContextTagInfo,
};
use crate::src::profiler::profile_generator::{
    CpuProfileMaxSamplesCallbackTask, CpuProfileMaxSamplesCallbackTaskVtable, InstructionStreamMap,
};
use crate::src::profiler::profiler_listener::{ProfilerListener, ProfilerListenerVtable};
use crate::src::profiler::sampling_heap_profiler::AllocationNode;
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tracing_cpu_profiler::{
    RunInterruptsTask, RunInterruptsTaskVtable, TracingCpuProfilerImpl, TracingCpuProfilerImplVtable,
};
use crate::src::regexp::regexp_ast::{Capture, Lookaround, Tree};
use crate::src::regexp::regexp_bytecode_peephole::BytecodeSequenceNode;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, RegExpMacroAssemblerVtable};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::snapshot::code_serializer::AlignedCachedData;
use crate::src::snapshot::serializer::{CodeAddressMap, CodeAddressMapVtable};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::snapshot::SerializableContext;
use crate::src::tasks::cancelable_task::{
    CancelableIdleTask, CancelableIdleTaskVtable, CancelableTask, CancelableTaskManager, CancelableTaskVtable,
};
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::tasks::task_utils::{
    CancelableFuncTask, CancelableFuncTaskVtable, CancelableIdleFuncTask, CancelableIdleFuncTaskVtable,
};
use crate::src::tracing::traced_value::{TracedValue, TracedValueVtable};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::identity_map::{IdentityMapVtableUsize, IdentityMapZoneAllocationPolicy};
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffCompiler, TraceFunctionExit};
use crate::src::wasm::compilation_environment::{
    CompilationEventCallback, CompilationEventCallbackVtable, CompilationState,
};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderLiftoffCompiler;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, AsyncCompileJobCompileTask, AsyncCompileJobCompileTaskVtable, AsyncStreamingProcessor,
    AsyncStreamingProcessorVtable, BackgroundCompileJob, BackgroundCompileJobVtable, CompilationPhase,
    CompilationStateCallback, CompilationStateCallbackVtable, CompileStep, CompileStepVtable, NonblockingPriorityUnit,
    QueueImpl, TriggerCodeCachingAfterTimeoutTask, TriggerCodeCachingAfterTimeoutTaskVtable,
    ValidateFunctionsStreamingJob, ValidateFunctionsStreamingJobVtable,
};
use crate::src::wasm::module_decoder::{ValidateFunctionsTask, ValidateFunctionsTaskVtable};
use crate::src::wasm::module_decoder_impl::{ModuleDecoderImpl, ModuleDecoderImplVtable};
use crate::src::wasm::module_instantiate::{WrapperCompilationInfo, WriteOutPGOTask, WriteOutPGOTaskVtable};
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::streaming_decoder::{
    CallMoreFunctionsCanBeSerializedCallback, CallMoreFunctionsCanBeSerializedCallbackVtable, DecodeFunctionLength,
    DecodeFunctionLengthVtable, DecodeNumberOfFunctions, DecodeNumberOfFunctionsVtable, DecodeSectionID,
    DecodeSectionIDVtable, DecodeSectionLength, DecodeSectionLengthVtable, DecodeSectionPayload,
    DecodeSectionPayloadVtable, DecodingState, DecodingStateVtable, SectionBuffer, SectionBufferVtable,
    StreamingDecoder, StreamingDecoderDecodeFunctionBody, StreamingDecoderDecodeFunctionBodyVtable,
    StreamingDecoderVtable, StreamingProcessor, StreamingProcessorVtable,
};
use crate::src::wasm::value_type::{CanonicalSig, RefTypeKind};
use crate::src::wasm::wasm_code_coverage::{WasmCodeRange, WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::{
    FastApiData, NativeModule, NativeModuleWireBytesStorage, UnpublishedWasmCode, WasmCode,
};
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, DebugInfoImpl, DebugSideTable};
use crate::src::wasm::wasm_disassembler_impl::{OffsetsProvider, OffsetsProviderVtable};
use crate::src::wasm::wasm_engine::{
    ClearWeakScriptHandleTask, ClearWeakScriptHandleTaskVtable, CompilationResultResolver, InstantiationResultResolver,
    InstantiationResultResolverVtable, IsolateInfo, LogCodesTask, LogCodesTaskVtable, NativeModuleCacheKey,
    NativeModuleInfo, WasmGCForegroundTask, WasmGCForegroundTaskVtable, WeakScriptHandle,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncCompilationResolverVtable, AsyncInstantiateCompileResultResolver,
    AsyncInstantiateCompileResultResolverVtable, ImplResolver, InstantiateBytesResultResolver,
    InstantiateBytesResultResolverVtable, WasmStreamingImpl,
};
use crate::src::wasm::wasm_module::{CallSiteFeedback, WasmExport, WasmModule};
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_serialization::{
    DeserializationQueue, DeserializeCodeTask, DeserializeCodeTaskVtable, NativeModuleDeserializer,
};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorCapture, ZoneAllocatorString};
use crate::src::zone::zone_containers::{ZoneMapLess, ZoneSet, ZoneVector, ZoneVectorAstRawString, ZoneVectorVariable};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetAstRawString;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DomainDispatcher, DomainDispatcherVtable, Notification, NotificationVtable, ProtocolError, ProtocolErrorVtable,
    Response, ResponseVtable, WeakPtr,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandlerVtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeferredMessage, DeferredMessageVtable, IncomingDeferredMessage, IncomingDeferredMessageVtable,
    OutgoingDeferredMessage, OutgoingDeferredMessageVtable,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{
    PreSerialized, PreSerializedVtable, Serializable, SerializableVtable,
};
use rt::offset_of;

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardAstRawString {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAstRawString) { AllocationGuardAstRawString::destroy(this) }
}

impl rt::Destroy for AllocationGuardHeapNumberRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardHeapNumberRequest) { AllocationGuardHeapNumberRequest::destroy(this) }
}

impl rt::Destroy for AllocationGuardMessageDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardMessageDetails) { AllocationGuardMessageDetails::destroy(this) }
}

impl rt::Destroy for AllocationGuardAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncStackTrace) { AllocationGuardAsyncStackTrace::destroy(this) }
}

impl rt::Destroy for AllocationGuardBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBasicBlockProfilerData) {
        AllocationGuardBasicBlockProfilerData::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardMemoryMeasurementRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardMemoryMeasurementRequest) {
        AllocationGuardMemoryMeasurementRequest::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardEntryBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardEntryBuilder) { AllocationGuardEntryBuilder::destroy(this) }
}

impl rt::Destroy for AllocationGuardBoolSharedPtrEmplaceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBoolSharedPtrEmplaceAllocator) {
        AllocationGuardBoolSharedPtrEmplaceAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardRelativeDateTimeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRelativeDateTimeFormatter) {
        AllocationGuardRelativeDateTimeFormatter::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardLocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardLocalizedNumberFormatter) {
        AllocationGuardLocalizedNumberFormatter::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardStringSharedPtrEmplaceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardStringSharedPtrEmplaceAllocator) {
        AllocationGuardStringSharedPtrEmplaceAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardU8VectorSharedPtrEmplaceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8VectorSharedPtrEmplaceAllocator) {
        AllocationGuardU8VectorSharedPtrEmplaceAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardFlexibleExternalSourceStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFlexibleExternalSourceStreamChunk) {
        AllocationGuardFlexibleExternalSourceStreamChunk::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardChunkedStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardChunkedStreamChunk) { AllocationGuardChunkedStreamChunk::destroy(this) }
}

impl rt::Destroy for AllocationGuardChunkedStreamChunk_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardChunkedStreamChunk_2) {
        AllocationGuardChunkedStreamChunk_2::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardUtf8ExternalStreamingStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardUtf8ExternalStreamingStreamChunk) {
        AllocationGuardUtf8ExternalStreamingStreamChunk::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardValue) { AllocationGuardValue::destroy(this) }
}

impl rt::Destroy for AllocationGuardImplResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardImplResolver) { AllocationGuardImplResolver::destroy(this) }
}

impl rt::Destroy for AllocationGuardWasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmStreaming) { AllocationGuardWasmStreaming::destroy(this) }
}

impl rt::Destroy for AllocationGuardU8UniqueArraySharedPtrEmplaceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardU8UniqueArraySharedPtrEmplaceAllocator) {
        AllocationGuardU8UniqueArraySharedPtrEmplaceAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardAsyncCompilationResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncCompilationResolver) {
        AllocationGuardAsyncCompilationResolver::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardAsyncInstantiateCompileResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncInstantiateCompileResultResolver) {
        AllocationGuardAsyncInstantiateCompileResultResolver::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardCodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCodeCacheForTesting) {
        AllocationGuardCodeCacheForTesting::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardCppgcPlatformAdapter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCppgcPlatformAdapter) {
        AllocationGuardCppgcPlatformAdapter::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardDefaultInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultInSandboxAllocator) {
        AllocationGuardDefaultInSandboxAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardCounters {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCounters) { AllocationGuardCounters::destroy(this) }
}

impl rt::Destroy for AllocationGuardFutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardFutexManagedObjectWaitList) {
        AllocationGuardFutexManagedObjectWaitList::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardIcuBreakIteratorWithText {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardIcuBreakIteratorWithText) {
        AllocationGuardIcuBreakIteratorWithText::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardOperationsBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardOperationsBarrier) { AllocationGuardOperationsBarrier::destroy(this) }
}

impl rt::Destroy for AllocationGuardWasmDispatchTableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmDispatchTableData) {
        AllocationGuardWasmDispatchTableData::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardOsrHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardOsrHelper) { AllocationGuardOsrHelper::destroy(this) }
}

impl rt::Destroy for AllocationGuardRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardRecorder) { AllocationGuardRecorder::destroy(this) }
}

impl rt::Destroy for AllocationGuardNativeModuleWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardNativeModuleWireBytesStorage) {
        AllocationGuardNativeModuleWireBytesStorage::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardSectionBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardSectionBuffer) { AllocationGuardSectionBuffer::destroy(this) }
}

impl rt::Destroy for AllocationGuardWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmModule) { AllocationGuardWasmModule::destroy(this) }
}

impl rt::Destroy for AllocationGuardWasmModuleCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmModuleCoverageData) {
        AllocationGuardWasmModuleCoverageData::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardWasmWrapperHandle) { AllocationGuardWasmWrapperHandle::destroy(this) }
}

impl rt::Destroy for AllocationGuardDefaultForegroundTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultForegroundTaskRunner) {
        AllocationGuardDefaultForegroundTaskRunner::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardDefaultJobState {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultJobState) { AllocationGuardDefaultJobState::destroy(this) }
}

impl rt::Destroy for AllocationGuardDefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDefaultWorkerThreadsTaskRunner) {
        AllocationGuardDefaultWorkerThreadsTaskRunner::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardInjectedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardInjectedScript) { AllocationGuardInjectedScript::destroy(this) }
}

impl rt::Destroy for AllocationGuardStackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardStackFrame) { AllocationGuardStackFrame::destroy(this) }
}

impl rt::Destroy for AllocationGuardV8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardV8DebuggerBarrier) { AllocationGuardV8DebuggerBarrier::destroy(this) }
}

impl rt::Destroy for AllocationGuardAsyncCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardAsyncCallbacks) { AllocationGuardAsyncCallbacks::destroy(this) }
}

impl allocator_traits<allocator<i8>> {
    #[inline]
    pub unsafe fn construct_i8_allocator_ref(p1: allocator<i8>, __p: *mut i8) { __construct_at_i8_ptr(__p); }
}

impl allocator_traits<allocator<Locale>> {
    #[inline]
    pub unsafe fn construct_locale_locale(p1: allocator<Locale>, __p: *mut Locale, __args: *const Locale) {
        __construct_at_locale_locale(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_locale_locale_move(p1: allocator<Locale>, __p: *mut Locale, __args: *mut Locale) {
        __construct_at_locale_locale_move(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_locale(p1: allocator<Locale>, __p: *mut Locale) { __destroy_at_locale(__p); }
}

impl allocator_traits<allocator<MeasureUnit>> {
    #[inline]
    pub unsafe fn construct_measure_unit(p1: allocator<MeasureUnit>, __p: *mut MeasureUnit) {
        __construct_at_measure_unit(__p);
    }

    #[inline]
    pub unsafe fn destroy_measure_unit(p1: allocator<MeasureUnit>, __p: *mut MeasureUnit) {
        __destroy_at_measure_unit(__p);
    }
}

impl allocator_traits<allocator<UnicodeString>> {
    #[inline]
    pub unsafe fn construct_unicode_string_unicode_string(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *const UnicodeString,
    ) {
        __construct_at_unicode_string_unicode_string(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_unicode_string_unicode_string_move(
        p1: allocator<UnicodeString>,
        __p: *mut UnicodeString,
        __args: *mut UnicodeString,
    ) {
        __construct_at_unicode_string_unicode_string_move(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_unicode_string(p1: allocator<UnicodeString>, __p: *mut UnicodeString) {
        __destroy_at_unicode_string(__p);
    }
}

impl allocator_traits<allocator<LocalizedNumberFormatter>> {
    #[inline]
    pub unsafe fn construct_localized_number_formatter(
        p1: allocator<LocalizedNumberFormatter>,
        __p: *mut LocalizedNumberFormatter,
        __args: *mut LocalizedNumberFormatter,
    ) {
        __construct_at_localized_number_formatter(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_localized_number_formatter(
        p1: allocator<LocalizedNumberFormatter>,
        __p: *mut LocalizedNumberFormatter,
    ) {
        __destroy_at_localized_number_formatter(__p);
    }
}

impl allocator_traits<allocator<isize>> {
    #[inline]
    pub unsafe fn construct_isize(p1: allocator<isize>, __p: *mut isize) { __construct_at_isize(__p); }
}

impl allocator_traits<AllocatorWasmCodePtrHashValueTypeHashNode> {
    #[inline]
    pub unsafe fn construct_u8(
        p1: AllocatorWasmCodePtrHashValueTypeHashNode,
        __p: *mut PairWasmCodePtrConst,
        __args: *const WasmCode,
        __args_4: *mut UniqueArray<u8>,
    ) {
        __construct_at_u8_unique_array(__p, __args, __args_4);
    }
}

impl allocator_traits<AllocatorStringHashValueTypeHashNodeI32> {
    #[inline]
    pub unsafe fn construct_builtin(
        p1: AllocatorStringHashValueTypeHashNodeI32,
        __p: *mut PairStringBasicStringConstI32,
        __args: *mut basic_string<i8>,
        __args_4: *mut Builtin,
    ) {
        __construct_at_builtin(__p, __args, __args_4);
    }
}

impl allocator_traits<AllocatorStringHashValueTypeHashNodeInstanceType> {
    #[inline]
    pub unsafe fn construct_string___hash_value_type___hash_node_allocator(
        p1: AllocatorStringHashValueTypeHashNodeInstanceType,
        __p: *mut PairStringBasicStringConstInstanceType,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        __construct_at_string_move_tuple_2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<HashNodeIsize>> {
    #[inline]
    pub unsafe fn construct_mutable_page(
        p1: allocator<HashNodeIsize>,
        __p: *mut pair<*mut MutablePage, isize>,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut *mut MutablePage>,
        __args_5: tuple_5,
    ) {
        __construct_at_mutable_page(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeMeasureUnit> {
    #[inline]
    pub unsafe fn construct_string___value_type___tree_node_allocator(
        p1: AllocatorStringValueTypeTreeNodeMeasureUnit,
        __p: *mut PairStringBasicStringConstMeasureUnit,
        __args: piecewise_construct_t,
        __args_4: tuple<*const basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        __construct_at_string_move_tuple(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_string_pair_measure_unit(
        p1: AllocatorStringValueTypeTreeNodeMeasureUnit,
        __p: *mut PairStringBasicStringConstMeasureUnit,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits<allocator<TreeNodeJumpInfo>> {
    #[inline]
    pub unsafe fn construct_i32___value_type___tree_node_allocator(
        p1: allocator<TreeNodeJumpInfo>,
        __p: *mut pair<i32, JumpInfo>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const i32>,
        __args_5: tuple_5,
    ) {
        __construct_at_i32_tuple(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeUsize> {
    #[inline]
    pub unsafe fn construct_string___value_type___tree_node_allocator(
        p1: AllocatorStringValueTypeTreeNodeUsize,
        __p: *mut PairStringBasicStringConstUsize,
        __args: piecewise_construct_t,
        __args_4: tuple<*const basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        __construct_at_string_tuple(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<TreeNodeNativeModule>> {
    #[inline]
    pub unsafe fn construct_nullopt_t(
        p1: allocator<TreeNodeNativeModule>,
        __p: *mut pair<NativeModuleCacheKey, OptionalNativeModule>,
        __args: *mut NativeModuleCacheKey,
        __args_4: *const nullopt_t,
    ) {
        __construct_at_nullopt_t(__p, __args, __args_4);
    }
}

impl AllocatorTraitsStringBasicString {
    #[inline]
    pub unsafe fn construct_usize_ref(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut i8,
        __args_4: usize,
    ) {
        __construct_at_usize_ref_string(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_usize(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *const i8,
        __args_4: usize,
    ) {
        __construct_at_usize_string(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_string_basic_string_string(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut basic_string<i8>,
    ) {
        __construct_at_string_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<UniquePtrUpdatingItem>> {
    #[inline]
    pub unsafe fn construct_updating_item(
        p1: allocator<UniquePtrUpdatingItem>,
        __p: *mut UniquePtrUpdatingItem,
        __args: *mut UniquePtrRememberedSetUpdatingItem,
    ) {
        __construct_at_updating_item(__p, __args);
    }
}

impl allocator_traits<allocator<UnorderedMapMap>> {
    #[inline]
    pub unsafe fn construct_heap_object(
        p1: allocator<UnorderedMapMap>,
        __p: *mut UnorderedMapMap,
        __args: *mut UnorderedMapMap,
    ) {
        __construct_at_heap_object(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_heap_object(p1: allocator<UnorderedMapMap>, __p: *mut UnorderedMapMap) {
        __destroy_at_heap_object(__p);
    }
}

impl allocator_traits<allocator<VectorWasmType>> {
    #[inline]
    pub unsafe fn construct_str___wrap_iter(
        p1: allocator<VectorWasmType>,
        __p: *mut VectorWasmType,
        __args: __wrap_iter<*const u8>,
        __args_4: __wrap_iter<*const u8>,
    ) {
        __construct_at_str___wrap_iter(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<u8>> {
    #[inline]
    pub unsafe fn construct_u8_allocator_ref(p1: allocator<u8>, __p: *mut u8) { __construct_at_u8_ptr_u8(__p); }

    #[inline]
    pub unsafe fn construct_u8_2(p1: allocator<u8>, __p: *mut u8, __args: u16) {
        __construct_at_u8_ptr_u16(__p, __args);
    }
}

impl allocator_traits<allocator<u32>> {
    #[inline]
    pub unsafe fn construct_u32_allocator_ref(p1: allocator<u32>, __p: *mut u32) { __construct_at_u32_ptr(__p); }
}

impl allocator_traits<allocator<usize>> {
    #[inline]
    pub unsafe fn construct_usize(p1: allocator<usize>, __p: *mut usize, __args: i32) {
        __construct_at_usize_ptr_i32(__p, __args);
    }
}

impl allocator_traits<allocator<FinalizeUnoptimizedCompilationData>> {
    #[inline]
    pub unsafe fn construct_time_delta(
        p1: allocator<FinalizeUnoptimizedCompilationData>,
        __p: *mut FinalizeUnoptimizedCompilationData,
        __args: *mut LocalIsolate,
        __args_4: Handle<SharedFunctionInfo>,
        __args_5: MaybeHandle<CoverageInfo>,
        __args_6: TimeDelta,
        __args_7: TimeDelta,
    ) {
        __construct_at_4::<
            FinalizeUnoptimizedCompilationData,
            *mut LocalIsolate,
            Handle<SharedFunctionInfo>,
            MaybeHandle<CoverageInfo>,
            TimeDelta,
            TimeDelta,
            (),
            (),
        >(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }
}

impl allocator_traits<allocator<SerializableContext>> {
    #[inline]
    pub unsafe fn construct_serialize_embedder_fields_callback(
        p1: allocator<SerializableContext>,
        __p: *mut SerializableContext,
        __args: *mut usize,
        __args_4: *mut SerializeEmbedderFieldsCallback,
    ) {
        __construct_at_serialize_embedder_fields_callback(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<OsrHelper>> {
    #[inline]
    pub unsafe fn construct_osr_helper(
        p1: allocator<OsrHelper>,
        __p: *mut OsrHelper,
        __args: *mut OptimizedCompilationInfo,
    ) {
        __construct_at_osr_helper(__p, __args);
    }
}

impl allocator_traits<allocator<NonblockingPriorityUnit>> {
    #[inline]
    pub unsafe fn construct_wasm_compilation_unit(
        p1: allocator<NonblockingPriorityUnit>,
        __p: *mut NonblockingPriorityUnit,
        __args: usize,
        __args_4: WasmCompilationUnit,
    ) {
        __construct_at_wasm_compilation_unit(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<NativeModuleWireBytesStorage>> {
    #[inline]
    pub unsafe fn construct_native_module_wire_bytes_storage(
        p1: allocator<NativeModuleWireBytesStorage>,
        __p: *mut NativeModuleWireBytesStorage,
        __args: *mut SharedPtrU8,
    ) {
        __construct_at_native_module_wire_bytes_storage(__p, __args);
    }
}

impl allocator_traits<allocator<WeakScriptHandle>> {
    #[inline]
    pub unsafe fn construct_isolate(
        p1: allocator<WeakScriptHandle>,
        __p: *mut WeakScriptHandle,
        __args: DirectHandle<Script>,
        __args_4: *mut Isolate,
    ) {
        __construct_at_isolate_ptr_ref_weak_script_handle(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<RefTypeKind>> {
    #[inline]
    pub unsafe fn construct_ref_type_kind(p1: allocator<RefTypeKind>, __p: *mut RefTypeKind) {
        __construct_at_ref_type_kind(__p);
    }
}

impl allocator_traits<allocator<WasmModuleCoverageData>> {
    #[inline]
    pub unsafe fn construct_wasm_module_coverage_data(
        p1: allocator<WasmModuleCoverageData>,
        __p: *mut WasmModuleCoverageData,
        __args: u32,
    ) {
        __construct_at_wasm_module_coverage_data(__p, __args);
    }
}

impl allocator_traits<allocator<WellKnownImport>> {
    #[inline]
    pub unsafe fn construct_well_known_import(p1: allocator<WellKnownImport>, __p: *mut WellKnownImport) {
        __construct_at_well_known_import(__p);
    }
}

impl allocator_traits<allocator<DefaultForegroundTaskRunner>> {
    #[inline]
    pub unsafe fn construct_fn(
        p1: allocator<DefaultForegroundTaskRunner>,
        __p: *mut DefaultForegroundTaskRunner,
        __args: IdleTaskSupport,
        __args_4: Option<unsafe fn() -> f64>,
    ) {
        __construct_at_fn_default_foreground_task_runner(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_default_foreground_task_runner(
        p1: allocator<DefaultForegroundTaskRunner>,
        __p: *mut DefaultForegroundTaskRunner,
    ) {
        __destroy_at_default_foreground_task_runner(__p);
    }
}

impl allocator_traits<allocator<InjectedScript>> {
    #[inline]
    pub unsafe fn construct_i32(
        p1: allocator<InjectedScript>,
        __p: *mut InjectedScript,
        __args: *mut InspectedContext,
        __args_4: i32,
    ) {
        __construct_at_i32_ref_injected_script(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<String16>> {
    #[inline]
    pub unsafe fn construct_usize_ref(p1: allocator<String16>, __p: *mut String16, __args: *const i8, __args_4: usize) {
        __construct_at_usize_ref_string16(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<V8DebuggerBarrier>> {
    #[inline]
    pub unsafe fn construct_i32(
        p1: allocator<V8DebuggerBarrier>,
        __p: *mut V8DebuggerBarrier,
        __args: *mut V8InspectorClient,
        __args_4: i32,
    ) {
        __construct_at_i32_ref_v8_debugger_barrier(__p, __args, __args_4);
    }
}

impl allocator_traits<ZoneAllocatorString> {
    #[inline]
    pub unsafe fn construct_string(
        p1: *mut ZoneAllocatorString,
        __p: *mut PairStringHandleConst,
        __args: PairStringHandleCell,
    ) {
        __construct_at_string_handle_pair_ptr(__p, __args);
    }
}

impl allocator_traits<ZoneAllocator<TreeNodeI32SlotKind>> {
    #[inline]
    pub unsafe fn construct_slot_kind(
        p1: *mut ZoneAllocator<TreeNodeI32SlotKind>,
        __p: *mut pair<TupleI32Void, i32>,
        __args: *mut pair<TupleI32Void, i32>,
    ) {
        __construct_at_slot_kind_tuple_pair_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<RelativeDateTimeFormatter>> {
    #[inline]
    pub unsafe fn destroy_relative_date_time_formatter(
        p1: allocator<RelativeDateTimeFormatter>,
        __p: *mut RelativeDateTimeFormatter,
    ) {
        __destroy_at_relative_date_time_formatter(__p);
    }
}

impl allocator_traits<allocator<HashNodeI32Map>> {
    #[inline]
    pub unsafe fn destroy_i32_pair(p1: allocator<HashNodeI32Map>, __p: *mut pair<i32, MapV8InspectorSessionImpl>) {
        __destroy_at_i32(__p);
    }
}

impl allocator_traits<allocator<HashNodeCallProbabilities>> {
    #[inline]
    pub unsafe fn destroy_builtin(
        p1: allocator<HashNodeCallProbabilities>,
        __p: *mut pair<Builtin, UnorderedMapCallProbability>,
    ) {
        __destroy_at_builtin(__p);
    }
}

impl allocator_traits<allocator<HashNodeString>> {
    #[inline]
    pub unsafe fn destroy_instance_type(
        p1: allocator<HashNodeString>,
        __p: *mut pair<InstanceType, UnorderedMapI32String>,
    ) {
        __destroy_at_instance_type(__p);
    }
}

impl allocator_traits<AllocatorEphemeronHashTable> {
    #[inline]
    pub unsafe fn destroy_ephemeron_hash_table(
        p1: AllocatorEphemeronHashTable,
        __p: *mut PairEphemeronHashTableTaggedConst,
    ) {
        __destroy_at_ephemeron_hash_table(__p);
    }
}

impl allocator_traits<allocator<thread>> {
    #[inline]
    pub unsafe fn destroy_thread(p1: allocator<thread>, __p: *mut thread) { __destroy_at_thread(__p); }
}

impl allocator_traits<allocator<AsyncCompilationResolver>> {
    #[inline]
    pub unsafe fn destroy_async_compilation_resolver(
        p1: allocator<AsyncCompilationResolver>,
        __p: *mut AsyncCompilationResolver,
    ) {
        __destroy_at_async_compilation_resolver(__p);
    }
}

impl allocator_traits<allocator<AsyncInstantiateCompileResultResolver>> {
    #[inline]
    pub unsafe fn destroy_async_instantiate_compile_result_resolver(
        p1: allocator<AsyncInstantiateCompileResultResolver>,
        __p: *mut AsyncInstantiateCompileResultResolver,
    ) {
        __destroy_at_async_instantiate_compile_result_resolver(__p);
    }
}

impl allocator_traits<allocator<PatternData>> {
    #[inline]
    pub unsafe fn destroy_pattern_data(p1: allocator<PatternData>, __p: *mut PatternData) {
        __destroy_at_pattern_data(__p);
    }
}

impl allocator_traits<allocator<PatternItem>> {
    #[inline]
    pub unsafe fn destroy_pattern_item(p1: allocator<PatternItem>, __p: *mut PatternItem) {
        __destroy_at_pattern_item(__p);
    }
}

impl allocator_traits<allocator<PatternMap>> {
    #[inline]
    pub unsafe fn destroy_pattern_map(p1: allocator<PatternMap>, __p: *mut PatternMap) {
        __destroy_at_pattern_map(__p);
    }
}

impl allocator_traits<allocator<SectionBuffer>> {
    #[inline]
    pub unsafe fn destroy_section_buffer(p1: allocator<SectionBuffer>, __p: *mut SectionBuffer) {
        __destroy_at_section_buffer(__p);
    }
}

impl allocator_traits<allocator<DefaultJobState>> {
    #[inline]
    pub unsafe fn destroy_default_job_state(p1: allocator<DefaultJobState>, __p: *mut DefaultJobState) {
        __destroy_at_default_job_state(__p);
    }
}

impl allocator_traits<allocator<DefaultWorkerThreadsTaskRunner>> {
    #[inline]
    pub unsafe fn destroy_default_worker_threads_task_runner(
        p1: allocator<DefaultWorkerThreadsTaskRunner>,
        __p: *mut DefaultWorkerThreadsTaskRunner,
    ) {
        __destroy_at_default_worker_threads_task_runner(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_with_stack_start_stack_start_scope(
    __location: *mut StackStartScope,
    stack_start: *mut rt::c_void,
) -> *mut StackStartScope {
    StackStartScope::construct(__location, stack_start);
    __location
}

#[inline]
pub unsafe fn construct_at_locale(__location: *mut Locale, __args: *const Locale) -> *mut Locale {
    construct_copy(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_locale_move(__location: *mut Locale, __args: *mut Locale) -> *mut Locale {
    construct_move(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at(__location: *mut MeasureUnit) -> *mut MeasureUnit {
    construct_8(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_u_display_context(
    __location: *mut RelativeDateTimeFormatter,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> *mut RelativeDateTimeFormatter {
    construct_with_locale_and_nf_to_adopt(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_unicode_string(
    __location: *mut UnicodeString,
    __args: *const UnicodeString,
) -> *mut UnicodeString {
    construct_copy_unicode_string(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_unicode_string_move(
    __location: *mut UnicodeString,
    __args: *mut UnicodeString,
) -> *mut UnicodeString {
    construct_move_unicode_string(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_localized_number_formatter(
    __location: *mut LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> *mut LocalizedNumberFormatter {
    construct_copy_localized_number_formatter(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_i32___hash_value_type___hash_node(
    __location: *mut __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector>,
    __hash: usize,
    __na: AllocatorI32HashValueTypeHashNodeI32,
    __args: piecewise_construct_t,
    __args_2: tuple<*const i32>,
    __args_3: tuple_5,
) -> *mut __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector> {
    __hash_node::<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector>::construct_i32_small_vector(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string___hash_value_type___hash_node(
    __location: *mut __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType>,
    __hash: usize,
    __na: AllocatorStringHashValueTypeHashNodeInstanceType,
    __args: piecewise_construct_t,
    __args_2: tuple<*mut basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType> {
    __hash_node::<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType>::construct_instance_type(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string(
    __location: *mut __hash_node<HashValueTypeObjectString, PairStringHandleConst>,
    __hash: usize,
    __na: *mut ZoneAllocatorString,
    __args: PairStringHandleCell,
) -> *mut __hash_node<HashValueTypeObjectString, PairStringHandleConst> {
    __hash_node::<HashValueTypeObjectString, PairStringHandleConst>::construct_object(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u32(
    __location: *mut __hash_node<u32, u32>,
    __hash: usize,
    __na: AllocatorU32HashNode,
    __args: i32,
) -> *mut __hash_node<u32, u32> {
    __hash_node::<u32, u32>::construct_void(__location, __hash, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string___value_type___tree_node_string_move_tuple_move(
    __location: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    __na: AllocatorStringValueTypeTreeNodeMeasureUnit,
    __args: piecewise_construct_t,
    __args_2: tuple<*const basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit> {
    __tree_node::<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>::construct_string_move_tuple(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_i32___value_type___tree_node(
    __location: *mut TreeNodePerContextData,
    __na: allocator<TreeNodePerContextData>,
    __args: piecewise_construct_t,
    __args_2: tuple<*const i32>,
    __args_3: tuple_5,
) -> *mut TreeNodePerContextData {
    TreeNodePerContextData::construct_i32(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string___value_type___tree_node_string_tuple_move(
    __location: *mut __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>,
    __na: AllocatorStringValueTypeTreeNodeUsize,
    __args: piecewise_construct_t,
    __args_2: tuple<*const basic_string<i8>>,
    __args_3: tuple_5,
) -> *mut __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize> {
    __tree_node::<ValueTypeUsize, PairStringBasicStringConstUsize>::construct_string_tuple_string___value_type_2(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_slot_kind(
    __location: *mut TreeNodeI32SlotKind,
    __na: *mut ZoneAllocator<TreeNodeI32SlotKind>,
    __args: *mut pair<TupleI32Void, i32>,
) -> *mut TreeNodeI32SlotKind {
    TreeNodeI32SlotKind::construct_slot_kind(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u8___value_type___tree_node(
    __location: *mut TreeNodeU8,
    __na: allocator<TreeNodeU8>,
    __args: u8,
    __args_2: i32,
) -> *mut TreeNodeU8 {
    TreeNodeU8::construct_i32(__location, __na, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_isolate(
    __location: *mut __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
    __na: AllocatorIsolatePtrValueTypeTreeNode,
    __args: *mut PairIsolatePtr,
) -> *mut __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr> {
    __tree_node::<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>::construct_isolate(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_top_level_live_range(
    __location: *mut TreeNodeComputeStateFromManyPredecessorsVote,
    __na: *mut ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
    __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
) -> *mut TreeNodeComputeStateFromManyPredecessorsVote {
    TreeNodeComputeStateFromManyPredecessorsVote::construct_top_level_live_range(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_capture(
    __location: *mut __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
    __na: *mut ZoneAllocatorCapture,
    __args: piecewise_construct_t,
    __args_2: tuple<*const *mut Capture>,
    __args_3: tuple<*mut *mut ZoneList<i32>>,
) -> *mut __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst> {
    __tree_node::<ValueTypeI32ZoneListPtr, PairCapturePtrConst>::construct_capture(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_unit_value(
    __location: *mut optional<u32>,
    __v: *const optional<Unit>,
) -> *mut optional<u32> {
    optional::<u32>::construct_from_optional(__location, __v);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair_string_move_tuple(
    __location: *mut PairStringBasicStringConstMeasureUnit,
    __pc: piecewise_construct_t,
    __first_args: tuple<*const basic_string<i8>>,
    __second_args: tuple_5,
) -> *mut PairStringBasicStringConstMeasureUnit {
    PairStringBasicStringConstMeasureUnit::construct_with_pc_measure_unit(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __t1: *const basic_string<i8>,
    __t2: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_t1(__location, __t1, __t2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair_string_tuple(
    __location: *mut PairStringBasicStringConstUsize,
    __pc: piecewise_construct_t,
    __first_args: tuple<*const basic_string<i8>>,
    __second_args: tuple_5,
) -> *mut PairStringBasicStringConstUsize {
    PairStringBasicStringConstUsize::construct_with_pc_string_3(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair_builtin(
    __location: *mut PairStringBasicStringConstI32,
    __u1: *mut basic_string<i8>,
    __u2: *mut Builtin,
) -> *mut PairStringBasicStringConstI32 {
    PairStringBasicStringConstI32::construct_with_u1_ref(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_pair_string_move_tuple_2(
    __location: *mut PairStringBasicStringConstInstanceType,
    __pc: piecewise_construct_t,
    __first_args: tuple<*mut basic_string<i8>>,
    __second_args: tuple_5,
) -> *mut PairStringBasicStringConstInstanceType {
    PairStringBasicStringConstInstanceType::construct_with_pc_instance_type(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_native_module_cache_key(
    __location: *mut pair<NativeModuleCacheKey, OptionalNativeModule>,
    __u1: *mut NativeModuleCacheKey,
    __u2: *const nullopt_t,
) -> *mut pair<NativeModuleCacheKey, OptionalNativeModule> {
    pair::<NativeModuleCacheKey, OptionalNativeModule>::construct_with_u1_nullopt_t(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_wasm_code(
    __location: *mut PairWasmCodePtrConst,
    __u1: *const WasmCode,
    __u2: *mut UniqueArray<u8>,
) -> *mut PairWasmCodePtrConst {
    PairWasmCodePtrConst::construct_with_u1_u8(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_basic_string_str_i8(
    __location: *mut basic_string<i8>,
    __s: *const i8,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::construct_with_s(__location, __s, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_basic_string_str_usize(
    __location: *mut basic_string<i8>,
    __s: *const i8,
    __n: usize,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::construct_with_s_and_n(__location, __s, __n, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string_basic_string_string_view(
    __location: *mut basic_string<i8>,
    __t: basic_string_view<i8, CharTraitsI8>,
    __a: allocator<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::construct_with_t(__location, __t, __a);
    __location
}

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut basic_string_view<i8, CharTraitsI8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string_view<i8, CharTraitsI8> {
    rt::new_at(__location, <basic_string<i8>>::to_string_view(__args))
}

#[inline]
pub unsafe fn construct_at_with_stack_start_heap_object(
    __location: *mut UnorderedMapMap,
    __u: *mut UnorderedMapMap,
) -> *mut UnorderedMapMap {
    UnorderedMapMap::construct_move(__location, __u);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_u8_vector(
    __location: *mut VectorWasmType,
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
) -> *mut VectorWasmType {
    VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(__location, __first, __last);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_microtasks_scope(
    __location: *mut MicrotasksScope,
    isolate: *mut v8_isolate::Isolate,
    microtask_queue: *mut MicrotaskQueue,
    type_: MicrotasksScopeType,
) -> *mut MicrotasksScope {
    MicrotasksScope::construct_with_v8_isolate(__location, isolate, microtask_queue, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_random_number_generator(
    __location: *mut RandomNumberGenerator,
    seed: isize,
) -> *mut RandomNumberGenerator {
    RandomNumberGenerator::construct_with_seed(__location, seed);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_break_location(
    __location: *mut BreakLocation,
    line_number: i32,
    column_number: i32,
    type_: BreakLocationType,
) -> *mut BreakLocation {
    BreakLocation::construct(__location, line_number, column_number, type_);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_async_compilation_resolver(
    __location: *mut AsyncCompilationResolver,
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
) -> *mut AsyncCompilationResolver {
    AsyncCompilationResolver::construct(__location, isolate, context, promise_resolver);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_async_instantiate_compile_result_resolver(
    __location: *mut AsyncInstantiateCompileResultResolver,
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
    imports: Local<Value>,
) -> *mut AsyncInstantiateCompileResultResolver {
    AsyncInstantiateCompileResultResolver::construct(__location, isolate, context, promise_resolver, imports);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_weak_processing_for_global_handles_scope(
    __location: *mut WeakProcessingForGlobalHandlesScope,
    traced_handles: *mut TracedHandles,
) -> *mut WeakProcessingForGlobalHandlesScope {
    WeakProcessingForGlobalHandlesScope::construct(__location, traced_handles);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_bit_vector(
    __location: *mut BitVector,
    length: i32,
    zone: *mut Zone,
) -> *mut BitVector {
    BitVector::construct_with_length(__location, length, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_compaction_space(
    __location: *mut CompactionSpace,
    heap: *mut Heap,
    id: AllocationSpace,
    executable: Executability,
    compaction_space_kind: CompactionSpaceKind,
    destination_heap: DestinationHeap,
) -> *mut CompactionSpace {
    CompactionSpace::construct(__location, heap, id, executable, compaction_space_kind, destination_heap);
    __location
}

#[inline]
pub unsafe fn construct_at_deferred_finalization_job_data_isolate(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut Isolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut UniquePtrUnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    rt::new_at(
        __location,
        DeferredFinalizationJobData::new(
            __args,
            DirectHandle::<SharedFunctionInfo>::from_handle(__args_3),
            UniquePtrUnoptimizedCompilationJob::new_move(__args_4),
        ),
    )
}

#[inline]
pub unsafe fn construct_at_deferred_finalization_job_data_local_isolate(
    __location: *mut DeferredFinalizationJobData,
    __args: *mut LocalIsolate,
    __args_3: Handle<SharedFunctionInfo>,
    __args_4: *mut UniquePtrUnoptimizedCompilationJob,
) -> *mut DeferredFinalizationJobData {
    DeferredFinalizationJobData::construct(
        __location,
        __args,
        __args_3,
        UniquePtrUnoptimizedCompilationJob::new_move(__args_4),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_embedder_stack_state_scope(
    __location: *mut EmbedderStackStateScope,
    heap: *mut Heap,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> *mut EmbedderStackStateScope {
    EmbedderStackStateScope::construct(__location, heap, origin, stack_state);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_feedback_nexus(
    __location: *mut FeedbackNexus,
    isolate: *mut Isolate,
    vector: Handle<FeedbackVector>,
    slot: FeedbackSlot,
) -> *mut FeedbackNexus {
    FeedbackNexus::construct(__location, isolate, vector, slot);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_finalize_unoptimized_compilation_data(
    __location: *mut FinalizeUnoptimizedCompilationData,
    isolate: *mut LocalIsolate,
    function_handle: Handle<SharedFunctionInfo>,
    coverage_info: MaybeHandle<CoverageInfo>,
    time_taken_to_execute: TimeDelta,
    time_taken_to_finalize: TimeDelta,
) -> *mut FinalizeUnoptimizedCompilationData {
    FinalizeUnoptimizedCompilationData::construct(
        __location,
        isolate,
        function_handle,
        coverage_info,
        time_taken_to_execute,
        time_taken_to_finalize,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_global_safepoint_scope(
    __location: *mut GlobalSafepointScope,
    initiator: *mut Isolate,
) -> *mut GlobalSafepointScope {
    GlobalSafepointScope::construct(__location, initiator);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_handler_table(
    __location: *mut HandlerTable,
    bytecode_array: Tagged<BytecodeArray>,
) -> *mut HandlerTable {
    HandlerTable::construct_from_bytecode_array(__location, bytecode_array);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_heap_entry(
    __location: *mut HeapEntry,
    snapshot: *mut HeapSnapshot,
    index: i32,
    type_: HeapEntryType,
    name: *const i8,
    id: u32,
    self_size: usize,
    trace_node_id: u32,
) -> *mut HeapEntry {
    HeapEntry::construct(__location, snapshot, index, type_, name, id, self_size, trace_node_id);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_heap_graph_edge_i32(
    __location: *mut HeapGraphEdge,
    type_: HeapGraphEdgeType,
    index: i32,
    from: *mut HeapEntry,
    to: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    HeapGraphEdge::construct_with_index(__location, type_, index, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_heap_graph_edge_str(
    __location: *mut HeapGraphEdge,
    type_: HeapGraphEdgeType,
    name: *const i8,
    from: *mut HeapEntry,
    to: *mut HeapEntry,
) -> *mut HeapGraphEdge {
    HeapGraphEdge::construct(__location, type_, name, from, to);
    __location
}

#[inline]
pub unsafe fn construct_at_icu_break_iterator_with_text(
    __location: *mut IcuBreakIteratorWithText,
    __args: *mut Isolate,
    __args_3: *mut UniquePtrBreakIterator,
    __args_4: *mut DirectHandle<String>,
) -> *mut IcuBreakIteratorWithText {
    IcuBreakIteratorWithText::construct_with_isolate(
        __location,
        __args,
        UniquePtrBreakIterator::new_move(__args_3),
        *__args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_isolate_safepoint_scope(
    __location: *mut IsolateSafepointScope,
    heap: *mut Heap,
) -> *mut IsolateSafepointScope {
    IsolateSafepointScope::construct(__location, heap);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_main_allocator_local_heap(
    __location: *mut MainAllocator,
    heap: *mut LocalHeap,
    space: *mut SpaceWithLinearArea,
    is_new_generation: StrongAlias<IsNewGenerationTag, bool>,
    allocation_info: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    MainAllocator::construct_with_local_heap(__location, heap, space, is_new_generation, allocation_info);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_main_allocator_heap(
    __location: *mut MainAllocator,
    heap: *mut Heap,
    space: *mut SpaceWithLinearArea,
    p3: InGCTag,
) -> *mut MainAllocator {
    MainAllocator::construct(__location, heap, space, p3);
    __location
}

#[inline]
pub unsafe fn construct_at_marking_worklists(
    __location: *mut MarkingWorklistsLocal,
    __args: *mut MarkingWorklists,
) -> *mut MarkingWorklistsLocal {
    MarkingWorklistsLocal::construct(
        __location,
        __args,
        UniquePtrCppMarkingState::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_of_stream(__location: *mut OFStream, f: *mut IOFILE) -> *mut OFStream {
    OFStream::construct(__location, f);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_parked_mutex_guard(
    __location: *mut ParkedMutexGuard,
    local_isolate: *mut LocalIsolate,
    mutex: *mut Mutex,
) -> *mut ParkedMutexGuard {
    ParkedMutexGuard::construct(__location, local_isolate, mutex);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_safepoint_scope(
    __location: *mut SafepointScope,
    initiator: *mut Isolate,
    p2: GlobalSafepointForSharedSpaceIsolateTag,
) -> *mut SafepointScope {
    SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(__location, initiator, p2);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_zone(
    __location: *mut Zone,
    allocator: *mut AccountingAllocator,
    name: *const i8,
) -> *mut Zone {
    Zone::construct(__location, allocator, name);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_i32_zone_map(
    __location: *mut ZoneMapLess<i32, i32>,
    zone: *mut Zone,
) -> *mut ZoneMapLess<i32, i32> {
    ZoneMapLess::<i32, i32>::construct(__location, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_bytecode_offset_iterator(
    __location: *mut BytecodeOffsetIterator,
    mapping_table: Handle<TrustedByteArray>,
    bytecodes: Handle<BytecodeArray>,
) -> *mut BytecodeOffsetIterator {
    BytecodeOffsetIterator::construct(__location, mapping_table, bytecodes);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_tf_data_and_pipeline(
    __location: *mut TFDataAndPipeline,
    job: *mut CodeAssemblerCompilationJob,
) -> *mut TFDataAndPipeline {
    TFDataAndPipeline::construct(__location, job);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_node_origin_table(
    __location: *mut NodeOriginTable,
    graph: *mut TFGraph,
) -> *mut NodeOriginTable {
    NodeOriginTable::construct(__location, graph);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_osr_helper(
    __location: *mut OsrHelper,
    info: *mut OptimizedCompilationInfo,
) -> *mut OsrHelper {
    OsrHelper::construct(__location, info);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_memory_analyzer(
    __location: *mut MemoryAnalyzer,
    data: *mut PipelineData,
    phase_zone: *mut Zone,
    input_graph: *const Graph,
    allocation_folding: AllocationFolding,
    is_wasm: bool,
) -> *mut MemoryAnalyzer {
    MemoryAnalyzer::construct(__location, data, phase_zone, input_graph, allocation_folding, is_wasm);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_pipeline_data(
    __location: *mut PipelineData,
    zone_stats: *mut ZoneStats,
    pipeline_kind: TurboshaftPipelineKind,
    isolate: *mut Isolate,
    info: *mut OptimizedCompilationInfo,
    assembler_options: *const AssemblerOptions,
    start_source_position: i32,
) -> *mut PipelineData {
    PipelineData::construct(
        __location,
        zone_stats,
        pipeline_kind,
        isolate,
        info,
        assembler_options,
        start_source_position,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_use_map(
    __location: *mut UseMap,
    graph: *const Graph,
    zone: *mut Zone,
) -> *mut UseMap {
    UseMap::construct(__location, graph, zone);
    __location
}

#[inline]
pub unsafe fn construct_at_zone_with_name(
    __location: *mut GraphComponent,
    __args: *mut ZoneWithName,
) -> *mut GraphComponent {
    rt::temp!(t, ZoneWithName);
    ZoneWithName::construct_move(t.p(), __args);
    GraphComponent::construct(__location, t.live());
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_context_scope(
    __location: *mut BytecodeGeneratorContextScope,
    generator: *mut BytecodeGenerator,
    scope: *mut Scope,
    outer_context_reg: Register,
) -> *mut BytecodeGeneratorContextScope {
    BytecodeGeneratorContextScope::construct(__location, generator, scope, outer_context_reg);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_maglev_graph_labeller_scope(
    __location: *mut MaglevGraphLabellerScope,
    graph_labeller: *mut MaglevGraphLabeller,
) -> *mut MaglevGraphLabellerScope {
    MaglevGraphLabellerScope::construct(__location, graph_labeller);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_trace_function_exit(
    __location: *mut TraceFunctionExit,
    compiler: *mut LiftoffCompiler,
    decoder: *mut WasmFullDecoderLiftoffCompiler,
) -> *mut TraceFunctionExit {
    TraceFunctionExit::construct(__location, compiler, decoder);
    __location
}

#[inline]
pub unsafe fn construct_at_u8(
    __location: *mut NativeModuleWireBytesStorage,
    __args: *mut SharedPtrU8,
) -> *mut NativeModuleWireBytesStorage {
    rt::new_at(__location, NativeModuleWireBytesStorage::new(SharedPtrU8::new_move(__args)))
}

#[inline]
pub unsafe fn construct_at_with_stack_start_weak_script_handle(
    __location: *mut WeakScriptHandle,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
) -> *mut WeakScriptHandle {
    WeakScriptHandle::construct(__location, script, isolate);
    __location
}

#[inline]
pub unsafe fn construct_at_unpublished_wasm_code(
    __location: *mut UnpublishedWasmCode,
    __args: *mut UniquePtrWasmCode,
    __args_3: *mut UniquePtrAssumptionsJournal,
) -> *mut UnpublishedWasmCode {
    rt::new_at(__location, {
        let mut v = rt::room!(UnpublishedWasmCode);
        v.code = UniquePtrWasmCode::new_move(__args);
        v.assumptions = UniquePtrAssumptionsJournal::new_move(__args_3);
        v.for_deopt = false;
        v
    })
}

#[inline]
pub unsafe fn construct_at_with_stack_start_wasm_module_coverage_data(
    __location: *mut WasmModuleCoverageData,
    declared_function_count: u32,
) -> *mut WasmModuleCoverageData {
    WasmModuleCoverageData::construct(__location, declared_function_count);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_wasm_wrapper_handle(
    __location: *mut WasmWrapperHandle,
    addr: usize,
    signature_hash: usize,
) -> *mut WasmWrapperHandle {
    WasmWrapperHandle::construct(__location, addr, signature_hash);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_default_foreground_task_runner(
    __location: *mut DefaultForegroundTaskRunner,
    idle_task_support: IdleTaskSupport,
    time_function: Option<unsafe fn() -> f64>,
) -> *mut DefaultForegroundTaskRunner {
    DefaultForegroundTaskRunner::construct(__location, idle_task_support, time_function);
    __location
}

#[inline]
pub unsafe fn construct_at_usize(
    __location: *mut DefaultJobState,
    __args: *mut Platform,
    __args_3: *mut UniquePtrJobTask,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> *mut DefaultJobState {
    DefaultJobState::construct(__location, __args, UniquePtrJobTask::new_move(__args_3), *__args_4, *__args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_default_worker_threads_task_runner(
    __location: *mut DefaultWorkerThreadsTaskRunner,
    thread_pool_size: u32,
    time_function: Option<unsafe fn() -> f64>,
    priority: ThreadPriority,
) -> *mut DefaultWorkerThreadsTaskRunner {
    DefaultWorkerThreadsTaskRunner::construct(__location, thread_pool_size, time_function, priority);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_injected_script(
    __location: *mut InjectedScript,
    p1: *mut InspectedContext,
    session_id: i32,
) -> *mut InjectedScript {
    InjectedScript::construct(__location, p1, session_id);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_stack_frame(
    __location: *mut StackFrame,
    function_name: *mut String16,
    script_id: i32,
    source_url: *mut String16,
    line_number: i32,
    column_number: i32,
    has_source_url_comment: bool,
    is_script_opaque: bool,
) -> *mut StackFrame {
    StackFrame::construct(
        __location,
        function_name,
        script_id,
        source_url,
        line_number,
        column_number,
        has_source_url_comment,
        is_script_opaque,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string16(
    __location: *mut String16,
    characters: *const i8,
) -> *mut String16 {
    String16::construct_from_str(__location, characters);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_string16_usize(
    __location: *mut String16,
    characters: *const i8,
    size: usize,
) -> *mut String16 {
    String16::construct_with_characters_str(__location, characters, size);
    __location
}

#[inline]
pub unsafe fn construct_at_with_stack_start_v8_debugger_barrier(
    __location: *mut V8DebuggerBarrier,
    client: *mut V8InspectorClient,
    context_group_id: i32,
) -> *mut V8DebuggerBarrier {
    V8DebuggerBarrier::construct(__location, client, context_group_id);
    __location
}

#[inline]
pub unsafe fn __construct_at_bool_bool_ptr(__location: *mut bool) -> *mut bool {
    memory::construct_at::<bool>(__location, false)
}

#[inline]
pub unsafe fn __construct_at_bool_bool_flag_value_ref(__location: *mut bool, __args: FlagValue<bool>) -> *mut bool {
    memory::construct_at::<bool>(__location, __args.to_bool())
}

#[inline]
pub unsafe fn __construct_at_i8_ptr(__location: *mut i8) -> *mut i8 { memory::construct_at::<i8>(__location, 0) }

#[inline]
pub unsafe fn __construct_at_stack_start_scope(
    __location: *mut StackStartScope,
    __args: StackSlot,
) -> *mut StackStartScope {
    construct_at_with_stack_start_stack_start_scope(__location, __args.to_void_ptr())
}

#[inline]
pub unsafe fn __construct_at_f64(__location: *mut f64, __args: i32) -> *mut f64 {
    memory::construct_at::<f64>(__location, __args as f64)
}

#[inline]
pub unsafe fn __construct_at_locale_locale(__location: *mut Locale, __args: *const Locale) -> *mut Locale {
    construct_at_locale(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_locale_locale_move(__location: *mut Locale, __args: *mut Locale) -> *mut Locale {
    construct_at_locale_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_measure_unit(__location: *mut MeasureUnit) -> *mut MeasureUnit { construct_at(__location) }

#[inline]
pub unsafe fn __construct_at_unicode_string_unicode_string(
    __location: *mut UnicodeString,
    __args: *const UnicodeString,
) -> *mut UnicodeString {
    construct_at_unicode_string(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unicode_string_unicode_string_move(
    __location: *mut UnicodeString,
    __args: *mut UnicodeString,
) -> *mut UnicodeString {
    construct_at_unicode_string_move(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_localized_number_formatter(
    __location: *mut LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> *mut LocalizedNumberFormatter {
    construct_at_localized_number_formatter(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_ptr(__location: *mut i32) -> *mut i32 { memory::construct_at::<i32>(__location, 0) }

#[inline]
pub unsafe fn __construct_at_isize(__location: *mut isize) -> *mut isize {
    memory::construct_at::<isize>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_i32___hash_value_type___hash_node_allocator_ref(
    __location: *mut __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector>,
    __args: usize,
    __args_3: AllocatorI32HashValueTypeHashNodeI32,
    __args_4: piecewise_construct_t,
    __args_5: tuple<*const i32>,
    __args_6: tuple_5,
) -> *mut __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector> {
    construct_at_with_stack_start_i32___hash_value_type___hash_node(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __construct_at_string___hash_value_type___hash_node_allocator_ref(
    __location: *mut __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType>,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeInstanceType,
    __args_4: piecewise_construct_t,
    __args_5: tuple<*mut basic_string<i8>>,
    __args_6: tuple_5,
) -> *mut __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType> {
    construct_at_with_stack_start_string___hash_value_type___hash_node(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    )
}

#[inline]
pub unsafe fn __construct_at_string_handle_hash_value_type_hash_node_zone_allocator_ref(
    __location: *mut __hash_node<HashValueTypeObjectString, PairStringHandleConst>,
    __args: usize,
    __args_3: *mut ZoneAllocatorString,
    __args_4: PairStringHandleCell,
) -> *mut __hash_node<HashValueTypeObjectString, PairStringHandleConst> {
    construct_at_with_stack_start_string(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_u32___hash_node_allocator_ref(
    __location: *mut __hash_node<u32, u32>,
    __args: i32,
    __args_3: AllocatorU32HashNode,
    __args_4: i32,
) -> *mut __hash_node<u32, u32> {
    construct_at_with_stack_start_u32(__location, __args as usize, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_u32___list_node_base_ptr_ref(
    __location: *mut __list_node<u32>,
    __args: *mut __list_node_base<u32>,
    __args_3: *mut __list_node_base<u32>,
) -> *mut __list_node<u32> {
    memory::construct_at::<__list_node<u32>>(__location, __list_node::<u32>::new_u32(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_lookaround(
    __location: *mut __list_node<*mut Lookaround>,
    __args: *mut __list_node_base<*mut Lookaround>,
    __args_3: *mut __list_node_base<*mut Lookaround>,
) -> *mut __list_node<*mut Lookaround> {
    memory::construct_at::<__list_node<*mut Lookaround>>(
        __location,
        __list_node::<*mut Lookaround>::new_lookaround(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_string_move_tuple(
    __location: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    __args: AllocatorStringValueTypeTreeNodeMeasureUnit,
    __args_3: piecewise_construct_t,
    __args_4: tuple<*const basic_string<i8>>,
    __args_5: tuple_5,
) -> *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit> {
    construct_at_with_stack_start_string___value_type___tree_node_string_move_tuple_move(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_i32(
    __location: *mut TreeNodePerContextData,
    __args: allocator<TreeNodePerContextData>,
    __args_3: piecewise_construct_t,
    __args_4: tuple<*const i32>,
    __args_5: tuple_5,
) -> *mut TreeNodePerContextData {
    construct_at_with_stack_start_i32___value_type___tree_node(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_string_tuple(
    __location: *mut __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>,
    __args: AllocatorStringValueTypeTreeNodeUsize,
    __args_3: piecewise_construct_t,
    __args_4: tuple<*const basic_string<i8>>,
    __args_5: tuple_5,
) -> *mut __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize> {
    construct_at_with_stack_start_string___value_type___tree_node_string_tuple_move(
        __location, __args, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_slot_kind_tuple_pair_ref(
    __location: *mut TreeNodeI32SlotKind,
    __args: *mut ZoneAllocator<TreeNodeI32SlotKind>,
    __args_3: *mut pair<TupleI32Void, i32>,
) -> *mut TreeNodeI32SlotKind {
    construct_at_with_stack_start_slot_kind(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_u8_ref(
    __location: *mut TreeNodeU8,
    __args: allocator<TreeNodeU8>,
    __args_3: u8,
    __args_4: i32,
) -> *mut TreeNodeU8 {
    construct_at_with_stack_start_u8___value_type___tree_node(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_isolate_ptr_pair(
    __location: *mut __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
    __args: AllocatorIsolatePtrValueTypeTreeNode,
    __args_3: *mut PairIsolatePtr,
) -> *mut __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr> {
    construct_at_with_stack_start_isolate(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_top_level_live_range(
    __location: *mut TreeNodeComputeStateFromManyPredecessorsVote,
    __args: *mut ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>,
    __args_3: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
) -> *mut TreeNodeComputeStateFromManyPredecessorsVote {
    construct_at_with_stack_start_top_level_live_range(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_capture(
    __location: *mut __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>,
    __args: *mut ZoneAllocatorCapture,
    __args_3: piecewise_construct_t,
    __args_4: tuple<*const *mut Capture>,
    __args_5: tuple<*mut *mut ZoneList<i32>>,
) -> *mut __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst> {
    construct_at_with_stack_start_capture(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_unit_value_optional_ptr(
    __location: *mut optional<u32>,
    __args: *const optional<Unit>,
) -> *mut optional<u32> {
    construct_at_with_stack_start_unit_value(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_osr_scope_state(
    __location: *mut pair<i32, OsrScopeState>,
    __args: i32,
    __args_3: *const OsrScopeState,
) -> *mut pair<i32, OsrScopeState> {
    memory::construct_at::<pair<i32, OsrScopeState>>(
        __location,
        pair::<i32, OsrScopeState>::with_u1_i32_ref(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_i32(
    __location: *mut pair<i32, i32>,
    __args: u32,
    __args_3: i32,
) -> *mut pair<i32, i32> {
    memory::construct_at::<pair<i32, i32>>(__location, pair::<i32, i32>::with_u1_u32_ref(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_i32_move_tuple(
    __location: *mut pair<i32, AllocationTrackerScriptData>,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut i32>,
    __args_4: *mut TupleIsolatePtrRef,
) -> *mut pair<i32, AllocationTrackerScriptData> {
    construct_at_pair_tuple_tuple::<i32, AllocationTrackerScriptData, *mut i32, TupleIsolatePtrRef, 0>(
        __location, __args, __args_3, *__args_4,
    )
}

#[inline]
pub unsafe fn __construct_at_i32_tuple(
    __location: *mut pair<i32, JumpInfo>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const i32>,
    __args_4: tuple_5,
) -> *mut pair<i32, JumpInfo> {
    memory::construct_at::<pair<i32, JumpInfo>>(
        __location,
        pair::<i32, JumpInfo>::with_pc_i32(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_string_move_tuple(
    __location: *mut PairStringBasicStringConstMeasureUnit,
    __args: piecewise_construct_t,
    __args_3: tuple<*const basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstMeasureUnit {
    construct_at_with_stack_start_string_pair_string_move_tuple(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_with_stack_start_string_pair_string(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_tuple(
    __location: *mut PairStringBasicStringConstUsize,
    __args: piecewise_construct_t,
    __args_3: tuple<*const basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstUsize {
    construct_at_with_stack_start_string_pair_string_tuple(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_builtin(
    __location: *mut PairStringBasicStringConstI32,
    __args: *mut basic_string<i8>,
    __args_3: *mut Builtin,
) -> *mut PairStringBasicStringConstI32 {
    construct_at_with_stack_start_string_pair_builtin(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_move_tuple_2(
    __location: *mut PairStringBasicStringConstInstanceType,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstInstanceType {
    construct_at_with_stack_start_string_pair_string_move_tuple_2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_slot_kind_tuple_pair_ptr(
    __location: *mut pair<TupleI32Void, i32>,
    __args: *mut pair<TupleI32Void, i32>,
) -> *mut pair<TupleI32Void, i32> {
    memory::construct_at::<pair<TupleI32Void, i32>>(__location, pair::<TupleI32Void, i32>::from_pair_3(__args))
}

#[inline]
pub unsafe fn __construct_at_i32_u8(__location: *mut pair<u8, u8>, __args: u8, __args_3: i32) -> *mut pair<u8, u8> {
    memory::construct_at::<pair<u8, u8>>(__location, pair::<u8, u8>::with_u1_u8(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_u32_vector(
    __location: *mut pair<u32, VectorU32Allocator>,
    __args: i32,
    __args_3: *mut VectorU32Allocator,
) -> *mut pair<u32, VectorU32Allocator> {
    memory::construct_at::<pair<u32, VectorU32Allocator>>(
        __location,
        pair::<u32, VectorU32Allocator>::with_u1_i32_u32_const(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_ref(
    __location: *mut pair<u32, *mut usize>,
    __args: i32,
    __args_3: *mut usize,
) -> *mut pair<u32, *mut usize> {
    memory::construct_at::<pair<u32, *mut usize>>(
        __location,
        pair::<u32, *mut usize>::with_u1_i32_i32(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_i32_ref_builtin(
    __location: *mut pair<i32, u32>,
    __args: Builtin,
    __args_3: i32,
) -> *mut pair<i32, u32> {
    memory::construct_at::<pair<i32, u32>>(__location, pair::<i32, u32>::with_u1_4(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_string_handle_pair_ptr(
    __location: *mut PairStringHandleConst,
    __args: PairStringHandleCell,
) -> *mut PairStringHandleConst {
    memory::construct_at::<PairStringHandleConst>(__location, PairStringHandleConst::from_pair_move_cell(__args))
}

#[inline]
pub unsafe fn __construct_at_native_context_tag_info(
    __location: *mut pair<TaggedHeapObject, NativeContextTagInfo>,
    __args: TaggedJSPrototype,
    __args_3: NativeContextTagInfo,
) -> *mut pair<TaggedHeapObject, NativeContextTagInfo> {
    memory::construct_at::<pair<TaggedHeapObject, NativeContextTagInfo>>(
        __location,
        pair::<TaggedHeapObject, NativeContextTagInfo>::with_u1_js_prototype(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_any(
    __location: *mut pair<*const NodeBase, OpIndex>,
    __args: *const NodeBase,
    __args_3: V<Any>,
) -> *mut pair<*const NodeBase, OpIndex> {
    memory::construct_at::<pair<*const NodeBase, OpIndex>>(
        __location,
        pair::<*const NodeBase, OpIndex>::with_u1_any(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_nullopt_t(
    __location: *mut pair<NativeModuleCacheKey, OptionalNativeModule>,
    __args: *mut NativeModuleCacheKey,
    __args_3: *const nullopt_t,
) -> *mut pair<NativeModuleCacheKey, OptionalNativeModule> {
    construct_at_with_stack_start_native_module_cache_key(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_debug_side_table(
    __location: *mut pair<*const WasmCode, UniquePtrDebugSideTable>,
    __args: *mut WasmCode,
    __args_3: *mut UniquePtrDebugSideTable,
) -> *mut pair<*const WasmCode, UniquePtrDebugSideTable> {
    memory::construct_at::<pair<*const WasmCode, UniquePtrDebugSideTable>>(
        __location,
        pair::<*const WasmCode, UniquePtrDebugSideTable>::with_u1_6::<*mut UniquePtrDebugSideTable>(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_u8_unique_array(
    __location: *mut PairWasmCodePtrConst,
    __args: *const WasmCode,
    __args_3: *mut UniqueArray<u8>,
) -> *mut PairWasmCodePtrConst {
    construct_at_with_stack_start_wasm_code(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_log_codes_task(
    __location: *mut PairTaskRunnerSharedPtr,
    __args: shared_ptr<TaskRunner>,
    __args_3: *mut UniquePtrLogCodesTask,
) -> *mut PairTaskRunnerSharedPtr {
    memory::construct_at::<PairTaskRunnerSharedPtr>(
        __location,
        PairTaskRunnerSharedPtr::with_u1_move_3::<shared_ptr<TaskRunner>>(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_u32_usize(
    __location: *mut pair<usize, usize>,
    __args: usize,
    __args_3: u32,
) -> *mut pair<usize, usize> {
    memory::construct_at::<pair<usize, usize>>(__location, pair::<usize, usize>::with_u1_usize(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_usize_ref_usize(
    __location: *mut pair<usize, usize>,
    __args: i32,
    __args_3: usize,
) -> *mut pair<usize, usize> {
    memory::construct_at::<pair<usize, usize>>(__location, pair::<usize, usize>::with_u1_i32_i32_ref(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_mutable_page(
    __location: *mut pair<*mut MutablePage, isize>,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut *mut MutablePage>,
    __args_4: tuple_5,
) -> *mut pair<*mut MutablePage, isize> {
    memory::construct_at::<pair<*mut MutablePage, isize>>(
        __location,
        pair::<*mut MutablePage, isize>::with_pc_mutable_page(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_block_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Block,
    __args_3: *mut BlockSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_block(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_jump_statement_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut JumpStatement,
    __args_3: *mut JumpStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_jump_statement(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_suspend_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Suspend,
    __args_3: *mut SuspendSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_suspend(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_switch_statement_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut SwitchStatement,
    __args_3: *mut SwitchStatementSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_switch_statement(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_throw_source_ranges(
    __location: *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges>,
    __args: *mut Throw,
    __args_3: *mut ThrowSourceRanges,
) -> *mut pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    memory::construct_at::<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>(
        __location,
        pair::<*mut ZoneObject, *mut AstNodeSourceRanges>::with_u1_throw(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ref_string(
    __location: *mut basic_string<i8>,
    __args: *mut i8,
    __args_3: usize,
) -> *mut basic_string<i8> {
    construct_at_with_stack_start_string_basic_string_str_usize(
        __location,
        __args,
        __args_3,
        rt::zeroed!(allocator<i8>),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_string(
    __location: *mut basic_string<i8>,
    __args: *const i8,
    __args_3: usize,
) -> *mut basic_string<i8> {
    construct_at_with_stack_start_string_basic_string_str_usize(
        __location,
        __args,
        __args_3,
        rt::zeroed!(allocator<i8>),
    )
}

#[inline]
pub unsafe fn __construct_at_string_ptr(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    construct_at_string_basic_string::<*const basic_string<i8>>(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view(
    __location: *mut basic_string_view<i8, CharTraitsI8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string_view<i8, CharTraitsI8> {
    construct_at_string(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_slot_type(
    __location: *mut TupleSlotType,
    __args: TaggedHeapObject,
    __args_3: SlotType,
    __args_4: usize,
) -> *mut TupleSlotType {
    memory::construct_at::<TupleSlotType>(__location, TupleSlotType::with_u(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_updating_item(
    __location: *mut UniquePtrUpdatingItem,
    __args: *mut UniquePtrRememberedSetUpdatingItem,
) -> *mut UniquePtrUpdatingItem {
    memory::construct_at::<UniquePtrUpdatingItem>(
        __location,
        UniquePtrUpdatingItem::from_unique_ptr::<UniquePtrRememberedSetUpdatingItem, RememberedSetUpdatingItem>(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_heap_object(
    __location: *mut UnorderedMapMap,
    __args: *mut UnorderedMapMap,
) -> *mut UnorderedMapMap {
    construct_at_with_stack_start_heap_object(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_str___wrap_iter(
    __location: *mut VectorWasmType,
    __args: __wrap_iter<*const u8>,
    __args_3: __wrap_iter<*const u8>,
) -> *mut VectorWasmType {
    construct_at_with_stack_start_u8_vector(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_unit_value_ptr(__location: *mut UnitValue, __args: Unit) -> *mut UnitValue {
    memory::construct_at::<UnitValue>(__location, __args.to_unit_value())
}

#[inline]
pub unsafe fn __construct_at_u8_ptr_u16(__location: *mut u8, __args: u16) -> *mut u8 {
    memory::construct_at::<u8>(__location, __args as u8)
}

#[inline]
pub unsafe fn __construct_at_u8_ptr_u8(__location: *mut u8) -> *mut u8 { memory::construct_at::<u8>(__location, 0) }

#[inline]
pub unsafe fn __construct_at_u32_ptr(__location: *mut u32) -> *mut u32 { memory::construct_at::<u32>(__location, 0) }

#[inline]
pub unsafe fn __construct_at_usize_ptr_i32(__location: *mut usize, __args: i32) -> *mut usize {
    memory::construct_at::<usize>(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_u32(__location: *mut usize, __args: u32) -> *mut usize {
    memory::construct_at::<usize>(__location, __args as usize)
}

#[inline]
pub unsafe fn __construct_at_usize_ptr_usize(__location: *mut usize) -> *mut usize {
    memory::construct_at::<usize>(__location, 0)
}

#[inline]
pub unsafe fn __construct_at_mutex_guard(
    __location: *mut LockGuard<Mutex>,
    __args: *mut Mutex,
) -> *mut LockGuard<Mutex> {
    memory::construct_at::<LockGuard<Mutex>>(__location, LockGuard::<Mutex>::from_mutex(__args))
}

#[inline]
pub unsafe fn __construct_at_random_number_generator_isize(
    __location: *mut RandomNumberGenerator,
    __args: isize,
) -> *mut RandomNumberGenerator {
    construct_at_with_stack_start_random_number_generator(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_random_number_generator_i32(
    __location: *mut RandomNumberGenerator,
    __args: FlagValue<i32>,
) -> *mut RandomNumberGenerator {
    construct_at_with_stack_start_random_number_generator(__location, __args.to_i32() as isize)
}

#[inline]
pub unsafe fn __construct_at_i32_break_location(
    __location: *mut BreakLocation,
    __args: i32,
    __args_3: i32,
    __args_4: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_with_stack_start_break_location(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_u32_ref(
    __location: *mut BreakLocation,
    __args: i32,
    __args_3: u32,
    __args_4: BreakLocationType,
) -> *mut BreakLocation {
    construct_at_with_stack_start_break_location(__location, __args, __args_3 as i32, __args_4)
}

#[inline]
pub unsafe fn __construct_at_context(
    __location: *mut AsyncCompilationResolver,
    __args: *mut v8_isolate::Isolate,
    __args_3: Local<Context>,
    __args_4: Local<PromiseResolver>,
) -> *mut AsyncCompilationResolver {
    construct_at_with_stack_start_async_compilation_resolver(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_weak_processing_for_global_handles_scope(
    __location: *mut WeakProcessingForGlobalHandlesScope,
    __args: *mut TracedHandles,
) -> *mut WeakProcessingForGlobalHandlesScope {
    construct_at_with_stack_start_weak_processing_for_global_handles_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_zone_bit_vector(
    __location: *mut BitVector,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut BitVector {
    construct_at_with_stack_start_bit_vector(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i32_coverage_block(
    __location: *mut CoverageBlock,
    __args: i32,
    __args_3: i32,
    __args_4: i32,
) -> *mut CoverageBlock {
    memory::construct_at::<CoverageBlock>(__location, CoverageBlock::with_s(__args, __args_3, __args_4 as u32))
}

#[inline]
pub unsafe fn __construct_at_u32_coverage_block(
    __location: *mut CoverageBlock,
    __args: u32,
    __args_3: u32,
    __args_4: u32,
) -> *mut CoverageBlock {
    memory::construct_at::<CoverageBlock>(__location, CoverageBlock::with_s(__args as i32, __args_3 as i32, __args_4))
}

#[inline]
pub unsafe fn __construct_at_embedder_stack_state_origin(
    __location: *mut EmbedderStackStateScope,
    __args: *mut Heap,
    __args_3: EmbedderStackStateOrigin,
    __args_4: EmbedderStackState,
) -> *mut EmbedderStackStateScope {
    construct_at_with_stack_start_embedder_stack_state_scope(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_feedback_vector(
    __location: *mut FeedbackNexus,
    __args: *mut Isolate,
    __args_3: Handle<FeedbackVector>,
    __args_4: FeedbackSlot,
) -> *mut FeedbackNexus {
    construct_at_with_stack_start_feedback_nexus(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_global_safepoint_scope(
    __location: *mut GlobalSafepointScope,
    __args: *mut Isolate,
) -> *mut GlobalSafepointScope {
    construct_at_with_stack_start_global_safepoint_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_handler_table(
    __location: *mut HandlerTable,
    __args: Tagged<BytecodeArray>,
) -> *mut HandlerTable {
    construct_at_with_stack_start_handler_table(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_usize_entry_info(
    __location: *mut EntryInfo,
    __args: i32,
    __args_3: usize,
    __args_4: i32,
    __args_5: bool,
) -> *mut EntryInfo {
    memory::construct_at::<EntryInfo>(__location, EntryInfo::new(__args as u32, __args_3, __args_4 as u32, __args_5))
}

#[inline]
pub unsafe fn __construct_at_isolate_safepoint_scope(
    __location: *mut IsolateSafepointScope,
    __args: *mut Heap,
) -> *mut IsolateSafepointScope {
    construct_at_with_stack_start_isolate_safepoint_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_old_space(
    __location: *mut MainAllocator,
    __args: *mut LocalHeap,
    __args_3: *mut OldSpace,
    __args_4: StrongAlias<IsNewGenerationTag, bool>,
    __args_5: *mut LinearAllocationArea,
) -> *mut MainAllocator {
    construct_at_with_stack_start_main_allocator_local_heap(
        __location,
        __args,
        __args_3 as *mut SpaceWithLinearArea,
        __args_4,
        __args_5,
    )
}

#[inline]
pub unsafe fn __construct_at_marking_worklists_local(
    __location: *mut MarkingWorklistsLocal,
    __args: *mut MarkingWorklists,
) -> *mut MarkingWorklistsLocal {
    construct_at_marking_worklists(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_of_stream(__location: *mut OFStream, __args: *mut IOFILE) -> *mut OFStream {
    construct_at_with_stack_start_of_stream(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_mutex(
    __location: *mut ParkedMutexGuard,
    __args: *mut LocalIsolate,
    __args_3: *mut Mutex,
) -> *mut ParkedMutexGuard {
    construct_at_with_stack_start_parked_mutex_guard(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_global_safepoint_for_shared_space_isolate_tag(
    __location: *mut SafepointScope,
    __args: *mut Isolate,
    __args_3: GlobalSafepointForSharedSpaceIsolateTag,
) -> *mut SafepointScope {
    construct_at_with_stack_start_safepoint_scope(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_allocation_type(
    __location: *mut SharedObjectConditionalSafePublishGuard,
    __args: *mut HeapObject,
    __args_3: AllocationType,
) -> *mut SharedObjectConditionalSafePublishGuard {
    memory::construct_at::<SharedObjectConditionalSafePublishGuard>(
        __location,
        SharedObjectConditionalSafePublishGuard::with_allocation(TaggedHeapObject::from_heap_object(__args), __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_serialize_embedder_fields_callback(
    __location: *mut SerializableContext,
    __args: *mut usize,
    __args_3: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializableContext {
    memory::construct_at::<SerializableContext>(
        __location,
        SerializableContext::with_handle_location(__args, *__args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_isolate_ptr_ref_timed_histogram_scope(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
    __args_3: *mut Isolate,
) -> *mut TimedHistogramScope {
    memory::construct_at::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, __args_3, std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_timed_histogram_scope(
    __location: *mut TimedHistogramScope,
    __args: *mut TimedHistogram,
) -> *mut TimedHistogramScope {
    memory::construct_at::<TimedHistogramScope>(
        __location,
        TimedHistogramScope::new(__args, std::ptr::null_mut::<Isolate>(), std::ptr::null_mut::<isize>()),
    )
}

#[inline]
pub unsafe fn __construct_at_usize_ref_utf8_external_streaming_stream_chunk(
    __location: *mut Utf8ExternalStreamingStreamChunk,
    __args: *const u8,
    __args_3: usize,
    __args_4: *mut StreamPosition,
) -> *mut Utf8ExternalStreamingStreamChunk {
    memory::construct_at::<Utf8ExternalStreamingStreamChunk>(
        __location,
        Utf8ExternalStreamingStreamChunk::new(__args, __args_3, *__args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_i8_array(
    __location: *mut Zone,
    __args: *mut AccountingAllocator,
    __args_3: *const [i8; 22],
) -> *mut Zone {
    construct_at_with_stack_start_zone(__location, __args, __args_3 as *const i8)
}

#[inline]
pub unsafe fn __construct_at_zone_bool(
    __location: *mut ZoneList<bool>,
    __args: i32,
    __args_3: *mut Zone,
) -> *mut ZoneList<bool> {
    memory::construct_at::<ZoneList<bool>>(__location, ZoneList::<bool>::new_bool(__args, __args_3))
}

#[inline]
pub unsafe fn __construct_at_i32_zone_map_ptr(
    __location: *mut ZoneMapLess<i32, i32>,
    __args: *mut Zone,
) -> *mut ZoneMapLess<i32, i32> {
    construct_at_with_stack_start_i32_zone_map(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_variable(
    __location: *mut ZoneVectorVariable,
    __args: *mut ZoneVectorVariable,
) -> *mut ZoneVectorVariable {
    construct_at_5::<ZoneVectorVariable, *const ZoneVectorVariable>(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_str(
    __location: *mut ZoneVector<u8>,
    __args: *const u8,
    __args_3: *const u8,
    __args_4: *mut Zone,
) -> *mut ZoneVector<u8> {
    memory::construct_at::<ZoneVector<u8>>(__location, ZoneVector::<u8>::with_first_str(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn __construct_at_bytecode_array(
    __location: *mut BytecodeOffsetIterator,
    __args: Handle<TrustedByteArray>,
    __args_3: Handle<BytecodeArray>,
) -> *mut BytecodeOffsetIterator {
    construct_at_with_stack_start_bytecode_offset_iterator(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_tf_data_and_pipeline(
    __location: *mut TFDataAndPipeline,
    __args: *mut CodeAssemblerTurboshaftCompilationJob,
) -> *mut TFDataAndPipeline {
    construct_at_with_stack_start_tf_data_and_pipeline(__location, __args as *mut CodeAssemblerCompilationJob)
}

#[inline]
pub unsafe fn __construct_at_node_origin_table(
    __location: *mut NodeOriginTable,
    __args: *mut TFGraph,
) -> *mut NodeOriginTable {
    construct_at_with_stack_start_node_origin_table(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_osr_helper(
    __location: *mut OsrHelper,
    __args: *mut OptimizedCompilationInfo,
) -> *mut OsrHelper {
    construct_at_with_stack_start_osr_helper(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_op_index(__location: *mut OpIndex, __args: V<WordWithBits<32>>) -> *mut OpIndex {
    memory::construct_at::<OpIndex>(__location, __args.base)
}

#[inline]
pub unsafe fn __construct_at_turboshaft_pipeline_kind(
    __location: *mut PipelineData,
    __args: *mut ZoneStats,
    __args_3: TurboshaftPipelineKind,
    __args_4: *mut Isolate,
    __args_5: *mut OptimizedCompilationInfo,
    __args_6: *mut AssemblerOptions,
    __args_7: i32,
) -> *mut PipelineData {
    construct_at_with_stack_start_pipeline_data(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_zone_use_map(
    __location: *mut UseMap,
    __args: *mut Graph,
    __args_3: *mut Zone,
) -> *mut UseMap {
    construct_at_with_stack_start_use_map(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_graph_component(
    __location: *mut GraphComponent,
    __args: *mut ZoneWithName,
) -> *mut GraphComponent {
    construct_at_zone_with_name(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_scope(
    __location: *mut BytecodeGeneratorContextScope,
    __args: *mut BytecodeGenerator,
    __args_3: *mut Scope,
    __args_4: Register,
) -> *mut BytecodeGeneratorContextScope {
    construct_at_with_stack_start_context_scope(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_value_node(
    __location: *mut LoopInvariantPropertyFilter,
    __args: *const LoopEffects,
    __args_3: *mut ZoneSet<*mut ValueNode>,
    __args_4: *mut KnownNodeAspects,
) -> *mut LoopInvariantPropertyFilter {
    memory::construct_at::<LoopInvariantPropertyFilter>(
        __location,
        LoopInvariantPropertyFilter::new(__args, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_maglev_graph_labeller_scope(
    __location: *mut MaglevGraphLabellerScope,
    __args: *mut MaglevGraphLabeller,
) -> *mut MaglevGraphLabellerScope {
    construct_at_with_stack_start_maglev_graph_labeller_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_subgraph_base_label(
    __location: *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>,
    __args: *mut LabelForTrackingInterpreterFrameState,
) -> *mut SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder> {
    memory::construct_at::<SubgraphBaseLabel<MaglevSubGraphBuilder, MaglevGraphBuilder>>(
        __location,
        SubgraphBaseLabel::<MaglevSubGraphBuilder, MaglevGraphBuilder>::new(__args),
    )
}

#[inline]
pub unsafe fn __construct_at_wasm_compilation_unit(
    __location: *mut NonblockingPriorityUnit,
    __args: usize,
    __args_3: WasmCompilationUnit,
) -> *mut NonblockingPriorityUnit {
    memory::construct_at::<NonblockingPriorityUnit>(__location, NonblockingPriorityUnit::new(__args as i32, __args_3))
}

#[inline]
pub unsafe fn __construct_at_no_validation_tag(
    __location: *mut TraceFunctionExit,
    __args: *mut LiftoffCompiler,
    __args_3: *mut WasmFullDecoderLiftoffCompiler,
) -> *mut TraceFunctionExit {
    construct_at_with_stack_start_trace_function_exit(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_native_module_wire_bytes_storage(
    __location: *mut NativeModuleWireBytesStorage,
    __args: *mut SharedPtrU8,
) -> *mut NativeModuleWireBytesStorage {
    construct_at_u8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_isolate_ptr_ref_weak_script_handle(
    __location: *mut WeakScriptHandle,
    __args: DirectHandle<Script>,
    __args_3: *mut Isolate,
) -> *mut WeakScriptHandle {
    construct_at_with_stack_start_weak_script_handle(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ref_type_kind(__location: *mut RefTypeKind) -> *mut RefTypeKind {
    memory::construct_at::<RefTypeKind>(__location, RefTypeKind::Other)
}

#[inline]
pub unsafe fn __construct_at_wasm_module_coverage_data(
    __location: *mut WasmModuleCoverageData,
    __args: u32,
) -> *mut WasmModuleCoverageData {
    construct_at_with_stack_start_wasm_module_coverage_data(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_well_known_import(__location: *mut WellKnownImport) -> *mut WellKnownImport {
    memory::construct_at::<WellKnownImport>(__location, WellKnownImport::Uninstantiated)
}

#[inline]
pub unsafe fn __construct_at_fn_default_foreground_task_runner(
    __location: *mut DefaultForegroundTaskRunner,
    __args: IdleTaskSupport,
    __args_3: Option<unsafe fn() -> f64>,
) -> *mut DefaultForegroundTaskRunner {
    construct_at_with_stack_start_default_foreground_task_runner(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_fn_default_worker_threads_task_runner(
    __location: *mut DefaultWorkerThreadsTaskRunner,
    __args: i32,
    __args_3: Option<unsafe fn() -> f64>,
    __args_4: ThreadPriority,
) -> *mut DefaultWorkerThreadsTaskRunner {
    construct_at_with_stack_start_default_worker_threads_task_runner(__location, __args as u32, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_i32_ref_injected_script(
    __location: *mut InjectedScript,
    __args: *mut InspectedContext,
    __args_3: i32,
) -> *mut InjectedScript {
    construct_at_with_stack_start_injected_script(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_usize_ref_string16(
    __location: *mut String16,
    __args: *const i8,
    __args_3: usize,
) -> *mut String16 {
    construct_at_with_stack_start_string16_usize(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i32_ref_v8_debugger_barrier(
    __location: *mut V8DebuggerBarrier,
    __args: *mut V8InspectorClient,
    __args_3: i32,
) -> *mut V8DebuggerBarrier {
    construct_at_with_stack_start_v8_debugger_barrier(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_locale(__loc: *mut Locale) { ((**(__loc as *const *const LocaleVtable)).destroy)(__loc); }

#[inline]
pub unsafe fn __destroy_at_measure_unit(__loc: *mut MeasureUnit) {
    ((**(__loc as *const *const MeasureUnitVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_relative_date_time_formatter(__loc: *mut RelativeDateTimeFormatter) {
    ((**(__loc as *const *const RelativeDateTimeFormatterVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unicode_string(__loc: *mut UnicodeString) {
    ((**(__loc as *const *const UnicodeStringVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_localized_number_formatter(__loc: *mut LocalizedNumberFormatter) { destroy_28(__loc); }

#[inline]
pub unsafe fn __destroy_at_i32(__loc: *mut pair<i32, MapV8InspectorSessionImpl>) {
    pair::<i32, MapV8InspectorSessionImpl>::destroy_i32_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string(__loc: *mut PairStringBasicStringConstMeasureUnit) {
    PairStringBasicStringConstMeasureUnit::destroy_measure_unit(__loc);
}

#[inline]
pub unsafe fn __destroy_at_builtin(__loc: *mut pair<Builtin, UnorderedMapCallProbability>) {
    pair::<Builtin, UnorderedMapCallProbability>::destroy_call_probabilities(__loc);
}

#[inline]
pub unsafe fn __destroy_at_instance_type(__loc: *mut pair<InstanceType, UnorderedMapI32String>) {
    pair::<InstanceType, UnorderedMapI32String>::destroy_string_unordered_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ephemeron_hash_table(__loc: *mut PairEphemeronHashTableTaggedConst) {
    PairEphemeronHashTableTaggedConst::destroy_i32_flat_hash_set(__loc);
}

#[inline]
pub unsafe fn __destroy_at_thread(__loc: *mut thread) { destroy_47(__loc); }

#[inline]
pub unsafe fn __destroy_at_heap_object(__loc: *mut UnorderedMapMap) { UnorderedMapMap::destroy(__loc); }

#[inline]
pub unsafe fn __destroy_at_async_compilation_resolver(__loc: *mut AsyncCompilationResolver) {
    ((**(__loc as *const *const AsyncCompilationResolverVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_async_instantiate_compile_result_resolver(
    __loc: *mut AsyncInstantiateCompileResultResolver,
) {
    ((**(__loc as *const *const AsyncInstantiateCompileResultResolverVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pattern_data(__loc: *mut PatternData) {
    ((**(__loc as *const *const PatternDataVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pattern_item(__loc: *mut PatternItem) {
    ((**(__loc as *const *const PatternItemVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pattern_map(__loc: *mut PatternMap) {
    ((**(__loc as *const *const PatternMapVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_section_buffer(__loc: *mut SectionBuffer) {
    ((**(__loc as *const *const SectionBufferVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_foreground_task_runner(__loc: *mut DefaultForegroundTaskRunner) {
    ((**(__loc as *const *const DefaultForegroundTaskRunnerVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_job_state(__loc: *mut DefaultJobState) {
    ((**(__loc as *const *const DefaultJobStateVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_worker_threads_task_runner(__loc: *mut DefaultWorkerThreadsTaskRunner) {
    ((**(__loc as *const *const DefaultWorkerThreadsTaskRunnerVtable)).destroy)(__loc);
}

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_locale(
    __alloc: *mut allocator<Locale>,
    mut __first: *mut Locale,
    __last: *mut Locale,
) {
    while __first != __last {
        allocator_traits::<allocator<Locale>>::destroy_locale(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_unicode_string(
    __alloc: *mut allocator<UnicodeString>,
    mut __first: *mut UnicodeString,
    __last: *mut UnicodeString,
) {
    while __first != __last {
        allocator_traits::<allocator<UnicodeString>>::destroy_unicode_string(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_context(
    __alloc: *mut allocator<PairContextGlobalStr>,
    mut __first: *mut PairContextGlobalStr,
    __last: *mut PairContextGlobalStr,
) {
    while __first != __last {
        allocator_traits::<allocator<PairContextGlobalStr>>::destroy_pair_4::<Global<Context>, *const i8>(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_heap_object(
    __alloc: *mut allocator<UnorderedMapMap>,
    mut __first: *mut UnorderedMapMap,
    __last: *mut UnorderedMapMap,
) {
    while __first != __last {
        allocator_traits::<allocator<UnorderedMapMap>>::destroy_heap_object(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_pattern_data(
    __alloc: *mut allocator<PatternData>,
    mut __first: *mut PatternData,
    __last: *mut PatternData,
) {
    while __first != __last {
        allocator_traits::<allocator<PatternData>>::destroy_pattern_data(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_pattern_item(
    __alloc: *mut allocator<PatternItem>,
    mut __first: *mut PatternItem,
    __last: *mut PatternItem,
) {
    while __first != __last {
        allocator_traits::<allocator<PatternItem>>::destroy_pattern_item(*__alloc, __first);
        __first = __first.add(1);
    }
}

impl __destruct_n {
    #[inline]
    pub unsafe fn __process(this: *mut Self, mut __p: *mut PairU8SpanDomainDispatcher, p2: integral_constant<bool>) {
        let mut i: usize = 0;
        while i < (*this).__size {
            PairU8SpanDomainDispatcher::destroy::<(), 0>(__p);
            i += 1;
            __p = __p.add(1);
        }
    }

    #[inline]
    pub unsafe fn __incr(this: *mut Self) { Self::__incr_with_false_type(this, rt::zeroed!(integral_constant<bool>)); }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut PairU8SpanDomainDispatcher) {
        Self::__process(this, __p, rt::zeroed!(integral_constant<bool>));
    }
}

/// Clang knows that a reference to a `_Tp` is aligned as the type is, so it never tests this in `std::atomic_ref`.
#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_u8(__ptr: *mut u8) -> bool {
    1usize <= align_of::<u8>() || __ptr as usize % 1usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_u16(__ptr: *mut u16) -> bool {
    2usize <= align_of::<u16>() || __ptr as usize % 2usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_i32(__ptr: *mut i32) -> bool {
    4usize <= align_of::<i32>() || __ptr as usize % 4usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_u32(__ptr: *mut u32) -> bool {
    4usize <= align_of::<u32>() || __ptr as usize % 4usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_isize(__ptr: *mut isize) -> bool {
    8usize <= align_of::<isize>() || __ptr as usize % 8usize == 0
}

#[inline(always)]
pub unsafe fn __is_sufficiently_aligned_usize(__ptr: *mut usize) -> bool {
    8usize <= align_of::<usize>() || __ptr as usize % 8usize == 0
}

impl SharedPtrPointerI8Ptr {
    #[inline]
    pub unsafe fn new(__p: *mut i8, __d: DefaultDeleteArray<[i8; 0]>, __a: allocator<[i8; 0]>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_I8_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerIncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new(
        __p: *mut IncrementalMarkingSchedule,
        __d: default_delete<IncrementalMarkingSchedule>,
        __a: allocator<IncrementalMarkingSchedule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_INCREMENTAL_MARKING_SCHEDULE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerBreakIterator {
    #[inline]
    pub unsafe fn new(
        __p: *mut BreakIterator,
        __d: default_delete<BreakIterator>,
        __a: allocator<BreakIterator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_BREAK_ITERATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_break_iterator(this: *mut Self) {
        default_delete::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }.call_break_iterator((*this).__ptr);
    }
}

impl SharedPtrPointerCollator {
    #[inline]
    pub unsafe fn new(__p: *mut Collator, __d: default_delete<Collator>, __a: allocator<Collator>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_COLLATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_collator(this: *mut Self) {
        default_delete::<Collator> { _empty: 0, _of: std::marker::PhantomData }.call_collator((*this).__ptr);
    }
}

impl SharedPtrPointerDateIntervalFormat {
    #[inline]
    pub unsafe fn new(
        __p: *mut DateIntervalFormat,
        __d: default_delete<DateIntervalFormat>,
        __a: allocator<DateIntervalFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_DATE_INTERVAL_FORMAT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_date_interval_format(this: *mut Self) {
        default_delete::<DateIntervalFormat> { _empty: 0, _of: std::marker::PhantomData }
            .call_date_interval_format((*this).__ptr);
    }
}

impl SharedPtrPointerListFormatter {
    #[inline]
    pub unsafe fn new(
        __p: *mut ListFormatter,
        __d: shared_ptr_shared_ptr_default_delete<ListFormatter, ListFormatter>,
        __a: allocator<ListFormatter>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_LIST_FORMATTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_list_formatter(this: *mut Self) {
        default_delete::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }.call_list_formatter((*this).__ptr);
    }
}

impl SharedPtrPointerLocale {
    #[inline]
    pub unsafe fn new(
        __p: *mut Locale,
        __d: shared_ptr_shared_ptr_default_delete<Locale, Locale>,
        __a: allocator<Locale>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_LOCALE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_locale(this: *mut Self) {
        default_delete::<Locale> { _empty: 0, _of: std::marker::PhantomData }.call_locale((*this).__ptr);
    }
}

impl SharedPtrPointerSimpleDateFormat {
    #[inline]
    pub unsafe fn new(
        __p: *mut SimpleDateFormat,
        __d: default_delete<SimpleDateFormat>,
        __a: allocator<SimpleDateFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_SIMPLE_DATE_FORMAT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_simple_date_format(this: *mut Self) {
        default_delete::<SimpleDateFormat> { _empty: 0, _of: std::marker::PhantomData }
            .call_simple_date_format((*this).__ptr);
    }
}

impl SharedPtrPointerI8EmptyStatePtr {
    #[inline]
    pub unsafe fn new(
        __p: *mut __empty_state,
        __d: shared_ptr_shared_ptr_default_delete<__empty_state, __empty_state>,
        __a: allocator<__empty_state>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_I8_EMPTY_STATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_i8(this: *mut Self) {
        default_delete::<__empty_state> { _empty: 0, _of: std::marker::PhantomData }
            .call_i8___empty_state((*this).__ptr);
    }
}

impl SharedPtrPointerU8 {
    #[inline]
    pub unsafe fn new(
        __p: *mut VectorWasmType,
        __d: shared_ptr_shared_ptr_default_delete<VectorWasmType, VectorWasmType>,
        __a: allocator<VectorWasmType>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_U8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerDuration {
    #[inline]
    pub unsafe fn new(__p: *mut Duration, __d: default_delete<Duration>, __a: allocator<Duration>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_DURATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerInstant {
    #[inline]
    pub unsafe fn new(__p: *mut Instant, __d: default_delete<Instant>, __a: allocator<Instant>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_INSTANT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerPlainDate {
    #[inline]
    pub unsafe fn new(__p: *mut PlainDate, __d: default_delete<PlainDate>, __a: allocator<PlainDate>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLAIN_DATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerPlainDateTime {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainDateTime,
        __d: default_delete<PlainDateTime>,
        __a: allocator<PlainDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLAIN_DATE_TIME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerPlainMonthDay {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainMonthDay,
        __d: default_delete<PlainMonthDay>,
        __a: allocator<PlainMonthDay>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLAIN_MONTH_DAY_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerPlainTime {
    #[inline]
    pub unsafe fn new(__p: *mut PlainTime, __d: default_delete<PlainTime>, __a: allocator<PlainTime>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLAIN_TIME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerPlainYearMonth {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainYearMonth,
        __d: default_delete<PlainYearMonth>,
        __a: allocator<PlainYearMonth>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLAIN_YEAR_MONTH_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerZonedDateTime {
    #[inline]
    pub unsafe fn new(
        __p: *mut ZonedDateTime,
        __d: default_delete<ZonedDateTime>,
        __a: allocator<ZonedDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_ZONED_DATE_TIME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerVirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn new(
        __p: *mut VirtualAddressSpacePageAllocator,
        __d: default_delete<VirtualAddressSpacePageAllocator>,
        __a: allocator<VirtualAddressSpacePageAllocator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_virtual_address_space_page_allocator(this: *mut Self) {
        default_delete::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
            .call_virtual_address_space_page_allocator((*this).__ptr);
    }
}

impl SharedPtrPointerAsyncCompilationResolver {
    #[inline]
    pub unsafe fn new(
        __p: *mut AsyncCompilationResolver,
        __d: shared_ptr_shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
        __a: allocator<AsyncCompilationResolver>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_ASYNC_COMPILATION_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_compilation_result_resolver(this: *mut Self) {
        default_delete::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData }
            .call_async_compilation_resolver((*this).__ptr);
    }
}

impl SharedPtrPointerBackingStore_2 {
    #[inline]
    pub unsafe fn new(__p: *mut BackingStore, __d: default_delete<BackingStore>, __a: allocator<BackingStore>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_BACKING_STORE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerCompilationStatistics {
    #[inline]
    pub unsafe fn new(
        __p: *mut CompilationStatistics,
        __d: shared_ptr_shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
        __a: allocator<CompilationStatistics>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_COMPILATION_STATISTICS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerCoverage {
    #[inline]
    pub unsafe fn new(__p: *mut Coverage, __d: default_delete<Coverage>, __a: allocator<Coverage>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerDisplayNamesInternal {
    #[inline]
    pub unsafe fn new(
        __p: *mut DisplayNamesInternal,
        __d: shared_ptr_shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
        __a: allocator<DisplayNamesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_DISPLAY_NAMES_INTERNAL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_display_names_internal(this: *mut Self) {
        default_delete::<DisplayNamesInternal> { _empty: 0, _of: std::marker::PhantomData }
            .call_display_names_internal((*this).__ptr);
    }
}

impl SharedPtrPointerPluralRulesInternal {
    #[inline]
    pub unsafe fn new(
        __p: *mut PluralRulesInternal,
        __d: default_delete<PluralRulesInternal>,
        __a: allocator<PluralRulesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_PLURAL_RULES_INTERNAL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_plural_rules_internal(this: *mut Self) {
        default_delete::<PluralRulesInternal> { _empty: 0, _of: std::marker::PhantomData }
            .call_plural_rules_internal((*this).__ptr);
    }
}

impl SharedPtrPointerJSHeapBroker {
    #[inline]
    pub unsafe fn new(
        __p: *mut JSHeapBroker,
        __d: shared_ptr_shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
        __a: allocator<JSHeapBroker>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_JS_HEAP_BROKER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerFastApiData {
    #[inline]
    pub unsafe fn new(
        __p: *mut FastApiData,
        __d: SharedPtrSharedPtrDefaultDeleteFastApiData,
        __a: allocator<FastApiData>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_FAST_API_DATA_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerNativeModule {
    #[inline]
    pub unsafe fn new(
        __p: *mut NativeModule,
        __d: shared_ptr_shared_ptr_default_delete<NativeModule, NativeModule>,
        __a: allocator<NativeModule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_NATIVE_MODULE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerStreamingDecoder {
    #[inline]
    pub unsafe fn new(
        __p: *mut StreamingDecoder,
        __d: default_delete<StreamingDecoder>,
        __a: allocator<StreamingDecoder>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_STREAMING_DECODER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_streaming_decoder(this: *mut Self) {
        default_delete::<StreamingDecoder> { _empty: 0, _of: std::marker::PhantomData }
            .call_streaming_decoder((*this).__ptr);
    }
}

impl SharedPtrPointerAwaitPromiseCallback {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapperVtable<AwaitPromiseCallback>,
        __d: SharedPtrSharedPtrDefaultDeleteAwaitPromiseCallback,
        __a: allocator<EvaluateCallbackWrapperVtable<AwaitPromiseCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_AWAIT_PROMISE_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerCallFunctionOnCallback {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapperVtable<CallFunctionOnCallback>,
        __d: SharedPtrSharedPtrDefaultDeleteCallFunctionOnCallback,
        __a: allocator<EvaluateCallbackWrapperVtable<CallFunctionOnCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_CALL_FUNCTION_ON_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerEvaluateCallback {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapperVtable<BackendEvaluateCallback>,
        __d: SharedPtrSharedPtrDefaultDeleteEvaluateCallback,
        __a: allocator<EvaluateCallbackWrapperVtable<BackendEvaluateCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_EVALUATE_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerRunScriptCallback {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapperVtable<RunScriptCallback>,
        __d: SharedPtrSharedPtrDefaultDeleteRunScriptCallback,
        __a: allocator<EvaluateCallbackWrapperVtable<RunScriptCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_RUN_SCRIPT_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerAsyncStackTrace {
    #[inline]
    pub unsafe fn new(
        __p: *mut AsyncStackTrace,
        __d: shared_ptr_shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
        __a: allocator<AsyncStackTrace>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_ASYNC_STACK_TRACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerInspectedContext {
    #[inline]
    pub unsafe fn new(
        __p: *mut InspectedContext,
        __d: shared_ptr_shared_ptr_default_delete<InspectedContext, InspectedContext>,
        __a: allocator<InspectedContext>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_INSPECTED_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerV8DebuggerScript {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8DebuggerScript,
        __d: default_delete<V8DebuggerScript>,
        __a: allocator<V8DebuggerScript>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_V8_DEBUGGER_SCRIPT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerCancelToken {
    #[inline]
    pub unsafe fn new(
        __p: *mut CancelToken,
        __d: shared_ptr_shared_ptr_default_delete<CancelToken, CancelToken>,
        __a: allocator<CancelToken>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_CANCEL_TOKEN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerV8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8InspectorSessionImpl,
        __d: shared_ptr_shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
        __a: allocator<V8InspectorSessionImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_v8_inspector_session_impl(this: *mut Self) {
        default_delete::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_v8_inspector_session_impl((*this).__ptr);
    }
}

impl SharedPtrPointerV8StackTraceImpl {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8StackTraceImpl,
        __d: default_delete<V8StackTraceImpl>,
        __a: allocator<V8StackTraceImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_v8_stack_trace_impl(this: *mut Self) {
        default_delete::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_v8_stack_trace_impl((*this).__ptr);
    }
}

unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable_destroy(p0: *mut SharedPtrPointerI8Ptr) {
    SharedPtrPointerI8Ptr::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable_delete(p0: *mut SharedPtrPointerI8Ptr) {
    SharedPtrPointerI8Ptr::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___on_zero_shared(p0: *mut SharedPtrPointerI8Ptr) {
    SharedPtrPointerI8Ptr::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___get_deleter(
    p0: *const SharedPtrPointerI8Ptr,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_i8_ptr_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerI8Ptr) {
    SharedPtrPointerI8Ptr::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_I8_PTR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableI8Ptr>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableI8Ptr {
            destroy: shared_ptr_pointer_i8_ptr_vtable_destroy,
            delete: shared_ptr_pointer_i8_ptr_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_i8_ptr_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_i8_ptr_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_i8_ptr_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable_destroy(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    SharedPtrPointerIncrementalMarkingSchedule::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable_delete(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    SharedPtrPointerIncrementalMarkingSchedule::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    SharedPtrPointerIncrementalMarkingSchedule::__on_zero_shared_3(p0)
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable___get_deleter(
    p0: *const SharedPtrPointerIncrementalMarkingSchedule,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerIncrementalMarkingSchedule,
) {
    SharedPtrPointerIncrementalMarkingSchedule::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_INCREMENTAL_MARKING_SCHEDULE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableIncrementalMarkingSchedule>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableIncrementalMarkingSchedule {
        destroy: shared_ptr_pointer_incremental_marking_schedule_vtable_destroy,
        delete: shared_ptr_pointer_incremental_marking_schedule_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_incremental_marking_schedule_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_incremental_marking_schedule_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable_destroy(p0: *mut SharedPtrPointerBreakIterator) {
    SharedPtrPointerBreakIterator::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable_delete(p0: *mut SharedPtrPointerBreakIterator) {
    SharedPtrPointerBreakIterator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable___on_zero_shared(p0: *mut SharedPtrPointerBreakIterator) {
    SharedPtrPointerBreakIterator::__on_zero_shared_break_iterator(p0)
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable___get_deleter(
    p0: *const SharedPtrPointerBreakIterator,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_break_iterator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerBreakIterator,
) {
    SharedPtrPointerBreakIterator::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_BREAK_ITERATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBreakIterator>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableBreakIterator {
            destroy: shared_ptr_pointer_break_iterator_vtable_destroy,
            delete: shared_ptr_pointer_break_iterator_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_break_iterator_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_break_iterator_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_break_iterator_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_collator_vtable_destroy(p0: *mut SharedPtrPointerCollator) {
    SharedPtrPointerCollator::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable_delete(p0: *mut SharedPtrPointerCollator) {
    SharedPtrPointerCollator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___on_zero_shared(p0: *mut SharedPtrPointerCollator) {
    SharedPtrPointerCollator::__on_zero_shared_collator(p0)
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___get_deleter(
    p0: *const SharedPtrPointerCollator,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_collator_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerCollator) {
    SharedPtrPointerCollator::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_COLLATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCollator>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableCollator {
            destroy: shared_ptr_pointer_collator_vtable_destroy,
            delete: shared_ptr_pointer_collator_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_collator_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_collator_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_collator_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable_destroy(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    SharedPtrPointerDateIntervalFormat::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable_delete(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    SharedPtrPointerDateIntervalFormat::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    SharedPtrPointerDateIntervalFormat::__on_zero_shared_date_interval_format(p0)
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable___get_deleter(
    p0: *const SharedPtrPointerDateIntervalFormat,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_date_interval_format_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerDateIntervalFormat,
) {
    SharedPtrPointerDateIntervalFormat::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_DATE_INTERVAL_FORMAT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableDateIntervalFormat>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableDateIntervalFormat {
        destroy: shared_ptr_pointer_date_interval_format_vtable_destroy,
        delete: shared_ptr_pointer_date_interval_format_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_date_interval_format_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_date_interval_format_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_date_interval_format_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable_destroy(p0: *mut SharedPtrPointerListFormatter) {
    SharedPtrPointerListFormatter::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable_delete(p0: *mut SharedPtrPointerListFormatter) {
    SharedPtrPointerListFormatter::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable___on_zero_shared(p0: *mut SharedPtrPointerListFormatter) {
    SharedPtrPointerListFormatter::__on_zero_shared_list_formatter(p0)
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable___get_deleter(
    p0: *const SharedPtrPointerListFormatter,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_list_formatter_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerListFormatter,
) {
    SharedPtrPointerListFormatter::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_LIST_FORMATTER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableListFormatter>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableListFormatter {
            destroy: shared_ptr_pointer_list_formatter_vtable_destroy,
            delete: shared_ptr_pointer_list_formatter_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_list_formatter_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_list_formatter_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_list_formatter_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_locale_vtable_destroy(p0: *mut SharedPtrPointerLocale) {
    SharedPtrPointerLocale::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable_delete(p0: *mut SharedPtrPointerLocale) {
    SharedPtrPointerLocale::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___on_zero_shared(p0: *mut SharedPtrPointerLocale) {
    SharedPtrPointerLocale::__on_zero_shared_locale(p0)
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___get_deleter(
    p0: *const SharedPtrPointerLocale,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_locale_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerLocale) {
    SharedPtrPointerLocale::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_LOCALE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableLocale>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableLocale {
            destroy: shared_ptr_pointer_locale_vtable_destroy,
            delete: shared_ptr_pointer_locale_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_locale_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_locale_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_locale_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable_destroy(p0: *mut SharedPtrPointerSimpleDateFormat) {
    SharedPtrPointerSimpleDateFormat::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable_delete(p0: *mut SharedPtrPointerSimpleDateFormat) {
    SharedPtrPointerSimpleDateFormat::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerSimpleDateFormat,
) {
    SharedPtrPointerSimpleDateFormat::__on_zero_shared_simple_date_format(p0)
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable___get_deleter(
    p0: *const SharedPtrPointerSimpleDateFormat,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_simple_date_format_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerSimpleDateFormat,
) {
    SharedPtrPointerSimpleDateFormat::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_SIMPLE_DATE_FORMAT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableSimpleDateFormat>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableSimpleDateFormat {
        destroy: shared_ptr_pointer_simple_date_format_vtable_destroy,
        delete: shared_ptr_pointer_simple_date_format_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_simple_date_format_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_simple_date_format_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_simple_date_format_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_ptr_vtable_destroy(p0: *mut SharedPtrPointerI8EmptyStatePtr) {
    SharedPtrPointerI8EmptyStatePtr::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_ptr_vtable_delete(p0: *mut SharedPtrPointerI8EmptyStatePtr) {
    SharedPtrPointerI8EmptyStatePtr::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_ptr_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerI8EmptyStatePtr,
) {
    SharedPtrPointerI8EmptyStatePtr::__on_zero_shared_i8(p0)
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_ptr_vtable___get_deleter(
    p0: *const SharedPtrPointerI8EmptyStatePtr,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_i8_empty_state_ptr_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerI8EmptyStatePtr,
) {
    SharedPtrPointerI8EmptyStatePtr::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_I8_EMPTY_STATE_PTR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableI8EmptyStatePtr>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableI8EmptyStatePtr {
        destroy: shared_ptr_pointer_i8_empty_state_ptr_vtable_destroy,
        delete: shared_ptr_pointer_i8_empty_state_ptr_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_i8_empty_state_ptr_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_i8_empty_state_ptr_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_i8_empty_state_ptr_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_u8_vtable_destroy(p0: *mut SharedPtrPointerU8) {
    SharedPtrPointerU8::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable_delete(p0: *mut SharedPtrPointerU8) {
    SharedPtrPointerU8::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___on_zero_shared(p0: *mut SharedPtrPointerU8) {
    SharedPtrPointerU8::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___get_deleter(
    p0: *const SharedPtrPointerU8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_u8_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerU8) {
    SharedPtrPointerU8::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_U8_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableU8 {
            destroy: shared_ptr_pointer_u8_vtable_destroy,
            delete: shared_ptr_pointer_u8_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_u8_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_u8_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_u8_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_duration_vtable_destroy(p0: *mut SharedPtrPointerDuration) {
    SharedPtrPointerDuration::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable_delete(p0: *mut SharedPtrPointerDuration) {
    SharedPtrPointerDuration::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___on_zero_shared(p0: *mut SharedPtrPointerDuration) {
    SharedPtrPointerDuration::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___get_deleter(
    p0: *const SharedPtrPointerDuration,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_duration_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerDuration) {
    SharedPtrPointerDuration::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_DURATION_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableDuration>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableDuration {
            destroy: shared_ptr_pointer_duration_vtable_destroy,
            delete: shared_ptr_pointer_duration_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_duration_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_duration_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_duration_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_instant_vtable_destroy(p0: *mut SharedPtrPointerInstant) {
    SharedPtrPointerInstant::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable_delete(p0: *mut SharedPtrPointerInstant) {
    SharedPtrPointerInstant::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___on_zero_shared(p0: *mut SharedPtrPointerInstant) {
    SharedPtrPointerInstant::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___get_deleter(
    p0: *const SharedPtrPointerInstant,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_instant_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerInstant) {
    SharedPtrPointerInstant::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_INSTANT_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableInstant>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableInstant {
            destroy: shared_ptr_pointer_instant_vtable_destroy,
            delete: shared_ptr_pointer_instant_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_instant_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_instant_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_instant_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable_destroy(p0: *mut SharedPtrPointerPlainDate) {
    SharedPtrPointerPlainDate::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable_delete(p0: *mut SharedPtrPointerPlainDate) {
    SharedPtrPointerPlainDate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___on_zero_shared(p0: *mut SharedPtrPointerPlainDate) {
    SharedPtrPointerPlainDate::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainDate,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerPlainDate) {
    SharedPtrPointerPlainDate::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLAIN_DATE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainDate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtablePlainDate {
            destroy: shared_ptr_pointer_plain_date_vtable_destroy,
            delete: shared_ptr_pointer_plain_date_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_date_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_date_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_date_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable_destroy(p0: *mut SharedPtrPointerPlainDateTime) {
    SharedPtrPointerPlainDateTime::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable_delete(p0: *mut SharedPtrPointerPlainDateTime) {
    SharedPtrPointerPlainDateTime::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainDateTime,
) {
    SharedPtrPointerPlainDateTime::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainDateTime,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_date_time_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerPlainDateTime,
) {
    SharedPtrPointerPlainDateTime::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLAIN_DATE_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainDateTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtablePlainDateTime {
            destroy: shared_ptr_pointer_plain_date_time_vtable_destroy,
            delete: shared_ptr_pointer_plain_date_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_date_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_date_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_date_time_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable_destroy(p0: *mut SharedPtrPointerPlainMonthDay) {
    SharedPtrPointerPlainMonthDay::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable_delete(p0: *mut SharedPtrPointerPlainMonthDay) {
    SharedPtrPointerPlainMonthDay::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainMonthDay,
) {
    SharedPtrPointerPlainMonthDay::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainMonthDay,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_month_day_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerPlainMonthDay,
) {
    SharedPtrPointerPlainMonthDay::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLAIN_MONTH_DAY_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainMonthDay>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtablePlainMonthDay {
            destroy: shared_ptr_pointer_plain_month_day_vtable_destroy,
            delete: shared_ptr_pointer_plain_month_day_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_month_day_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_month_day_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_month_day_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable_destroy(p0: *mut SharedPtrPointerPlainTime) {
    SharedPtrPointerPlainTime::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable_delete(p0: *mut SharedPtrPointerPlainTime) {
    SharedPtrPointerPlainTime::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___on_zero_shared(p0: *mut SharedPtrPointerPlainTime) {
    SharedPtrPointerPlainTime::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainTime,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_time_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerPlainTime) {
    SharedPtrPointerPlainTime::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLAIN_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtablePlainTime {
            destroy: shared_ptr_pointer_plain_time_vtable_destroy,
            delete: shared_ptr_pointer_plain_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_time_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable_destroy(p0: *mut SharedPtrPointerPlainYearMonth) {
    SharedPtrPointerPlainYearMonth::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable_delete(p0: *mut SharedPtrPointerPlainYearMonth) {
    SharedPtrPointerPlainYearMonth::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPlainYearMonth,
) {
    SharedPtrPointerPlainYearMonth::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable___get_deleter(
    p0: *const SharedPtrPointerPlainYearMonth,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plain_year_month_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerPlainYearMonth,
) {
    SharedPtrPointerPlainYearMonth::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLAIN_YEAR_MONTH_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtablePlainYearMonth>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtablePlainYearMonth {
            destroy: shared_ptr_pointer_plain_year_month_vtable_destroy,
            delete: shared_ptr_pointer_plain_year_month_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_plain_year_month_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_plain_year_month_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_plain_year_month_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable_destroy(p0: *mut SharedPtrPointerZonedDateTime) {
    SharedPtrPointerZonedDateTime::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable_delete(p0: *mut SharedPtrPointerZonedDateTime) {
    SharedPtrPointerZonedDateTime::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerZonedDateTime,
) {
    SharedPtrPointerZonedDateTime::__on_zero_shared_4(p0)
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable___get_deleter(
    p0: *const SharedPtrPointerZonedDateTime,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerZonedDateTime,
) {
    SharedPtrPointerZonedDateTime::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_ZONED_DATE_TIME_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableZonedDateTime>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableZonedDateTime {
            destroy: shared_ptr_pointer_zoned_date_time_vtable_destroy,
            delete: shared_ptr_pointer_zoned_date_time_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_zoned_date_time_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_zoned_date_time_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable_destroy(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable_delete(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::__on_zero_shared_virtual_address_space_page_allocator(p0)
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___get_deleter(
    p0: *const SharedPtrPointerVirtualAddressSpacePageAllocator,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableVirtualAddressSpacePageAllocator>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableVirtualAddressSpacePageAllocator {
        destroy: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_destroy,
        delete: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable_destroy(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    SharedPtrPointerAsyncCompilationResolver::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable_delete(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    SharedPtrPointerAsyncCompilationResolver::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    SharedPtrPointerAsyncCompilationResolver::__on_zero_shared_compilation_result_resolver(p0)
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable___get_deleter(
    p0: *const SharedPtrPointerAsyncCompilationResolver,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerAsyncCompilationResolver,
) {
    SharedPtrPointerAsyncCompilationResolver::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableAsyncCompilationResolver>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableAsyncCompilationResolver {
        destroy: shared_ptr_pointer_async_compilation_resolver_vtable_destroy,
        delete: shared_ptr_pointer_async_compilation_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_async_compilation_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_async_compilation_resolver_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_destroy(p0: *mut SharedPtrPointerBackingStore_2) {
    SharedPtrPointerBackingStore_2::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_delete(p0: *mut SharedPtrPointerBackingStore_2) {
    SharedPtrPointerBackingStore_2::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared(p0: *mut SharedPtrPointerBackingStore_2) {
    SharedPtrPointerBackingStore_2::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___get_deleter(
    p0: *const SharedPtrPointerBackingStore_2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerBackingStore_2,
) {
    SharedPtrPointerBackingStore_2::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_BACKING_STORE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBackingStore_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableBackingStore_2 {
            destroy: shared_ptr_pointer_backing_store_vtable_destroy,
            delete: shared_ptr_pointer_backing_store_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_backing_store_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_backing_store_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable_destroy(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    SharedPtrPointerCompilationStatistics::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable_delete(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    SharedPtrPointerCompilationStatistics::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    SharedPtrPointerCompilationStatistics::__on_zero_shared_7::<Malloced>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable___get_deleter(
    p0: *const SharedPtrPointerCompilationStatistics,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerCompilationStatistics,
) {
    SharedPtrPointerCompilationStatistics::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_COMPILATION_STATISTICS_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCompilationStatistics>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableCompilationStatistics {
        destroy: shared_ptr_pointer_compilation_statistics_vtable_destroy,
        delete: shared_ptr_pointer_compilation_statistics_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_compilation_statistics_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_compilation_statistics_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_coverage_vtable_destroy(p0: *mut SharedPtrPointerCoverage) {
    SharedPtrPointerCoverage::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable_delete(p0: *mut SharedPtrPointerCoverage) {
    SharedPtrPointerCoverage::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___on_zero_shared(p0: *mut SharedPtrPointerCoverage) {
    SharedPtrPointerCoverage::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___get_deleter(
    p0: *const SharedPtrPointerCoverage,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_coverage_vtable___on_zero_shared_weak(p0: *mut SharedPtrPointerCoverage) {
    SharedPtrPointerCoverage::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_COVERAGE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCoverage>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableCoverage {
            destroy: shared_ptr_pointer_coverage_vtable_destroy,
            delete: shared_ptr_pointer_coverage_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_coverage_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_coverage_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_coverage_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable_destroy(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    SharedPtrPointerDisplayNamesInternal::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable_delete(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    SharedPtrPointerDisplayNamesInternal::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    SharedPtrPointerDisplayNamesInternal::__on_zero_shared_display_names_internal(p0)
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable___get_deleter(
    p0: *const SharedPtrPointerDisplayNamesInternal,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_display_names_internal_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerDisplayNamesInternal,
) {
    SharedPtrPointerDisplayNamesInternal::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_DISPLAY_NAMES_INTERNAL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableDisplayNamesInternal>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableDisplayNamesInternal {
        destroy: shared_ptr_pointer_display_names_internal_vtable_destroy,
        delete: shared_ptr_pointer_display_names_internal_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_display_names_internal_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_display_names_internal_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_display_names_internal_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable_destroy(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    SharedPtrPointerPluralRulesInternal::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable_delete(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    SharedPtrPointerPluralRulesInternal::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    SharedPtrPointerPluralRulesInternal::__on_zero_shared_plural_rules_internal(p0)
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable___get_deleter(
    p0: *const SharedPtrPointerPluralRulesInternal,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerPluralRulesInternal,
) {
    SharedPtrPointerPluralRulesInternal::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_PLURAL_RULES_INTERNAL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtablePluralRulesInternal>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtablePluralRulesInternal {
        destroy: shared_ptr_pointer_plural_rules_internal_vtable_destroy,
        delete: shared_ptr_pointer_plural_rules_internal_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_plural_rules_internal_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_plural_rules_internal_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable_destroy(p0: *mut SharedPtrPointerJSHeapBroker) {
    SharedPtrPointerJSHeapBroker::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable_delete(p0: *mut SharedPtrPointerJSHeapBroker) {
    SharedPtrPointerJSHeapBroker::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared(p0: *mut SharedPtrPointerJSHeapBroker) {
    SharedPtrPointerJSHeapBroker::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable___get_deleter(
    p0: *const SharedPtrPointerJSHeapBroker,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerJSHeapBroker,
) {
    SharedPtrPointerJSHeapBroker::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_JS_HEAP_BROKER_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableJSHeapBroker>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableJSHeapBroker {
            destroy: shared_ptr_pointer_js_heap_broker_vtable_destroy,
            delete: shared_ptr_pointer_js_heap_broker_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_js_heap_broker_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_js_heap_broker_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_destroy(p0: *mut SharedPtrPointerFastApiData) {
    SharedPtrPointerFastApiData::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable_delete(p0: *mut SharedPtrPointerFastApiData) {
    SharedPtrPointerFastApiData::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared(p0: *mut SharedPtrPointerFastApiData) {
    SharedPtrPointerFastApiData::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___get_deleter(
    p0: *const SharedPtrPointerFastApiData,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_fast_api_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerFastApiData,
) {
    SharedPtrPointerFastApiData::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_FAST_API_DATA_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableFastApiData>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableFastApiData {
            destroy: shared_ptr_pointer_fast_api_data_vtable_destroy,
            delete: shared_ptr_pointer_fast_api_data_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_fast_api_data_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_fast_api_data_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_fast_api_data_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_native_module_vtable_destroy(p0: *mut SharedPtrPointerNativeModule) {
    SharedPtrPointerNativeModule::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable_delete(p0: *mut SharedPtrPointerNativeModule) {
    SharedPtrPointerNativeModule::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable___on_zero_shared(p0: *mut SharedPtrPointerNativeModule) {
    SharedPtrPointerNativeModule::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable___get_deleter(
    p0: *const SharedPtrPointerNativeModule,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_native_module_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerNativeModule,
) {
    SharedPtrPointerNativeModule::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_NATIVE_MODULE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableNativeModule>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableNativeModule {
            destroy: shared_ptr_pointer_native_module_vtable_destroy,
            delete: shared_ptr_pointer_native_module_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_native_module_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_native_module_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_native_module_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable_destroy(p0: *mut SharedPtrPointerStreamingDecoder) {
    SharedPtrPointerStreamingDecoder::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable_delete(p0: *mut SharedPtrPointerStreamingDecoder) {
    SharedPtrPointerStreamingDecoder::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerStreamingDecoder,
) {
    SharedPtrPointerStreamingDecoder::__on_zero_shared_streaming_decoder(p0)
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable___get_deleter(
    p0: *const SharedPtrPointerStreamingDecoder,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerStreamingDecoder,
) {
    SharedPtrPointerStreamingDecoder::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_STREAMING_DECODER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableStreamingDecoder>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableStreamingDecoder {
        destroy: shared_ptr_pointer_streaming_decoder_vtable_destroy,
        delete: shared_ptr_pointer_streaming_decoder_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_streaming_decoder_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_streaming_decoder_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable_destroy(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    SharedPtrPointerAwaitPromiseCallback::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable_delete(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    SharedPtrPointerAwaitPromiseCallback::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    SharedPtrPointerAwaitPromiseCallback::__on_zero_shared_8(p0)
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable___get_deleter(
    p0: *const SharedPtrPointerAwaitPromiseCallback,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerAwaitPromiseCallback,
) {
    SharedPtrPointerAwaitPromiseCallback::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_AWAIT_PROMISE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableAwaitPromiseCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableAwaitPromiseCallback {
        destroy: shared_ptr_pointer_await_promise_callback_vtable_destroy,
        delete: shared_ptr_pointer_await_promise_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_await_promise_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_await_promise_callback_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable_destroy(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    SharedPtrPointerCallFunctionOnCallback::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable_delete(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    SharedPtrPointerCallFunctionOnCallback::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    SharedPtrPointerCallFunctionOnCallback::__on_zero_shared_8(p0)
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable___get_deleter(
    p0: *const SharedPtrPointerCallFunctionOnCallback,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerCallFunctionOnCallback,
) {
    SharedPtrPointerCallFunctionOnCallback::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableCallFunctionOnCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableCallFunctionOnCallback {
        destroy: shared_ptr_pointer_call_function_on_callback_vtable_destroy,
        delete: shared_ptr_pointer_call_function_on_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_call_function_on_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_call_function_on_callback_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable_destroy(p0: *mut SharedPtrPointerEvaluateCallback) {
    SharedPtrPointerEvaluateCallback::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable_delete(p0: *mut SharedPtrPointerEvaluateCallback) {
    SharedPtrPointerEvaluateCallback::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerEvaluateCallback,
) {
    SharedPtrPointerEvaluateCallback::__on_zero_shared_8(p0)
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable___get_deleter(
    p0: *const SharedPtrPointerEvaluateCallback,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerEvaluateCallback,
) {
    SharedPtrPointerEvaluateCallback::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_EVALUATE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableEvaluateCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableEvaluateCallback {
        destroy: shared_ptr_pointer_evaluate_callback_vtable_destroy,
        delete: shared_ptr_pointer_evaluate_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_evaluate_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_evaluate_callback_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable_destroy(p0: *mut SharedPtrPointerRunScriptCallback) {
    SharedPtrPointerRunScriptCallback::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable_delete(p0: *mut SharedPtrPointerRunScriptCallback) {
    SharedPtrPointerRunScriptCallback::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerRunScriptCallback,
) {
    SharedPtrPointerRunScriptCallback::__on_zero_shared_8(p0)
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable___get_deleter(
    p0: *const SharedPtrPointerRunScriptCallback,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_run_script_callback_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerRunScriptCallback,
) {
    SharedPtrPointerRunScriptCallback::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableRunScriptCallback>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableRunScriptCallback {
        destroy: shared_ptr_pointer_run_script_callback_vtable_destroy,
        delete: shared_ptr_pointer_run_script_callback_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_run_script_callback_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_run_script_callback_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_run_script_callback_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable_destroy(p0: *mut SharedPtrPointerAsyncStackTrace) {
    SharedPtrPointerAsyncStackTrace::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable_delete(p0: *mut SharedPtrPointerAsyncStackTrace) {
    SharedPtrPointerAsyncStackTrace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerAsyncStackTrace,
) {
    SharedPtrPointerAsyncStackTrace::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable___get_deleter(
    p0: *const SharedPtrPointerAsyncStackTrace,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerAsyncStackTrace,
) {
    SharedPtrPointerAsyncStackTrace::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_ASYNC_STACK_TRACE_VTABLE: rt::Const<
    (rt::VTable<SharedPtrPointerVtableAsyncStackTrace>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableAsyncStackTrace {
        destroy: shared_ptr_pointer_async_stack_trace_vtable_destroy,
        delete: shared_ptr_pointer_async_stack_trace_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_async_stack_trace_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_async_stack_trace_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable_destroy(p0: *mut SharedPtrPointerInspectedContext) {
    SharedPtrPointerInspectedContext::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable_delete(p0: *mut SharedPtrPointerInspectedContext) {
    SharedPtrPointerInspectedContext::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerInspectedContext,
) {
    SharedPtrPointerInspectedContext::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable___get_deleter(
    p0: *const SharedPtrPointerInspectedContext,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_inspected_context_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerInspectedContext,
) {
    SharedPtrPointerInspectedContext::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_INSPECTED_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableInspectedContext>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableInspectedContext {
        destroy: shared_ptr_pointer_inspected_context_vtable_destroy,
        delete: shared_ptr_pointer_inspected_context_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_inspected_context_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_inspected_context_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_inspected_context_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable_destroy(p0: *mut SharedPtrPointerV8DebuggerScript) {
    SharedPtrPointerV8DebuggerScript::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable_delete(p0: *mut SharedPtrPointerV8DebuggerScript) {
    SharedPtrPointerV8DebuggerScript::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8DebuggerScript,
) {
    SharedPtrPointerV8DebuggerScript::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable___get_deleter(
    p0: *const SharedPtrPointerV8DebuggerScript,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerV8DebuggerScript,
) {
    SharedPtrPointerV8DebuggerScript::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_V8_DEBUGGER_SCRIPT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8DebuggerScript>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableV8DebuggerScript {
        destroy: shared_ptr_pointer_v8_debugger_script_vtable_destroy,
        delete: shared_ptr_pointer_v8_debugger_script_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_debugger_script_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_debugger_script_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable_destroy(p0: *mut SharedPtrPointerCancelToken) {
    SharedPtrPointerCancelToken::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable_delete(p0: *mut SharedPtrPointerCancelToken) {
    SharedPtrPointerCancelToken::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable___on_zero_shared(p0: *mut SharedPtrPointerCancelToken) {
    SharedPtrPointerCancelToken::__on_zero_shared::<()>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable___get_deleter(
    p0: *const SharedPtrPointerCancelToken,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_cancel_token_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerCancelToken,
) {
    SharedPtrPointerCancelToken::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_CANCEL_TOKEN_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableCancelToken>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableCancelToken {
            destroy: shared_ptr_pointer_cancel_token_vtable_destroy,
            delete: shared_ptr_pointer_cancel_token_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_cancel_token_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_cancel_token_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_cancel_token_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable_destroy(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable_delete(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::__on_zero_shared_v8_inspector_session_impl(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___get_deleter(
    p0: *const SharedPtrPointerV8InspectorSessionImpl,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8InspectorSessionImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableV8InspectorSessionImpl {
        destroy: shared_ptr_pointer_v8_inspector_session_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_inspector_session_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_inspector_session_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable_destroy(p0: *mut SharedPtrPointerV8StackTraceImpl) {
    SharedPtrPointerV8StackTraceImpl::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable_delete(p0: *mut SharedPtrPointerV8StackTraceImpl) {
    SharedPtrPointerV8StackTraceImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8StackTraceImpl,
) {
    SharedPtrPointerV8StackTraceImpl::__on_zero_shared_v8_stack_trace_impl(p0)
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___get_deleter(
    p0: *const SharedPtrPointerV8StackTraceImpl,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerV8StackTraceImpl,
) {
    SharedPtrPointerV8StackTraceImpl::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8StackTraceImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableV8StackTraceImpl {
        destroy: shared_ptr_pointer_v8_stack_trace_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_stack_trace_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_stack_trace_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

impl SharedPtrEmplaceVtable<bool> {
    #[inline]
    pub unsafe fn construct_bool(this: *mut Self, __a: allocator<bool>, __args: bool) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_BOOL_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<bool>>::construct_ref_3::<allocator<bool>, bool>(
            allocator::<bool> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<RelativeDateTimeFormatter> {
    #[inline]
    pub unsafe fn construct_number_format(
        this: *mut Self,
        __a: allocator<RelativeDateTimeFormatter>,
        __args: *mut Locale,
        __args_3: *mut NumberFormat,
        __args_4: UDateRelativeDateTimeFormatterStyle,
        __args_5: UDisplayContext,
        __args_6: *mut UErrorCode,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<RelativeDateTimeFormatter>>::construct_ref_ptr::<
            Locale,
            NumberFormat,
            UDateRelativeDateTimeFormatterStyle,
            UDisplayContext,
            *mut Locale,
            *mut NumberFormat,
        >(
            allocator::<RelativeDateTimeFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_relative_date_time_formatter(this: *mut Self) {
        allocator_traits::<allocator<RelativeDateTimeFormatter>>::destroy_relative_date_time_formatter(
            allocator::<RelativeDateTimeFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<LocalizedNumberFormatter> {
    #[inline]
    pub unsafe fn construct_localized_number_formatter(
        this: *mut Self,
        __a: allocator<LocalizedNumberFormatter>,
        __args: *mut LocalizedNumberFormatter,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<LocalizedNumberFormatter>>::construct_localized_number_formatter(
            allocator::<LocalizedNumberFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_localized_number_formatter(this: *mut Self) {
        allocator_traits::<allocator<LocalizedNumberFormatter>>::destroy_localized_number_formatter(
            allocator::<LocalizedNumberFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_from_string_allocator_string(this: *mut Self, __a: allocator<basic_string<i8>>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_STRING_VTABLE.0.0.slots as *const rt::Table;
        AllocatorTraitsStringBasicString::construct_allocator_ref_2(
            allocator::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<VectorWasmType> {
    #[inline]
    pub unsafe fn construct_from_u8_vector_allocator(this: *mut Self, __a: allocator<VectorWasmType>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_U8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorWasmType>>::construct_allocator_ref(
            allocator::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn construct_str(
        this: *mut Self,
        __a: allocator<VectorWasmType>,
        __args: __wrap_iter<*const u8>,
        __args_3: __wrap_iter<*const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_U8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorWasmType>>::construct_str___wrap_iter(
            allocator::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_u8_vector(this: *mut Self, __a: allocator<VectorWasmType>, __args: *mut VectorWasmType) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_U8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorWasmType>>::construct_allocator_ref_6::<
            VectorWasmType,
            *mut VectorWasmType,
            false,
        >(
            allocator::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_u8(this: *mut Self) {
        allocator_traits::<allocator<VectorWasmType>>::destroy::<VectorWasmType, (), (), 0>(
            allocator::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk> {
    #[inline]
    pub unsafe fn construct_from_flexible_external_source_stream_chunk(
        this: *mut Self,
        __a: allocator<VectorFlexibleExternalSourceStreamChunk>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorFlexibleExternalSourceStreamChunk>>::construct_allocator_ref(
            allocator::<VectorFlexibleExternalSourceStreamChunk> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_flexible_external_source_stream_chunk(this: *mut Self) {
        allocator_traits::<allocator<VectorFlexibleExternalSourceStreamChunk>>::destroy::<
            VectorFlexibleExternalSourceStreamChunk,
            (),
            (),
            0,
        >(
            allocator::<VectorFlexibleExternalSourceStreamChunk> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<VectorChunkedStreamChunk> {
    #[inline]
    pub unsafe fn construct_from_chunked_stream_chunk(this: *mut Self, __a: allocator<VectorChunkedStreamChunk>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorChunkedStreamChunk>>::construct_allocator_ref(
            allocator::<VectorChunkedStreamChunk> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2> {
    #[inline]
    pub unsafe fn construct_from_chunked_stream_chunk(this: *mut Self, __a: allocator<VectorChunkedStreamChunk_2>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorChunkedStreamChunk_2>>::construct_allocator_ref(
            allocator::<VectorChunkedStreamChunk_2> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk> {
    #[inline]
    pub unsafe fn construct_from_utf8_external_streaming_stream_chunk(
        this: *mut Self,
        __a: allocator<VectorUtf8ExternalStreamingStreamChunk>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<VectorUtf8ExternalStreamingStreamChunk>>::construct_allocator_ref(
            allocator::<VectorUtf8ExternalStreamingStreamChunk> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<Global<Value>> {
    #[inline]
    pub unsafe fn construct_value(
        this: *mut Self,
        __a: allocator<Global<Value>>,
        __args: *mut v8_isolate::Isolate,
        __args_3: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_VALUE_VTABLE.0.0.slots as *const rt::Table;
        AllocatorTraitsValueGlobal::construct_global_ptr(
            allocator::<Global<Value>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl SharedPtrEmplaceVtable<ImplResolver> {
    #[inline]
    pub unsafe fn construct_from_impl_resolver(this: *mut Self, __a: allocator<ImplResolver>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ImplResolver>>::construct_allocator_ref(
            allocator::<ImplResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<WasmStreaming> {
    #[inline]
    pub unsafe fn construct_wasm_streaming(
        this: *mut Self,
        __a: allocator<WasmStreaming>,
        __args: *mut UniquePtrWasmStreamingImpl,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmStreaming>>::construct_unique_ptr_move::<WasmStreamingImpl>(
            allocator::<WasmStreaming> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceU8 {
    #[inline]
    pub unsafe fn construct_u8_unique_array(
        this: *mut Self,
        __a: AllocatorU8UniqueArray,
        __args: *mut UniqueArray<u8, *const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_U8_2_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<AllocatorU8UniqueArray>::construct_unique_array_move(
            AllocatorU8UniqueArray { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn construct_context(
        this: *mut Self,
        __a: allocator<AsyncCompilationResolver>,
        __args: *mut v8_isolate::Isolate,
        __args_3: Local<Context>,
        __args_4: Local<PromiseResolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncCompilationResolver>>::construct_ref_8::<
            allocator<AsyncCompilationResolver>,
            AsyncCompilationResolver,
            *mut v8_isolate::Isolate,
            Local<Context>,
            Local<PromiseResolver>,
            *mut *mut v8_isolate::Isolate,
            *mut Local<Context>,
            *mut Local<PromiseResolver>,
        >(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_async_compilation_resolver(this: *mut Self) {
        allocator_traits::<allocator<AsyncCompilationResolver>>::destroy_async_compilation_resolver(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver> {
    #[inline]
    pub unsafe fn construct_context(
        this: *mut Self,
        __a: allocator<AsyncInstantiateCompileResultResolver>,
        __args: *mut v8_isolate::Isolate,
        __args_3: Local<Context>,
        __args_4: Local<PromiseResolver>,
        __args_5: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE.0.0.slots
                as *const rt::Table;
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::construct_0_allocator_ref::<
            *mut v8_isolate::Isolate,
            Local<Context>,
            Local<PromiseResolver>,
            Local<Value>,
            *mut *mut v8_isolate::Isolate,
            *mut Local<Context>,
            *mut Local<PromiseResolver>,
            Local<Value>,
        >(
            allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_async_instantiate_compile_result_resolver(this: *mut Self) {
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::destroy_async_instantiate_compile_result_resolver(allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl SharedPtrEmplaceVtable<CodeCacheForTesting> {
    #[inline]
    pub unsafe fn construct_from_code_cache_for_testing(this: *mut Self, __a: allocator<CodeCacheForTesting>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CodeCacheForTesting>>::construct_allocator_ref(
            allocator::<CodeCacheForTesting> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<CppgcPlatformAdapter> {
    #[inline]
    pub unsafe fn construct_cppgc_platform_adapter(
        this: *mut Self,
        __a: allocator<CppgcPlatformAdapter>,
        __args: *mut Platform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CppgcPlatformAdapter>>::construct_allocator_ref_6::<
            CppgcPlatformAdapter,
            *mut Platform,
            false,
        >(
            allocator::<CppgcPlatformAdapter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<DefaultInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct_default_in_sandbox_allocator(
        this: *mut Self,
        __a: allocator<DefaultInSandboxAllocator>,
        __args: *mut Sandbox,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultInSandboxAllocator>>::construct_sandbox(
            allocator::<DefaultInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<Counters> {
    #[inline]
    pub unsafe fn construct_counters(this: *mut Self, __a: allocator<Counters>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_COUNTERS_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Counters>>::construct_allocator_ref_12::<Isolate>(
            allocator::<Counters> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<FutexManagedObjectWaitList> {
    #[inline]
    pub unsafe fn construct_from_futex_managed_object_wait_list(
        this: *mut Self,
        __a: allocator<FutexManagedObjectWaitList>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FutexManagedObjectWaitList>>::construct_allocator_ref(
            allocator::<FutexManagedObjectWaitList> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<IcuBreakIteratorWithText> {
    #[inline]
    pub unsafe fn construct_icu_break_iterator_with_text(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut UniquePtrBreakIterator,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_unique_ptr_move::<BreakIterator>(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn construct_break_iterator(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut Isolate,
        __args_3: *mut UniquePtrBreakIterator,
        __args_4: *mut DirectHandle<String>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_allocator_ref_14::<
            IcuBreakIteratorWithText,
            *mut Isolate,
            *mut UniquePtrBreakIterator,
            *mut DirectHandle<String>,
            *mut *mut Isolate,
            UniquePtrBreakIterator,
            *mut DirectHandle<String>,
        >(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl SharedPtrEmplaceVtable<OperationsBarrier> {
    #[inline]
    pub unsafe fn construct_from_operations_barrier(this: *mut Self, __a: allocator<OperationsBarrier>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<OperationsBarrier>>::construct_allocator_ref_3(
            allocator::<OperationsBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<WasmDispatchTableData> {
    #[inline]
    pub unsafe fn construct_from_wasm_dispatch_table_data(this: *mut Self, __a: allocator<WasmDispatchTableData>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmDispatchTableData>>::construct_allocator_ref(
            allocator::<WasmDispatchTableData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<OsrHelper> {
    #[inline]
    pub unsafe fn construct_osr_helper(
        this: *mut Self,
        __a: allocator<OsrHelper>,
        __args: *mut OptimizedCompilationInfo,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<OsrHelper>>::construct_osr_helper(
            allocator::<OsrHelper> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<Recorder> {
    #[inline]
    pub unsafe fn construct_from_recorder(this: *mut Self, __a: allocator<Recorder>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_RECORDER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Recorder>>::construct_allocator_ref_3(
            allocator::<Recorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<NativeModuleWireBytesStorage> {
    #[inline]
    pub unsafe fn construct_native_module_wire_bytes_storage(
        this: *mut Self,
        __a: allocator<NativeModuleWireBytesStorage>,
        __args: *mut SharedPtrU8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<NativeModuleWireBytesStorage>>::construct_native_module_wire_bytes_storage(
            allocator::<NativeModuleWireBytesStorage> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<SectionBuffer> {
    #[inline]
    pub unsafe fn construct_u8_ref(
        this: *mut Self,
        __a: allocator<SectionBuffer>,
        __args: u32,
        __args_3: u8,
        __args_4: usize,
        __args_5: ConstVector<u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<SectionBuffer>>::construct_0_ref::<
            allocator<SectionBuffer>,
            SectionBuffer,
            u32,
            u8,
            usize,
            ConstVector<u8>,
        >(
            allocator::<SectionBuffer> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_section_buffer(this: *mut Self) {
        allocator_traits::<allocator<SectionBuffer>>::destroy_section_buffer(
            allocator::<SectionBuffer> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<WasmModule> {
    #[inline]
    pub unsafe fn construct_from_wasm_module(this: *mut Self, __a: allocator<WasmModule>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmModule>>::construct_allocator_ref_2(
            allocator::<WasmModule> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<WasmModuleCoverageData> {
    #[inline]
    pub unsafe fn construct_wasm_module_coverage_data(
        this: *mut Self,
        __a: allocator<WasmModuleCoverageData>,
        __args: u32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmModuleCoverageData>>::construct_wasm_module_coverage_data(
            allocator::<WasmModuleCoverageData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl SharedPtrEmplaceVtable<DefaultForegroundTaskRunner> {
    #[inline]
    pub unsafe fn construct_fn(
        this: *mut Self,
        __a: allocator<DefaultForegroundTaskRunner>,
        __args: IdleTaskSupport,
        __args_3: Option<unsafe fn() -> f64>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::construct_fn(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_default_foreground_task_runner(this: *mut Self) {
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::destroy_default_foreground_task_runner(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner> {
    #[inline]
    pub unsafe fn construct_fn(
        this: *mut Self,
        __a: allocator<DefaultWorkerThreadsTaskRunner>,
        __args: i32,
        __args_3: Option<unsafe fn() -> f64>,
        __args_4: ThreadPriority,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::construct_ref_8::<
            allocator<DefaultWorkerThreadsTaskRunner>,
            DefaultWorkerThreadsTaskRunner,
            i32,
            Option<unsafe fn() -> f64>,
            ThreadPriority,
            *const i32,
            Option<unsafe fn() -> f64>,
            ThreadPriority,
        >(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_default_worker_threads_task_runner(this: *mut Self) {
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::destroy_default_worker_threads_task_runner(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<InjectedScript> {
    #[inline]
    pub unsafe fn construct_i32_ref(
        this: *mut Self,
        __a: allocator<InjectedScript>,
        __args: *mut InspectedContext,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<InjectedScript>>::construct_i32(
            allocator::<InjectedScript> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl SharedPtrEmplaceVtable<StackFrame> {
    #[inline]
    pub unsafe fn construct_i32_ref(
        this: *mut Self,
        __a: allocator<StackFrame>,
        __args: *mut String16,
        __args_3: i32,
        __args_4: *mut String16,
        __args_5: i32,
        __args_6: i32,
        __args_7: bool,
        __args_8: bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<StackFrame>>::construct_ref_0::<String16, *mut String16, i32, i32, bool, bool>(
            allocator::<StackFrame> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
            __args_7,
            __args_8,
        );
    }
}

impl SharedPtrEmplaceVtable<V8DebuggerBarrier> {
    #[inline]
    pub unsafe fn construct_i32_ref(
        this: *mut Self,
        __a: allocator<V8DebuggerBarrier>,
        __args: *mut V8InspectorClient,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<V8DebuggerBarrier>>::construct_i32(
            allocator::<V8DebuggerBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl SharedPtrEmplaceVtable<AsyncCallbacks> {
    #[inline]
    pub unsafe fn construct_from_async_callbacks(this: *mut Self, __a: allocator<AsyncCallbacks>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncCallbacks>>::construct_allocator_ref_3(
            allocator::<AsyncCallbacks> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<DefaultJobState> {
    #[inline]
    pub unsafe fn __on_zero_shared_default_job_state(this: *mut Self) {
        allocator_traits::<allocator<DefaultJobState>>::destroy_default_job_state(
            allocator::<DefaultJobState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_bool_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<bool>) {
    SharedPtrEmplaceVtable::<bool>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable_delete(p0: *mut SharedPtrEmplaceVtable<bool>) {
    SharedPtrEmplaceVtable::<bool>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<bool>) {
    SharedPtrEmplaceVtable::<bool>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<bool>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_bool_vtable___on_zero_shared_weak(p0: *mut SharedPtrEmplaceVtable<bool>) {
    SharedPtrEmplaceVtable::<bool>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_BOOL_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<bool>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<bool> {
            destroy: shared_ptr_emplace_bool_vtable_destroy,
            delete: shared_ptr_emplace_bool_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_bool_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_bool_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_bool_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<RelativeDateTimeFormatter>,
) {
    SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<RelativeDateTimeFormatter>,
) {
    SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<RelativeDateTimeFormatter>,
) {
    SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::__on_zero_shared_relative_date_time_formatter(p0)
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<RelativeDateTimeFormatter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<RelativeDateTimeFormatter>,
) {
    SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_RELATIVE_DATE_TIME_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<RelativeDateTimeFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<RelativeDateTimeFormatter> {
        destroy: shared_ptr_emplace_relative_date_time_formatter_vtable_destroy,
        delete: shared_ptr_emplace_relative_date_time_formatter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_relative_date_time_formatter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_relative_date_time_formatter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<LocalizedNumberFormatter>,
) {
    SharedPtrEmplaceVtable::<LocalizedNumberFormatter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<LocalizedNumberFormatter>,
) {
    SharedPtrEmplaceVtable::<LocalizedNumberFormatter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<LocalizedNumberFormatter>,
) {
    SharedPtrEmplaceVtable::<LocalizedNumberFormatter>::__on_zero_shared_localized_number_formatter(p0)
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<LocalizedNumberFormatter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<LocalizedNumberFormatter>,
) {
    SharedPtrEmplaceVtable::<LocalizedNumberFormatter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_LOCALIZED_NUMBER_FORMATTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<LocalizedNumberFormatter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<LocalizedNumberFormatter> {
        destroy: shared_ptr_emplace_localized_number_formatter_vtable_destroy,
        delete: shared_ptr_emplace_localized_number_formatter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_localized_number_formatter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_localized_number_formatter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_string_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<basic_string<i8>>) {
    SharedPtrEmplaceVtable::<basic_string<i8>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable_delete(p0: *mut SharedPtrEmplaceVtable<basic_string<i8>>) {
    SharedPtrEmplaceVtable::<basic_string<i8>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<basic_string<i8>>,
) {
    SharedPtrEmplaceVtable::<basic_string<i8>>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<basic_string<i8>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_string_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<basic_string<i8>>,
) {
    SharedPtrEmplaceVtable::<basic_string<i8>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_STRING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<basic_string<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<basic_string<i8>> {
            destroy: shared_ptr_emplace_string_vtable_destroy,
            delete: shared_ptr_emplace_string_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_string_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_string_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_string_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_u8_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<VectorWasmType>) {
    SharedPtrEmplaceVtable::<VectorWasmType>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_vtable_delete(p0: *mut SharedPtrEmplaceVtable<VectorWasmType>) {
    SharedPtrEmplaceVtable::<VectorWasmType>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_u8_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<VectorWasmType>) {
    SharedPtrEmplaceVtable::<VectorWasmType>::__on_zero_shared_u8(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<VectorWasmType>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_u8_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<VectorWasmType>,
) {
    SharedPtrEmplaceVtable::<VectorWasmType>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_U8_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<VectorWasmType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<VectorWasmType> {
            destroy: shared_ptr_emplace_u8_vtable_destroy,
            delete: shared_ptr_emplace_u8_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_u8_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_u8_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_u8_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorFlexibleExternalSourceStreamChunk>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorFlexibleExternalSourceStreamChunk>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorFlexibleExternalSourceStreamChunk>::__on_zero_shared_flexible_external_source_stream_chunk(p0)
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<VectorFlexibleExternalSourceStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorFlexibleExternalSourceStreamChunk>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FLEXIBLE_EXTERNAL_SOURCE_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<VectorFlexibleExternalSourceStreamChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<VectorFlexibleExternalSourceStreamChunk> {
        destroy: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_flexible_external_source_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk>::__on_zero_shared_3(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<VectorChunkedStreamChunk>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<VectorChunkedStreamChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<VectorChunkedStreamChunk> {
        destroy: shared_ptr_emplace_chunked_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_chunked_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_chunked_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_chunked_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk_2>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk_2>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk_2>::__on_zero_shared_3(p0)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<VectorChunkedStreamChunk_2>,
) {
    SharedPtrEmplaceVtable::<VectorChunkedStreamChunk_2>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CHUNKED_STREAM_CHUNK_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<VectorChunkedStreamChunk_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<VectorChunkedStreamChunk_2> {
        destroy: shared_ptr_emplace_chunked_stream_chunk_2_vtable_destroy,
        delete: shared_ptr_emplace_chunked_stream_chunk_2_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_chunked_stream_chunk_2_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_chunked_stream_chunk_2_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorUtf8ExternalStreamingStreamChunk>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorUtf8ExternalStreamingStreamChunk>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorUtf8ExternalStreamingStreamChunk>::__on_zero_shared_3(p0)
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<VectorUtf8ExternalStreamingStreamChunk>,
) {
    SharedPtrEmplaceVtable::<VectorUtf8ExternalStreamingStreamChunk>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_UTF8_EXTERNAL_STREAMING_STREAM_CHUNK_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<VectorUtf8ExternalStreamingStreamChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<VectorUtf8ExternalStreamingStreamChunk> {
        destroy: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_destroy,
        delete: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_utf8_external_streaming_stream_chunk_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_value_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<Global<Value>>) {
    SharedPtrEmplaceVtable::<Global<Value>>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable_delete(p0: *mut SharedPtrEmplaceVtable<Global<Value>>) {
    SharedPtrEmplaceVtable::<Global<Value>>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<Global<Value>>) {
    SharedPtrEmplaceVtable::<Global<Value>>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<Global<Value>>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_value_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<Global<Value>>,
) {
    SharedPtrEmplaceVtable::<Global<Value>>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_VALUE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<Global<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<Global<Value>> {
            destroy: shared_ptr_emplace_value_vtable_destroy,
            delete: shared_ptr_emplace_value_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_value_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_value_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_value_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<ImplResolver>) {
    SharedPtrEmplaceVtable::<ImplResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable_delete(p0: *mut SharedPtrEmplaceVtable<ImplResolver>) {
    SharedPtrEmplaceVtable::<ImplResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<ImplResolver>,
) {
    SharedPtrEmplaceVtable::<ImplResolver>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<ImplResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_impl_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<ImplResolver>,
) {
    SharedPtrEmplaceVtable::<ImplResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_IMPL_RESOLVER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<ImplResolver>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<ImplResolver> {
            destroy: shared_ptr_emplace_impl_resolver_vtable_destroy,
            delete: shared_ptr_emplace_impl_resolver_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_impl_resolver_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_impl_resolver_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<WasmStreaming>) {
    SharedPtrEmplaceVtable::<WasmStreaming>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable_delete(p0: *mut SharedPtrEmplaceVtable<WasmStreaming>) {
    SharedPtrEmplaceVtable::<WasmStreaming>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<WasmStreaming>,
) {
    SharedPtrEmplaceVtable::<WasmStreaming>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<WasmStreaming>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<WasmStreaming>,
) {
    SharedPtrEmplaceVtable::<WasmStreaming>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_STREAMING_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<WasmStreaming>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<WasmStreaming> {
            destroy: shared_ptr_emplace_wasm_streaming_vtable_destroy,
            delete: shared_ptr_emplace_wasm_streaming_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_wasm_streaming_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_wasm_streaming_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_u8_2_vtable_destroy(p0: *mut SharedPtrEmplaceU8) {
    SharedPtrEmplaceU8::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_2_vtable_delete(p0: *mut SharedPtrEmplaceU8) {
    SharedPtrEmplaceU8::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_u8_2_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceU8) {
    SharedPtrEmplaceU8::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_u8_2_vtable___get_deleter(
    p0: *const SharedPtrEmplaceU8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_u8_2_vtable___on_zero_shared_weak(p0: *mut SharedPtrEmplaceU8) {
    SharedPtrEmplaceU8::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_U8_2_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtableU8 {
            destroy: shared_ptr_emplace_u8_2_vtable_destroy,
            delete: shared_ptr_emplace_u8_2_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_u8_2_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_u8_2_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_u8_2_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<AsyncCompilationResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncCompilationResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<AsyncCompilationResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncCompilationResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<AsyncCompilationResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncCompilationResolver>::__on_zero_shared_async_compilation_resolver(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<AsyncCompilationResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<AsyncCompilationResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncCompilationResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_COMPILATION_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<AsyncCompilationResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<AsyncCompilationResolver> {
        destroy: shared_ptr_emplace_async_compilation_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_compilation_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_compilation_resolver_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_compilation_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncInstantiateCompileResultResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncInstantiateCompileResultResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncInstantiateCompileResultResolver>::__on_zero_shared_async_instantiate_compile_result_resolver(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<AsyncInstantiateCompileResultResolver>,
) {
    SharedPtrEmplaceVtable::<AsyncInstantiateCompileResultResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_INSTANTIATE_COMPILE_RESULT_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<AsyncInstantiateCompileResultResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<AsyncInstantiateCompileResultResolver> {
        destroy: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_destroy,
        delete: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___get_deleter,
        __on_zero_shared_weak:
            shared_ptr_emplace_async_instantiate_compile_result_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<CodeCacheForTesting>,
) {
    SharedPtrEmplaceVtable::<CodeCacheForTesting>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<CodeCacheForTesting>,
) {
    SharedPtrEmplaceVtable::<CodeCacheForTesting>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<CodeCacheForTesting>,
) {
    SharedPtrEmplaceVtable::<CodeCacheForTesting>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<CodeCacheForTesting>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<CodeCacheForTesting>,
) {
    SharedPtrEmplaceVtable::<CodeCacheForTesting>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CODE_CACHE_FOR_TESTING_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<CodeCacheForTesting>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<CodeCacheForTesting> {
        destroy: shared_ptr_emplace_code_cache_for_testing_vtable_destroy,
        delete: shared_ptr_emplace_code_cache_for_testing_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_code_cache_for_testing_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_code_cache_for_testing_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<CppgcPlatformAdapter>,
) {
    SharedPtrEmplaceVtable::<CppgcPlatformAdapter>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<CppgcPlatformAdapter>,
) {
    SharedPtrEmplaceVtable::<CppgcPlatformAdapter>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<CppgcPlatformAdapter>,
) {
    SharedPtrEmplaceVtable::<CppgcPlatformAdapter>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<CppgcPlatformAdapter>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<CppgcPlatformAdapter>,
) {
    SharedPtrEmplaceVtable::<CppgcPlatformAdapter>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CPPGC_PLATFORM_ADAPTER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<CppgcPlatformAdapter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<CppgcPlatformAdapter> {
        destroy: shared_ptr_emplace_cppgc_platform_adapter_vtable_destroy,
        delete: shared_ptr_emplace_cppgc_platform_adapter_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_cppgc_platform_adapter_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_cppgc_platform_adapter_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DefaultInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<DefaultInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<DefaultInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<DefaultInSandboxAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DefaultInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<DefaultInSandboxAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DefaultInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DefaultInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<DefaultInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DefaultInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DefaultInSandboxAllocator> {
        destroy: shared_ptr_emplace_default_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_default_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_counters_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<Counters>) {
    SharedPtrEmplaceVtable::<Counters>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable_delete(p0: *mut SharedPtrEmplaceVtable<Counters>) {
    SharedPtrEmplaceVtable::<Counters>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<Counters>) {
    SharedPtrEmplaceVtable::<Counters>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<Counters>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_counters_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<Counters>,
) {
    SharedPtrEmplaceVtable::<Counters>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_COUNTERS_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<Counters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<Counters> {
            destroy: shared_ptr_emplace_counters_vtable_destroy,
            delete: shared_ptr_emplace_counters_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_counters_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_counters_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_counters_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<FutexManagedObjectWaitList>,
) {
    SharedPtrEmplaceVtable::<FutexManagedObjectWaitList>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<FutexManagedObjectWaitList>,
) {
    SharedPtrEmplaceVtable::<FutexManagedObjectWaitList>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<FutexManagedObjectWaitList>,
) {
    SharedPtrEmplaceVtable::<FutexManagedObjectWaitList>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<FutexManagedObjectWaitList>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<FutexManagedObjectWaitList>,
) {
    SharedPtrEmplaceVtable::<FutexManagedObjectWaitList>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_FUTEX_MANAGED_OBJECT_WAIT_LIST_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<FutexManagedObjectWaitList>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<FutexManagedObjectWaitList> {
        destroy: shared_ptr_emplace_futex_managed_object_wait_list_vtable_destroy,
        delete: shared_ptr_emplace_futex_managed_object_wait_list_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_futex_managed_object_wait_list_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_futex_managed_object_wait_list_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<IcuBreakIteratorWithText>,
) {
    SharedPtrEmplaceVtable::<IcuBreakIteratorWithText>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<IcuBreakIteratorWithText>,
) {
    SharedPtrEmplaceVtable::<IcuBreakIteratorWithText>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<IcuBreakIteratorWithText>,
) {
    SharedPtrEmplaceVtable::<IcuBreakIteratorWithText>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<IcuBreakIteratorWithText>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<IcuBreakIteratorWithText>,
) {
    SharedPtrEmplaceVtable::<IcuBreakIteratorWithText>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ICU_BREAK_ITERATOR_WITH_TEXT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<IcuBreakIteratorWithText>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<IcuBreakIteratorWithText> {
        destroy: shared_ptr_emplace_icu_break_iterator_with_text_vtable_destroy,
        delete: shared_ptr_emplace_icu_break_iterator_with_text_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_icu_break_iterator_with_text_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_icu_break_iterator_with_text_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<OperationsBarrier>,
) {
    SharedPtrEmplaceVtable::<OperationsBarrier>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<OperationsBarrier>,
) {
    SharedPtrEmplaceVtable::<OperationsBarrier>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<OperationsBarrier>,
) {
    SharedPtrEmplaceVtable::<OperationsBarrier>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<OperationsBarrier>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_operations_barrier_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<OperationsBarrier>,
) {
    SharedPtrEmplaceVtable::<OperationsBarrier>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_OPERATIONS_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<OperationsBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<OperationsBarrier> {
        destroy: shared_ptr_emplace_operations_barrier_vtable_destroy,
        delete: shared_ptr_emplace_operations_barrier_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_operations_barrier_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_operations_barrier_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_operations_barrier_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<WasmDispatchTableData>,
) {
    SharedPtrEmplaceVtable::<WasmDispatchTableData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<WasmDispatchTableData>,
) {
    SharedPtrEmplaceVtable::<WasmDispatchTableData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<WasmDispatchTableData>,
) {
    SharedPtrEmplaceVtable::<WasmDispatchTableData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<WasmDispatchTableData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<WasmDispatchTableData>,
) {
    SharedPtrEmplaceVtable::<WasmDispatchTableData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_DISPATCH_TABLE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<WasmDispatchTableData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<WasmDispatchTableData> {
        destroy: shared_ptr_emplace_wasm_dispatch_table_data_vtable_destroy,
        delete: shared_ptr_emplace_wasm_dispatch_table_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_dispatch_table_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_dispatch_table_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<OsrHelper>) {
    SharedPtrEmplaceVtable::<OsrHelper>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable_delete(p0: *mut SharedPtrEmplaceVtable<OsrHelper>) {
    SharedPtrEmplaceVtable::<OsrHelper>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<OsrHelper>) {
    SharedPtrEmplaceVtable::<OsrHelper>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<OsrHelper>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_osr_helper_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<OsrHelper>,
) {
    SharedPtrEmplaceVtable::<OsrHelper>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_OSR_HELPER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<OsrHelper>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<OsrHelper> {
            destroy: shared_ptr_emplace_osr_helper_vtable_destroy,
            delete: shared_ptr_emplace_osr_helper_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_osr_helper_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_osr_helper_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_osr_helper_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<Recorder>) {
    SharedPtrEmplaceVtable::<Recorder>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable_delete(p0: *mut SharedPtrEmplaceVtable<Recorder>) {
    SharedPtrEmplaceVtable::<Recorder>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<Recorder>) {
    SharedPtrEmplaceVtable::<Recorder>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<Recorder>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_recorder_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<Recorder>,
) {
    SharedPtrEmplaceVtable::<Recorder>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_RECORDER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<Recorder>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<Recorder> {
            destroy: shared_ptr_emplace_recorder_vtable_destroy,
            delete: shared_ptr_emplace_recorder_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_recorder_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_recorder_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_recorder_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>,
) {
    SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>,
) {
    SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>,
) {
    SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<NativeModuleWireBytesStorage>,
) {
    SharedPtrEmplaceVtable::<NativeModuleWireBytesStorage>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_NATIVE_MODULE_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<NativeModuleWireBytesStorage>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<NativeModuleWireBytesStorage> {
        destroy: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_destroy,
        delete: shared_ptr_emplace_native_module_wire_bytes_storage_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_native_module_wire_bytes_storage_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<SectionBuffer>) {
    SharedPtrEmplaceVtable::<SectionBuffer>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable_delete(p0: *mut SharedPtrEmplaceVtable<SectionBuffer>) {
    SharedPtrEmplaceVtable::<SectionBuffer>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<SectionBuffer>,
) {
    SharedPtrEmplaceVtable::<SectionBuffer>::__on_zero_shared_section_buffer(p0)
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<SectionBuffer>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_section_buffer_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<SectionBuffer>,
) {
    SharedPtrEmplaceVtable::<SectionBuffer>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_SECTION_BUFFER_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<SectionBuffer>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<SectionBuffer> {
            destroy: shared_ptr_emplace_section_buffer_vtable_destroy,
            delete: shared_ptr_emplace_section_buffer_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_section_buffer_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_section_buffer_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_section_buffer_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<WasmModule>) {
    SharedPtrEmplaceVtable::<WasmModule>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable_delete(p0: *mut SharedPtrEmplaceVtable<WasmModule>) {
    SharedPtrEmplaceVtable::<WasmModule>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<WasmModule>,
) {
    SharedPtrEmplaceVtable::<WasmModule>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<WasmModule>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<WasmModule>,
) {
    SharedPtrEmplaceVtable::<WasmModule>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<WasmModule>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<WasmModule> {
            destroy: shared_ptr_emplace_wasm_module_vtable_destroy,
            delete: shared_ptr_emplace_wasm_module_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_wasm_module_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_wasm_module_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_wasm_module_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<WasmModuleCoverageData>,
) {
    SharedPtrEmplaceVtable::<WasmModuleCoverageData>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<WasmModuleCoverageData>,
) {
    SharedPtrEmplaceVtable::<WasmModuleCoverageData>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<WasmModuleCoverageData>,
) {
    SharedPtrEmplaceVtable::<WasmModuleCoverageData>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<WasmModuleCoverageData>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<WasmModuleCoverageData>,
) {
    SharedPtrEmplaceVtable::<WasmModuleCoverageData>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_MODULE_COVERAGE_DATA_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<WasmModuleCoverageData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<WasmModuleCoverageData> {
        destroy: shared_ptr_emplace_wasm_module_coverage_data_vtable_destroy,
        delete: shared_ptr_emplace_wasm_module_coverage_data_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_module_coverage_data_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_module_coverage_data_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<WasmWrapperHandle>,
) {
    SharedPtrEmplaceVtable::<WasmWrapperHandle>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<WasmWrapperHandle>,
) {
    SharedPtrEmplaceVtable::<WasmWrapperHandle>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<WasmWrapperHandle>,
) {
    SharedPtrEmplaceVtable::<WasmWrapperHandle>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<WasmWrapperHandle>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<WasmWrapperHandle>,
) {
    SharedPtrEmplaceVtable::<WasmWrapperHandle>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_WASM_WRAPPER_HANDLE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<WasmWrapperHandle>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<WasmWrapperHandle> {
        destroy: shared_ptr_emplace_wasm_wrapper_handle_vtable_destroy,
        delete: shared_ptr_emplace_wasm_wrapper_handle_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_wasm_wrapper_handle_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_wasm_wrapper_handle_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner>::__on_zero_shared_default_foreground_task_runner(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DefaultForegroundTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DefaultForegroundTaskRunner> {
        destroy: shared_ptr_emplace_default_foreground_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_foreground_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_foreground_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DefaultJobState>,
) {
    SharedPtrEmplaceVtable::<DefaultJobState>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<DefaultJobState>,
) {
    SharedPtrEmplaceVtable::<DefaultJobState>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DefaultJobState>,
) {
    SharedPtrEmplaceVtable::<DefaultJobState>::__on_zero_shared_default_job_state(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DefaultJobState>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_job_state_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DefaultJobState>,
) {
    SharedPtrEmplaceVtable::<DefaultJobState>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_JOB_STATE_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DefaultJobState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DefaultJobState> {
        destroy: shared_ptr_emplace_default_job_state_vtable_destroy,
        delete: shared_ptr_emplace_default_job_state_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_job_state_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_job_state_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_job_state_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner>::__on_zero_shared_default_worker_threads_task_runner(p0)
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>,
) {
    SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DefaultWorkerThreadsTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DefaultWorkerThreadsTaskRunner> {
        destroy: shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<InjectedScript>,
) {
    SharedPtrEmplaceVtable::<InjectedScript>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable_delete(p0: *mut SharedPtrEmplaceVtable<InjectedScript>) {
    SharedPtrEmplaceVtable::<InjectedScript>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<InjectedScript>,
) {
    SharedPtrEmplaceVtable::<InjectedScript>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<InjectedScript>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_injected_script_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<InjectedScript>,
) {
    SharedPtrEmplaceVtable::<InjectedScript>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_INJECTED_SCRIPT_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<InjectedScript>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<InjectedScript> {
        destroy: shared_ptr_emplace_injected_script_vtable_destroy,
        delete: shared_ptr_emplace_injected_script_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_injected_script_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_injected_script_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_injected_script_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<StackFrame>) {
    SharedPtrEmplaceVtable::<StackFrame>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable_delete(p0: *mut SharedPtrEmplaceVtable<StackFrame>) {
    SharedPtrEmplaceVtable::<StackFrame>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<StackFrame>,
) {
    SharedPtrEmplaceVtable::<StackFrame>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<StackFrame>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_stack_frame_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<StackFrame>,
) {
    SharedPtrEmplaceVtable::<StackFrame>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_STACK_FRAME_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<StackFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<StackFrame> {
            destroy: shared_ptr_emplace_stack_frame_vtable_destroy,
            delete: shared_ptr_emplace_stack_frame_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_stack_frame_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_stack_frame_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_stack_frame_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<V8DebuggerBarrier>,
) {
    SharedPtrEmplaceVtable::<V8DebuggerBarrier>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<V8DebuggerBarrier>,
) {
    SharedPtrEmplaceVtable::<V8DebuggerBarrier>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<V8DebuggerBarrier>,
) {
    SharedPtrEmplaceVtable::<V8DebuggerBarrier>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<V8DebuggerBarrier>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<V8DebuggerBarrier>,
) {
    SharedPtrEmplaceVtable::<V8DebuggerBarrier>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_V8_DEBUGGER_BARRIER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<V8DebuggerBarrier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<V8DebuggerBarrier> {
        destroy: shared_ptr_emplace_v8_debugger_barrier_vtable_destroy,
        delete: shared_ptr_emplace_v8_debugger_barrier_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_v8_debugger_barrier_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_v8_debugger_barrier_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<AsyncCallbacks>,
) {
    SharedPtrEmplaceVtable::<AsyncCallbacks>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable_delete(p0: *mut SharedPtrEmplaceVtable<AsyncCallbacks>) {
    SharedPtrEmplaceVtable::<AsyncCallbacks>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<AsyncCallbacks>,
) {
    SharedPtrEmplaceVtable::<AsyncCallbacks>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<AsyncCallbacks>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_async_callbacks_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<AsyncCallbacks>,
) {
    SharedPtrEmplaceVtable::<AsyncCallbacks>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_ASYNC_CALLBACKS_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<AsyncCallbacks>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<AsyncCallbacks> {
        destroy: shared_ptr_emplace_async_callbacks_vtable_destroy,
        delete: shared_ptr_emplace_async_callbacks_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_async_callbacks_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_async_callbacks_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_async_callbacks_vtable___on_zero_shared_weak,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPtrSharedPtrDefaultDeleteFastApiData {
    pub _empty: u8,
}

impl shared_ptr<UMemory> {
    #[inline]
    pub unsafe fn from_shared_ptr_move_localized_number_formatter(
        __r: *mut shared_ptr<LocalizedNumberFormatter>,
    ) -> Self {
        let this = Self {
            __ptr: if (*__r).__ptr.is_null() {
                std::ptr::null_mut::<UMemory>()
            } else {
                ((*__r).__ptr as *mut u8).add(offset_of!(LocalizedNumberFormatter, f_compiled)) as *mut UMemory
            },
            __cntrl: (*__r).__cntrl,
            _of: std::marker::PhantomData,
        };
        (*__r).__ptr = std::ptr::null_mut::<LocalizedNumberFormatter>();
        (*__r).__cntrl = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl SharedPtrI8 {
    #[inline]
    pub unsafe fn from_unique_ptr_i8(__r: *mut UniquePtrI8Array) -> Self {
        let mut this = Self {
            __ptr: (*__r).get(),
            __cntrl: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl = if !this.__ptr.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<SharedPtrPointerI8Ptr>()) as *mut SharedPtrPointerI8Ptr,
                SharedPtrPointerI8Ptr::new(
                    (*__r).get(),
                    *UniquePtrI8Array::get_deleter(__r),
                    rt::zeroed!(allocator<[i8; 0]>),
                ),
            )
        } else {
            std::ptr::null_mut::<SharedPtrPointerI8Ptr>()
        } as *mut __shared_weak_count;
        UniquePtrI8Array::release(__r);
        this
    }
}

impl shared_ptr<PageAllocator> {
    #[inline]
    pub unsafe fn assign_unique_ptr_virtual_address_space_page_allocator(
        this: *mut Self,
        __r: *mut UniquePtrVirtualAddressSpacePageAllocator,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::from_unique_ptr_3::<VirtualAddressSpacePageAllocator>(__r)).0, this);
        this
    }
}

impl SharedPtrFastApiData {
    #[inline]
    pub unsafe fn index(self, __i: isize) -> *mut FastApiData { self.__ptr.offset(__i) }
}

impl shared_ptr<DefaultJobState> {
    #[inline]
    pub unsafe fn __create_with_control_block_default_job_state(
        __p: *mut DefaultJobState,
        __cntrl: *mut SharedPtrEmplaceVtable<DefaultJobState>,
    ) -> Self {
        let mut r = Self::new();
        let _r = rt::guard(&raw mut r);
        r.__ptr = __p;
        r.__cntrl = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this(
            &raw mut r,
            if r.__ptr.is_null() {
                std::ptr::null_mut::<enable_shared_from_this<DefaultJobState>>()
            } else {
                &raw mut (*r.__ptr).base
            },
            r.__ptr,
        );
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_relative_date_time_formatter(
    __alloc: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter> {
    rt::object!(guard = AllocationGuardRelativeDateTimeFormatter::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::construct_number_format(
        AllocationGuardRelativeDateTimeFormatter::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
    );
    let control_block = AllocationGuardRelativeDateTimeFormatter::__release_ptr(guard);
    <shared_ptr<RelativeDateTimeFormatter>>::__create_with_control_block(
        SharedPtrEmplaceVtable::<RelativeDateTimeFormatter>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_counters(
    __alloc: allocator<Counters>,
    __args: *mut Isolate,
) -> shared_ptr<Counters> {
    rt::object!(guard = AllocationGuardCounters::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<Counters>::construct_counters(AllocationGuardCounters::__get(guard), __alloc, __args);
    let control_block = AllocationGuardCounters::__release_ptr(guard);
    <shared_ptr<Counters>>::__create_with_control_block_2(
        SharedPtrEmplaceVtable::<Counters>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_recorder(__alloc: allocator<Recorder>) -> shared_ptr<Recorder> {
    rt::object!(guard = AllocationGuardRecorder::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<Recorder>::construct_from_recorder(AllocationGuardRecorder::__get(guard), __alloc);
    let control_block = AllocationGuardRecorder::__release_ptr(guard);
    <shared_ptr<Recorder>>::__create_with_control_block_2(
        SharedPtrEmplaceVtable::<Recorder>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_stack_frame(
    __alloc: allocator<StackFrame>,
    __args: *mut String16,
    __args_3: i32,
    __args_4: *mut String16,
    __args_5: i32,
    __args_6: i32,
    __args_7: bool,
    __args_8: bool,
) -> shared_ptr<StackFrame> {
    rt::object!(guard = AllocationGuardStackFrame::construct_allocator_2(__alloc, 1));
    SharedPtrEmplaceVtable::<StackFrame>::construct_i32_ref(
        AllocationGuardStackFrame::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
    let control_block = AllocationGuardStackFrame::__release_ptr(guard);
    <shared_ptr<StackFrame>>::__create_with_control_block(
        SharedPtrEmplaceVtable::<StackFrame>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_relative_date_time_formatter(
    __a: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter> {
    __allocate_shared_impl_relative_date_time_formatter(__a, __args, __args_3, __args_4, __args_5, __args_6)
}

pub unsafe fn allocate_shared_counters(__a: allocator<Counters>, __args: *mut Isolate) -> shared_ptr<Counters> {
    __allocate_shared_impl_counters(__a, __args)
}

pub unsafe fn allocate_shared_recorder(__a: allocator<Recorder>) -> shared_ptr<Recorder> {
    __allocate_shared_impl_recorder(__a)
}

pub unsafe fn allocate_shared_stack_frame(
    __a: allocator<StackFrame>,
    __args: *mut String16,
    __args_3: i32,
    __args_4: *mut String16,
    __args_5: i32,
    __args_6: i32,
    __args_7: bool,
    __args_8: bool,
) -> shared_ptr<StackFrame> {
    __allocate_shared_impl_stack_frame(__a, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

pub unsafe fn make_shared_relative_date_time_formatter(
    __args: *mut Locale,
    __args_2: *mut NumberFormat,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter> {
    allocate_shared_relative_date_time_formatter(
        rt::zeroed!(allocator<RelativeDateTimeFormatter>),
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
    )
}

pub unsafe fn make_shared_counters(__args: *mut Isolate) -> shared_ptr<Counters> {
    allocate_shared_counters(rt::zeroed!(allocator<Counters>), __args)
}

pub unsafe fn make_shared_recorder() -> shared_ptr<Recorder> {
    allocate_shared_recorder(rt::zeroed!(allocator<Recorder>))
}

pub unsafe fn make_shared_stack_frame(
    __args: *mut String16,
    __args_2: i32,
    __args_3: *mut String16,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame> {
    allocate_shared_stack_frame(
        rt::zeroed!(allocator<StackFrame>),
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
        __args_7,
    )
}

// LWG-2996
// We don't backport because it is an evolutionary change.

pub unsafe fn static_pointer_cast(__r: *mut shared_ptr<UMemory>) -> shared_ptr<LocalizedNumberFormatter> {
    let p = (*__r).get();
    <shared_ptr<LocalizedNumberFormatter>>::with_r_u_memory(
        __r,
        if p.is_null() {
            std::ptr::null_mut::<LocalizedNumberFormatter>()
        } else {
            (p as *mut u8).sub(size_of::<NumberFormatterSettings<LocalizedNumberFormatter>>())
                as *mut LocalizedNumberFormatter
        },
    )
}

impl weak_ptr<EvaluateCallback> {
    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl.is_null() { __shared_weak_count::use_count(self.__cntrl) } else { 0 }
    }
}

pub unsafe fn atomic_load(__p: *const SharedPtrU8) -> SharedPtrU8 {
    let m = __get_sp_mut(__p as *const rt::c_void);
    lock_3(m);
    let mut q = SharedPtrU8::new_copy(*__p);
    let _q = rt::guard(&raw mut q);
    unlock_2(m);
    core::mem::forget(_q);
    q
}

pub unsafe fn atomic_store(__p: *mut SharedPtrU8, mut __r: SharedPtrU8) {
    let _r = rt::guard(&raw mut __r);
    let m = __get_sp_mut(__p as *const rt::c_void);
    lock_3(m);
    SharedPtrU8::swap(__p, &raw mut __r);
    unlock_2(m);
}

impl __temp_value<u8> {
    #[inline]
    pub unsafe fn construct_u8(this: *mut Self, __alloc: *mut allocator<u8>, __args: u16) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<u8>>::construct_u8_2(*(*this).__a, Self::__addr(this), __args);
    }
}

impl rt::Destroy for __temp_value<PairU8SpanDomainDispatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<PairU8SpanDomainDispatcher>) {
        __temp_value::<PairU8SpanDomainDispatcher>::destroy(this)
    }
}

impl rt::Destroy for __temp_value<UniquePtrV8InspectorSessionInspectable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<UniquePtrV8InspectorSessionInspectable>) {
        __temp_value::<UniquePtrV8InspectorSessionInspectable>::destroy(this)
    }
}

impl rt::Destroy for __temp_value<CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<CachedDebuggingCode>) {
        __temp_value::<CachedDebuggingCode>::destroy(this)
    }
}

// uninitialized_value_construct_n

#[inline]
pub unsafe fn __uninitialized_value_construct_n(
    mut __first: *mut ThreadedListBaseLessEqualConstraint,
    mut __n: usize,
) -> *mut ThreadedListBaseLessEqualConstraint {
    let mut idx = __first;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<UninitializedValueConstructNClosure<ThreadedListBaseLessEqualConstraint>>
    );
    __make_exception_guard::<
        __exception_guard_noexceptions<UninitializedValueConstructNClosure<ThreadedListBaseLessEqualConstraint>>,
        UninitializedValueConstructNClosure<ThreadedListBaseLessEqualConstraint>,
    >(
        &raw mut guard,
        UninitializedValueConstructNClosure::<ThreadedListBaseLessEqualConstraint> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        ThreadedListBaseLessEqualConstraint::construct(idx);
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<UninitializedValueConstructNClosure<ThreadedListBaseLessEqualConstraint>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn uninitialized_value_construct_n(
    __first: *mut ThreadedListBaseLessEqualConstraint,
    __n: usize,
) -> *mut ThreadedListBaseLessEqualConstraint {
    __uninitialized_value_construct_n(__first, __n)
}

// uninitialized_move

#[inline]
pub unsafe fn __uninitialized_move(
    mut __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    mut __ofirst: *mut TranslatedFrame,
    __stop_moving: __always_false,
    __iter_move: UninitializedMoveClosurePtr<*mut TranslatedFrame, *mut TranslatedFrame>,
) -> __in_out_result<*mut TranslatedFrame, *mut TranslatedFrame> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(ExceptionGuardNoexceptionsUninitializedMoveClosure_61);
    __make_exception_guard::<
        ExceptionGuardNoexceptionsUninitializedMoveClosure_61,
        UninitializedMoveClosure<TranslatedFrame, *mut TranslatedFrame>,
    >(
        &raw mut guard,
        UninitializedMoveClosure::<TranslatedFrame, *mut TranslatedFrame> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<TranslatedFrame>(&raw mut idx) {
        TranslatedFrame::construct_move(
            idx,
            UninitializedMoveClosurePtr::<*mut TranslatedFrame, *mut TranslatedFrame>::call(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    ExceptionGuardNoexceptionsUninitializedMoveClosure_61::__complete(&raw mut guard);
    __in_out_result::<*mut TranslatedFrame, *mut TranslatedFrame> { __in: __ifirst, __out: idx }
}

#[inline]
pub unsafe fn uninitialized_move(
    __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    __ofirst: *mut TranslatedFrame,
) -> *mut TranslatedFrame {
    let iter_move = UninitializedMoveClosurePtr::<*mut TranslatedFrame, *mut TranslatedFrame> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result = __uninitialized_move(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_i8_u16(
    __alloc: *mut allocator<u16>,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU16>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU16>,
        AllocatorDestroyRangeReverseU16,
    >(&raw mut guard, AllocatorDestroyRangeReverseU16::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_u16_2(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU16>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_str_u16(
    __alloc: *mut allocator<u16>,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU16>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU16>,
        AllocatorDestroyRangeReverseU16,
    >(&raw mut guard, AllocatorDestroyRangeReverseU16::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_u16_2(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU16>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_unicode_string(
    __alloc: *mut allocator<UnicodeString>,
    mut __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    mut __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseUnicodeString>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseUnicodeString>,
        AllocatorDestroyRangeReverseUnicodeString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseUnicodeString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseUnicodeString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_i32(
    __alloc: *mut allocator<i32>,
    mut __first1: TreeConstIteratorI32,
    __last1: TreeConstIteratorI32,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseI32>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseI32>,
        AllocatorDestroyRangeReverseI32,
    >(&raw mut guard, AllocatorDestroyRangeReverseI32::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(__first1, __last1) {
        allocator_traits::<allocator<i32>>::construct_ref_3::<allocator<i32>, i32>(
            *__alloc,
            __first2,
            *TreeConstIteratorI32::deref::<i32>(&raw const __first1),
        );
        TreeConstIteratorI32::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseI32>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseStringBasicString>,
        AllocatorDestroyRangeReverseStringBasicString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringBasicString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        AllocatorTraitsStringBasicString::construct_string_string::<*const basic_string<i8>>(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseStringBasicString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_i8_u8(
    __alloc: *mut allocator<u8>,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>,
        AllocatorDestroyRangeReverseU8,
    >(&raw mut guard, AllocatorDestroyRangeReverseU8::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_str_u8(
    __alloc: *mut allocator<u8>,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>,
        AllocatorDestroyRangeReverseU8,
    >(&raw mut guard, AllocatorDestroyRangeReverseU8::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_u16(
    __alloc: *mut allocator<u8>,
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>);
    __make_exception_guard::<
        __exception_guard_noexceptions<AllocatorDestroyRangeReverseU8>,
        AllocatorDestroyRangeReverseU8,
    >(&raw mut guard, AllocatorDestroyRangeReverseU8::new(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8_2(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<AllocatorDestroyRangeReverseU8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_wasm_compilation_unit(
    p1: allocator<WasmCompilationUnit>,
    __first1: *mut WasmCompilationUnit,
    __last1: *mut WasmCompilationUnit,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    copy_ptr_ptr_3::<WasmCompilationUnit, 7>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_u16(
    __alloc: *mut allocator<u16>,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __unwrap_range::<*const i8, pair<*const i8, *const i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_str_u16(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut u16>(__first2),
    );
    __rewrap_iter::<*mut u16, *mut u16, __unwrap_iter_impl<*mut u16>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_unicode_string(
    __alloc: *mut allocator<UnicodeString>,
    __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let unwrapped_range =
        __unwrap_range::<*const UnicodeString, pair<*const UnicodeString, *const UnicodeString>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_unicode_string(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut UnicodeString>(__first2),
    );
    __rewrap_iter::<*mut UnicodeString, *mut UnicodeString, __unwrap_iter_impl<*mut UnicodeString>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_u8(
    __alloc: *mut allocator<u8>,
    __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range =
        __unwrap_range_2::<__wrap_iter<*const u16>, *const u16, __unwrap_iter_impl<__wrap_iter<*const u16>>>(
            __first1, __last1,
        );
    let result = __uninitialized_allocator_copy_impl_u16(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut u8>(__first2),
    );
    __rewrap_iter::<*mut u8, *mut u8, __unwrap_iter_impl<*mut u8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_wasm_compilation_unit(
    __alloc: allocator<WasmCompilationUnit>,
    __first1: __wrap_iter<*mut WasmCompilationUnit>,
    __last1: __wrap_iter<*mut WasmCompilationUnit>,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    let unwrapped_range = __unwrap_range_2::<
        __wrap_iter<*mut WasmCompilationUnit>,
        *mut WasmCompilationUnit,
        __unwrap_iter_impl<__wrap_iter<*mut WasmCompilationUnit>>,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_wasm_compilation_unit(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut WasmCompilationUnit>(__first2),
    );
    __rewrap_iter::<*mut WasmCompilationUnit, *mut WasmCompilationUnit, __unwrap_iter_impl<*mut WasmCompilationUnit>>(
        __first2, result,
    )
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_locale(
    __alloc: *mut allocator<Locale>,
    __first: *mut Locale,
    __last: *mut Locale,
    mut __result: *mut Locale,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseLocale>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseLocale>,
            AllocatorDestroyRangeReverseLocale,
        >(
            &raw mut guard, AllocatorDestroyRangeReverseLocale::new(__alloc, &raw mut destruct_first, &raw mut __result)
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Locale>>::construct_locale_locale_move(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseLocale>::__complete(&raw mut guard);
        __allocator_destroy_locale(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_unicode_string(
    __alloc: *mut allocator<UnicodeString>,
    __first: *mut UnicodeString,
    __last: *mut UnicodeString,
    mut __result: *mut UnicodeString,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseUnicodeString>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseUnicodeString>,
            AllocatorDestroyRangeReverseUnicodeString,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseUnicodeString::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnicodeString>>::construct_unicode_string_unicode_string_move(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseUnicodeString>::__complete(&raw mut guard);
        __allocator_destroy_unicode_string(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_context(
    __alloc: *mut allocator<PairContextGlobalStr>,
    __first: *mut PairContextGlobalStr,
    __last: *mut PairContextGlobalStr,
    mut __result: *mut PairContextGlobalStr,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseContextGlobalPair>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseContextGlobalPair>,
            AllocatorDestroyRangeReverseContextGlobalPair,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseContextGlobalPair::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PairContextGlobalStr>>::construct_ref_4::<
                allocator<PairContextGlobalStr>,
                PairContextGlobalStr,
                *mut PairContextGlobalStr,
                0,
                0,
            >(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseContextGlobalPair>::__complete(&raw mut guard);
        __allocator_destroy_context(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_string16(
    __alloc: *mut AllocatorString16PairDictionaryValue,
    __first: *mut pair<String16, UniquePtrDictionaryValue>,
    __last: *mut pair<String16, UniquePtrDictionaryValue>,
    mut __result: *mut pair<String16, UniquePtrDictionaryValue>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseString16Pair>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseString16Pair>,
            AllocatorDestroyRangeReverseString16Pair,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseString16Pair::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<AllocatorString16PairDictionaryValue>::construct_pair_move_pair_allocator_ref(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseString16Pair>::__complete(&raw mut guard);
        __allocator_destroy_pair_ptr::<String16, UniquePtrDictionaryValue>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_heap_object(
    __alloc: *mut allocator<UnorderedMapMap>,
    __first: *mut UnorderedMapMap,
    __last: *mut UnorderedMapMap,
    mut __result: *mut UnorderedMapMap,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseHeapObject>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseHeapObject>,
            AllocatorDestroyRangeReverseHeapObject,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseHeapObject::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnorderedMapMap>>::construct_heap_object(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseHeapObject>::__complete(&raw mut guard);
        __allocator_destroy_heap_object(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_i8(
    __alloc: *mut allocator<UniqueArray<i8>>,
    __first: *mut UniqueArray<i8>,
    __last: *mut UniqueArray<i8>,
    mut __result: *mut UniqueArray<i8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseI8UniqueArray>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseI8UniqueArray>,
            AllocatorDestroyRangeReverseI8UniqueArray,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseI8UniqueArray::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            AllocatorTraitsI8UniqueArray::construct_unique_array_move(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseI8UniqueArray>::__complete(&raw mut guard);
        __allocator_destroy::<UniqueArray<i8>, ()>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_pattern_data(
    __alloc: *mut allocator<PatternData>,
    __first: *mut PatternData,
    __last: *mut PatternData,
    mut __result: *mut PatternData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReversePatternData>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReversePatternData>,
            AllocatorDestroyRangeReversePatternData,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReversePatternData::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternData>>::construct_allocator_ref_7(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReversePatternData>::__complete(&raw mut guard);
        __allocator_destroy_pattern_data(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_pattern_item(
    __alloc: *mut allocator<PatternItem>,
    __first: *mut PatternItem,
    __last: *mut PatternItem,
    mut __result: *mut PatternItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReversePatternItem>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReversePatternItem>,
            AllocatorDestroyRangeReversePatternItem,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReversePatternItem::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternItem>>::construct_allocator_ref_7(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReversePatternItem>::__complete(&raw mut guard);
        __allocator_destroy_pattern_item(__alloc, __first, __last);
    }
}

impl default_delete<BasicTimeZone> {
    #[inline]
    pub unsafe fn call_basic_time_zone(self, __ptr: *const BasicTimeZone) {
        if !(__ptr as *mut BasicTimeZone).is_null() {
            ((**(__ptr as *const *const BasicTimeZoneVtable)).delete)(__ptr as *mut BasicTimeZone);
        }
    }
}

impl default_delete<RegisterConfiguration> {
    #[inline]
    pub unsafe fn call_register_configuration_const(self, __ptr: *const RegisterConfiguration) {
        if !(__ptr as *mut RegisterConfiguration).is_null() {
            ((**(__ptr as *const *const RegisterConfigurationVtable)).delete)(__ptr as *mut RegisterConfiguration);
        }
    }
}

impl default_delete<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call_custom_space_base(self, __ptr: *mut CustomSpaceBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<heap::Heap> {
    #[inline]
    pub unsafe fn call_heap(self, __ptr: *mut heap::Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Visitor> {
    #[inline]
    pub unsafe fn call_visitor(self, __ptr: *mut Visitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call_concurrent_marking_task(self, __ptr: *mut ConcurrentMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call_concurrent_sweep_task(self, __ptr: *mut ConcurrentSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FreeHandlerBase> {
    #[inline]
    pub unsafe fn call_free_handler_base(self, __ptr: *mut FreeHandlerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FreeHandlerBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VerificationVisitor> {
    #[inline]
    pub unsafe fn call_verification_visitor(self, __ptr: *mut VerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BaseSpace> {
    #[inline]
    pub unsafe fn call_base_space(self, __ptr: *mut BaseSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BaseSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_marking_visitor(self, __ptr: *mut ConcurrentMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCInvokerImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut GCInvokerImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCInvokerImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<crate::src::heap::cppgc_internal::heap::Heap> {
    #[inline]
    pub unsafe fn call_heap(self, __ptr: *mut crate::src::heap::cppgc_internal::heap::Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::src::heap::cppgc_internal::heap::HeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LargePageSpace> {
    #[inline]
    pub unsafe fn call_large_page_space(self, __ptr: *mut LargePageSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LargePageSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Marker> {
    #[inline]
    pub unsafe fn call_marker(self, __ptr: *mut Marker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call_incremental_marking_task(self, __ptr: *mut IncrementalMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MarkerBase> {
    #[inline]
    pub unsafe fn call_marker_base(self, __ptr: *mut MarkerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkerBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MarkingStateBase> {
    #[inline]
    pub unsafe fn call_marking_state_base(self, __ptr: *mut MarkingStateBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MarkingStateBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MetricRecorder> {
    #[inline]
    pub unsafe fn call_metric_recorder(self, __ptr: *mut MetricRecorder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MetricRecorderVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NormalPageSpace> {
    #[inline]
    pub unsafe fn call_normal_page_space(self, __ptr: *mut NormalPageSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NormalPageSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call_incremental_sweep_task(self, __ptr: *mut IncrementalSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SweepingOnMutatorThreadObserver> {
    #[inline]
    pub unsafe fn call_sweeping_on_mutator_thread_observer(self, __ptr: *mut SweepingOnMutatorThreadObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingOnMutatorThreadObserverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call_weak_callback_job_task(self, __ptr: *mut WeakCallbackJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeakCallbackJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BreakIterator> {
    #[inline]
    pub unsafe fn call_break_iterator(self, __ptr: *mut BreakIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Calendar> {
    #[inline]
    pub unsafe fn call_calendar(self, __ptr: *mut Calendar) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CalendarVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Collator> {
    #[inline]
    pub unsafe fn call_collator(self, __ptr: *mut Collator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DateIntervalFormat> {
    #[inline]
    pub unsafe fn call_date_interval_format(self, __ptr: *mut DateIntervalFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DateIntervalFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DateTimePatternGenerator> {
    #[inline]
    pub unsafe fn call_date_time_pattern_generator(self, __ptr: *mut DateTimePatternGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DateTimePatternGeneratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ListFormatter> {
    #[inline]
    pub unsafe fn call_list_formatter(self, __ptr: *mut ListFormatter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListFormatterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Locale> {
    #[inline]
    pub unsafe fn call_locale(self, __ptr: *mut Locale) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocaleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LocaleDisplayNames> {
    #[inline]
    pub unsafe fn call_locale_display_names(self, __ptr: *mut LocaleDisplayNames) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocaleDisplayNamesVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NumberingSystem> {
    #[inline]
    pub unsafe fn call_numbering_system(self, __ptr: *mut NumberingSystem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NumberingSystemVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PluralRules> {
    #[inline]
    pub unsafe fn call_plural_rules(self, __ptr: *mut PluralRules) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PluralRulesVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SimpleDateFormat> {
    #[inline]
    pub unsafe fn call_simple_date_format(self, __ptr: *mut SimpleDateFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SimpleDateFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringEnumeration> {
    #[inline]
    pub unsafe fn call_string_enumeration(self, __ptr: *mut StringEnumeration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringEnumerationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TimeZone> {
    #[inline]
    pub unsafe fn call_time_zone(self, __ptr: *mut TimeZone) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TimeZoneVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnicodeString> {
    #[inline]
    pub unsafe fn call_unicode_string(self, __ptr: *mut UnicodeString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnicodeStringVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<__empty_state> {
    #[inline]
    pub unsafe fn call_i8___empty_state(self, __ptr: *mut __empty_state) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmptyStateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<__loop> {
    #[inline]
    pub unsafe fn call_i8___loop(self, __ptr: *mut __loop) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LoopVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<__node> {
    #[inline]
    pub unsafe fn call_i8___node(self, __ptr: *mut __node) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<__thread_struct> {
    #[inline]
    pub unsafe fn call_thread_struct(self, __ptr: *mut __thread_struct) {
        if !__ptr.is_null() {
            destroy_46(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<basic_ostream> {
    #[inline]
    pub unsafe fn call_ostream(self, __ptr: *mut basic_ostream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BasicOstreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocationProfile> {
    #[inline]
    pub unsafe fn call_allocation_profile(self, __ptr: *mut AllocationProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationProfileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ArrayBufferAllocator> {
    #[inline]
    pub unsafe fn call_array_buffer_allocator(self, __ptr: *mut ArrayBufferAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ArrayBufferAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call_convertable_to_trace_format(self, __ptr: *mut ConvertableToTraceFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConvertableToTraceFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CppHeap> {
    #[inline]
    pub unsafe fn call_cpp_heap(self, __ptr: *mut CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppHeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call_custom_space_statistics_receiver(self, __ptr: *mut CustomSpaceStatisticsReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceStatisticsReceiverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call_discarded_samples_delegate(self, __ptr: *mut DiscardedSamplesDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmbedderGraphNode> {
    #[inline]
    pub unsafe fn call_embedder_graph_node(self, __ptr: *mut EmbedderGraphNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Extension> {
    #[inline]
    pub unsafe fn call_extension(self, __ptr: *mut Extension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IdleTask> {
    #[inline]
    pub unsafe fn call_idle_task(self, __ptr: *mut IdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobHandle> {
    #[inline]
    pub unsafe fn call_job_handle(self, __ptr: *mut JobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Platform> {
    #[inline]
    pub unsafe fn call_platform(self, __ptr: *mut Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call_scoped_blocking_call(self, __ptr: *mut ScopedBlockingCall) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBlockingCallVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call_scoped_boostable_priority(self, __ptr: *mut ScopedBoostablePriority) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBoostablePriorityVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStream> {
    #[inline]
    pub unsafe fn call_external_source_stream(self, __ptr: *mut ExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call_external_source_stream_base(self, __ptr: *mut ExternalSourceStreamBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call_flexible_external_source_stream(self, __ptr: *mut FlexibleExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlexibleExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Task> {
    #[inline]
    pub unsafe fn call_task(self, __ptr: *mut Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call_bounded_page_allocator(self, __ptr: *mut BoundedPageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BoundedPageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call_emulated_virtual_address_subspace(self, __ptr: *mut EmulatedVirtualAddressSubspace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmulatedVirtualAddressSubspaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MemoryMappedFile> {
    #[inline]
    pub unsafe fn call_memory_mapped_file(self, __ptr: *mut MemoryMappedFile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryMappedFileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut page_allocator::PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const page_allocator::PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call_virtual_address_space_page_allocator(self, __ptr: *mut VirtualAddressSpacePageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpacePageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<bigint::Platform> {
    #[inline]
    pub unsafe fn call_platform(self, __ptr: *mut bigint::Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const bigint::PlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PropertyIterator> {
    #[inline]
    pub unsafe fn call_property_iterator(self, __ptr: *mut PropertyIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopeIterator> {
    #[inline]
    pub unsafe fn call_scope_iterator(self, __ptr: *mut ScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopeIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StackTraceIterator> {
    #[inline]
    pub unsafe fn call_stack_trace_iterator(self, __ptr: *mut StackTraceIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTraceIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AsyncCompilationResolver> {
    #[inline]
    pub unsafe fn call_async_compilation_resolver(self, __ptr: *mut AsyncCompilationResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompilationResolverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AsyncGC> {
    #[inline]
    pub unsafe fn call_async_gc(self, __ptr: *mut AsyncGC) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncGCVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BackgroundCollectionInterruptTask> {
    #[inline]
    pub unsafe fn call_background_collection_interrupt_task(self, __ptr: *mut BackgroundCollectionInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCollectionInterruptTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CancelableFuncTask> {
    #[inline]
    pub unsafe fn call_cancelable_func_task(self, __ptr: *mut CancelableFuncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableFuncTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CancelableIdleFuncTask> {
    #[inline]
    pub unsafe fn call_cancelable_idle_func_task(self, __ptr: *mut CancelableIdleFuncTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableIdleFuncTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call_collect_custom_space_statistics_at_last_gc_task(
        self,
        __ptr: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectCustomSpaceStatisticsAtLastGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DebugWasmScopeIterator> {
    #[inline]
    pub unsafe fn call_debug_wasm_scope_iterator(self, __ptr: *mut DebugWasmScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugWasmScopeIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultAssemblerBuffer> {
    #[inline]
    pub unsafe fn call_default_assembler_buffer(self, __ptr: *mut DefaultAssemblerBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultAssemblerBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalAssemblerBufferImpl> {
    #[inline]
    pub unsafe fn call_external_assembler_buffer_impl(self, __ptr: *mut ExternalAssemblerBufferImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalAssemblerBufferImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ICU4CPluralRulesBackend> {
    #[inline]
    pub unsafe fn call_icu4_c_plural_rules_backend(self, __ptr: *mut ICU4CPluralRulesBackend) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ICU4CPluralRulesBackendVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InstantiateBytesResultResolver> {
    #[inline]
    pub unsafe fn call_instantiate_bytes_result_resolver(self, __ptr: *mut InstantiateBytesResultResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstantiateBytesResultResolverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JsonTraceValue> {
    #[inline]
    pub unsafe fn call_json_trace_value(self, __ptr: *mut JsonTraceValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JsonTraceValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MoveListenerImpl> {
    #[inline]
    pub unsafe fn call_move_listener_impl(self, __ptr: *mut MoveListenerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MoveListenerImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call_parallel_clearing_job(self, __ptr: *mut ParallelClearingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelClearingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RememberedSetUpdatingItem> {
    #[inline]
    pub unsafe fn call_remembered_set_updating_item(self, __ptr: *mut RememberedSetUpdatingItem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RememberedSetUpdatingItemVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call_run_interrupts_task(self, __ptr: *mut RunInterruptsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunInterruptsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SourceStream> {
    #[inline]
    pub unsafe fn call_source_stream(self, __ptr: *mut SourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SweepingOnMutatorThreadForGlobalHandlesObserver> {
    #[inline]
    pub unsafe fn call_sweeping_on_mutator_thread_for_global_handles_observer(
        self,
        __ptr: *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingOnMutatorThreadForGlobalHandlesObserverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call_unified_heap_verification_visitor(self, __ptr: *mut UnifiedHeapVerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapVerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ActivateMemoryReducerTask> {
    #[inline]
    pub unsafe fn call_activate_memory_reducer_task(self, __ptr: *mut ActivateMemoryReducerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ActivateMemoryReducerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocationObserver> {
    #[inline]
    pub unsafe fn call_allocation_observer(self, __ptr: *mut AllocationObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationObserverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocatorPolicy> {
    #[inline]
    pub unsafe fn call_allocator_policy(self, __ptr: *mut AllocatorPolicy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocatorPolicyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SweepingJob> {
    #[inline]
    pub unsafe fn call_sweeping_job(self, __ptr: *mut SweepingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AssemblerBuffer> {
    #[inline]
    pub unsafe fn call_assembler_buffer(self, __ptr: *mut AssemblerBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssemblerBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AsyncWaiterTimeoutTask> {
    #[inline]
    pub unsafe fn call_async_waiter_timeout_task(self, __ptr: *mut AsyncWaiterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncWaiterTimeoutTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CancelableIdleTask> {
    #[inline]
    pub unsafe fn call_cancelable_idle_task(self, __ptr: *mut CancelableIdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableIdleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CancelableTask> {
    #[inline]
    pub unsafe fn call_cancelable_task(self, __ptr: *mut CancelableTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CancelableTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeAddressMap> {
    #[inline]
    pub unsafe fn call_code_address_map(self, __ptr: *mut CodeAddressMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAddressMapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_code_large_object_space(self, __ptr: *mut CodeLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeRange> {
    #[inline]
    pub unsafe fn call_code_range(self, __ptr: *mut CodeRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeRangeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeSpace> {
    #[inline]
    pub unsafe fn call_code_space(self, __ptr: *mut CodeSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMajor> {
    #[inline]
    pub unsafe fn call_job_task_major(self, __ptr: *mut JobTaskMajor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMajorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMinor> {
    #[inline]
    pub unsafe fn call_job_task_minor(self, __ptr: *mut JobTaskMinor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMinorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_unified_heap_marking_visitor(self, __ptr: *mut ConcurrentUnifiedHeapMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentUnifiedHeapMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConservativeTracedHandlesMarkingVisitor> {
    #[inline]
    pub unsafe fn call_conservative_traced_handles_marking_visitor(
        self,
        __ptr: *mut ConservativeTracedHandlesMarkingVisitor,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConservativeTracedHandlesMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_consumed_preparse_data(self, __ptr: *mut ConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConsumedPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MetricRecorderAdapter> {
    #[inline]
    pub unsafe fn call_metric_recorder_adapter(self, __ptr: *mut MetricRecorderAdapter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MetricRecorderAdapterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<cpp_heap::CppHeap> {
    #[inline]
    pub unsafe fn call_cpp_heap(self, __ptr: *mut cpp_heap::CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const cpp_heap::CppHeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call_cpu_profile_max_samples_callback_task(self, __ptr: *mut CpuProfileMaxSamplesCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuProfileMaxSamplesCallbackTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call_cpu_trace_mark_extension(self, __ptr: *mut CpuTraceMarkExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuTraceMarkExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TemporaryObjectsTracker> {
    #[inline]
    pub unsafe fn call_temporary_objects_tracker(self, __ptr: *mut TemporaryObjectsTracker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TemporaryObjectsTrackerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DebugPropertyIterator> {
    #[inline]
    pub unsafe fn call_debug_property_iterator(self, __ptr: *mut DebugPropertyIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugPropertyIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DebugScopeIterator> {
    #[inline]
    pub unsafe fn call_debug_scope_iterator(self, __ptr: *mut DebugScopeIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugScopeIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DisplayNamesInternal> {
    #[inline]
    pub unsafe fn call_display_names_internal(self, __ptr: *mut DisplayNamesInternal) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DisplayNamesInternalVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call_externalize_string_extension(self, __ptr: *mut ExternalizeStringExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalizeStringExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FinalizationRegistryCleanupTask> {
    #[inline]
    pub unsafe fn call_finalization_registry_cleanup_task(self, __ptr: *mut FinalizationRegistryCleanupTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FinalizationRegistryCleanupTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCExtension> {
    #[inline]
    pub unsafe fn call_gc_extension(self, __ptr: *mut GCExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GlobalSafepointInterruptTask> {
    #[inline]
    pub unsafe fn call_global_safepoint_interrupt_task(self, __ptr: *mut GlobalSafepointInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GlobalSafepointInterruptTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocationTrackerForDebugging> {
    #[inline]
    pub unsafe fn call_allocation_tracker_for_debugging(self, __ptr: *mut AllocationTrackerForDebugging) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationTrackerForDebuggingVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapEntriesAllocator> {
    #[inline]
    pub unsafe fn call_heap_entries_allocator(self, __ptr: *mut HeapEntriesAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapEntriesAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapObjectsFilter> {
    #[inline]
    pub unsafe fn call_heap_objects_filter(self, __ptr: *mut HeapObjectsFilter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapObjectsFilterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapProfiler> {
    #[inline]
    pub unsafe fn call_heap_profiler(self, __ptr: *mut HeapProfiler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapProfilerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapProfilerNativeMoveListener> {
    #[inline]
    pub unsafe fn call_heap_profiler_native_move_listener(self, __ptr: *mut HeapProfilerNativeMoveListener) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapProfilerNativeMoveListenerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeartbeatTask> {
    #[inline]
    pub unsafe fn call_heartbeat_task(self, __ptr: *mut HeartbeatTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeartbeatTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IdentityMapZoneAllocationPolicy<*mut usize>> {
    #[inline]
    pub unsafe fn call_canonical_handles_map(self, __ptr: *mut IdentityMapZoneAllocationPolicy<*mut usize>) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdentityMapVtableUsize)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalMarkingJobTask> {
    #[inline]
    pub unsafe fn call_incremental_marking_job_task(self, __ptr: *mut IncrementalMarkingJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalMarkingJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JitLogger> {
    #[inline]
    pub unsafe fn call_jit_logger(self, __ptr: *mut JitLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JitLoggerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LazyCompileDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut LazyCompileDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LazyCompileDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LimitBasedMemoryReducerTimerTask> {
    #[inline]
    pub unsafe fn call_timer_task(self, __ptr: *mut LimitBasedMemoryReducerTimerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LimitBasedMemoryReducerTimerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LimitBasedMemoryReducer> {
    #[inline]
    pub unsafe fn call_limit_based_memory_reducer(self, __ptr: *mut LimitBasedMemoryReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LimitBasedMemoryReducerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LowLevelLogger> {
    #[inline]
    pub unsafe fn call_low_level_logger(self, __ptr: *mut LowLevelLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LowLevelLoggerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn call_main_marking_visitor(self, __ptr: *mut MainMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MainMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut memory_measurement::MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const memory_measurement::MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ReleasePooledChunksTask> {
    #[inline]
    pub unsafe fn call_release_pooled_chunks_task(self, __ptr: *mut ReleasePooledChunksTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReleasePooledChunksTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MemoryPressureInterruptTask> {
    #[inline]
    pub unsafe fn call_memory_pressure_interrupt_task(self, __ptr: *mut MemoryPressureInterruptTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryPressureInterruptTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MemoryReducerTimerTask> {
    #[inline]
    pub unsafe fn call_timer_task(self, __ptr: *mut MemoryReducerTimerTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducerTimerTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MemoryReducer> {
    #[inline]
    pub unsafe fn call_memory_reducer(self, __ptr: *mut MemoryReducer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MemoryReducerBase> {
    #[inline]
    pub unsafe fn call_memory_reducer_base(self, __ptr: *mut MemoryReducerBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MemoryReducerBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MinorGCHeapGrowing> {
    #[inline]
    pub unsafe fn call_minor_gc_heap_growing(self, __ptr: *mut MinorGCHeapGrowing) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorGCHeapGrowingVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MinorGCJobTask> {
    #[inline]
    pub unsafe fn call_minor_gc_job_task(self, __ptr: *mut MinorGCJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorGCJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NewLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_new_large_object_space(self, __ptr: *mut NewLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NewLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ObjectIterator> {
    #[inline]
    pub unsafe fn call_object_iterator(self, __ptr: *mut ObjectIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectIteratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OldLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_old_large_object_space(self, __ptr: *mut OldLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OldLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OldSpace> {
    #[inline]
    pub unsafe fn call_old_space(self, __ptr: *mut OldSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OldSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OnHeapConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_on_heap_consumed_preparse_data(self, __ptr: *mut OnHeapConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OnHeapConsumedPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call_optimized_compilation_job(self, __ptr: *mut OptimizedCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizedCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OptimizingCompileTaskExecutorCompileTask> {
    #[inline]
    pub unsafe fn call_compile_task(self, __ptr: *mut OptimizingCompileTaskExecutorCompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizingCompileTaskExecutorCompileTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call_page_evacuation_job(self, __ptr: *mut PageEvacuationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageEvacuationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PagedNewSpace> {
    #[inline]
    pub unsafe fn call_paged_new_space(self, __ptr: *mut PagedNewSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PagedNewSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PagedSpaceAllocatorPolicy> {
    #[inline]
    pub unsafe fn call_paged_space_allocator_policy(self, __ptr: *mut PagedSpaceAllocatorPolicy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PagedSpaceAllocatorPolicyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PerfBasicLogger> {
    #[inline]
    pub unsafe fn call_perf_basic_logger(self, __ptr: *mut PerfBasicLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PerfBasicLoggerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PerfJitLogger> {
    #[inline]
    pub unsafe fn call_perf_jit_logger(self, __ptr: *mut PerfJitLogger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PerfJitLoggerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PluralRulesInternal> {
    #[inline]
    pub unsafe fn call_plural_rules_internal(self, __ptr: *mut PluralRulesInternal) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PluralRulesInternalVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call_pointers_updating_job(self, __ptr: *mut PointersUpdatingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PointersUpdatingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Profiler> {
    #[inline]
    pub unsafe fn call_profiler(self, __ptr: *mut Profiler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProfilerCodeObserver> {
    #[inline]
    pub unsafe fn call_profiler_code_observer(self, __ptr: *mut ProfilerCodeObserver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerCodeObserverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProfilerEventsProcessor> {
    #[inline]
    pub unsafe fn call_profiler_events_processor(self, __ptr: *mut ProfilerEventsProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerEventsProcessorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProfilerListener> {
    #[inline]
    pub unsafe fn call_profiler_listener(self, __ptr: *mut ProfilerListener) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerListenerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ResolveAsyncWaiterPromisesTask> {
    #[inline]
    pub unsafe fn call_resolve_async_waiter_promises_task(self, __ptr: *mut ResolveAsyncWaiterPromisesTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ResolveAsyncWaiterPromisesTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SamplingThread> {
    #[inline]
    pub unsafe fn call_sampling_thread(self, __ptr: *mut SamplingThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingThreadVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<QuarantinedPageSweeperJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut QuarantinedPageSweeperJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const QuarantinedPageSweeperJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call_scavenger_job_task(self, __ptr: *mut ScavengerJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScavengerJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SemiSpaceNewSpace> {
    #[inline]
    pub unsafe fn call_semi_space_new_space(self, __ptr: *mut SemiSpaceNewSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SemiSpaceNewSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_shared_large_object_space(self, __ptr: *mut SharedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedReadOnlySpace> {
    #[inline]
    pub unsafe fn call_shared_read_only_space(self, __ptr: *mut SharedReadOnlySpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedReadOnlySpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedSpace> {
    #[inline]
    pub unsafe fn call_shared_space(self, __ptr: *mut SharedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedTrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_shared_trusted_large_object_space(self, __ptr: *mut SharedTrustedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedTrustedLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedTrustedSpace> {
    #[inline]
    pub unsafe fn call_shared_trusted_space(self, __ptr: *mut SharedTrustedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedTrustedSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Space> {
    #[inline]
    pub unsafe fn call_space(self, __ptr: *mut Space) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StatisticsExtension> {
    #[inline]
    pub unsafe fn call_statistics_extension(self, __ptr: *mut StatisticsExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatisticsExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StickySpace> {
    #[inline]
    pub unsafe fn call_sticky_space(self, __ptr: *mut StickySpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StickySpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StressConcurrentAllocationTask> {
    #[inline]
    pub unsafe fn call_stress_concurrent_allocation_task(self, __ptr: *mut StressConcurrentAllocationTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StressConcurrentAllocationTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MajorSweeperJob> {
    #[inline]
    pub unsafe fn call_major_sweeper_job(self, __ptr: *mut MajorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MajorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MinorSweeperJob> {
    #[inline]
    pub unsafe fn call_minor_sweeper_job(self, __ptr: *mut MinorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TaskOnContextDispose> {
    #[inline]
    pub unsafe fn call_task_on_context_dispose(self, __ptr: *mut TaskOnContextDispose) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskOnContextDisposeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Ticker> {
    #[inline]
    pub unsafe fn call_ticker(self, __ptr: *mut Ticker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TickerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call_tracing_cpu_profiler_impl(self, __ptr: *mut TracingCpuProfilerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingCpuProfilerImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call_trigger_failure_extension(self, __ptr: *mut TriggerFailureExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerFailureExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TrustedLargeObjectSpace> {
    #[inline]
    pub unsafe fn call_trusted_large_object_space(self, __ptr: *mut TrustedLargeObjectSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TrustedLargeObjectSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TrustedSpace> {
    #[inline]
    pub unsafe fn call_trusted_space(self, __ptr: *mut TrustedSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TrustedSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TurbofanCompilationJob> {
    #[inline]
    pub unsafe fn call_turbofan_compilation_job(self, __ptr: *mut TurbofanCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurbofanCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TypedSlots> {
    #[inline]
    pub unsafe fn call_typed_slots(self, __ptr: *mut TypedSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypedSlotsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnifiedHeapMarker> {
    #[inline]
    pub unsafe fn call_unified_heap_marker(self, __ptr: *mut UnifiedHeapMarker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapMarkerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnoptimizedCompilationJob> {
    #[inline]
    pub unsafe fn call_unoptimized_compilation_job(self, __ptr: *mut UnoptimizedCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnoptimizedCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnreachableObjectsFilter> {
    #[inline]
    pub unsafe fn call_unreachable_objects_filter(self, __ptr: *mut UnreachableObjectsFilter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnreachableObjectsFilterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UpdatingItem> {
    #[inline]
    pub unsafe fn call_updating_item(self, __ptr: *mut UpdatingItem) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UpdatingItemVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Utf16CharacterStream> {
    #[inline]
    pub unsafe fn call_utf16_character_stream(self, __ptr: *mut Utf16CharacterStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Utf16CharacterStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>> {
    #[inline]
    pub unsafe fn call_young_generation_marking_visitor(
        self,
        __ptr: *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr
                as *const *const YoungGenerationMarkingVisitorVtable_2<
                    { YoungGenerationMarkingVisitationMode::Parallel as i32 },
                >))
                .delete)(__ptr);
        }
    }
}

impl default_delete<ZoneConsumedPreparseData> {
    #[inline]
    pub unsafe fn call_zone_consumed_preparse_data(self, __ptr: *mut ZoneConsumedPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ZoneConsumedPreparseDataVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobDispatcher> {
    #[inline]
    pub unsafe fn call_job_dispatcher(self, __ptr: *mut JobDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobDispatcherVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeAssemblerTurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call_code_assembler_turboshaft_compilation_job(
        self,
        __ptr: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeAssemblerTurboshaftCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CodeGenerator> {
    #[inline]
    pub unsafe fn call_code_generator(self, __ptr: *mut CodeGenerator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CodeGeneratorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PipelineCompilationJob> {
    #[inline]
    pub unsafe fn call_pipeline_compilation_job(self, __ptr: *mut PipelineCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PipelineCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TurboshaftAssemblerBuiltinCompilationJob> {
    #[inline]
    pub unsafe fn call_turboshaft_assembler_builtin_compilation_job(
        self,
        __ptr: *mut TurboshaftAssemblerBuiltinCompilationJob,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurboshaftAssemblerBuiltinCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WasmTurboshaftWrapperCompilationJob> {
    #[inline]
    pub unsafe fn call_wasm_turboshaft_wrapper_compilation_job(self, __ptr: *mut WasmTurboshaftWrapperCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmTurboshaftWrapperCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TurboshaftCompilationJob> {
    #[inline]
    pub unsafe fn call_turboshaft_compilation_job(self, __ptr: *mut TurboshaftCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TurboshaftCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InterpreterCompilationJob> {
    #[inline]
    pub unsafe fn call_interpreter_compilation_job(self, __ptr: *mut InterpreterCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InterpreterCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MaglevCompilationJob> {
    #[inline]
    pub unsafe fn call_maglev_compilation_job(self, __ptr: *mut MaglevCompilationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevCompilationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MaglevConcurrentDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut MaglevConcurrentDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevConcurrentDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DelayedEventBase> {
    #[inline]
    pub unsafe fn call_delayed_event_base(self, __ptr: *mut DelayedEventBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DelayedEventBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RecorderTask> {
    #[inline]
    pub unsafe fn call_recorder_task(self, __ptr: *mut RecorderTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecorderTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RegExpMacroAssembler> {
    #[inline]
    pub unsafe fn call_regexp_macro_assembler(self, __ptr: *mut RegExpMacroAssembler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RegExpMacroAssemblerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call_background_compile_job(self, __ptr: *mut BackgroundCompileJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCompileJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallMoreFunctionsCanBeSerializedCallback> {
    #[inline]
    pub unsafe fn call_call_more_functions_can_be_serialized_callback(
        self,
        __ptr: *mut CallMoreFunctionsCanBeSerializedCallback,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMoreFunctionsCanBeSerializedCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ClearWeakScriptHandleTask> {
    #[inline]
    pub unsafe fn call_clear_weak_script_handle_task(self, __ptr: *mut ClearWeakScriptHandleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClearWeakScriptHandleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call_trigger_code_caching_after_timeout_task(self, __ptr: *mut TriggerCodeCachingAfterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerCodeCachingAfterTimeoutTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call_validate_functions_task(self, __ptr: *mut ValidateFunctionsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WasmGCForegroundTask> {
    #[inline]
    pub unsafe fn call_wasm_gc_foreground_task(self, __ptr: *mut WasmGCForegroundTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmGCForegroundTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call_write_out_pgo_task(self, __ptr: *mut WriteOutPGOTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WriteOutPGOTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CompilationStateCallback> {
    #[inline]
    pub unsafe fn call_compilation_state_callback(self, __ptr: *mut CompilationStateCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompilationStateCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CompileStep> {
    #[inline]
    pub unsafe fn call_compile_step(self, __ptr: *mut CompileStep) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompileStepVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AsyncCompileJobCompileTask> {
    #[inline]
    pub unsafe fn call_compile_task(self, __ptr: *mut AsyncCompileJobCompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncCompileJobCompileTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AsyncStreamingProcessor> {
    #[inline]
    pub unsafe fn call_async_streaming_processor(self, __ptr: *mut AsyncStreamingProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AsyncStreamingProcessorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CompilationEventCallback> {
    #[inline]
    pub unsafe fn call_compilation_event_callback(self, __ptr: *mut CompilationEventCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CompilationEventCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call_deserialize_code_task(self, __ptr: *mut DeserializeCodeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeserializeCodeTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InstantiationResultResolver> {
    #[inline]
    pub unsafe fn call_instantiation_result_resolver(self, __ptr: *mut InstantiationResultResolver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstantiationResultResolverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ModuleDecoderImpl> {
    #[inline]
    pub unsafe fn call_module_decoder_impl(self, __ptr: *mut ModuleDecoderImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ModuleDecoderImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OffsetsProvider> {
    #[inline]
    pub unsafe fn call_offsets_provider(self, __ptr: *mut OffsetsProvider) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OffsetsProviderVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StreamingDecoderDecodeFunctionBody> {
    #[inline]
    pub unsafe fn call_decode_function_body(self, __ptr: *mut StreamingDecoderDecodeFunctionBody) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoderDecodeFunctionBodyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodeFunctionLength> {
    #[inline]
    pub unsafe fn call_decode_function_length(self, __ptr: *mut DecodeFunctionLength) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodeFunctionLengthVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodeNumberOfFunctions> {
    #[inline]
    pub unsafe fn call_decode_number_of_functions(self, __ptr: *mut DecodeNumberOfFunctions) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodeNumberOfFunctionsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodeSectionID> {
    #[inline]
    pub unsafe fn call_decode_section_id(self, __ptr: *mut DecodeSectionID) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodeSectionIDVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodeSectionLength> {
    #[inline]
    pub unsafe fn call_decode_section_length(self, __ptr: *mut DecodeSectionLength) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodeSectionLengthVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodeSectionPayload> {
    #[inline]
    pub unsafe fn call_decode_section_payload(self, __ptr: *mut DecodeSectionPayload) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodeSectionPayloadVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DecodingState> {
    #[inline]
    pub unsafe fn call_decoding_state(self, __ptr: *mut DecodingState) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DecodingStateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StreamingDecoder> {
    #[inline]
    pub unsafe fn call_streaming_decoder(self, __ptr: *mut StreamingDecoder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingDecoderVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StreamingProcessor> {
    #[inline]
    pub unsafe fn call_streaming_processor(self, __ptr: *mut StreamingProcessor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StreamingProcessorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_validate_functions_streaming_job(self, __ptr: *mut ValidateFunctionsStreamingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsStreamingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LogCodesTask> {
    #[inline]
    pub unsafe fn call_log_codes_task(self, __ptr: *mut LogCodesTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogCodesTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_default_job_handle(self, __ptr: *mut DefaultJobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_default_job_worker(self, __ptr: *mut DefaultJobWorker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobWorkerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultPlatform> {
    #[inline]
    pub unsafe fn call_default_platform(self, __ptr: *mut DefaultPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultPlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultWorkerThreadsTaskRunnerWorkerThread> {
    #[inline]
    pub unsafe fn call_worker_thread(self, __ptr: *mut DefaultWorkerThreadsTaskRunnerWorkerThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultWorkerThreadsTaskRunnerWorkerThreadVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceBuffer> {
    #[inline]
    pub unsafe fn call_trace_buffer(self, __ptr: *mut TraceBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceWriter> {
    #[inline]
    pub unsafe fn call_trace_writer(self, __ptr: *mut TraceWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceWriterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut v8_tracing::TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const v8_tracing::TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Sampler> {
    #[inline]
    pub unsafe fn call_sampler(self, __ptr: *mut Sampler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracedValue> {
    #[inline]
    pub unsafe fn call_traced_value(self, __ptr: *mut TracedValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracedValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Notification> {
    #[inline]
    pub unsafe fn call_notification(self, __ptr: *mut Notification) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NotificationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PreSerialized> {
    #[inline]
    pub unsafe fn call_pre_serialized(self, __ptr: *mut PreSerialized) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PreSerializedVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProtocolError> {
    #[inline]
    pub unsafe fn call_protocol_error(self, __ptr: *mut ProtocolError) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProtocolErrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Response> {
    #[inline]
    pub unsafe fn call_response(self, __ptr: *mut Response) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ResponseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeferredMessage> {
    #[inline]
    pub unsafe fn call_deferred_message(self, __ptr: *mut DeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeferredMessageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DomainDispatcher> {
    #[inline]
    pub unsafe fn call_domain_dispatcher(self, __ptr: *mut DomainDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainDispatcherVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncomingDeferredMessage> {
    #[inline]
    pub unsafe fn call_incoming_deferred_message(self, __ptr: *mut IncomingDeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncomingDeferredMessageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OutgoingDeferredMessage> {
    #[inline]
    pub unsafe fn call_outgoing_deferred_message(self, __ptr: *mut OutgoingDeferredMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OutgoingDeferredMessageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParserHandler> {
    #[inline]
    pub unsafe fn call_parser_handler(self, __ptr: *mut ParserHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParserHandlerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Serializable> {
    #[inline]
    pub unsafe fn call_serializable(self, __ptr: *mut Serializable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SerializableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BigIntMirror> {
    #[inline]
    pub unsafe fn call_bigint_mirror(self, __ptr: *mut BigIntMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BigIntMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_empty_string_buffer(self, __ptr: *mut EmptyStringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmptyStringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FunctionMirror> {
    #[inline]
    pub unsafe fn call_function_mirror(self, __ptr: *mut FunctionMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_heap_snapshot_progress(self, __ptr: *mut HeapSnapshotProgress) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotProgressVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_inspectable_heap_object(self, __ptr: *mut InspectableHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectableHeapObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LocationMirror> {
    #[inline]
    pub unsafe fn call_location_mirror(self, __ptr: *mut LocationMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocationMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NumberMirror> {
    #[inline]
    pub unsafe fn call_number_mirror(self, __ptr: *mut NumberMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NumberMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ObjectMirror> {
    #[inline]
    pub unsafe fn call_object_mirror(self, __ptr: *mut ObjectMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PrimitiveValueMirror> {
    #[inline]
    pub unsafe fn call_primitive_value_mirror(self, __ptr: *mut PrimitiveValueMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrimitiveValueMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer16> {
    #[inline]
    pub unsafe fn call_string_buffer16(self, __ptr: *mut StringBuffer16) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer16Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer8> {
    #[inline]
    pub unsafe fn call_string_buffer8(self, __ptr: *mut StringBuffer8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer8Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SymbolMirror> {
    #[inline]
    pub unsafe fn call_symbol_mirror(self, __ptr: *mut SymbolMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SymbolMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ContextCollectedCallbacks> {
    #[inline]
    pub unsafe fn call_context_collected_callbacks(self, __ptr: *mut ContextCollectedCallbacks) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ContextCollectedCallbacksVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer> {
    #[inline]
    pub unsafe fn call_string_buffer(self, __ptr: *mut StringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8ConsoleAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_console_agent_impl(self, __ptr: *mut V8ConsoleAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8ConsoleAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8Debugger> {
    #[inline]
    pub unsafe fn call_v8_debugger(self, __ptr: *mut V8Debugger) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8DebuggerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8DebuggerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_debugger_agent_impl(self, __ptr: *mut V8DebuggerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8DebuggerAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8HeapProfilerAgentImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut V8HeapProfilerAgentImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_heap_snapshot_task(self, __ptr: *mut HeapSnapshotTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8HeapProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_heap_profiler_agent_impl(self, __ptr: *mut V8HeapProfilerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8Inspector> {
    #[inline]
    pub unsafe fn call_v8_inspector(self, __ptr: *mut V8Inspector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EvaluateScopeTerminateTask> {
    #[inline]
    pub unsafe fn call_terminate_task(self, __ptr: *mut EvaluateScopeTerminateTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EvaluateScopeTerminateTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionInspectable> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(self, __ptr: *mut V8InspectorSessionInspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionInspectableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_v8_inspector_session(self, __ptr: *mut V8InspectorSession) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_impl(self, __ptr: *mut V8InspectorSessionImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8ProfilerAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_profiler_agent_impl(self, __ptr: *mut V8ProfilerAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8ProfilerAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8RuntimeAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_runtime_agent_impl(self, __ptr: *mut V8RuntimeAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8RuntimeAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8SchemaAgentImpl> {
    #[inline]
    pub unsafe fn call_v8_schema_agent_impl(self, __ptr: *mut V8SchemaAgentImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8SchemaAgentImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTrace> {
    #[inline]
    pub unsafe fn call_v8_stack_trace(self, __ptr: *mut V8StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_v8_stack_trace_impl(self, __ptr: *mut V8StackTraceImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValueMirror> {
    #[inline]
    pub unsafe fn call_value_mirror(self, __ptr: *mut ValueMirror) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValueMirrorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BinaryValue> {
    #[inline]
    pub unsafe fn call_binary_value(self, __ptr: *mut BinaryValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BinaryValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConsoleMessage> {
    #[inline]
    pub unsafe fn call_console_message(self, __ptr: *mut ConsoleMessage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConsoleMessageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: *mut DomainDispatcherImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainDispatcherImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: *mut SearchMatch) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SearchMatchVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Debugger::BreakLocation> {
    #[inline]
    pub unsafe fn call_break_location(self, __ptr: *mut Debugger::BreakLocation) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakLocationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallFrame> {
    #[inline]
    pub unsafe fn call_call_frame(self, __ptr: *mut CallFrame) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallFrameVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DebugSymbols> {
    #[inline]
    pub unsafe fn call_debug_symbols(self, __ptr: *mut DebugSymbols) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugSymbolsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Debugger::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: *mut Debugger::DomainDispatcherImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Debugger::DomainDispatcherImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Location> {
    #[inline]
    pub unsafe fn call_location(self, __ptr: *mut Location) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LocationRange> {
    #[inline]
    pub unsafe fn call_location_range(self, __ptr: *mut LocationRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LocationRangeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn call_resolved_breakpoint(self, __ptr: *mut ResolvedBreakpoint) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ResolvedBreakpointVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Debugger::Scope> {
    #[inline]
    pub unsafe fn call_scope(self, __ptr: *mut Debugger::Scope) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScriptPosition> {
    #[inline]
    pub unsafe fn call_script_position(self, __ptr: *mut ScriptPosition) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptPositionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Debugger::SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: *mut Debugger::SearchMatch) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Debugger::SearchMatchVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn call_wasm_disassembly_chunk(self, __ptr: *mut WasmDisassemblyChunk) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WasmDisassemblyChunkVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DictionaryValue> {
    #[inline]
    pub unsafe fn call_dictionary_value(self, __ptr: *mut DictionaryValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DictionaryValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FundamentalValue> {
    #[inline]
    pub unsafe fn call_fundamental_value(self, __ptr: *mut FundamentalValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FundamentalValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CollectGarbageCallback> {
    #[inline]
    pub unsafe fn call_collect_garbage_callback(self, __ptr: *mut CollectGarbageCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectGarbageCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TakeHeapSnapshotCallback> {
    #[inline]
    pub unsafe fn call_take_heap_snapshot_callback(self, __ptr: *mut TakeHeapSnapshotCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TakeHeapSnapshotCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CollectGarbageCallbackImpl> {
    #[inline]
    pub unsafe fn call_collect_garbage_callback_impl(self, __ptr: *mut CollectGarbageCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectGarbageCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr
                as *const *const crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImplVtable))
                .delete)(__ptr);
        }
    }
}

impl default_delete<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile(self, __ptr: *mut SamplingHeapProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile_node(self, __ptr: *mut SamplingHeapProfileNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfileNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn call_sampling_heap_profile_sample(self, __ptr: *mut SamplingHeapProfileSample) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SamplingHeapProfileSampleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TakeHeapSnapshotCallbackImpl> {
    #[inline]
    pub unsafe fn call_take_heap_snapshot_callback_impl(self, __ptr: *mut TakeHeapSnapshotCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TakeHeapSnapshotCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ListValue> {
    #[inline]
    pub unsafe fn call_list_value(self, __ptr: *mut ListValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ListValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Object> {
    #[inline]
    pub unsafe fn call_object(self, __ptr: *mut Object) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CoverageRange> {
    #[inline]
    pub unsafe fn call_coverage_range(self, __ptr: *mut CoverageRange) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CoverageRangeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(
        self,
        __ptr: *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImplVtable))
                .delete)(__ptr);
        }
    }
}

impl default_delete<FunctionCoverage> {
    #[inline]
    pub unsafe fn call_function_coverage(self, __ptr: *mut FunctionCoverage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionCoverageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PositionTickInfo> {
    #[inline]
    pub unsafe fn call_position_tick_info(self, __ptr: *mut PositionTickInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PositionTickInfoVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Profile> {
    #[inline]
    pub unsafe fn call_profile(self, __ptr: *mut Profile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProfileNode> {
    #[inline]
    pub unsafe fn call_profile_node(self, __ptr: *mut ProfileNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfileNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScriptCoverage> {
    #[inline]
    pub unsafe fn call_script_coverage(self, __ptr: *mut ScriptCoverage) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScriptCoverageVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AwaitPromiseCallbackImpl> {
    #[inline]
    pub unsafe fn call_await_promise_callback_impl(self, __ptr: *mut AwaitPromiseCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AwaitPromiseCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AwaitPromiseCallback> {
    #[inline]
    pub unsafe fn call_await_promise_callback(self, __ptr: *mut AwaitPromiseCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AwaitPromiseCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallFunctionOnCallback> {
    #[inline]
    pub unsafe fn call_call_function_on_callback(self, __ptr: *mut CallFunctionOnCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallFunctionOnCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BackendEvaluateCallback> {
    #[inline]
    pub unsafe fn call_evaluate_callback(self, __ptr: *mut BackendEvaluateCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackendEvaluateCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RunScriptCallback> {
    #[inline]
    pub unsafe fn call_run_script_callback(self, __ptr: *mut RunScriptCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunScriptCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TerminateExecutionCallback> {
    #[inline]
    pub unsafe fn call_terminate_execution_callback(self, __ptr: *mut TerminateExecutionCallback) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TerminateExecutionCallbackVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallArgument> {
    #[inline]
    pub unsafe fn call_call_argument(self, __ptr: *mut CallArgument) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallArgumentVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Runtime::CallFrame> {
    #[inline]
    pub unsafe fn call_call_frame(self, __ptr: *mut Runtime::CallFrame) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Runtime::CallFrameVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallFunctionOnCallbackImpl> {
    #[inline]
    pub unsafe fn call_call_function_on_callback_impl(self, __ptr: *mut CallFunctionOnCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallFunctionOnCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CustomPreview> {
    #[inline]
    pub unsafe fn call_custom_preview(self, __ptr: *mut CustomPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomPreviewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeepSerializedValue> {
    #[inline]
    pub unsafe fn call_deep_serialized_value(self, __ptr: *mut DeepSerializedValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeepSerializedValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Runtime::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: *mut Runtime::DomainDispatcherImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Runtime::DomainDispatcherImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EntryPreview> {
    #[inline]
    pub unsafe fn call_entry_preview(self, __ptr: *mut EntryPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EntryPreviewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EvaluateCallbackImpl> {
    #[inline]
    pub unsafe fn call_evaluate_callback_impl(self, __ptr: *mut EvaluateCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EvaluateCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExceptionDetails> {
    #[inline]
    pub unsafe fn call_exception_details(self, __ptr: *mut ExceptionDetails) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExceptionDetailsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn call_execution_context_description(self, __ptr: *mut ExecutionContextDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExecutionContextDescriptionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn call_internal_property_descriptor(self, __ptr: *mut InternalPropertyDescriptor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InternalPropertyDescriptorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ObjectPreview> {
    #[inline]
    pub unsafe fn call_object_preview(self, __ptr: *mut ObjectPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ObjectPreviewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn call_private_property_descriptor(self, __ptr: *mut PrivatePropertyDescriptor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrivatePropertyDescriptorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PropertyDescriptor> {
    #[inline]
    pub unsafe fn call_property_descriptor(self, __ptr: *mut PropertyDescriptor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyDescriptorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PropertyPreview> {
    #[inline]
    pub unsafe fn call_property_preview(self, __ptr: *mut PropertyPreview) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PropertyPreviewVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RemoteObject> {
    #[inline]
    pub unsafe fn call_remote_object(self, __ptr: *mut RemoteObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RemoteObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RunScriptCallbackImpl> {
    #[inline]
    pub unsafe fn call_run_script_callback_impl(self, __ptr: *mut RunScriptCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunScriptCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SerializationOptions> {
    #[inline]
    pub unsafe fn call_serialization_options(self, __ptr: *mut SerializationOptions) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SerializationOptionsVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StackTrace> {
    #[inline]
    pub unsafe fn call_stack_trace(self, __ptr: *mut StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTraceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StackTraceId> {
    #[inline]
    pub unsafe fn call_stack_trace_id(self, __ptr: *mut StackTraceId) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StackTraceIdVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TerminateExecutionCallbackImpl> {
    #[inline]
    pub unsafe fn call_terminate_execution_callback_impl(self, __ptr: *mut TerminateExecutionCallbackImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TerminateExecutionCallbackImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: *mut Domain) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Schema::Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: *mut Schema::Domain) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Schema::DomainVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Schema::DomainDispatcherImpl> {
    #[inline]
    pub unsafe fn call_domain_dispatcher_impl(self, __ptr: *mut Schema::DomainDispatcherImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Schema::DomainDispatcherImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringValue> {
    #[inline]
    pub unsafe fn call_string_value(self, __ptr: *mut StringValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Protocol::Value> {
    #[inline]
    pub unsafe fn call_value(self, __ptr: *mut Protocol::Value) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValueVtable)).delete)(__ptr);
        }
    }
}

impl DefaultDeleteArray<[u8; 0]> {
    #[inline]
    pub unsafe fn new(p1: DefaultDeleteArray<[u8; 0]>) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

impl DefaultDeleteArray<[OptimizingCompileTaskState; 0]> {
    #[inline]
    pub unsafe fn call_optimizing_compile_task_state(self, __ptr: *mut OptimizingCompileTaskState) {
        if !__ptr.is_null() {
            rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        }
    }
}

impl UniquePtrHeap {
    #[inline]
    pub unsafe fn from_unique_ptr_heap(__u: *mut UniquePtrHeap_2) -> Self {
        let p_ = UniquePtrHeap_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<heap::Heap>() } else { &raw mut (*p_).base_heap },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<heap::Heap>::new::<crate::src::heap::cppgc_internal::heap::Heap>(
            *UniquePtrHeap_2::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn reset_heap(this: *mut Self, __p: *mut heap::Heap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<heap::Heap> { _empty: 0, _of: std::marker::PhantomData }.call_heap(tmp);
        }
    }
}

impl UniquePtrVisitor {
    #[inline]
    pub unsafe fn from_unique_ptr_concurrent_marking_visitor(__u: *mut UniquePtrConcurrentMarkingVisitor) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrConcurrentMarkingVisitor::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Visitor>::new::<ConcurrentMarkingVisitor>(
            *UniquePtrConcurrentMarkingVisitor::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_unified_heap_verification_visitor(
        __u: *mut UniquePtrUnifiedHeapVerificationVisitor,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrUnifiedHeapVerificationVisitor::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Visitor>::new::<UnifiedHeapVerificationVisitor>(
            *UniquePtrUnifiedHeapVerificationVisitor::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn reset_visitor(this: *mut Self, __p: *mut Visitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Visitor> { _empty: 0, _of: std::marker::PhantomData }.call_visitor(tmp);
        }
    }
}

impl UniquePtrCppHeap {
    #[inline]
    pub unsafe fn from_unique_ptr_cpp_heap(__u: *mut UniquePtrCppHeap_2) -> Self {
        let p_ = UniquePtrCppHeap_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<CppHeap>() } else { &raw mut (*p_).base_cpp_heap },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<CppHeap>::new::<cpp_heap::CppHeap>(*UniquePtrCppHeap_2::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_cpp_heap(this: *mut Self, __p: *mut CppHeap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CppHeap> { _empty: 0, _of: std::marker::PhantomData }.call_cpp_heap(tmp);
        }
    }
}

impl UniquePtrIdleTask {
    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_idle_task(__u: *mut UniquePtrCancelableIdleTask) -> Self {
        let p_ = UniquePtrCancelableIdleTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<IdleTask>() } else { &raw mut (*p_).base_idle_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<IdleTask>::new::<CancelableIdleTask>(*UniquePtrCancelableIdleTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_idle_task(this: *mut Self, __p: *mut IdleTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IdleTask> { _empty: 0, _of: std::marker::PhantomData }.call_idle_task(tmp);
        }
    }
}

impl UniquePtrTask {
    #[inline]
    pub unsafe fn from_unique_ptr_async_gc(__u: *mut UniquePtrAsyncGC) -> Self {
        let p_ = UniquePtrAsyncGC::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncGC>(*UniquePtrAsyncGC::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_background_collection_interrupt_task(
        __u: *mut UniquePtrBackgroundCollectionInterruptTask,
    ) -> Self {
        let p_ = UniquePtrBackgroundCollectionInterruptTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<BackgroundCollectionInterruptTask>(
            *UniquePtrBackgroundCollectionInterruptTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_activate_memory_reducer_task(__u: *mut UniquePtrActivateMemoryReducerTask) -> Self {
        let p_ = UniquePtrActivateMemoryReducerTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ActivateMemoryReducerTask>(*UniquePtrActivateMemoryReducerTask::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_async_waiter_timeout_task(__u: *mut UniquePtrAsyncWaiterTimeoutTask) -> Self {
        let p_ = UniquePtrAsyncWaiterTimeoutTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncWaiterTimeoutTask>(*UniquePtrAsyncWaiterTimeoutTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_cancelable_task(__u: *mut UniquePtrCancelableTask) -> Self {
        let p_ = UniquePtrCancelableTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<CancelableTask>(*UniquePtrCancelableTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_finalization_registry_cleanup_task(
        __u: *mut UniquePtrFinalizationRegistryCleanupTask,
    ) -> Self {
        let p_ = UniquePtrFinalizationRegistryCleanupTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<FinalizationRegistryCleanupTask>(
            *UniquePtrFinalizationRegistryCleanupTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_global_safepoint_interrupt_task(
        __u: *mut UniquePtrGlobalSafepointInterruptTask,
    ) -> Self {
        let p_ = UniquePtrGlobalSafepointInterruptTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<GlobalSafepointInterruptTask>(
            *UniquePtrGlobalSafepointInterruptTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_heartbeat_task(__u: *mut UniquePtrHeartbeatTask) -> Self {
        let p_ = UniquePtrHeartbeatTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<HeartbeatTask>(*UniquePtrHeartbeatTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_incremental_marking_job_task(__u: *mut UniquePtrIncrementalMarkingJobTask) -> Self {
        let p_ = UniquePtrIncrementalMarkingJobTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<IncrementalMarkingJobTask>(*UniquePtrIncrementalMarkingJobTask::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task(__u: *mut UniquePtrTimerTask) -> Self {
        let p_ = UniquePtrTimerTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<LimitBasedMemoryReducerTimerTask>(*UniquePtrTimerTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_release_pooled_chunks_task(__u: *mut UniquePtrReleasePooledChunksTask) -> Self {
        let p_ = UniquePtrReleasePooledChunksTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ReleasePooledChunksTask>(*UniquePtrReleasePooledChunksTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_memory_pressure_interrupt_task(
        __u: *mut UniquePtrMemoryPressureInterruptTask,
    ) -> Self {
        let p_ = UniquePtrMemoryPressureInterruptTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MemoryPressureInterruptTask>(
            *UniquePtrMemoryPressureInterruptTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_timer_task_2(__u: *mut UniquePtrTimerTask_2) -> Self {
        let p_ = UniquePtrTimerTask_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MemoryReducerTimerTask>(*UniquePtrTimerTask_2::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_minor_gc_job_task(__u: *mut UniquePtrMinorGCJobTask) -> Self {
        let p_ = UniquePtrMinorGCJobTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<MinorGCJobTask>(*UniquePtrMinorGCJobTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_resolve_async_waiter_promises_task(
        __u: *mut UniquePtrResolveAsyncWaiterPromisesTask,
    ) -> Self {
        let p_ = UniquePtrResolveAsyncWaiterPromisesTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ResolveAsyncWaiterPromisesTask>(
            *UniquePtrResolveAsyncWaiterPromisesTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_stress_concurrent_allocation_task(
        __u: *mut UniquePtrStressConcurrentAllocationTask,
    ) -> Self {
        let p_ = UniquePtrStressConcurrentAllocationTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<StressConcurrentAllocationTask>(
            *UniquePtrStressConcurrentAllocationTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_task_on_context_dispose(__u: *mut UniquePtrTaskOnContextDispose) -> Self {
        let p_ = UniquePtrTaskOnContextDispose::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<TaskOnContextDispose>(*UniquePtrTaskOnContextDispose::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_clear_weak_script_handle_task(__u: *mut UniquePtrClearWeakScriptHandleTask) -> Self {
        let p_ = UniquePtrClearWeakScriptHandleTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<ClearWeakScriptHandleTask>(*UniquePtrClearWeakScriptHandleTask::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_wasm_gc_foreground_task(__u: *mut UniquePtrWasmGCForegroundTask) -> Self {
        let p_ = UniquePtrWasmGCForegroundTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<WasmGCForegroundTask>(*UniquePtrWasmGCForegroundTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_compile_task(__u: *mut UniquePtrCompileTask_3) -> Self {
        let p_ = UniquePtrCompileTask_3::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<AsyncCompileJobCompileTask>(*UniquePtrCompileTask_3::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_log_codes_task(__u: *mut UniquePtrLogCodesTask) -> Self {
        let p_ = UniquePtrLogCodesTask::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Task>() } else { &raw mut (*p_).base.base_task },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Task>::new::<LogCodesTask>(*UniquePtrLogCodesTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_task(this: *mut Self, __p: *mut Task) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Task> { _empty: 0, _of: std::marker::PhantomData }.call_task(tmp);
        }
    }
}

impl UniquePtrConsumedPreparseData {
    #[inline]
    pub unsafe fn from_unique_ptr_on_heap_consumed_preparse_data(
        __u: *mut UniquePtrOnHeapConsumedPreparseData,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrOnHeapConsumedPreparseData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ConsumedPreparseData>::new::<OnHeapConsumedPreparseData>(
            *UniquePtrOnHeapConsumedPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_zone_consumed_preparse_data(__u: *mut UniquePtrZoneConsumedPreparseData) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrZoneConsumedPreparseData::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<ConsumedPreparseData>::new::<ZoneConsumedPreparseData>(
            *UniquePtrZoneConsumedPreparseData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn reset_consumed_preparse_data(this: *mut Self, __p: *mut ConsumedPreparseData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_consumed_preparse_data(tmp);
        }
    }
}

impl UniquePtrDecodingState {
    #[inline]
    pub unsafe fn from_unique_ptr_decode_number_of_functions(__u: *mut UniquePtrDecodeNumberOfFunctions) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrDecodeNumberOfFunctions::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<DecodingState>::new::<DecodeNumberOfFunctions>(
            *UniquePtrDecodeNumberOfFunctions::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_decode_section_length(__u: *mut UniquePtrDecodeSectionLength) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrDecodeSectionLength::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<DecodingState>::new::<DecodeSectionLength>(*UniquePtrDecodeSectionLength::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn reset_decoding_state(this: *mut Self, __p: *mut DecodingState) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodingState> { _empty: 0, _of: std::marker::PhantomData }.call_decoding_state(tmp);
        }
    }
}

impl UniquePtrValueMirror {
    #[inline]
    pub unsafe fn from_unique_ptr_bigint_mirror(__u: *mut UniquePtrBigIntMirror) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrBigIntMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ValueMirror>::new::<BigIntMirror>(*UniquePtrBigIntMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_function_mirror(__u: *mut UniquePtrFunctionMirror) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrFunctionMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ValueMirror>::new::<FunctionMirror>(*UniquePtrFunctionMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_location_mirror(__u: *mut UniquePtrLocationMirror) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrLocationMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ValueMirror>::new::<LocationMirror>(*UniquePtrLocationMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_number_mirror(__u: *mut UniquePtrNumberMirror) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrNumberMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ValueMirror>::new::<NumberMirror>(*UniquePtrNumberMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_symbol_mirror(__u: *mut UniquePtrSymbolMirror) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrSymbolMirror::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<ValueMirror>::new::<SymbolMirror>(*UniquePtrSymbolMirror::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_value_mirror(this: *mut Self, __p: *mut ValueMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ValueMirror> { _empty: 0, _of: std::marker::PhantomData }.call_value_mirror(tmp);
        }
    }
}

impl UniquePtrSearchMatch {
    #[inline]
    pub unsafe fn from_unique_ptr_search_match(__u: *mut UniquePtrSearchMatch_2) -> Self {
        let p_ = UniquePtrSearchMatch_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<SearchMatch>() } else { &raw mut (*p_).base_search_match },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<SearchMatch>::new::<Debugger::SearchMatch>(*UniquePtrSearchMatch_2::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_search_match(this: *mut Self, __p: *mut SearchMatch) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SearchMatch> { _empty: 0, _of: std::marker::PhantomData }.call_search_match(tmp);
        }
    }
}

impl UniquePtrRemoteObject {
    #[inline]
    pub unsafe fn from_unique_ptr_remote_object(__u: *mut UniquePtrRemoteObject_2) -> Self {
        let p_ = UniquePtrRemoteObject_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::RemoteObject>()
            } else {
                &raw mut (*p_).base_remote_object
            },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<crate::gen_::include::inspector::Runtime::RemoteObject>::new::<RemoteObject>(
            *UniquePtrRemoteObject_2::get_deleter(__u),
        );
        this
    }
}

impl UniquePtrStackTrace {
    #[inline]
    pub unsafe fn from_unique_ptr_stack_trace(__u: *mut UniquePtrStackTrace_2) -> Self {
        let p_ = UniquePtrStackTrace_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::StackTrace>()
            } else {
                &raw mut (*p_).base_stack_trace
            },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<crate::gen_::include::inspector::Runtime::StackTrace>::new::<StackTrace>(
            *UniquePtrStackTrace_2::get_deleter(__u),
        );
        this
    }
}

impl UniquePtrStackTraceId {
    #[inline]
    pub unsafe fn from_unique_ptr_stack_trace_id(__u: *mut UniquePtrStackTraceId_2) -> Self {
        let p_ = UniquePtrStackTraceId_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() {
                std::ptr::null_mut::<crate::gen_::include::inspector::Runtime::StackTraceId>()
            } else {
                &raw mut (*p_).base_stack_trace_id
            },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<crate::gen_::include::inspector::Runtime::StackTraceId>::new::<StackTraceId>(
            *UniquePtrStackTraceId_2::get_deleter(__u),
        );
        this
    }
}

impl UniquePtrDomain {
    #[inline]
    pub unsafe fn from_unique_ptr_domain(__u: *mut UniquePtrDomain_2) -> Self {
        let p_ = UniquePtrDomain_2::release(__u);
        let this = Self {
            __ptr: if p_.is_null() { std::ptr::null_mut::<Domain>() } else { &raw mut (*p_).base_domain },
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<Domain>::new::<Schema::Domain>(*UniquePtrDomain_2::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_domain(this: *mut Self, __p: *mut Domain) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Domain> { _empty: 0, _of: std::marker::PhantomData }.call_domain(tmp);
        }
    }
}

impl unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline]
    pub unsafe fn assign_move_slot_set(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_slot_set(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        (*this).__deleter = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn destroy_slot_set(this: *mut Self) { Self::reset_slot_set(this, std::ptr::null_mut::<SlotSet>()); }

    #[inline]
    pub unsafe fn deref_slot_set(self) -> *mut SlotSet { self.__ptr }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }

    #[inline]
    pub unsafe fn reset_slot_set(this: *mut Self, __p: *mut SlotSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            SlotSetDeleter::call(&raw const (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrI32Vector {
    #[inline]
    pub unsafe fn assign_move_i32(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset::<()>(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }
}

impl UniquePtrI32HashValueTypeHashNodeI32Map {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        Self::reset_i32___hash_value_type___hash_node(this, std::ptr::null_mut::<HashNodeI32Map>());
    }

    #[inline]
    pub unsafe fn reset_i32___hash_value_type___hash_node(this: *mut Self, __p: *mut HashNodeI32Map) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeI32Map>>::call_i32(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrBuiltinHashValueTypeHashNodeCallProbabilities {
    #[inline]
    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        Self::reset_builtin(this, std::ptr::null_mut::<HashNodeCallProbabilities>());
    }

    #[inline]
    pub unsafe fn reset_builtin(this: *mut Self, __p: *mut HashNodeCallProbabilities) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeCallProbabilities>>::call_builtin(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrInstanceTypeHashValueTypeHashNode {
    #[inline]
    pub unsafe fn destroy_string_unordered_map(this: *mut Self) {
        Self::reset_instance_type(this, std::ptr::null_mut::<HashNodeString>());
    }

    #[inline]
    pub unsafe fn reset_instance_type(this: *mut Self, __p: *mut HashNodeString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeString>>::call_instance_type(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode {
    #[inline]
    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        Self::reset_ephemeron_hash_table(
            this,
            std::ptr::null_mut::<__hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_ephemeron_hash_table(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<AllocatorEphemeronHashTable>::call_ephemeron_hash_table(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrNativeModulePtrHashValueTypeHashNodeWeakScriptHandle {
    #[inline]
    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        Self::reset_native_module(this, std::ptr::null_mut::<HashNodeWeakScriptHandle>());
    }

    #[inline]
    pub unsafe fn reset_native_module(this: *mut Self, __p: *mut HashNodeWeakScriptHandle) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<HashNodeWeakScriptHandle>>::call_native_module(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeI8StringBasicStringConst {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeTreeDeleterStringBasicStringConst::call_value_type___tree_node_ptr(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeMeasureUnit>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrUsizeTreeNodeTreeDeleter {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        Self::reset_usize(this, std::ptr::null_mut::<__tree_node<usize, usize>>());
    }

    #[inline]
    pub unsafe fn reset_usize(this: *mut Self, __p: *mut __tree_node<usize, usize>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeTreeDeleterUsizeUsizeAllocator::call::<usize>(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n> {
    #[inline]
    pub unsafe fn destroy_domain_dispatcher(this: *mut Self) {
        Self::reset_u8(this, std::ptr::null_mut::<PairU8SpanDomainDispatcher>());
    }

    #[inline]
    pub unsafe fn reset_u8(this: *mut Self, __p: *mut PairU8SpanDomainDispatcher) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __destruct_n::call((*this).__deleter, tmp);
        }
    }
}

impl UniquePtrRemoteObjectUniquePtrVector {
    #[inline]
    pub unsafe fn assign_mutrtcvoid_remote_object(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_vector_ptr(this, std::ptr::null_mut::<VectorRemoteObject>());
        this
    }
}

impl UniquePtrProvider {
    #[inline]
    pub unsafe fn assign_mutrtcvoid_provider(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::reset_ptr_5(this, std::ptr::null_mut::<Provider>());
        this
    }
}

impl ConstUniquePtr<BasicTimeZone> {
    #[inline]
    pub unsafe fn reset_basic_time_zone(this: *mut Self, __p: *const BasicTimeZone) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BasicTimeZone> { _empty: 0, _of: std::marker::PhantomData }.call_basic_time_zone(tmp);
        }
    }
}

impl ConstUniquePtr<RegisterConfiguration> {
    #[inline]
    pub unsafe fn reset_register_configuration(this: *mut Self, __p: *const RegisterConfiguration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RegisterConfiguration> { _empty: 0, _of: std::marker::PhantomData }
                .call_register_configuration_const(tmp);
        }
    }
}

impl UniquePtrCustomSpaceBase {
    #[inline]
    pub unsafe fn reset_custom_space_base(this: *mut Self, __p: *mut CustomSpaceBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CustomSpaceBase> { _empty: 0, _of: std::marker::PhantomData }.call_custom_space_base(tmp);
        }
    }
}

impl UniquePtrConcurrentMarkingTask {
    #[inline]
    pub unsafe fn reset_concurrent_marking_task(this: *mut Self, __p: *mut ConcurrentMarkingTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_marking_task(tmp);
        }
    }
}

impl UniquePtrConcurrentSweepTask {
    #[inline]
    pub unsafe fn reset_concurrent_sweep_task(this: *mut Self, __p: *mut ConcurrentSweepTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentSweepTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_sweep_task(tmp);
        }
    }
}

impl UniquePtrFreeHandlerBase {
    #[inline]
    pub unsafe fn reset_free_handler_base(this: *mut Self, __p: *mut FreeHandlerBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FreeHandlerBase> { _empty: 0, _of: std::marker::PhantomData }.call_free_handler_base(tmp);
        }
    }
}

impl UniquePtrVerificationVisitor {
    #[inline]
    pub unsafe fn reset_verification_visitor(this: *mut Self, __p: *mut VerificationVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_verification_visitor(tmp);
        }
    }
}

impl UniquePtrBaseSpace {
    #[inline]
    pub unsafe fn reset_base_space(this: *mut Self, __p: *mut BaseSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BaseSpace> { _empty: 0, _of: std::marker::PhantomData }.call_base_space(tmp);
        }
    }
}

impl UniquePtrConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn reset_concurrent_marking_visitor(this: *mut Self, __p: *mut ConcurrentMarkingVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_marking_visitor(tmp);
        }
    }
}

impl UniquePtrGCTask {
    #[inline]
    pub unsafe fn reset_gc_task(this: *mut Self, __p: *mut GCInvokerImplGCTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GCInvokerImplGCTask> { _empty: 0, _of: std::marker::PhantomData }.call_gc_task(tmp);
        }
    }
}

impl UniquePtrHeap_2 {
    #[inline]
    pub unsafe fn reset_heap(this: *mut Self, __p: *mut crate::src::heap::cppgc_internal::heap::Heap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<crate::src::heap::cppgc_internal::heap::Heap> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap(tmp);
        }
    }
}

impl UniquePtrLargePageSpace {
    #[inline]
    pub unsafe fn reset_large_page_space(this: *mut Self, __p: *mut LargePageSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LargePageSpace> { _empty: 0, _of: std::marker::PhantomData }.call_large_page_space(tmp);
        }
    }
}

impl UniquePtrMarker {
    #[inline]
    pub unsafe fn reset_marker(this: *mut Self, __p: *mut Marker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Marker> { _empty: 0, _of: std::marker::PhantomData }.call_marker(tmp);
        }
    }
}

impl UniquePtrMarkerBase {
    #[inline]
    pub unsafe fn reset_marker_base(this: *mut Self, __p: *mut MarkerBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MarkerBase> { _empty: 0, _of: std::marker::PhantomData }.call_marker_base(tmp);
        }
    }
}

impl UniquePtrIncrementalMarkingTask {
    #[inline]
    pub unsafe fn reset_incremental_marking_task(this: *mut Self, __p: *mut IncrementalMarkingTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementalMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_incremental_marking_task(tmp);
        }
    }
}

impl UniquePtrMarkingStateBase {
    #[inline]
    pub unsafe fn reset_marking_state_base(this: *mut Self, __p: *mut MarkingStateBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MarkingStateBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_marking_state_base(tmp);
        }
    }
}

impl UniquePtrMetricRecorder {
    #[inline]
    pub unsafe fn reset_metric_recorder(this: *mut Self, __p: *mut MetricRecorder) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MetricRecorder> { _empty: 0, _of: std::marker::PhantomData }.call_metric_recorder(tmp);
        }
    }
}

impl UniquePtrNormalPageSpace {
    #[inline]
    pub unsafe fn reset_normal_page_space(this: *mut Self, __p: *mut NormalPageSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NormalPageSpace> { _empty: 0, _of: std::marker::PhantomData }.call_normal_page_space(tmp);
        }
    }
}

impl UniquePtrIncrementalSweepTask {
    #[inline]
    pub unsafe fn reset_incremental_sweep_task(this: *mut Self, __p: *mut IncrementalSweepTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementalSweepTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_incremental_sweep_task(tmp);
        }
    }
}

impl UniquePtrSweepingOnMutatorThreadObserver {
    #[inline]
    pub unsafe fn reset_sweeping_on_mutator_thread_observer(
        this: *mut Self,
        __p: *mut SweepingOnMutatorThreadObserver,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SweepingOnMutatorThreadObserver> { _empty: 0, _of: std::marker::PhantomData }
                .call_sweeping_on_mutator_thread_observer(tmp);
        }
    }
}

impl UniquePtrWeakCallbackJobTask {
    #[inline]
    pub unsafe fn reset_weak_callback_job_task(this: *mut Self, __p: *mut WeakCallbackJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WeakCallbackJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_weak_callback_job_task(tmp);
        }
    }
}

impl UniquePtrBreakIterator {
    #[inline]
    pub unsafe fn reset_break_iterator(this: *mut Self, __p: *mut BreakIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }.call_break_iterator(tmp);
        }
    }
}

impl UniquePtrCalendar {
    #[inline]
    pub unsafe fn reset_calendar(this: *mut Self, __p: *mut Calendar) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Calendar> { _empty: 0, _of: std::marker::PhantomData }.call_calendar(tmp);
        }
    }
}

impl UniquePtrCollator {
    #[inline]
    pub unsafe fn reset_collator(this: *mut Self, __p: *mut Collator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Collator> { _empty: 0, _of: std::marker::PhantomData }.call_collator(tmp);
        }
    }
}

impl UniquePtrDateIntervalFormat {
    #[inline]
    pub unsafe fn reset_date_interval_format(this: *mut Self, __p: *mut DateIntervalFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DateIntervalFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_date_interval_format(tmp);
        }
    }
}

impl UniquePtrDateTimePatternGenerator {
    #[inline]
    pub unsafe fn reset_date_time_pattern_generator(this: *mut Self, __p: *mut DateTimePatternGenerator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DateTimePatternGenerator> { _empty: 0, _of: std::marker::PhantomData }
                .call_date_time_pattern_generator(tmp);
        }
    }
}

impl UniquePtrListFormatter {
    #[inline]
    pub unsafe fn reset_list_formatter(this: *mut Self, __p: *mut ListFormatter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }.call_list_formatter(tmp);
        }
    }
}

impl UniquePtrLocale {
    #[inline]
    pub unsafe fn reset_locale(this: *mut Self, __p: *mut Locale) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Locale> { _empty: 0, _of: std::marker::PhantomData }.call_locale(tmp);
        }
    }
}

impl UniquePtrLocaleDisplayNames {
    #[inline]
    pub unsafe fn reset_locale_display_names(this: *mut Self, __p: *mut LocaleDisplayNames) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LocaleDisplayNames> { _empty: 0, _of: std::marker::PhantomData }
                .call_locale_display_names(tmp);
        }
    }
}

impl UniquePtrNumberingSystem {
    #[inline]
    pub unsafe fn reset_numbering_system(this: *mut Self, __p: *mut NumberingSystem) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NumberingSystem> { _empty: 0, _of: std::marker::PhantomData }.call_numbering_system(tmp);
        }
    }
}

impl UniquePtrPluralRules {
    #[inline]
    pub unsafe fn reset_plural_rules(this: *mut Self, __p: *mut PluralRules) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PluralRules> { _empty: 0, _of: std::marker::PhantomData }.call_plural_rules(tmp);
        }
    }
}

impl UniquePtrSimpleDateFormat {
    #[inline]
    pub unsafe fn reset_simple_date_format(this: *mut Self, __p: *mut SimpleDateFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SimpleDateFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_simple_date_format(tmp);
        }
    }
}

impl UniquePtrStringEnumeration {
    #[inline]
    pub unsafe fn reset_string_enumeration(this: *mut Self, __p: *mut StringEnumeration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringEnumeration> { _empty: 0, _of: std::marker::PhantomData }
                .call_string_enumeration(tmp);
        }
    }
}

impl UniquePtrTimeZone {
    #[inline]
    pub unsafe fn reset_time_zone(this: *mut Self, __p: *mut TimeZone) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TimeZone> { _empty: 0, _of: std::marker::PhantomData }.call_time_zone(tmp);
        }
    }
}

impl UniquePtrUnicodeString {
    #[inline]
    pub unsafe fn reset_unicode_string(this: *mut Self, __p: *mut UnicodeString) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnicodeString> { _empty: 0, _of: std::marker::PhantomData }.call_unicode_string(tmp);
        }
    }
}

impl UniquePtrI8EmptyState {
    #[inline]
    pub unsafe fn reset_i8___empty_state(this: *mut Self, __p: *mut __empty_state) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<__empty_state> { _empty: 0, _of: std::marker::PhantomData }.call_i8___empty_state(tmp);
        }
    }
}

impl UniquePtrI8Loop {
    #[inline]
    pub unsafe fn reset_i8___loop(this: *mut Self, __p: *mut __loop) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<__loop> { _empty: 0, _of: std::marker::PhantomData }.call_i8___loop(tmp);
        }
    }
}

impl UniquePtrI8Node {
    #[inline]
    pub unsafe fn reset_i8___node(this: *mut Self, __p: *mut __node) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<__node> { _empty: 0, _of: std::marker::PhantomData }.call_i8___node(tmp);
        }
    }
}

impl UniquePtrThreadStruct {
    #[inline]
    pub unsafe fn reset_thread_struct(this: *mut Self, __p: *mut __thread_struct) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<__thread_struct> { _empty: 0, _of: std::marker::PhantomData }.call_thread_struct(tmp);
        }
    }
}

impl UniquePtrOstream {
    #[inline]
    pub unsafe fn reset_ostream(this: *mut Self, __p: *mut basic_ostream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<basic_ostream> { _empty: 0, _of: std::marker::PhantomData }.call_ostream(tmp);
        }
    }
}

impl unique_ptr<u8, SandboxFreeDeleter> {
    #[inline]
    pub unsafe fn reset_u8(this: *mut Self, __p: *mut u8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            SandboxFreeDeleter { _empty: 0 }.call(tmp as *mut rt::c_void);
        }
    }
}

impl UniquePtrAllocationProfile {
    #[inline]
    pub unsafe fn reset_allocation_profile(this: *mut Self, __p: *mut AllocationProfile) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocationProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocation_profile(tmp);
        }
    }
}

impl UniquePtrArrayBufferAllocator {
    #[inline]
    pub unsafe fn reset_array_buffer_allocator(this: *mut Self, __p: *mut ArrayBufferAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ArrayBufferAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_array_buffer_allocator(tmp);
        }
    }
}

impl UniquePtrConvertableToTraceFormat {
    #[inline]
    pub unsafe fn reset_convertable_to_trace_format(this: *mut Self, __p: *mut ConvertableToTraceFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConvertableToTraceFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_convertable_to_trace_format(tmp);
        }
    }
}

impl UniquePtrCustomSpaceStatisticsReceiver {
    #[inline]
    pub unsafe fn reset_custom_space_statistics_receiver(this: *mut Self, __p: *mut CustomSpaceStatisticsReceiver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CustomSpaceStatisticsReceiver> { _empty: 0, _of: std::marker::PhantomData }
                .call_custom_space_statistics_receiver(tmp);
        }
    }
}

impl UniquePtrDiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn reset_discarded_samples_delegate(this: *mut Self, __p: *mut DiscardedSamplesDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DiscardedSamplesDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_discarded_samples_delegate(tmp);
        }
    }
}

impl UniquePtrEmbedderGraphNode {
    #[inline]
    pub unsafe fn reset_embedder_graph_node(this: *mut Self, __p: *mut EmbedderGraphNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmbedderGraphNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_embedder_graph_node(tmp);
        }
    }
}

impl UniquePtrExtension {
    #[inline]
    pub unsafe fn reset_extension(this: *mut Self, __p: *mut Extension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Extension> { _empty: 0, _of: std::marker::PhantomData }.call_extension(tmp);
        }
    }
}

impl UniquePtrJobHandle {
    #[inline]
    pub unsafe fn reset_job_handle(this: *mut Self, __p: *mut JobHandle) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobHandle> { _empty: 0, _of: std::marker::PhantomData }.call_job_handle(tmp);
        }
    }
}

impl UniquePtrJobTask {
    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut JobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTask> { _empty: 0, _of: std::marker::PhantomData }.call_job_task(tmp);
        }
    }
}

impl UniquePtrMeasureMemoryDelegate {
    #[inline]
    pub unsafe fn reset_measure_memory_delegate(this: *mut Self, __p: *mut MeasureMemoryDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MeasureMemoryDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_measure_memory_delegate(tmp);
        }
    }
}

impl UniquePtrPageAllocator {
    #[inline]
    pub unsafe fn reset_page_allocator(this: *mut Self, __p: *mut PageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PageAllocator> { _empty: 0, _of: std::marker::PhantomData }.call_page_allocator(tmp);
        }
    }
}

impl UniquePtrPlatform {
    #[inline]
    pub unsafe fn reset_platform(this: *mut Self, __p: *mut Platform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Platform> { _empty: 0, _of: std::marker::PhantomData }.call_platform(tmp);
        }
    }
}

impl UniquePtrScopedBlockingCall {
    #[inline]
    pub unsafe fn reset_scoped_blocking_call(this: *mut Self, __p: *mut ScopedBlockingCall) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScopedBlockingCall> { _empty: 0, _of: std::marker::PhantomData }
                .call_scoped_blocking_call(tmp);
        }
    }
}

impl UniquePtrScopedBoostablePriority {
    #[inline]
    pub unsafe fn reset_scoped_boostable_priority(this: *mut Self, __p: *mut ScopedBoostablePriority) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScopedBoostablePriority> { _empty: 0, _of: std::marker::PhantomData }
                .call_scoped_boostable_priority(tmp);
        }
    }
}

impl UniquePtrExternalSourceStream {
    #[inline]
    pub unsafe fn reset_external_source_stream(this: *mut Self, __p: *mut ExternalSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_source_stream(tmp);
        }
    }
}

impl UniquePtrExternalSourceStreamBase {
    #[inline]
    pub unsafe fn reset_external_source_stream_base(this: *mut Self, __p: *mut ExternalSourceStreamBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalSourceStreamBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_source_stream_base(tmp);
        }
    }
}

impl UniquePtrFlexibleExternalSourceStream {
    #[inline]
    pub unsafe fn reset_flexible_external_source_stream(this: *mut Self, __p: *mut FlexibleExternalSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FlexibleExternalSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_flexible_external_source_stream(tmp);
        }
    }
}

impl UniquePtrTracingController {
    #[inline]
    pub unsafe fn reset_tracing_controller(this: *mut Self, __p: *mut TracingController) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracingController> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_controller(tmp);
        }
    }
}

impl UniquePtrBoundedPageAllocator {
    #[inline]
    pub unsafe fn reset_bounded_page_allocator(this: *mut Self, __p: *mut BoundedPageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BoundedPageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_bounded_page_allocator(tmp);
        }
    }
}

impl UniquePtrEmulatedVirtualAddressSubspace {
    #[inline]
    pub unsafe fn reset_emulated_virtual_address_subspace(this: *mut Self, __p: *mut EmulatedVirtualAddressSubspace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmulatedVirtualAddressSubspace> { _empty: 0, _of: std::marker::PhantomData }
                .call_emulated_virtual_address_subspace(tmp);
        }
    }
}

impl UniquePtrMemoryMappedFile {
    #[inline]
    pub unsafe fn reset_memory_mapped_file(this: *mut Self, __p: *mut MemoryMappedFile) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MemoryMappedFile> { _empty: 0, _of: std::marker::PhantomData }
                .call_memory_mapped_file(tmp);
        }
    }
}

impl UniquePtrPageAllocator_2 {
    #[inline]
    pub unsafe fn reset_page_allocator(this: *mut Self, __p: *mut page_allocator::PageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<page_allocator::PageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_page_allocator(tmp);
        }
    }
}

impl UniquePtrVirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn reset_virtual_address_space_page_allocator(
        this: *mut Self,
        __p: *mut VirtualAddressSpacePageAllocator,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_virtual_address_space_page_allocator(tmp);
        }
    }
}

impl UniquePtrPlatform_2 {
    #[inline]
    pub unsafe fn reset_platform(this: *mut Self, __p: *mut bigint::Platform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<bigint::Platform> { _empty: 0, _of: std::marker::PhantomData }.call_platform(tmp);
        }
    }
}

impl UniquePtrPropertyIterator {
    #[inline]
    pub unsafe fn reset_property_iterator(this: *mut Self, __p: *mut PropertyIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PropertyIterator> { _empty: 0, _of: std::marker::PhantomData }.call_property_iterator(tmp);
        }
    }
}

impl UniquePtrScopeIterator {
    #[inline]
    pub unsafe fn reset_scope_iterator(this: *mut Self, __p: *mut ScopeIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScopeIterator> { _empty: 0, _of: std::marker::PhantomData }.call_scope_iterator(tmp);
        }
    }
}

impl UniquePtrStackTraceIterator {
    #[inline]
    pub unsafe fn reset_stack_trace_iterator(this: *mut Self, __p: *mut StackTraceIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StackTraceIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_stack_trace_iterator(tmp);
        }
    }
}

impl UniquePtrAsyncCompilationResolver {
    #[inline]
    pub unsafe fn reset_async_compilation_resolver(this: *mut Self, __p: *mut AsyncCompilationResolver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_async_compilation_resolver(tmp);
        }
    }
}

impl UniquePtrAsyncGC {
    #[inline]
    pub unsafe fn reset_async_gc(this: *mut Self, __p: *mut AsyncGC) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncGC> { _empty: 0, _of: std::marker::PhantomData }.call_async_gc(tmp);
        }
    }
}

impl UniquePtrBackgroundCollectionInterruptTask {
    #[inline]
    pub unsafe fn reset_background_collection_interrupt_task(
        this: *mut Self,
        __p: *mut BackgroundCollectionInterruptTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BackgroundCollectionInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_background_collection_interrupt_task(tmp);
        }
    }
}

impl UniquePtrCancelableFuncTask {
    #[inline]
    pub unsafe fn reset_cancelable_func_task(this: *mut Self, __p: *mut CancelableFuncTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CancelableFuncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_cancelable_func_task(tmp);
        }
    }
}

impl UniquePtrCancelableIdleFuncTask {
    #[inline]
    pub unsafe fn reset_cancelable_idle_func_task(this: *mut Self, __p: *mut CancelableIdleFuncTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CancelableIdleFuncTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_cancelable_idle_func_task(tmp);
        }
    }
}

impl UniquePtrCollectCustomSpaceStatisticsAtLastGCTask {
    #[inline]
    pub unsafe fn reset_collect_custom_space_statistics_at_last_gc_task(
        this: *mut Self,
        __p: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CollectCustomSpaceStatisticsAtLastGCTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_collect_custom_space_statistics_at_last_gc_task(tmp);
        }
    }
}

impl UniquePtrDebugWasmScopeIterator {
    #[inline]
    pub unsafe fn reset_debug_wasm_scope_iterator(this: *mut Self, __p: *mut DebugWasmScopeIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DebugWasmScopeIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_debug_wasm_scope_iterator(tmp);
        }
    }
}

impl UniquePtrDefaultAssemblerBuffer {
    #[inline]
    pub unsafe fn reset_default_assembler_buffer(this: *mut Self, __p: *mut DefaultAssemblerBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultAssemblerBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_default_assembler_buffer(tmp);
        }
    }
}

impl UniquePtrExternalAssemblerBufferImpl {
    #[inline]
    pub unsafe fn reset_external_assembler_buffer_impl(this: *mut Self, __p: *mut ExternalAssemblerBufferImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalAssemblerBufferImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_assembler_buffer_impl(tmp);
        }
    }
}

impl UniquePtrICU4CPluralRulesBackend {
    #[inline]
    pub unsafe fn reset_icu4_c_plural_rules_backend(this: *mut Self, __p: *mut ICU4CPluralRulesBackend) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ICU4CPluralRulesBackend> { _empty: 0, _of: std::marker::PhantomData }
                .call_icu4_c_plural_rules_backend(tmp);
        }
    }
}

impl UniquePtrInstantiateBytesResultResolver {
    #[inline]
    pub unsafe fn reset_instantiate_bytes_result_resolver(this: *mut Self, __p: *mut InstantiateBytesResultResolver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InstantiateBytesResultResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_instantiate_bytes_result_resolver(tmp);
        }
    }
}

impl UniquePtrJsonTraceValue {
    #[inline]
    pub unsafe fn reset_json_trace_value(this: *mut Self, __p: *mut JsonTraceValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JsonTraceValue> { _empty: 0, _of: std::marker::PhantomData }.call_json_trace_value(tmp);
        }
    }
}

impl UniquePtrMoveListenerImpl {
    #[inline]
    pub unsafe fn reset_move_listener_impl(this: *mut Self, __p: *mut MoveListenerImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MoveListenerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_move_listener_impl(tmp);
        }
    }
}

impl UniquePtrParallelClearingJob {
    #[inline]
    pub unsafe fn reset_parallel_clearing_job(this: *mut Self, __p: *mut ParallelClearingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParallelClearingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_parallel_clearing_job(tmp);
        }
    }
}

impl UniquePtrRememberedSetUpdatingItem {
    #[inline]
    pub unsafe fn reset_remembered_set_updating_item(this: *mut Self, __p: *mut RememberedSetUpdatingItem) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RememberedSetUpdatingItem> { _empty: 0, _of: std::marker::PhantomData }
                .call_remembered_set_updating_item(tmp);
        }
    }
}

impl UniquePtrRunInterruptsTask {
    #[inline]
    pub unsafe fn reset_run_interrupts_task(this: *mut Self, __p: *mut RunInterruptsTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RunInterruptsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_run_interrupts_task(tmp);
        }
    }
}

impl UniquePtrSourceStream {
    #[inline]
    pub unsafe fn reset_source_stream(this: *mut Self, __p: *mut SourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SourceStream> { _empty: 0, _of: std::marker::PhantomData }.call_source_stream(tmp);
        }
    }
}

impl UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline]
    pub unsafe fn reset_sweeping_on_mutator_thread_for_global_handles_observer(
        this: *mut Self,
        __p: *mut SweepingOnMutatorThreadForGlobalHandlesObserver,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SweepingOnMutatorThreadForGlobalHandlesObserver> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_sweeping_on_mutator_thread_for_global_handles_observer(tmp);
        }
    }
}

impl UniquePtrUnifiedHeapVerificationVisitor {
    #[inline]
    pub unsafe fn reset_unified_heap_verification_visitor(this: *mut Self, __p: *mut UnifiedHeapVerificationVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnifiedHeapVerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_unified_heap_verification_visitor(tmp);
        }
    }
}

impl UniquePtrActivateMemoryReducerTask {
    #[inline]
    pub unsafe fn reset_activate_memory_reducer_task(this: *mut Self, __p: *mut ActivateMemoryReducerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ActivateMemoryReducerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_activate_memory_reducer_task(tmp);
        }
    }
}

impl UniquePtrAllocationObserver {
    #[inline]
    pub unsafe fn reset_allocation_observer(this: *mut Self, __p: *mut AllocationObserver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocationObserver> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocation_observer(tmp);
        }
    }
}

impl UniquePtrAllocatorPolicy {
    #[inline]
    pub unsafe fn reset_allocator_policy(this: *mut Self, __p: *mut AllocatorPolicy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocatorPolicy> { _empty: 0, _of: std::marker::PhantomData }.call_allocator_policy(tmp);
        }
    }
}

impl UniquePtrSweepingJob {
    #[inline]
    pub unsafe fn reset_sweeping_job(this: *mut Self, __p: *mut SweepingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SweepingJob> { _empty: 0, _of: std::marker::PhantomData }.call_sweeping_job(tmp);
        }
    }
}

impl UniquePtrAssemblerBuffer {
    #[inline]
    pub unsafe fn reset_assembler_buffer(this: *mut Self, __p: *mut AssemblerBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AssemblerBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_assembler_buffer(tmp);
        }
    }
}

impl UniquePtrAsyncWaiterTimeoutTask {
    #[inline]
    pub unsafe fn reset_async_waiter_timeout_task(this: *mut Self, __p: *mut AsyncWaiterTimeoutTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncWaiterTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_async_waiter_timeout_task(tmp);
        }
    }
}

impl UniquePtrCancelableIdleTask {
    #[inline]
    pub unsafe fn reset_cancelable_idle_task(this: *mut Self, __p: *mut CancelableIdleTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CancelableIdleTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_cancelable_idle_task(tmp);
        }
    }
}

impl UniquePtrCancelableTask {
    #[inline]
    pub unsafe fn reset_cancelable_task(this: *mut Self, __p: *mut CancelableTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CancelableTask> { _empty: 0, _of: std::marker::PhantomData }.call_cancelable_task(tmp);
        }
    }
}

impl UniquePtrCodeAddressMap {
    #[inline]
    pub unsafe fn reset_code_address_map(this: *mut Self, __p: *mut CodeAddressMap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeAddressMap> { _empty: 0, _of: std::marker::PhantomData }.call_code_address_map(tmp);
        }
    }
}

impl UniquePtrCodeLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_code_large_object_space(this: *mut Self, __p: *mut CodeLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_code_large_object_space(tmp);
        }
    }
}

impl UniquePtrCodeRange {
    #[inline]
    pub unsafe fn reset_code_range(this: *mut Self, __p: *mut CodeRange) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeRange> { _empty: 0, _of: std::marker::PhantomData }.call_code_range(tmp);
        }
    }
}

impl UniquePtrCodeSpace {
    #[inline]
    pub unsafe fn reset_code_space(this: *mut Self, __p: *mut CodeSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeSpace> { _empty: 0, _of: std::marker::PhantomData }.call_code_space(tmp);
        }
    }
}

impl UniquePtrJobTaskMajor {
    #[inline]
    pub unsafe fn reset_job_task_major(this: *mut Self, __p: *mut JobTaskMajor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTaskMajor> { _empty: 0, _of: std::marker::PhantomData }.call_job_task_major(tmp);
        }
    }
}

impl UniquePtrJobTaskMinor {
    #[inline]
    pub unsafe fn reset_job_task_minor(this: *mut Self, __p: *mut JobTaskMinor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTaskMinor> { _empty: 0, _of: std::marker::PhantomData }.call_job_task_minor(tmp);
        }
    }
}

impl UniquePtrConcurrentUnifiedHeapMarkingVisitor {
    #[inline]
    pub unsafe fn reset_concurrent_unified_heap_marking_visitor(
        this: *mut Self,
        __p: *mut ConcurrentUnifiedHeapMarkingVisitor,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentUnifiedHeapMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_unified_heap_marking_visitor(tmp);
        }
    }
}

impl UniquePtrConservativeTracedHandlesMarkingVisitor {
    #[inline]
    pub unsafe fn reset_conservative_traced_handles_marking_visitor(
        this: *mut Self,
        __p: *mut ConservativeTracedHandlesMarkingVisitor,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConservativeTracedHandlesMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_conservative_traced_handles_marking_visitor(tmp);
        }
    }
}

impl UniquePtrCppHeap_2 {
    #[inline]
    pub unsafe fn reset_cpp_heap(this: *mut Self, __p: *mut cpp_heap::CppHeap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<cpp_heap::CppHeap> { _empty: 0, _of: std::marker::PhantomData }.call_cpp_heap(tmp);
        }
    }
}

impl UniquePtrMetricRecorderAdapter {
    #[inline]
    pub unsafe fn reset_metric_recorder_adapter(this: *mut Self, __p: *mut MetricRecorderAdapter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MetricRecorderAdapter> { _empty: 0, _of: std::marker::PhantomData }
                .call_metric_recorder_adapter(tmp);
        }
    }
}

impl UniquePtrCpuProfileMaxSamplesCallbackTask {
    #[inline]
    pub unsafe fn reset_cpu_profile_max_samples_callback_task(
        this: *mut Self,
        __p: *mut CpuProfileMaxSamplesCallbackTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CpuProfileMaxSamplesCallbackTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_cpu_profile_max_samples_callback_task(tmp);
        }
    }
}

impl UniquePtrCpuTraceMarkExtension {
    #[inline]
    pub unsafe fn reset_cpu_trace_mark_extension(this: *mut Self, __p: *mut CpuTraceMarkExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CpuTraceMarkExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_cpu_trace_mark_extension(tmp);
        }
    }
}

impl UniquePtrTemporaryObjectsTracker {
    #[inline]
    pub unsafe fn reset_temporary_objects_tracker(this: *mut Self, __p: *mut TemporaryObjectsTracker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TemporaryObjectsTracker> { _empty: 0, _of: std::marker::PhantomData }
                .call_temporary_objects_tracker(tmp);
        }
    }
}

impl UniquePtrDebugPropertyIterator {
    #[inline]
    pub unsafe fn reset_debug_property_iterator(this: *mut Self, __p: *mut DebugPropertyIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DebugPropertyIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_debug_property_iterator(tmp);
        }
    }
}

impl UniquePtrDebugScopeIterator {
    #[inline]
    pub unsafe fn reset_debug_scope_iterator(this: *mut Self, __p: *mut DebugScopeIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DebugScopeIterator> { _empty: 0, _of: std::marker::PhantomData }
                .call_debug_scope_iterator(tmp);
        }
    }
}

impl UniquePtrDisplayNamesInternal {
    #[inline]
    pub unsafe fn reset_display_names_internal(this: *mut Self, __p: *mut DisplayNamesInternal) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DisplayNamesInternal> { _empty: 0, _of: std::marker::PhantomData }
                .call_display_names_internal(tmp);
        }
    }
}

impl UniquePtrExternalizeStringExtension {
    #[inline]
    pub unsafe fn reset_externalize_string_extension(this: *mut Self, __p: *mut ExternalizeStringExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalizeStringExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_externalize_string_extension(tmp);
        }
    }
}

impl UniquePtrFinalizationRegistryCleanupTask {
    #[inline]
    pub unsafe fn reset_finalization_registry_cleanup_task(this: *mut Self, __p: *mut FinalizationRegistryCleanupTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FinalizationRegistryCleanupTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_finalization_registry_cleanup_task(tmp);
        }
    }
}

impl UniquePtrGCExtension {
    #[inline]
    pub unsafe fn reset_gc_extension(this: *mut Self, __p: *mut GCExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GCExtension> { _empty: 0, _of: std::marker::PhantomData }.call_gc_extension(tmp);
        }
    }
}

impl UniquePtrGlobalSafepointInterruptTask {
    #[inline]
    pub unsafe fn reset_global_safepoint_interrupt_task(this: *mut Self, __p: *mut GlobalSafepointInterruptTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GlobalSafepointInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_global_safepoint_interrupt_task(tmp);
        }
    }
}

impl UniquePtrAllocationTrackerForDebugging {
    #[inline]
    pub unsafe fn reset_allocation_tracker_for_debugging(this: *mut Self, __p: *mut AllocationTrackerForDebugging) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocationTrackerForDebugging> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocation_tracker_for_debugging(tmp);
        }
    }
}

impl UniquePtrHeapEntriesAllocator {
    #[inline]
    pub unsafe fn reset_heap_entries_allocator(this: *mut Self, __p: *mut HeapEntriesAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapEntriesAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_entries_allocator(tmp);
        }
    }
}

impl UniquePtrHeapObjectsFilter {
    #[inline]
    pub unsafe fn reset_heap_objects_filter(this: *mut Self, __p: *mut HeapObjectsFilter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapObjectsFilter> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_objects_filter(tmp);
        }
    }
}

impl UniquePtrHeapProfiler {
    #[inline]
    pub unsafe fn reset_heap_profiler(this: *mut Self, __p: *mut HeapProfiler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapProfiler> { _empty: 0, _of: std::marker::PhantomData }.call_heap_profiler(tmp);
        }
    }
}

impl UniquePtrHeapProfilerNativeMoveListener {
    #[inline]
    pub unsafe fn reset_heap_profiler_native_move_listener(this: *mut Self, __p: *mut HeapProfilerNativeMoveListener) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapProfilerNativeMoveListener> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_profiler_native_move_listener(tmp);
        }
    }
}

impl UniquePtrHeartbeatTask {
    #[inline]
    pub unsafe fn reset_heartbeat_task(this: *mut Self, __p: *mut HeartbeatTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeartbeatTask> { _empty: 0, _of: std::marker::PhantomData }.call_heartbeat_task(tmp);
        }
    }
}

impl UniquePtrCanonicalHandlesMap {
    #[inline]
    pub unsafe fn reset_canonical_handles_map(this: *mut Self, __p: *mut IdentityMapZoneAllocationPolicy<*mut usize>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IdentityMapZoneAllocationPolicy<*mut usize>> { _empty: 0, _of: std::marker::PhantomData }
                .call_canonical_handles_map(tmp);
        }
    }
}

impl UniquePtrIncrementalMarkingJobTask {
    #[inline]
    pub unsafe fn reset_incremental_marking_job_task(this: *mut Self, __p: *mut IncrementalMarkingJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementalMarkingJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_incremental_marking_job_task(tmp);
        }
    }
}

impl UniquePtrJitLogger {
    #[inline]
    pub unsafe fn reset_jit_logger(this: *mut Self, __p: *mut JitLogger) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JitLogger> { _empty: 0, _of: std::marker::PhantomData }.call_jit_logger(tmp);
        }
    }
}

impl UniquePtrJobTask_2 {
    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut LazyCompileDispatcherJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LazyCompileDispatcherJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl UniquePtrLimitBasedMemoryReducer {
    #[inline]
    pub unsafe fn reset_limit_based_memory_reducer(this: *mut Self, __p: *mut LimitBasedMemoryReducer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LimitBasedMemoryReducer> { _empty: 0, _of: std::marker::PhantomData }
                .call_limit_based_memory_reducer(tmp);
        }
    }
}

impl UniquePtrTimerTask {
    #[inline]
    pub unsafe fn reset_timer_task(this: *mut Self, __p: *mut LimitBasedMemoryReducerTimerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LimitBasedMemoryReducerTimerTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_timer_task(tmp);
        }
    }
}

impl UniquePtrLowLevelLogger {
    #[inline]
    pub unsafe fn reset_low_level_logger(this: *mut Self, __p: *mut LowLevelLogger) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LowLevelLogger> { _empty: 0, _of: std::marker::PhantomData }.call_low_level_logger(tmp);
        }
    }
}

impl UniquePtrMainMarkingVisitor {
    #[inline]
    pub unsafe fn reset_main_marking_visitor(this: *mut Self, __p: *mut MainMarkingVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MainMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_main_marking_visitor(tmp);
        }
    }
}

impl UniquePtrMeasureMemoryDelegate_2 {
    #[inline]
    pub unsafe fn reset_measure_memory_delegate(this: *mut Self, __p: *mut memory_measurement::MeasureMemoryDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<memory_measurement::MeasureMemoryDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_measure_memory_delegate(tmp);
        }
    }
}

impl UniquePtrReleasePooledChunksTask {
    #[inline]
    pub unsafe fn reset_release_pooled_chunks_task(this: *mut Self, __p: *mut ReleasePooledChunksTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ReleasePooledChunksTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_release_pooled_chunks_task(tmp);
        }
    }
}

impl UniquePtrMemoryPressureInterruptTask {
    #[inline]
    pub unsafe fn reset_memory_pressure_interrupt_task(this: *mut Self, __p: *mut MemoryPressureInterruptTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MemoryPressureInterruptTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_memory_pressure_interrupt_task(tmp);
        }
    }
}

impl UniquePtrMemoryReducer {
    #[inline]
    pub unsafe fn reset_memory_reducer(this: *mut Self, __p: *mut MemoryReducer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MemoryReducer> { _empty: 0, _of: std::marker::PhantomData }.call_memory_reducer(tmp);
        }
    }
}

impl UniquePtrTimerTask_2 {
    #[inline]
    pub unsafe fn reset_timer_task(this: *mut Self, __p: *mut MemoryReducerTimerTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MemoryReducerTimerTask> { _empty: 0, _of: std::marker::PhantomData }.call_timer_task(tmp);
        }
    }
}

impl UniquePtrMemoryReducerBase {
    #[inline]
    pub unsafe fn reset_memory_reducer_base(this: *mut Self, __p: *mut MemoryReducerBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MemoryReducerBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_memory_reducer_base(tmp);
        }
    }
}

impl UniquePtrMinorGCHeapGrowing {
    #[inline]
    pub unsafe fn reset_minor_gc_heap_growing(this: *mut Self, __p: *mut MinorGCHeapGrowing) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MinorGCHeapGrowing> { _empty: 0, _of: std::marker::PhantomData }
                .call_minor_gc_heap_growing(tmp);
        }
    }
}

impl UniquePtrMinorGCJobTask {
    #[inline]
    pub unsafe fn reset_minor_gc_job_task(this: *mut Self, __p: *mut MinorGCJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MinorGCJobTask> { _empty: 0, _of: std::marker::PhantomData }.call_minor_gc_job_task(tmp);
        }
    }
}

impl UniquePtrNewLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_new_large_object_space(this: *mut Self, __p: *mut NewLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NewLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_new_large_object_space(tmp);
        }
    }
}

impl UniquePtrObjectIterator {
    #[inline]
    pub unsafe fn reset_object_iterator(this: *mut Self, __p: *mut ObjectIterator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ObjectIterator> { _empty: 0, _of: std::marker::PhantomData }.call_object_iterator(tmp);
        }
    }
}

impl UniquePtrOldLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_old_large_object_space(this: *mut Self, __p: *mut OldLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OldLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_old_large_object_space(tmp);
        }
    }
}

impl UniquePtrOldSpace {
    #[inline]
    pub unsafe fn reset_old_space(this: *mut Self, __p: *mut OldSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OldSpace> { _empty: 0, _of: std::marker::PhantomData }.call_old_space(tmp);
        }
    }
}

impl UniquePtrOnHeapConsumedPreparseData {
    #[inline]
    pub unsafe fn reset_on_heap_consumed_preparse_data(this: *mut Self, __p: *mut OnHeapConsumedPreparseData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OnHeapConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_on_heap_consumed_preparse_data(tmp);
        }
    }
}

impl UniquePtrOptimizedCompilationJob {
    #[inline]
    pub unsafe fn reset_optimized_compilation_job(this: *mut Self, __p: *mut OptimizedCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OptimizedCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_optimized_compilation_job(tmp);
        }
    }
}

impl UniquePtrCompileTask_2 {
    #[inline]
    pub unsafe fn reset_compile_task(this: *mut Self, __p: *mut OptimizingCompileTaskExecutorCompileTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OptimizingCompileTaskExecutorCompileTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_compile_task(tmp);
        }
    }
}

impl UniquePtrPageEvacuationJob {
    #[inline]
    pub unsafe fn reset_page_evacuation_job(this: *mut Self, __p: *mut PageEvacuationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PageEvacuationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_page_evacuation_job(tmp);
        }
    }
}

impl UniquePtrPagedNewSpace {
    #[inline]
    pub unsafe fn reset_paged_new_space(this: *mut Self, __p: *mut PagedNewSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PagedNewSpace> { _empty: 0, _of: std::marker::PhantomData }.call_paged_new_space(tmp);
        }
    }
}

impl UniquePtrPagedSpaceAllocatorPolicy {
    #[inline]
    pub unsafe fn reset_paged_space_allocator_policy(this: *mut Self, __p: *mut PagedSpaceAllocatorPolicy) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PagedSpaceAllocatorPolicy> { _empty: 0, _of: std::marker::PhantomData }
                .call_paged_space_allocator_policy(tmp);
        }
    }
}

impl UniquePtrPerfBasicLogger {
    #[inline]
    pub unsafe fn reset_perf_basic_logger(this: *mut Self, __p: *mut PerfBasicLogger) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PerfBasicLogger> { _empty: 0, _of: std::marker::PhantomData }.call_perf_basic_logger(tmp);
        }
    }
}

impl UniquePtrPerfJitLogger {
    #[inline]
    pub unsafe fn reset_perf_jit_logger(this: *mut Self, __p: *mut PerfJitLogger) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PerfJitLogger> { _empty: 0, _of: std::marker::PhantomData }.call_perf_jit_logger(tmp);
        }
    }
}

impl UniquePtrPluralRulesInternal {
    #[inline]
    pub unsafe fn reset_plural_rules_internal(this: *mut Self, __p: *mut PluralRulesInternal) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PluralRulesInternal> { _empty: 0, _of: std::marker::PhantomData }
                .call_plural_rules_internal(tmp);
        }
    }
}

impl UniquePtrPointersUpdatingJob {
    #[inline]
    pub unsafe fn reset_pointers_updating_job(this: *mut Self, __p: *mut PointersUpdatingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PointersUpdatingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_pointers_updating_job(tmp);
        }
    }
}

impl UniquePtrProfiler {
    #[inline]
    pub unsafe fn reset_profiler(this: *mut Self, __p: *mut Profiler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Profiler> { _empty: 0, _of: std::marker::PhantomData }.call_profiler(tmp);
        }
    }
}

impl UniquePtrProfilerCodeObserver {
    #[inline]
    pub unsafe fn reset_profiler_code_observer(this: *mut Self, __p: *mut ProfilerCodeObserver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProfilerCodeObserver> { _empty: 0, _of: std::marker::PhantomData }
                .call_profiler_code_observer(tmp);
        }
    }
}

impl UniquePtrProfilerEventsProcessor {
    #[inline]
    pub unsafe fn reset_profiler_events_processor(this: *mut Self, __p: *mut ProfilerEventsProcessor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProfilerEventsProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_profiler_events_processor(tmp);
        }
    }
}

impl UniquePtrProfilerListener {
    #[inline]
    pub unsafe fn reset_profiler_listener(this: *mut Self, __p: *mut ProfilerListener) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProfilerListener> { _empty: 0, _of: std::marker::PhantomData }.call_profiler_listener(tmp);
        }
    }
}

impl UniquePtrResolveAsyncWaiterPromisesTask {
    #[inline]
    pub unsafe fn reset_resolve_async_waiter_promises_task(this: *mut Self, __p: *mut ResolveAsyncWaiterPromisesTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ResolveAsyncWaiterPromisesTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_resolve_async_waiter_promises_task(tmp);
        }
    }
}

impl UniquePtrSamplingThread {
    #[inline]
    pub unsafe fn reset_sampling_thread(this: *mut Self, __p: *mut SamplingThread) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SamplingThread> { _empty: 0, _of: std::marker::PhantomData }.call_sampling_thread(tmp);
        }
    }
}

impl UniquePtrJobTask_3 {
    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut QuarantinedPageSweeperJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<QuarantinedPageSweeperJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl UniquePtrScavengerJobTask {
    #[inline]
    pub unsafe fn reset_scavenger_job_task(this: *mut Self, __p: *mut ScavengerJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScavengerJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_scavenger_job_task(tmp);
        }
    }
}

impl UniquePtrSemiSpaceNewSpace {
    #[inline]
    pub unsafe fn reset_semi_space_new_space(this: *mut Self, __p: *mut SemiSpaceNewSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SemiSpaceNewSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_semi_space_new_space(tmp);
        }
    }
}

impl UniquePtrSharedLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_shared_large_object_space(this: *mut Self, __p: *mut SharedLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_large_object_space(tmp);
        }
    }
}

impl UniquePtrSharedReadOnlySpace {
    #[inline]
    pub unsafe fn reset_shared_read_only_space(this: *mut Self, __p: *mut SharedReadOnlySpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedReadOnlySpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_read_only_space(tmp);
        }
    }
}

impl UniquePtrSharedSpace {
    #[inline]
    pub unsafe fn reset_shared_space(this: *mut Self, __p: *mut SharedSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedSpace> { _empty: 0, _of: std::marker::PhantomData }.call_shared_space(tmp);
        }
    }
}

impl UniquePtrSharedTrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_shared_trusted_large_object_space(this: *mut Self, __p: *mut SharedTrustedLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedTrustedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_trusted_large_object_space(tmp);
        }
    }
}

impl UniquePtrSharedTrustedSpace {
    #[inline]
    pub unsafe fn reset_shared_trusted_space(this: *mut Self, __p: *mut SharedTrustedSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedTrustedSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_trusted_space(tmp);
        }
    }
}

impl UniquePtrSpace {
    #[inline]
    pub unsafe fn reset_space(this: *mut Self, __p: *mut Space) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Space> { _empty: 0, _of: std::marker::PhantomData }.call_space(tmp);
        }
    }
}

impl UniquePtrStatisticsExtension {
    #[inline]
    pub unsafe fn reset_statistics_extension(this: *mut Self, __p: *mut StatisticsExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StatisticsExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_statistics_extension(tmp);
        }
    }
}

impl UniquePtrStickySpace {
    #[inline]
    pub unsafe fn reset_sticky_space(this: *mut Self, __p: *mut StickySpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StickySpace> { _empty: 0, _of: std::marker::PhantomData }.call_sticky_space(tmp);
        }
    }
}

impl UniquePtrStressConcurrentAllocationTask {
    #[inline]
    pub unsafe fn reset_stress_concurrent_allocation_task(this: *mut Self, __p: *mut StressConcurrentAllocationTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StressConcurrentAllocationTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_stress_concurrent_allocation_task(tmp);
        }
    }
}

impl UniquePtrMajorSweeperJob {
    #[inline]
    pub unsafe fn reset_major_sweeper_job(this: *mut Self, __p: *mut MajorSweeperJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MajorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }.call_major_sweeper_job(tmp);
        }
    }
}

impl UniquePtrMinorSweeperJob {
    #[inline]
    pub unsafe fn reset_minor_sweeper_job(this: *mut Self, __p: *mut MinorSweeperJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MinorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }.call_minor_sweeper_job(tmp);
        }
    }
}

impl UniquePtrTaskOnContextDispose {
    #[inline]
    pub unsafe fn reset_task_on_context_dispose(this: *mut Self, __p: *mut TaskOnContextDispose) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TaskOnContextDispose> { _empty: 0, _of: std::marker::PhantomData }
                .call_task_on_context_dispose(tmp);
        }
    }
}

impl UniquePtrTicker {
    #[inline]
    pub unsafe fn reset_ticker(this: *mut Self, __p: *mut Ticker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Ticker> { _empty: 0, _of: std::marker::PhantomData }.call_ticker(tmp);
        }
    }
}

impl UniquePtrTracingCpuProfilerImpl {
    #[inline]
    pub unsafe fn reset_tracing_cpu_profiler_impl(this: *mut Self, __p: *mut TracingCpuProfilerImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracingCpuProfilerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_cpu_profiler_impl(tmp);
        }
    }
}

impl UniquePtrTriggerFailureExtension {
    #[inline]
    pub unsafe fn reset_trigger_failure_extension(this: *mut Self, __p: *mut TriggerFailureExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TriggerFailureExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_trigger_failure_extension(tmp);
        }
    }
}

impl UniquePtrTrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn reset_trusted_large_object_space(this: *mut Self, __p: *mut TrustedLargeObjectSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TrustedLargeObjectSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_trusted_large_object_space(tmp);
        }
    }
}

impl UniquePtrTrustedSpace {
    #[inline]
    pub unsafe fn reset_trusted_space(this: *mut Self, __p: *mut TrustedSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TrustedSpace> { _empty: 0, _of: std::marker::PhantomData }.call_trusted_space(tmp);
        }
    }
}

impl UniquePtrTurbofanCompilationJob {
    #[inline]
    pub unsafe fn reset_turbofan_compilation_job(this: *mut Self, __p: *mut TurbofanCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TurbofanCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_turbofan_compilation_job(tmp);
        }
    }
}

impl UniquePtrTypedSlots {
    #[inline]
    pub unsafe fn reset_typed_slots(this: *mut Self, __p: *mut TypedSlots) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TypedSlots> { _empty: 0, _of: std::marker::PhantomData }.call_typed_slots(tmp);
        }
    }
}

impl UniquePtrUnifiedHeapMarker {
    #[inline]
    pub unsafe fn reset_unified_heap_marker(this: *mut Self, __p: *mut UnifiedHeapMarker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnifiedHeapMarker> { _empty: 0, _of: std::marker::PhantomData }
                .call_unified_heap_marker(tmp);
        }
    }
}

impl UniquePtrUnoptimizedCompilationJob {
    #[inline]
    pub unsafe fn reset_unoptimized_compilation_job(this: *mut Self, __p: *mut UnoptimizedCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnoptimizedCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_unoptimized_compilation_job(tmp);
        }
    }
}

impl UniquePtrUnreachableObjectsFilter {
    #[inline]
    pub unsafe fn reset_unreachable_objects_filter(this: *mut Self, __p: *mut UnreachableObjectsFilter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnreachableObjectsFilter> { _empty: 0, _of: std::marker::PhantomData }
                .call_unreachable_objects_filter(tmp);
        }
    }
}

impl UniquePtrUpdatingItem {
    #[inline]
    pub unsafe fn reset_updating_item(this: *mut Self, __p: *mut UpdatingItem) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UpdatingItem> { _empty: 0, _of: std::marker::PhantomData }.call_updating_item(tmp);
        }
    }
}

impl UniquePtrUtf16CharacterStream {
    #[inline]
    pub unsafe fn reset_utf16_character_stream(this: *mut Self, __p: *mut Utf16CharacterStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Utf16CharacterStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_utf16_character_stream(tmp);
        }
    }
}

impl UniquePtrYoungGenerationMarkingVisitor {
    #[inline]
    pub unsafe fn reset_young_generation_marking_visitor(
        this: *mut Self,
        __p: *mut YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<
                YoungGenerationMarkingVisitorVtable<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_young_generation_marking_visitor(tmp);
        }
    }
}

impl UniquePtrZoneConsumedPreparseData {
    #[inline]
    pub unsafe fn reset_zone_consumed_preparse_data(this: *mut Self, __p: *mut ZoneConsumedPreparseData) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ZoneConsumedPreparseData> { _empty: 0, _of: std::marker::PhantomData }
                .call_zone_consumed_preparse_data(tmp);
        }
    }
}

impl UniquePtrJobDispatcher {
    #[inline]
    pub unsafe fn reset_job_dispatcher(this: *mut Self, __p: *mut JobDispatcher) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobDispatcher> { _empty: 0, _of: std::marker::PhantomData }.call_job_dispatcher(tmp);
        }
    }
}

impl UniquePtrCodeAssemblerTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn reset_code_assembler_turboshaft_compilation_job(
        this: *mut Self,
        __p: *mut CodeAssemblerTurboshaftCompilationJob,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeAssemblerTurboshaftCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_code_assembler_turboshaft_compilation_job(tmp);
        }
    }
}

impl UniquePtrCodeGenerator {
    #[inline]
    pub unsafe fn reset_code_generator(this: *mut Self, __p: *mut CodeGenerator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CodeGenerator> { _empty: 0, _of: std::marker::PhantomData }.call_code_generator(tmp);
        }
    }
}

impl UniquePtrPipelineCompilationJob {
    #[inline]
    pub unsafe fn reset_pipeline_compilation_job(this: *mut Self, __p: *mut PipelineCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PipelineCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_pipeline_compilation_job(tmp);
        }
    }
}

impl UniquePtrTurboshaftAssemblerBuiltinCompilationJob {
    #[inline]
    pub unsafe fn reset_turboshaft_assembler_builtin_compilation_job(
        this: *mut Self,
        __p: *mut TurboshaftAssemblerBuiltinCompilationJob,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TurboshaftAssemblerBuiltinCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_turboshaft_assembler_builtin_compilation_job(tmp);
        }
    }
}

impl UniquePtrWasmTurboshaftWrapperCompilationJob {
    #[inline]
    pub unsafe fn reset_wasm_turboshaft_wrapper_compilation_job(
        this: *mut Self,
        __p: *mut WasmTurboshaftWrapperCompilationJob,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WasmTurboshaftWrapperCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_wasm_turboshaft_wrapper_compilation_job(tmp);
        }
    }
}

impl UniquePtrTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn reset_turboshaft_compilation_job(this: *mut Self, __p: *mut TurboshaftCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TurboshaftCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_turboshaft_compilation_job(tmp);
        }
    }
}

impl UniquePtrInterpreterCompilationJob {
    #[inline]
    pub unsafe fn reset_interpreter_compilation_job(this: *mut Self, __p: *mut InterpreterCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InterpreterCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_interpreter_compilation_job(tmp);
        }
    }
}

impl unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
    #[inline]
    pub unsafe fn reset_known_node_aspects(this: *mut Self, __p: *mut KnownNodeAspects) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            KnownNodeAspectsDeleter { _empty: 0 }.call(tmp);
        }
    }
}

impl UniquePtrMaglevCompilationJob {
    #[inline]
    pub unsafe fn reset_maglev_compilation_job(this: *mut Self, __p: *mut MaglevCompilationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MaglevCompilationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_maglev_compilation_job(tmp);
        }
    }
}

impl UniquePtrJobTask_4 {
    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut MaglevConcurrentDispatcherJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MaglevConcurrentDispatcherJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl UniquePtrDelayedEventBase {
    #[inline]
    pub unsafe fn reset_delayed_event_base(this: *mut Self, __p: *mut DelayedEventBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DelayedEventBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_delayed_event_base(tmp);
        }
    }
}

impl UniquePtrRecorderTask {
    #[inline]
    pub unsafe fn reset_recorder_task(this: *mut Self, __p: *mut RecorderTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RecorderTask> { _empty: 0, _of: std::marker::PhantomData }.call_recorder_task(tmp);
        }
    }
}

impl UniquePtrRegExpMacroAssembler {
    #[inline]
    pub unsafe fn reset_regexp_macro_assembler(this: *mut Self, __p: *mut RegExpMacroAssembler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RegExpMacroAssembler> { _empty: 0, _of: std::marker::PhantomData }
                .call_regexp_macro_assembler(tmp);
        }
    }
}

impl UniquePtrBackgroundCompileJob {
    #[inline]
    pub unsafe fn reset_background_compile_job(this: *mut Self, __p: *mut BackgroundCompileJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BackgroundCompileJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_background_compile_job(tmp);
        }
    }
}

impl UniquePtrCallMoreFunctionsCanBeSerializedCallback {
    #[inline]
    pub unsafe fn reset_call_more_functions_can_be_serialized_callback(
        this: *mut Self,
        __p: *mut CallMoreFunctionsCanBeSerializedCallback,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallMoreFunctionsCanBeSerializedCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_call_more_functions_can_be_serialized_callback(tmp);
        }
    }
}

impl UniquePtrClearWeakScriptHandleTask {
    #[inline]
    pub unsafe fn reset_clear_weak_script_handle_task(this: *mut Self, __p: *mut ClearWeakScriptHandleTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ClearWeakScriptHandleTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_clear_weak_script_handle_task(tmp);
        }
    }
}

impl UniquePtrTriggerCodeCachingAfterTimeoutTask {
    #[inline]
    pub unsafe fn reset_trigger_code_caching_after_timeout_task(
        this: *mut Self,
        __p: *mut TriggerCodeCachingAfterTimeoutTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TriggerCodeCachingAfterTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_trigger_code_caching_after_timeout_task(tmp);
        }
    }
}

impl UniquePtrValidateFunctionsTask {
    #[inline]
    pub unsafe fn reset_validate_functions_task(this: *mut Self, __p: *mut ValidateFunctionsTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ValidateFunctionsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_validate_functions_task(tmp);
        }
    }
}

impl UniquePtrWasmGCForegroundTask {
    #[inline]
    pub unsafe fn reset_wasm_gc_foreground_task(this: *mut Self, __p: *mut WasmGCForegroundTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WasmGCForegroundTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_wasm_gc_foreground_task(tmp);
        }
    }
}

impl UniquePtrWriteOutPGOTask {
    #[inline]
    pub unsafe fn reset_write_out_pgo_task(this: *mut Self, __p: *mut WriteOutPGOTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WriteOutPGOTask> { _empty: 0, _of: std::marker::PhantomData }.call_write_out_pgo_task(tmp);
        }
    }
}

impl UniquePtrCompilationStateCallback {
    #[inline]
    pub unsafe fn reset_compilation_state_callback(this: *mut Self, __p: *mut CompilationStateCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CompilationStateCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_compilation_state_callback(tmp);
        }
    }
}

impl UniquePtrCompileStep {
    #[inline]
    pub unsafe fn reset_compile_step(this: *mut Self, __p: *mut CompileStep) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CompileStep> { _empty: 0, _of: std::marker::PhantomData }.call_compile_step(tmp);
        }
    }
}

impl UniquePtrCompileTask_3 {
    #[inline]
    pub unsafe fn reset_compile_task(this: *mut Self, __p: *mut AsyncCompileJobCompileTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncCompileJobCompileTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_compile_task(tmp);
        }
    }
}

impl UniquePtrAsyncStreamingProcessor {
    #[inline]
    pub unsafe fn reset_async_streaming_processor(this: *mut Self, __p: *mut AsyncStreamingProcessor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AsyncStreamingProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_async_streaming_processor(tmp);
        }
    }
}

impl UniquePtrCompilationEventCallback {
    #[inline]
    pub unsafe fn reset_compilation_event_callback(this: *mut Self, __p: *mut CompilationEventCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CompilationEventCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_compilation_event_callback(tmp);
        }
    }
}

impl UniquePtrDeserializeCodeTask {
    #[inline]
    pub unsafe fn reset_deserialize_code_task(this: *mut Self, __p: *mut DeserializeCodeTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DeserializeCodeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_deserialize_code_task(tmp);
        }
    }
}

impl UniquePtrInstantiationResultResolver {
    #[inline]
    pub unsafe fn reset_instantiation_result_resolver(this: *mut Self, __p: *mut InstantiationResultResolver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InstantiationResultResolver> { _empty: 0, _of: std::marker::PhantomData }
                .call_instantiation_result_resolver(tmp);
        }
    }
}

impl UniquePtrModuleDecoderImpl {
    #[inline]
    pub unsafe fn reset_module_decoder_impl(this: *mut Self, __p: *mut ModuleDecoderImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ModuleDecoderImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_module_decoder_impl(tmp);
        }
    }
}

impl UniquePtrOffsetsProvider {
    #[inline]
    pub unsafe fn reset_offsets_provider(this: *mut Self, __p: *mut OffsetsProvider) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OffsetsProvider> { _empty: 0, _of: std::marker::PhantomData }.call_offsets_provider(tmp);
        }
    }
}

impl UniquePtrStreamingDecoder {
    #[inline]
    pub unsafe fn reset_streaming_decoder(this: *mut Self, __p: *mut StreamingDecoder) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StreamingDecoder> { _empty: 0, _of: std::marker::PhantomData }.call_streaming_decoder(tmp);
        }
    }
}

impl UniquePtrDecodeFunctionBody {
    #[inline]
    pub unsafe fn reset_decode_function_body(this: *mut Self, __p: *mut StreamingDecoderDecodeFunctionBody) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StreamingDecoderDecodeFunctionBody> { _empty: 0, _of: std::marker::PhantomData }
                .call_decode_function_body(tmp);
        }
    }
}

impl UniquePtrDecodeFunctionLength {
    #[inline]
    pub unsafe fn reset_decode_function_length(this: *mut Self, __p: *mut DecodeFunctionLength) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodeFunctionLength> { _empty: 0, _of: std::marker::PhantomData }
                .call_decode_function_length(tmp);
        }
    }
}

impl UniquePtrDecodeNumberOfFunctions {
    #[inline]
    pub unsafe fn reset_decode_number_of_functions(this: *mut Self, __p: *mut DecodeNumberOfFunctions) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodeNumberOfFunctions> { _empty: 0, _of: std::marker::PhantomData }
                .call_decode_number_of_functions(tmp);
        }
    }
}

impl UniquePtrDecodeSectionID {
    #[inline]
    pub unsafe fn reset_decode_section_id(this: *mut Self, __p: *mut DecodeSectionID) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodeSectionID> { _empty: 0, _of: std::marker::PhantomData }.call_decode_section_id(tmp);
        }
    }
}

impl UniquePtrDecodeSectionLength {
    #[inline]
    pub unsafe fn reset_decode_section_length(this: *mut Self, __p: *mut DecodeSectionLength) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodeSectionLength> { _empty: 0, _of: std::marker::PhantomData }
                .call_decode_section_length(tmp);
        }
    }
}

impl UniquePtrDecodeSectionPayload {
    #[inline]
    pub unsafe fn reset_decode_section_payload(this: *mut Self, __p: *mut DecodeSectionPayload) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DecodeSectionPayload> { _empty: 0, _of: std::marker::PhantomData }
                .call_decode_section_payload(tmp);
        }
    }
}

impl UniquePtrStreamingProcessor {
    #[inline]
    pub unsafe fn reset_streaming_processor(this: *mut Self, __p: *mut StreamingProcessor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StreamingProcessor> { _empty: 0, _of: std::marker::PhantomData }
                .call_streaming_processor(tmp);
        }
    }
}

impl UniquePtrValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn reset_validate_functions_streaming_job(this: *mut Self, __p: *mut ValidateFunctionsStreamingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ValidateFunctionsStreamingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_validate_functions_streaming_job(tmp);
        }
    }
}

impl UniquePtrLogCodesTask {
    #[inline]
    pub unsafe fn reset_log_codes_task(this: *mut Self, __p: *mut LogCodesTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LogCodesTask> { _empty: 0, _of: std::marker::PhantomData }.call_log_codes_task(tmp);
        }
    }
}

impl UniquePtrDefaultJobHandle {
    #[inline]
    pub unsafe fn reset_default_job_handle(this: *mut Self, __p: *mut DefaultJobHandle) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultJobHandle> { _empty: 0, _of: std::marker::PhantomData }
                .call_default_job_handle(tmp);
        }
    }
}

impl UniquePtrDefaultJobWorker {
    #[inline]
    pub unsafe fn reset_default_job_worker(this: *mut Self, __p: *mut DefaultJobWorker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultJobWorker> { _empty: 0, _of: std::marker::PhantomData }
                .call_default_job_worker(tmp);
        }
    }
}

impl UniquePtrDefaultPlatform {
    #[inline]
    pub unsafe fn reset_default_platform(this: *mut Self, __p: *mut DefaultPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultPlatform> { _empty: 0, _of: std::marker::PhantomData }.call_default_platform(tmp);
        }
    }
}

impl UniquePtrWorkerThread {
    #[inline]
    pub unsafe fn reset_worker_thread(this: *mut Self, __p: *mut DefaultWorkerThreadsTaskRunnerWorkerThread) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultWorkerThreadsTaskRunnerWorkerThread> { _empty: 0, _of: std::marker::PhantomData }
                .call_worker_thread(tmp);
        }
    }
}

impl UniquePtrTraceBuffer {
    #[inline]
    pub unsafe fn reset_trace_buffer(this: *mut Self, __p: *mut TraceBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_trace_buffer(tmp);
        }
    }
}

impl UniquePtrTraceWriter {
    #[inline]
    pub unsafe fn reset_trace_writer(this: *mut Self, __p: *mut TraceWriter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceWriter> { _empty: 0, _of: std::marker::PhantomData }.call_trace_writer(tmp);
        }
    }
}

impl UniquePtrTracingController_2 {
    #[inline]
    pub unsafe fn reset_tracing_controller(this: *mut Self, __p: *mut v8_tracing::TracingController) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<v8_tracing::TracingController> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_controller(tmp);
        }
    }
}

impl UniquePtrSampler {
    #[inline]
    pub unsafe fn reset_sampler(this: *mut Self, __p: *mut Sampler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Sampler> { _empty: 0, _of: std::marker::PhantomData }.call_sampler(tmp);
        }
    }
}

impl UniquePtrTracedValue {
    #[inline]
    pub unsafe fn reset_traced_value(this: *mut Self, __p: *mut TracedValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracedValue> { _empty: 0, _of: std::marker::PhantomData }.call_traced_value(tmp);
        }
    }
}

impl UniquePtrNotification {
    #[inline]
    pub unsafe fn reset_notification(this: *mut Self, __p: *mut Notification) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Notification> { _empty: 0, _of: std::marker::PhantomData }.call_notification(tmp);
        }
    }
}

impl UniquePtrPreSerialized {
    #[inline]
    pub unsafe fn reset_pre_serialized(this: *mut Self, __p: *mut PreSerialized) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PreSerialized> { _empty: 0, _of: std::marker::PhantomData }.call_pre_serialized(tmp);
        }
    }
}

impl UniquePtrProtocolError {
    #[inline]
    pub unsafe fn reset_protocol_error(this: *mut Self, __p: *mut ProtocolError) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProtocolError> { _empty: 0, _of: std::marker::PhantomData }.call_protocol_error(tmp);
        }
    }
}

impl UniquePtrResponse {
    #[inline]
    pub unsafe fn reset_response(this: *mut Self, __p: *mut Response) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Response> { _empty: 0, _of: std::marker::PhantomData }.call_response(tmp);
        }
    }
}

impl UniquePtrDeferredMessage {
    #[inline]
    pub unsafe fn reset_deferred_message(this: *mut Self, __p: *mut DeferredMessage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DeferredMessage> { _empty: 0, _of: std::marker::PhantomData }.call_deferred_message(tmp);
        }
    }
}

impl UniquePtrDomainDispatcher {
    #[inline]
    pub unsafe fn reset_domain_dispatcher(this: *mut Self, __p: *mut DomainDispatcher) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DomainDispatcher> { _empty: 0, _of: std::marker::PhantomData }.call_domain_dispatcher(tmp);
        }
    }
}

impl UniquePtrIncomingDeferredMessage {
    #[inline]
    pub unsafe fn reset_incoming_deferred_message(this: *mut Self, __p: *mut IncomingDeferredMessage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncomingDeferredMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_incoming_deferred_message(tmp);
        }
    }
}

impl UniquePtrOutgoingDeferredMessage {
    #[inline]
    pub unsafe fn reset_outgoing_deferred_message(this: *mut Self, __p: *mut OutgoingDeferredMessage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OutgoingDeferredMessage> { _empty: 0, _of: std::marker::PhantomData }
                .call_outgoing_deferred_message(tmp);
        }
    }
}

impl UniquePtrParserHandler {
    #[inline]
    pub unsafe fn reset_parser_handler(this: *mut Self, __p: *mut ParserHandler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParserHandler> { _empty: 0, _of: std::marker::PhantomData }.call_parser_handler(tmp);
        }
    }
}

impl UniquePtrSerializable {
    #[inline]
    pub unsafe fn reset_serializable(this: *mut Self, __p: *mut Serializable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Serializable> { _empty: 0, _of: std::marker::PhantomData }.call_serializable(tmp);
        }
    }
}

impl UniquePtrBigIntMirror {
    #[inline]
    pub unsafe fn reset_bigint_mirror(this: *mut Self, __p: *mut BigIntMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BigIntMirror> { _empty: 0, _of: std::marker::PhantomData }.call_bigint_mirror(tmp);
        }
    }
}

impl UniquePtrEmptyStringBuffer {
    #[inline]
    pub unsafe fn reset_empty_string_buffer(this: *mut Self, __p: *mut EmptyStringBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmptyStringBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_empty_string_buffer(tmp);
        }
    }
}

impl UniquePtrFunctionMirror {
    #[inline]
    pub unsafe fn reset_function_mirror(this: *mut Self, __p: *mut FunctionMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FunctionMirror> { _empty: 0, _of: std::marker::PhantomData }.call_function_mirror(tmp);
        }
    }
}

impl UniquePtrHeapSnapshotProgress {
    #[inline]
    pub unsafe fn reset_heap_snapshot_progress(this: *mut Self, __p: *mut HeapSnapshotProgress) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapSnapshotProgress> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_snapshot_progress(tmp);
        }
    }
}

impl UniquePtrInspectableHeapObject {
    #[inline]
    pub unsafe fn reset_inspectable_heap_object(this: *mut Self, __p: *mut InspectableHeapObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InspectableHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_inspectable_heap_object(tmp);
        }
    }
}

impl UniquePtrLocationMirror {
    #[inline]
    pub unsafe fn reset_location_mirror(this: *mut Self, __p: *mut LocationMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LocationMirror> { _empty: 0, _of: std::marker::PhantomData }.call_location_mirror(tmp);
        }
    }
}

impl UniquePtrNumberMirror {
    #[inline]
    pub unsafe fn reset_number_mirror(this: *mut Self, __p: *mut NumberMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NumberMirror> { _empty: 0, _of: std::marker::PhantomData }.call_number_mirror(tmp);
        }
    }
}

impl UniquePtrObjectMirror {
    #[inline]
    pub unsafe fn reset_object_mirror(this: *mut Self, __p: *mut ObjectMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ObjectMirror> { _empty: 0, _of: std::marker::PhantomData }.call_object_mirror(tmp);
        }
    }
}

impl UniquePtrPrimitiveValueMirror {
    #[inline]
    pub unsafe fn reset_primitive_value_mirror(this: *mut Self, __p: *mut PrimitiveValueMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PrimitiveValueMirror> { _empty: 0, _of: std::marker::PhantomData }
                .call_primitive_value_mirror(tmp);
        }
    }
}

impl UniquePtrStringBuffer16 {
    #[inline]
    pub unsafe fn reset_string_buffer16(this: *mut Self, __p: *mut StringBuffer16) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer16> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer16(tmp);
        }
    }
}

impl UniquePtrStringBuffer8 {
    #[inline]
    pub unsafe fn reset_string_buffer8(this: *mut Self, __p: *mut StringBuffer8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer8> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer8(tmp);
        }
    }
}

impl UniquePtrSymbolMirror {
    #[inline]
    pub unsafe fn reset_symbol_mirror(this: *mut Self, __p: *mut SymbolMirror) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SymbolMirror> { _empty: 0, _of: std::marker::PhantomData }.call_symbol_mirror(tmp);
        }
    }
}

impl UniquePtrContextCollectedCallbacks {
    #[inline]
    pub unsafe fn reset_context_collected_callbacks(this: *mut Self, __p: *mut ContextCollectedCallbacks) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ContextCollectedCallbacks> { _empty: 0, _of: std::marker::PhantomData }
                .call_context_collected_callbacks(tmp);
        }
    }
}

impl UniquePtrStringBuffer {
    #[inline]
    pub unsafe fn reset_string_buffer(this: *mut Self, __p: *mut StringBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer(tmp);
        }
    }
}

impl UniquePtrV8ConsoleAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_console_agent_impl(this: *mut Self, __p: *mut V8ConsoleAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8ConsoleAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_console_agent_impl(tmp);
        }
    }
}

impl UniquePtrV8Debugger {
    #[inline]
    pub unsafe fn reset_v8_debugger(this: *mut Self, __p: *mut V8Debugger) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8Debugger> { _empty: 0, _of: std::marker::PhantomData }.call_v8_debugger(tmp);
        }
    }
}

impl UniquePtrV8DebuggerAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_debugger_agent_impl(this: *mut Self, __p: *mut V8DebuggerAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8DebuggerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_debugger_agent_impl(tmp);
        }
    }
}

impl UniquePtrV8HeapProfilerAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_heap_profiler_agent_impl(this: *mut Self, __p: *mut V8HeapProfilerAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8HeapProfilerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_heap_profiler_agent_impl(tmp);
        }
    }
}

impl UniquePtrGCTask_2 {
    #[inline]
    pub unsafe fn reset_gc_task(this: *mut Self, __p: *mut V8HeapProfilerAgentImplGCTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8HeapProfilerAgentImplGCTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_gc_task(tmp);
        }
    }
}

impl UniquePtrHeapSnapshotTask {
    #[inline]
    pub unsafe fn reset_heap_snapshot_task(this: *mut Self, __p: *mut HeapSnapshotTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapSnapshotTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_snapshot_task(tmp);
        }
    }
}

impl UniquePtrV8Inspector {
    #[inline]
    pub unsafe fn reset_v8_inspector(this: *mut Self, __p: *mut V8Inspector) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8Inspector> { _empty: 0, _of: std::marker::PhantomData }.call_v8_inspector(tmp);
        }
    }
}

impl UniquePtrTerminateTask {
    #[inline]
    pub unsafe fn reset_terminate_task(this: *mut Self, __p: *mut EvaluateScopeTerminateTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EvaluateScopeTerminateTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_terminate_task(tmp);
        }
    }
}

impl UniquePtrV8InspectorSession {
    #[inline]
    pub unsafe fn reset_v8_inspector_session(this: *mut Self, __p: *mut V8InspectorSession) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSession> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session(tmp);
        }
    }
}

impl UniquePtrV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn reset_v8_inspector_session_inspectable(this: *mut Self, __p: *mut V8InspectorSessionInspectable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSessionInspectable> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session_inspectable(tmp);
        }
    }
}

impl UniquePtrV8InspectorSessionImpl {
    #[inline]
    pub unsafe fn reset_v8_inspector_session_impl(this: *mut Self, __p: *mut V8InspectorSessionImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session_impl(tmp);
        }
    }
}

impl UniquePtrV8ProfilerAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_profiler_agent_impl(this: *mut Self, __p: *mut V8ProfilerAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8ProfilerAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_profiler_agent_impl(tmp);
        }
    }
}

impl UniquePtrV8RuntimeAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_runtime_agent_impl(this: *mut Self, __p: *mut V8RuntimeAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8RuntimeAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_runtime_agent_impl(tmp);
        }
    }
}

impl UniquePtrV8SchemaAgentImpl {
    #[inline]
    pub unsafe fn reset_v8_schema_agent_impl(this: *mut Self, __p: *mut V8SchemaAgentImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8SchemaAgentImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_schema_agent_impl(tmp);
        }
    }
}

impl UniquePtrV8StackTrace {
    #[inline]
    pub unsafe fn reset_v8_stack_trace(this: *mut Self, __p: *mut V8StackTrace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8StackTrace> { _empty: 0, _of: std::marker::PhantomData }.call_v8_stack_trace(tmp);
        }
    }
}

impl UniquePtrV8StackTraceImpl {
    #[inline]
    pub unsafe fn reset_v8_stack_trace_impl(this: *mut Self, __p: *mut V8StackTraceImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_stack_trace_impl(tmp);
        }
    }
}

impl UniquePtrBinaryValue {
    #[inline]
    pub unsafe fn reset_binary_value(this: *mut Self, __p: *mut BinaryValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BinaryValue> { _empty: 0, _of: std::marker::PhantomData }.call_binary_value(tmp);
        }
    }
}

impl UniquePtrConsoleMessage {
    #[inline]
    pub unsafe fn reset_console_message(this: *mut Self, __p: *mut ConsoleMessage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConsoleMessage> { _empty: 0, _of: std::marker::PhantomData }.call_console_message(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(this: *mut Self, __p: *mut DomainDispatcherImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DomainDispatcherImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrBreakLocation {
    #[inline]
    pub unsafe fn reset_break_location(this: *mut Self, __p: *mut Debugger::BreakLocation) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Debugger::BreakLocation> { _empty: 0, _of: std::marker::PhantomData }
                .call_break_location(tmp);
        }
    }
}

impl UniquePtrCallFrame {
    #[inline]
    pub unsafe fn reset_call_frame(this: *mut Self, __p: *mut CallFrame) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallFrame> { _empty: 0, _of: std::marker::PhantomData }.call_call_frame(tmp);
        }
    }
}

impl UniquePtrDebugSymbols {
    #[inline]
    pub unsafe fn reset_debug_symbols(this: *mut Self, __p: *mut DebugSymbols) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DebugSymbols> { _empty: 0, _of: std::marker::PhantomData }.call_debug_symbols(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl_2 {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(this: *mut Self, __p: *mut Debugger::DomainDispatcherImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Debugger::DomainDispatcherImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrLocation {
    #[inline]
    pub unsafe fn reset_location(this: *mut Self, __p: *mut Location) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Location> { _empty: 0, _of: std::marker::PhantomData }.call_location(tmp);
        }
    }
}

impl UniquePtrLocationRange {
    #[inline]
    pub unsafe fn reset_location_range(this: *mut Self, __p: *mut LocationRange) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LocationRange> { _empty: 0, _of: std::marker::PhantomData }.call_location_range(tmp);
        }
    }
}

impl UniquePtrResolvedBreakpoint {
    #[inline]
    pub unsafe fn reset_resolved_breakpoint(this: *mut Self, __p: *mut ResolvedBreakpoint) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ResolvedBreakpoint> { _empty: 0, _of: std::marker::PhantomData }
                .call_resolved_breakpoint(tmp);
        }
    }
}

impl UniquePtrScope {
    #[inline]
    pub unsafe fn reset_scope(this: *mut Self, __p: *mut Debugger::Scope) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Debugger::Scope> { _empty: 0, _of: std::marker::PhantomData }.call_scope(tmp);
        }
    }
}

impl UniquePtrScriptPosition {
    #[inline]
    pub unsafe fn reset_script_position(this: *mut Self, __p: *mut ScriptPosition) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScriptPosition> { _empty: 0, _of: std::marker::PhantomData }.call_script_position(tmp);
        }
    }
}

impl UniquePtrSearchMatch_2 {
    #[inline]
    pub unsafe fn reset_search_match(this: *mut Self, __p: *mut Debugger::SearchMatch) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Debugger::SearchMatch> { _empty: 0, _of: std::marker::PhantomData }.call_search_match(tmp);
        }
    }
}

impl UniquePtrWasmDisassemblyChunk {
    #[inline]
    pub unsafe fn reset_wasm_disassembly_chunk(this: *mut Self, __p: *mut WasmDisassemblyChunk) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WasmDisassemblyChunk> { _empty: 0, _of: std::marker::PhantomData }
                .call_wasm_disassembly_chunk(tmp);
        }
    }
}

impl UniquePtrDictionaryValue {
    #[inline]
    pub unsafe fn reset_dictionary_value(this: *mut Self, __p: *mut DictionaryValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DictionaryValue> { _empty: 0, _of: std::marker::PhantomData }.call_dictionary_value(tmp);
        }
    }
}

impl UniquePtrFundamentalValue {
    #[inline]
    pub unsafe fn reset_fundamental_value(this: *mut Self, __p: *mut FundamentalValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FundamentalValue> { _empty: 0, _of: std::marker::PhantomData }.call_fundamental_value(tmp);
        }
    }
}

impl UniquePtrCollectGarbageCallback {
    #[inline]
    pub unsafe fn reset_collect_garbage_callback(this: *mut Self, __p: *mut CollectGarbageCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CollectGarbageCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_collect_garbage_callback(tmp);
        }
    }
}

impl UniquePtrTakeHeapSnapshotCallback {
    #[inline]
    pub unsafe fn reset_take_heap_snapshot_callback(this: *mut Self, __p: *mut TakeHeapSnapshotCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TakeHeapSnapshotCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_take_heap_snapshot_callback(tmp);
        }
    }
}

impl UniquePtrCollectGarbageCallbackImpl {
    #[inline]
    pub unsafe fn reset_collect_garbage_callback_impl(this: *mut Self, __p: *mut CollectGarbageCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CollectGarbageCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_collect_garbage_callback_impl(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl_3 {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<crate::gen_::src::inspector::protocol::HeapProfiler::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrSamplingHeapProfile {
    #[inline]
    pub unsafe fn reset_sampling_heap_profile(this: *mut Self, __p: *mut SamplingHeapProfile) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SamplingHeapProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_sampling_heap_profile(tmp);
        }
    }
}

impl UniquePtrSamplingHeapProfileNode {
    #[inline]
    pub unsafe fn reset_sampling_heap_profile_node(this: *mut Self, __p: *mut SamplingHeapProfileNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SamplingHeapProfileNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_sampling_heap_profile_node(tmp);
        }
    }
}

impl UniquePtrSamplingHeapProfileSample {
    #[inline]
    pub unsafe fn reset_sampling_heap_profile_sample(this: *mut Self, __p: *mut SamplingHeapProfileSample) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SamplingHeapProfileSample> { _empty: 0, _of: std::marker::PhantomData }
                .call_sampling_heap_profile_sample(tmp);
        }
    }
}

impl UniquePtrTakeHeapSnapshotCallbackImpl {
    #[inline]
    pub unsafe fn reset_take_heap_snapshot_callback_impl(this: *mut Self, __p: *mut TakeHeapSnapshotCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TakeHeapSnapshotCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_take_heap_snapshot_callback_impl(tmp);
        }
    }
}

impl UniquePtrListValue {
    #[inline]
    pub unsafe fn reset_list_value(this: *mut Self, __p: *mut ListValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ListValue> { _empty: 0, _of: std::marker::PhantomData }.call_list_value(tmp);
        }
    }
}

impl UniquePtrObject {
    #[inline]
    pub unsafe fn reset_object(this: *mut Self, __p: *mut Object) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Object> { _empty: 0, _of: std::marker::PhantomData }.call_object(tmp);
        }
    }
}

impl UniquePtrCoverageRange {
    #[inline]
    pub unsafe fn reset_coverage_range(this: *mut Self, __p: *mut CoverageRange) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CoverageRange> { _empty: 0, _of: std::marker::PhantomData }.call_coverage_range(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl_4 {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(
        this: *mut Self,
        __p: *mut crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<crate::gen_::src::inspector::protocol::Profiler::DomainDispatcherImpl> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrFunctionCoverage {
    #[inline]
    pub unsafe fn reset_function_coverage(this: *mut Self, __p: *mut FunctionCoverage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FunctionCoverage> { _empty: 0, _of: std::marker::PhantomData }.call_function_coverage(tmp);
        }
    }
}

impl UniquePtrPositionTickInfo {
    #[inline]
    pub unsafe fn reset_position_tick_info(this: *mut Self, __p: *mut PositionTickInfo) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PositionTickInfo> { _empty: 0, _of: std::marker::PhantomData }
                .call_position_tick_info(tmp);
        }
    }
}

impl UniquePtrProfile {
    #[inline]
    pub unsafe fn reset_profile(this: *mut Self, __p: *mut Profile) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Profile> { _empty: 0, _of: std::marker::PhantomData }.call_profile(tmp);
        }
    }
}

impl UniquePtrProfileNode {
    #[inline]
    pub unsafe fn reset_profile_node(this: *mut Self, __p: *mut ProfileNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProfileNode> { _empty: 0, _of: std::marker::PhantomData }.call_profile_node(tmp);
        }
    }
}

impl UniquePtrScriptCoverage {
    #[inline]
    pub unsafe fn reset_script_coverage(this: *mut Self, __p: *mut ScriptCoverage) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScriptCoverage> { _empty: 0, _of: std::marker::PhantomData }.call_script_coverage(tmp);
        }
    }
}

impl UniquePtrAwaitPromiseCallbackImpl {
    #[inline]
    pub unsafe fn reset_await_promise_callback_impl(this: *mut Self, __p: *mut AwaitPromiseCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AwaitPromiseCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_await_promise_callback_impl(tmp);
        }
    }
}

impl UniquePtrAwaitPromiseCallback {
    #[inline]
    pub unsafe fn reset_await_promise_callback(this: *mut Self, __p: *mut AwaitPromiseCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AwaitPromiseCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_await_promise_callback(tmp);
        }
    }
}

impl UniquePtrCallFunctionOnCallback {
    #[inline]
    pub unsafe fn reset_call_function_on_callback(this: *mut Self, __p: *mut CallFunctionOnCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallFunctionOnCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_call_function_on_callback(tmp);
        }
    }
}

impl UniquePtrEvaluateCallback {
    #[inline]
    pub unsafe fn reset_evaluate_callback(this: *mut Self, __p: *mut BackendEvaluateCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BackendEvaluateCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_evaluate_callback(tmp);
        }
    }
}

impl UniquePtrRunScriptCallback {
    #[inline]
    pub unsafe fn reset_run_script_callback(this: *mut Self, __p: *mut RunScriptCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RunScriptCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_run_script_callback(tmp);
        }
    }
}

impl UniquePtrTerminateExecutionCallback {
    #[inline]
    pub unsafe fn reset_terminate_execution_callback(this: *mut Self, __p: *mut TerminateExecutionCallback) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TerminateExecutionCallback> { _empty: 0, _of: std::marker::PhantomData }
                .call_terminate_execution_callback(tmp);
        }
    }
}

impl UniquePtrCallArgument {
    #[inline]
    pub unsafe fn reset_call_argument(this: *mut Self, __p: *mut CallArgument) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallArgument> { _empty: 0, _of: std::marker::PhantomData }.call_call_argument(tmp);
        }
    }
}

impl UniquePtrCallFrame_2 {
    #[inline]
    pub unsafe fn reset_call_frame(this: *mut Self, __p: *mut Runtime::CallFrame) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Runtime::CallFrame> { _empty: 0, _of: std::marker::PhantomData }.call_call_frame(tmp);
        }
    }
}

impl UniquePtrCallFunctionOnCallbackImpl {
    #[inline]
    pub unsafe fn reset_call_function_on_callback_impl(this: *mut Self, __p: *mut CallFunctionOnCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallFunctionOnCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_call_function_on_callback_impl(tmp);
        }
    }
}

impl UniquePtrCustomPreview {
    #[inline]
    pub unsafe fn reset_custom_preview(this: *mut Self, __p: *mut CustomPreview) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CustomPreview> { _empty: 0, _of: std::marker::PhantomData }.call_custom_preview(tmp);
        }
    }
}

impl UniquePtrDeepSerializedValue_2 {
    #[inline]
    pub unsafe fn reset_deep_serialized_value(this: *mut Self, __p: *mut DeepSerializedValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DeepSerializedValue> { _empty: 0, _of: std::marker::PhantomData }
                .call_deep_serialized_value(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl_5 {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(this: *mut Self, __p: *mut Runtime::DomainDispatcherImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Runtime::DomainDispatcherImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrEntryPreview {
    #[inline]
    pub unsafe fn reset_entry_preview(this: *mut Self, __p: *mut EntryPreview) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EntryPreview> { _empty: 0, _of: std::marker::PhantomData }.call_entry_preview(tmp);
        }
    }
}

impl UniquePtrEvaluateCallbackImpl {
    #[inline]
    pub unsafe fn reset_evaluate_callback_impl(this: *mut Self, __p: *mut EvaluateCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EvaluateCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_evaluate_callback_impl(tmp);
        }
    }
}

impl UniquePtrExceptionDetails {
    #[inline]
    pub unsafe fn reset_exception_details(this: *mut Self, __p: *mut ExceptionDetails) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExceptionDetails> { _empty: 0, _of: std::marker::PhantomData }.call_exception_details(tmp);
        }
    }
}

impl UniquePtrExecutionContextDescription {
    #[inline]
    pub unsafe fn reset_execution_context_description(this: *mut Self, __p: *mut ExecutionContextDescription) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExecutionContextDescription> { _empty: 0, _of: std::marker::PhantomData }
                .call_execution_context_description(tmp);
        }
    }
}

impl UniquePtrInternalPropertyDescriptor {
    #[inline]
    pub unsafe fn reset_internal_property_descriptor(this: *mut Self, __p: *mut InternalPropertyDescriptor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InternalPropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_internal_property_descriptor(tmp);
        }
    }
}

impl UniquePtrObjectPreview {
    #[inline]
    pub unsafe fn reset_object_preview(this: *mut Self, __p: *mut ObjectPreview) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ObjectPreview> { _empty: 0, _of: std::marker::PhantomData }.call_object_preview(tmp);
        }
    }
}

impl UniquePtrPrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn reset_private_property_descriptor(this: *mut Self, __p: *mut PrivatePropertyDescriptor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PrivatePropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_private_property_descriptor(tmp);
        }
    }
}

impl UniquePtrPropertyDescriptor_2 {
    #[inline]
    pub unsafe fn reset_property_descriptor(this: *mut Self, __p: *mut PropertyDescriptor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PropertyDescriptor> { _empty: 0, _of: std::marker::PhantomData }
                .call_property_descriptor(tmp);
        }
    }
}

impl UniquePtrPropertyPreview {
    #[inline]
    pub unsafe fn reset_property_preview(this: *mut Self, __p: *mut PropertyPreview) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PropertyPreview> { _empty: 0, _of: std::marker::PhantomData }.call_property_preview(tmp);
        }
    }
}

impl UniquePtrRemoteObject_2 {
    #[inline]
    pub unsafe fn reset_remote_object(this: *mut Self, __p: *mut RemoteObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RemoteObject> { _empty: 0, _of: std::marker::PhantomData }.call_remote_object(tmp);
        }
    }
}

impl UniquePtrRunScriptCallbackImpl {
    #[inline]
    pub unsafe fn reset_run_script_callback_impl(this: *mut Self, __p: *mut RunScriptCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RunScriptCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_run_script_callback_impl(tmp);
        }
    }
}

impl UniquePtrSerializationOptions {
    #[inline]
    pub unsafe fn reset_serialization_options(this: *mut Self, __p: *mut SerializationOptions) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SerializationOptions> { _empty: 0, _of: std::marker::PhantomData }
                .call_serialization_options(tmp);
        }
    }
}

impl UniquePtrStackTrace_2 {
    #[inline]
    pub unsafe fn reset_stack_trace(this: *mut Self, __p: *mut StackTrace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StackTrace> { _empty: 0, _of: std::marker::PhantomData }.call_stack_trace(tmp);
        }
    }
}

impl UniquePtrStackTraceId_2 {
    #[inline]
    pub unsafe fn reset_stack_trace_id(this: *mut Self, __p: *mut StackTraceId) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StackTraceId> { _empty: 0, _of: std::marker::PhantomData }.call_stack_trace_id(tmp);
        }
    }
}

impl UniquePtrTerminateExecutionCallbackImpl {
    #[inline]
    pub unsafe fn reset_terminate_execution_callback_impl(this: *mut Self, __p: *mut TerminateExecutionCallbackImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TerminateExecutionCallbackImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_terminate_execution_callback_impl(tmp);
        }
    }
}

impl UniquePtrDomain_2 {
    #[inline]
    pub unsafe fn reset_domain(this: *mut Self, __p: *mut Schema::Domain) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Schema::Domain> { _empty: 0, _of: std::marker::PhantomData }.call_domain(tmp);
        }
    }
}

impl UniquePtrDomainDispatcherImpl_6 {
    #[inline]
    pub unsafe fn reset_domain_dispatcher_impl(this: *mut Self, __p: *mut Schema::DomainDispatcherImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Schema::DomainDispatcherImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_domain_dispatcher_impl(tmp);
        }
    }
}

impl UniquePtrStringValue {
    #[inline]
    pub unsafe fn reset_string_value(this: *mut Self, __p: *mut StringValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringValue> { _empty: 0, _of: std::marker::PhantomData }.call_string_value(tmp);
        }
    }
}

impl UniquePtrValue {
    #[inline]
    pub unsafe fn reset_value(this: *mut Self, __p: *mut Protocol::Value) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Protocol::Value> { _empty: 0, _of: std::marker::PhantomData }.call_value(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFormatterState) { UniquePtrFormatterState::destroy::<()>(this) }
}

impl rt::Destroy for ConstUniquePtr<BasicTimeZone> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstUniquePtr<BasicTimeZone>) { ConstUniquePtr::<BasicTimeZone>::destroy(this) }
}

impl rt::Destroy for ConstUniquePtr<RegisterConfiguration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstUniquePtr<RegisterConfiguration>) {
        ConstUniquePtr::<RegisterConfiguration>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeap) { UniquePtrHeap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVisitor) { UniquePtrVisitor::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrConcurrentMarkingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConcurrentMarkingTask) {
        UniquePtrConcurrentMarkingTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrConcurrentSweepTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConcurrentSweepTask) {
        UniquePtrConcurrentSweepTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFreeHandlerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFreeHandlerBase) { UniquePtrFreeHandlerBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrVerificationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVerificationVisitor) {
        UniquePtrVerificationVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBaseSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBaseSpace) { UniquePtrBaseSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCompactionWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompactionWorklists) { UniquePtrCompactionWorklists::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrConcurrentMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConcurrentMarkingVisitor) {
        UniquePtrConcurrentMarkingVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrGCTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGCTask) { UniquePtrGCTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrHeap_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeap_2) { UniquePtrHeap_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLargePageSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLargePageSpace) { UniquePtrLargePageSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMarker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMarker) { UniquePtrMarker::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIncrementalMarkingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingTask) {
        UniquePtrIncrementalMarkingTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMarkingStateBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMarkingStateBase) { UniquePtrMarkingStateBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMetricRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMetricRecorder) { UniquePtrMetricRecorder::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNormalPageSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNormalPageSpace) { UniquePtrNormalPageSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPageMemoryRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageMemoryRegion) { UniquePtrPageMemoryRegion::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<SlotSet, SlotSetDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SlotSet, SlotSetDeleter>) {
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::destroy_slot_set(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalSweepTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalSweepTask) {
        UniquePtrIncrementalSweepTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWeakCallbackJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakCallbackJobTask) {
        UniquePtrWeakCallbackJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActiveSystemPages {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActiveSystemPages) { UniquePtrActiveSystemPages::destroy_3(this) }
}

impl rt::Destroy for UniquePtrIncrementalMarkingSchedule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingSchedule) {
        UniquePtrIncrementalMarkingSchedule::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrWorklistLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorklistLocal) { UniquePtrWorklistLocal::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrEphemeronHashTableTaggedWorklist {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEphemeronHashTableTaggedWorklist) {
        UniquePtrEphemeronHashTableTaggedWorklist::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBreakIterator) { UniquePtrBreakIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCalendar {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCalendar) { UniquePtrCalendar::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCollator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCollator) { UniquePtrCollator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDateIntervalFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDateIntervalFormat) {
        UniquePtrDateIntervalFormat::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDateTimePatternGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDateTimePatternGenerator) {
        UniquePtrDateTimePatternGenerator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrListFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrListFormatter) { UniquePtrListFormatter::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocale) { UniquePtrLocale::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNumberingSystem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNumberingSystem) { UniquePtrNumberingSystem::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPluralRules {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPluralRules) { UniquePtrPluralRules::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSimpleDateFormat) { UniquePtrSimpleDateFormat::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStringEnumeration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringEnumeration) { UniquePtrStringEnumeration::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTimeZone {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTimeZone) { UniquePtrTimeZone::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrI32PtrI32AllocatorAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PtrI32AllocatorAllocatorDestructor) {
        UniquePtrI32PtrI32AllocatorAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32PtrI32RecyclingZoneAllocatorAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PtrI32RecyclingZoneAllocatorAllocatorDestructor) {
        UniquePtrI32PtrI32RecyclingZoneAllocatorAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI8EmptyState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8EmptyState) { UniquePtrI8EmptyState::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMemoryChunkPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkPtrHashNode) {
        UniquePtrMemoryChunkPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrZonePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZonePtrHashNode) { UniquePtrZonePtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCompilationDependencyPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationDependencyPtrHashNode) {
        UniquePtrCompilationDependencyPtrHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOperationPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOperationPtrHashNode) { UniquePtrOperationPtrHashNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrHashNode) { UniquePtrBasicBlockPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDeoptFramePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptFramePtrHashNode) { UniquePtrDeoptFramePtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrVirtualObjectPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVirtualObjectPtrHashNode) {
        UniquePtrVirtualObjectPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32PtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PtrHashNode) { UniquePtrI32PtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashNode) { UniquePtrI32HashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrBlockPtrHashValueTypeHashNodeIterationCount {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrHashValueTypeHashNodeIterationCount) {
        UniquePtrBlockPtrHashValueTypeHashNodeIterationCount::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrBlockPtrHashValueTypeHashNodeLoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrHashValueTypeHashNodeLoopInfo) {
        UniquePtrBlockPtrHashValueTypeHashNodeLoopInfo::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrLoadOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLoadOp) { UniquePtrLoadOp::destroy_2(this) }
}

impl rt::Destroy for UniquePtrSimd128ReplaceLaneOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSimd128ReplaceLaneOp) { UniquePtrSimd128ReplaceLaneOp::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockPtrHashValueTypeHashNodeBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrHashValueTypeHashNodeBasicBlock) {
        UniquePtrBasicBlockPtrHashValueTypeHashNodeBasicBlock::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockPtrHashValueTypeHashNodeNodeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrHashValueTypeHashNodeNodeBase) {
        UniquePtrBasicBlockPtrHashValueTypeHashNodeNodeBase::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockPtrHashValueTypeHashNodeGeneratorSplitEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrHashValueTypeHashNodeGeneratorSplitEdge) {
        UniquePtrBasicBlockPtrHashValueTypeHashNodeGeneratorSplitEdge::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrBasicBlockPtrHashValueTypeHashNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrHashValueTypeHashNodeBlock) {
        UniquePtrBasicBlockPtrHashValueTypeHashNodeBlock::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrDeoptFramePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptFramePtrHashValueTypeHashNode) {
        UniquePtrDeoptFramePtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeAllocatorHashNodeDestructor) {
        UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeAllocatorHashNodeDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeZoneAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeZoneAllocatorHashNodeDestructor) {
        UniquePtrNodeBaseNodeBasePtrHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrVirtualObjectPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVirtualObjectPtrHashValueTypeHashNode) {
        UniquePtrVirtualObjectPtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable) {
        UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodePtrHashValueTypeHashNodeU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodePtrHashValueTypeHashNodeU8) {
        UniquePtrWasmCodePtrHashValueTypeHashNodeU8::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr) {
        UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeBackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeBackingStore) {
        UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeUsize) {
        UniquePtrVoidPtrHashValueTypeHashNodeUsize::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrPageMemoryRegionPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageMemoryRegionPtrHashValueTypeHashNode) {
        UniquePtrPageMemoryRegionPtrHashValueTypeHashNode::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeI32) {
        UniquePtrI32HashValueTypeHashNodeI32::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeI32Map {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeI32Map) {
        UniquePtrI32HashValueTypeHashNodeI32Map::destroy_i32_map(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeBuiltin) {
        UniquePtrI32HashValueTypeHashNodeBuiltin::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeWasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeWasmWrapperHandle) {
        UniquePtrI32HashValueTypeHashNodeWasmWrapperHandle::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeInjectedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeInjectedScript) {
        UniquePtrI32HashValueTypeHashNodeInjectedScript::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeInspectedContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeInspectedContext) {
        UniquePtrI32HashValueTypeHashNodeInspectedContext::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr) {
        UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeV8ConsoleMessageStorage) {
        UniquePtrI32HashValueTypeHashNodeV8ConsoleMessageStorage::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeI32Vector) {
        UniquePtrI32HashValueTypeHashNodeI32Vector::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeProfileStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeProfileStackTrace) {
        UniquePtrI32HashValueTypeHashNodeProfileStackTrace::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeSampler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeSampler) {
        UniquePtrI32HashValueTypeHashNodeSampler::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeAsyncStackTrace) {
        UniquePtrI32HashValueTypeHashNodeAsyncStackTrace::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier) {
        UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeUsize) {
        UniquePtrI32HashValueTypeHashNodeUsize::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeValue) {
        UniquePtrI32HashValueTypeHashNodeValue::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeOpIndex) {
        UniquePtrI32HashValueTypeHashNodeOpIndex::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeI32SmallVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeI32SmallVector) {
        UniquePtrI32HashValueTypeHashNodeI32SmallVector::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeScriptData) {
        UniquePtrI32HashValueTypeHashNodeScriptData::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeObject) {
        UniquePtrI32HashValueTypeHashNodeObject::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeScopeInfoHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeScopeInfoHandle) {
        UniquePtrI32HashValueTypeHashNodeScopeInfoHandle::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeScopeInfoTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeScopeInfoTagged) {
        UniquePtrI32HashValueTypeHashNodeScopeInfoTagged::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeConstant) {
        UniquePtrI32HashValueTypeHashNodeConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeScheduleGraphNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeScheduleGraphNode) {
        UniquePtrI32HashValueTypeHashNodeScheduleGraphNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeNode) {
        UniquePtrI32HashValueTypeHashNodeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeValueNode) {
        UniquePtrI32HashValueTypeHashNodeValueNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeVariable) {
        UniquePtrI32HashValueTypeHashNodeVariable::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeString16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeString16) {
        UniquePtrI32HashValueTypeHashNodeString16::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrI32HashValueTypeHashNodeV8DebuggerId {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32HashValueTypeHashNodeV8DebuggerId) {
        UniquePtrI32HashValueTypeHashNodeV8DebuggerId::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrIsizeHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeHashValueTypeHashNode) {
        UniquePtrIsizeHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor,
    ) {
        UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::destroy_2(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor,
    ) {
        UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrIsizePairHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizePairHashValueTypeHashNode) {
        UniquePtrIsizePairHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeI32) {
        UniquePtrStringHashValueTypeHashNodeI32::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeFlag) {
        UniquePtrStringHashValueTypeHashNodeFlag::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeInstanceType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeInstanceType) {
        UniquePtrStringHashValueTypeHashNodeInstanceType::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrTupleHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrTupleHashValueTypeHashNode) {
        UniquePtrValueNodePtrTupleHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeU32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeU32Vector) {
        UniquePtrU32HashValueTypeHashNodeU32Vector::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeU32) {
        UniquePtrU32HashValueTypeHashNodeU32::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeUsizePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeUsizePtr) {
        UniquePtrU32HashValueTypeHashNodeUsizePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeBranchHint {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeBranchHint) {
        UniquePtrU32HashValueTypeHashNodeBranchHint::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeFixedUInt16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeFixedUInt16Array) {
        UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeCharacterRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeCharacterRange) {
        UniquePtrU32HashValueTypeHashNodeCharacterRange::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeVariableTrackerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeVariableTrackerState) {
        UniquePtrU32HashValueTypeHashNodeVariableTrackerState::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeVirtualObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeVirtualObject) {
        UniquePtrU32HashValueTypeHashNodeVirtualObject::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeBranchHintMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeBranchHintMap) {
        UniquePtrU32HashValueTypeHashNodeBranchHintMap::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrU32HashValueTypeHashNodeFunctionTypeFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashValueTypeHashNodeFunctionTypeFeedback) {
        UniquePtrU32HashValueTypeHashNodeFunctionTypeFeedback::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeStr) {
        UniquePtrUsizeHashValueTypeHashNodeStr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeU16) {
        UniquePtrUsizeHashValueTypeHashNodeU16::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeI8) {
        UniquePtrUsizeHashValueTypeHashNodeI8::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeUsizeVector) {
        UniquePtrUsizeHashValueTypeHashNodeUsizeVector::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeAsyncStackTrace) {
        UniquePtrUsizeHashValueTypeHashNodeAsyncStackTrace::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeU32) {
        UniquePtrUsizeHashValueTypeHashNodeU32::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeContext) {
        UniquePtrUsizeHashValueTypeHashNodeContext::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeCancelable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeCancelable) {
        UniquePtrUsizeHashValueTypeHashNodeCancelable::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodeVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodeVoid) {
        UniquePtrUsizeHashValueTypeHashNodeVoid::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrJSDispatchHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJSDispatchHandle) { UniquePtrJSDispatchHandle::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrThreadIdHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadIdHashValueTypeHashNode) {
        UniquePtrThreadIdHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBasePagePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasePagePtrHashValueTypeHashNode) {
        UniquePtrBasePagePtrHashValueTypeHashNode::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinHashValueTypeHashNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinHashValueTypeHashNodeI32) {
        UniquePtrBuiltinHashValueTypeHashNodeI32::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinHashValueTypeHashNodeCallProbabilities {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinHashValueTypeHashNodeCallProbabilities) {
        UniquePtrBuiltinHashValueTypeHashNodeCallProbabilities::destroy_call_probabilities(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinHashValueTypeHashNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinHashValueTypeHashNodeU32) {
        UniquePtrBuiltinHashValueTypeHashNodeU32::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinHashValueTypeHashNodeCallProbability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinHashValueTypeHashNodeCallProbability) {
        UniquePtrBuiltinHashValueTypeHashNodeCallProbability::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinHashValueTypeHashNodeCluster {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinHashValueTypeHashNodeCluster) {
        UniquePtrBuiltinHashValueTypeHashNodeCluster::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeEntryAndPositionHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeEntryAndPositionHashValueTypeHashNode) {
        UniquePtrCodeEntryAndPositionHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectHandleHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHandleHashValueTypeHashNode) {
        UniquePtrHeapObjectHandleHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrModuleHandleHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrModuleHandleHashValueTypeHashNode) {
        UniquePtrModuleHandleHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrStringHandleHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHandleHashValueTypeHashNode) {
        UniquePtrStringHandleHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstanceTypeHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstanceTypeHashValueTypeHashNode) {
        UniquePtrInstanceTypeHashValueTypeHashNode::destroy_string_unordered_map(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrHashValueTypeHashNodeIsolateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrHashValueTypeHashNodeIsolateInfo) {
        UniquePtrIsolatePtrHashValueTypeHashNodeIsolateInfo::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler) {
        UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrHashValueTypeHashNodeWasmGCForegroundTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrHashValueTypeHashNodeWasmGCForegroundTask) {
        UniquePtrIsolatePtrHashValueTypeHashNodeWasmGCForegroundTask::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrHashValueTypeHashNodePerIsolateDebugData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrHashValueTypeHashNodePerIsolateDebugData) {
        UniquePtrIsolatePtrHashValueTypeHashNodePerIsolateDebugData::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrMemoryChunkPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkPtrHashValueTypeHashNode) {
        UniquePtrMemoryChunkPtrHashValueTypeHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrMutablePageIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutablePageIsize) { UniquePtrMutablePageIsize::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrMutablePageTypedSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMutablePageTypedSlots) { UniquePtrMutablePageTypedSlots::destroy_4(this) }
}

impl rt::Destroy for UniquePtrSamplingHeapProfilerSamplePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfilerSamplePtrHashValueTypeHashNode) {
        UniquePtrSamplingHeapProfilerSamplePtrHashValueTypeHashNode::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrScopePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopePtrHashValueTypeHashNode) {
        UniquePtrScopePtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrFunctionSig {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionSig) { UniquePtrFunctionSig::destroy_2(this) }
}

impl rt::Destroy for UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode) {
        UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::destroy_i32_flat_hash_set(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedHashValueTypeHashNodeStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedHashValueTypeHashNodeStr) {
        UniquePtrHeapObjectTaggedHashValueTypeHashNodeStr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedHashValueTypeHashNodeHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedHashValueTypeHashNodeHeapObject) {
        UniquePtrHeapObjectTaggedHashValueTypeHashNodeHeapObject::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap) {
        UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo) {
        UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMap) { UniquePtrMap::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrFeedbackSourceHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFeedbackSourceHashValueTypeHashNode) {
        UniquePtrFeedbackSourceHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrHashValueTypeHashNodeBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrHashValueTypeHashNodeBool) {
        UniquePtrNodePtrHashValueTypeHashNodeBool::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrHashValueTypeHashNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrHashValueTypeHashNodeI32) {
        UniquePtrNodePtrHashValueTypeHashNodeI32::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrHashValueTypeHashNodeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrHashValueTypeHashNodeNode) {
        UniquePtrNodePtrHashValueTypeHashNodeNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrPropertyAccessTargetHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyAccessTargetHashValueTypeHashNode) {
        UniquePtrPropertyAccessTargetHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberHashValueTypeHashNode) {
        UniquePtrRpoNumberHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashValueTypeHashNodePackNodePtrZoneVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashValueTypeHashNodePackNodePtrZoneVector) {
        UniquePtrOpIndexHashValueTypeHashNodePackNodePtrZoneVector::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashValueTypeHashNodeShufflePackNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashValueTypeHashNodeShufflePackNode) {
        UniquePtrOpIndexHashValueTypeHashNodeShufflePackNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashValueTypeHashNodePackNodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashValueTypeHashNodePackNodePtr) {
        UniquePtrOpIndexHashValueTypeHashNodePackNodePtr::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashValueTypeHashNodeBaseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashValueTypeHashNodeBaseData) {
        UniquePtrOpIndexHashValueTypeHashNodeBaseData::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashValueTypeHashNodeValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashValueTypeHashNodeValueType) {
        UniquePtrOpIndexHashValueTypeHashNodeValueType::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrWasmMemoryAddressHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmMemoryAddressHashValueTypeHashNode) {
        UniquePtrWasmMemoryAddressHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInlinedAllocationPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationPtrHashValueTypeHashNode) {
        UniquePtrInlinedAllocationPtrHashValueTypeHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrHashValueTypeHashNode) {
        UniquePtrValueNodePtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBytecodeHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytecodeHashValueTypeHashNode) {
        UniquePtrBytecodeHashValueTypeHashNode::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrAsyncCompileJobPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncCompileJobPtrHashValueTypeHashNode) {
        UniquePtrAsyncCompileJobPtrHashValueTypeHashNode::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrImportWrapperCacheKeyHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrImportWrapperCacheKeyHashValueTypeHashNode) {
        UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo) {
        UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::destroy_5(this)
    }
}

impl rt::Destroy for UniquePtrNativeModulePtrHashValueTypeHashNodeWeakScriptHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModulePtrHashValueTypeHashNodeWeakScriptHandle) {
        UniquePtrNativeModulePtrHashValueTypeHashNodeWeakScriptHandle::destroy_weak_script_handle(this)
    }
}

impl rt::Destroy for UniquePtrNativeModulePtrHashValueTypeHashNodeWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModulePtrHashValueTypeHashNodeWasmCode) {
        UniquePtrNativeModulePtrHashValueTypeHashNodeWasmCode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrNativeModulePtrHashValueTypeHashNodeCodeToLogPerModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModulePtrHashValueTypeHashNodeCodeToLogPerModule) {
        UniquePtrNativeModulePtrHashValueTypeHashNodeCodeToLogPerModule::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode) {
        UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeV8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeV8DebuggerScript) {
        UniquePtrString16HashValueTypeHashNodeV8DebuggerScript::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeScript) {
        UniquePtrString16HashValueTypeHashNodeScript::destroy_9(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeValue) {
        UniquePtrString16HashValueTypeHashNodeValue::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeI32UnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeI32UnorderedSet) {
        UniquePtrString16HashValueTypeHashNodeI32UnorderedSet::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeI32Vector) {
        UniquePtrString16HashValueTypeHashNodeI32Vector::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodeI32PairVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodeI32PairVector) {
        UniquePtrString16HashValueTypeHashNodeI32PairVector::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrString16HashValueTypeHashNodePropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashValueTypeHashNodePropertyPreview) {
        UniquePtrString16HashValueTypeHashNodePropertyPreview::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrCachedStackFrameKeyHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCachedStackFrameKeyHashValueTypeHashNode) {
        UniquePtrCachedStackFrameKeyHashValueTypeHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrV8DebuggerAgentImplPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8DebuggerAgentImplPtrHashValueTypeHashNode) {
        UniquePtrV8DebuggerAgentImplPtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrV8RuntimeAgentImplPtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8RuntimeAgentImplPtrHashValueTypeHashNode) {
        UniquePtrV8RuntimeAgentImplPtrHashValueTypeHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeAsyncStackTrace) {
        UniquePtrVoidPtrHashValueTypeHashNodeAsyncStackTrace::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeUsize_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeUsize_2) {
        UniquePtrVoidPtrHashValueTypeHashNodeUsize_2::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrHashValueTypeHashNodeSerializerReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashValueTypeHashNodeSerializerReference) {
        UniquePtrVoidPtrHashValueTypeHashNodeSerializerReference::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedFunctionInfo) { UniquePtrSharedFunctionInfo::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrWasmWrapperHandleSharedPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmWrapperHandleSharedPtrHashNode) {
        UniquePtrWasmWrapperHandleSharedPtrHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrEvaluateCallbackSharedPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackSharedPtrHashNode) {
        UniquePtrEvaluateCallbackSharedPtrHashNode::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrU32HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32HashNode) { UniquePtrU32HashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTraceStateObserverPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTraceStateObserverPtrHashNode) {
        UniquePtrTraceStateObserverPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrAllocationObserverPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationObserverPtrHashNode) {
        UniquePtrAllocationObserverPtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeEntryPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeEntryPtrHashNode) { UniquePtrCodeEntryPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapObjectHandleHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHandleHashNode) {
        UniquePtrHeapObjectHandleHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrModuleHandleHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrModuleHandleHashNode) { UniquePtrModuleHandleHashNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrStringHandleHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHandleHashNode) { UniquePtrStringHandleHashNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrIsolatePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrHashNode) { UniquePtrIsolatePtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedHashNode) {
        UniquePtrHeapObjectTaggedHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrObjectTaggedHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectTaggedHashNode) { UniquePtrObjectTaggedHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSourceTextModuleTaggedHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleTaggedHashNode) {
        UniquePtrSourceTextModuleTaggedHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrHashNodeNodePtrHashNodeAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrHashNodeNodePtrHashNodeAllocatorHashNodeDestructor) {
        UniquePtrNodePtrHashNodeNodePtrHashNodeAllocatorHashNodeDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor) {
        UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor) {
        UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInlinedAllocationPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationPtrHashNode) {
        UniquePtrInlinedAllocationPtrHashNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNativeModulePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModulePtrHashNode) {
        UniquePtrNativeModulePtrHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCanonicalGroupHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalGroupHashNode) {
        UniquePtrCanonicalGroupHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCanonicalSingletonGroupHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalSingletonGroupHashNode) {
        UniquePtrCanonicalSingletonGroupHashNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodePtrHashNode) { UniquePtrWasmCodePtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrWeakPtrPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakPtrPtrHashNode) { UniquePtrWeakPtrPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrString16HashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16HashNode) { UniquePtrString16HashNode::destroy_4(this) }
}

impl rt::Destroy for UniquePtrVoidPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrHashNode) { UniquePtrVoidPtrHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI8Loop {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8Loop) { UniquePtrI8Loop::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrI8Node {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8Node) { UniquePtrI8Node::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrI8StatePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8StatePtr) { UniquePtrI8StatePtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrThreadStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrThreadStruct) { UniquePtrThreadStruct::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrU16TreeNodeTreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16TreeNodeTreeDeleter) {
        UniquePtrU16TreeNodeTreeDeleter::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU16TreeNodeU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16TreeNodeU16) { UniquePtrU16TreeNodeU16::destroy_12(this) }
}

impl rt::Destroy for UniquePtrMemoryChunkPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryChunkPtrTreeNode) { UniquePtrMemoryChunkPtrTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrAstModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstModuleRequest) { UniquePtrAstModuleRequest::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBlockPtrTreeNodeTreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrTreeNodeTreeDeleter) {
        UniquePtrBlockPtrTreeNodeTreeDeleter::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBlockPtrTreeNodeBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrTreeNodeBlock) { UniquePtrBlockPtrTreeNodeBlock::destroy_2(this) }
}

impl rt::Destroy for UniquePtrHeapObjectHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectHeader) { UniquePtrHeapObjectHeader::destroy_12(this) }
}

impl rt::Destroy for UniquePtrWeakCallbackItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakCallbackItem) { UniquePtrWeakCallbackItem::destroy_12(this) }
}

impl rt::Destroy for UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrI32TreeNodeI32TreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32TreeNodeI32TreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32TreeNodeI32TreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrI32TreeNodeI32TreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeI8StringBasicStringConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeI8StringBasicStringConst) {
        UniquePtrStringValueTypeTreeNodeI8StringBasicStringConst::destroy_i8(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeStringBasicStringConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeStringBasicStringConst) {
        UniquePtrStringValueTypeTreeNodeStringBasicStringConst::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeMeasureUnit) {
        UniquePtrStringValueTypeTreeNodeMeasureUnit::destroy_measure_unit(this)
    }
}

impl rt::Destroy for UniquePtrStrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStrValueTypeTreeNode) { UniquePtrStrValueTypeTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrAstRawStringSourceTextModuleDescriptorEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstRawStringSourceTextModuleDescriptorEntry) {
        UniquePtrAstRawStringSourceTextModuleDescriptorEntry::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrAstRawStringAstRawString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstRawStringAstRawString) {
        UniquePtrAstRawStringAstRawString::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2) {
        UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrPtrValueTypeTreeNode) {
        UniquePtrVoidPtrPtrValueTypeTreeNode::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeOsrScopeState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeOsrScopeState) {
        UniquePtrI32ValueTypeTreeNodeOsrScopeState::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeStackSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeStackSegment) {
        UniquePtrI32ValueTypeTreeNodeStackSegment::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrI32ValueTypeTreeNodeI32I32ValueTypeTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeI32UnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeI32UnorderedSet) {
        UniquePtrI32ValueTypeTreeNodeI32UnorderedSet::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeCaseClause {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeCaseClause) {
        UniquePtrI32ValueTypeTreeNodeCaseClause::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeScript) {
        UniquePtrI32ValueTypeTreeNodeScript::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeJumpInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeJumpInfo) {
        UniquePtrI32ValueTypeTreeNodeJumpInfo::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeI32ZoneMapPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeI32ZoneMapPtr) {
        UniquePtrI32ValueTypeTreeNodeI32ZoneMapPtr::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeBasicBlock) {
        UniquePtrI32ValueTypeTreeNodeBasicBlock::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeBytecodeGraphBuilderEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeBytecodeGraphBuilderEnvironment) {
        UniquePtrI32ValueTypeTreeNodeBytecodeGraphBuilderEnvironment::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeInductionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeInductionVariable) {
        UniquePtrI32ValueTypeTreeNodeInductionVariable::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeNodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeNodePtr) {
        UniquePtrI32ValueTypeTreeNodeNodePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeNodePtrPersistentMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeNodePtrPersistentMap) {
        UniquePtrI32ValueTypeTreeNodeNodePtrPersistentMap::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodePhiMapValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodePhiMapValue) {
        UniquePtrI32ValueTypeTreeNodePhiMapValue::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeContextScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeContextScopeInfo) {
        UniquePtrI32ValueTypeTreeNodeContextScopeInfo::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeInt32Constant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeInt32Constant) {
        UniquePtrI32ValueTypeTreeNodeInt32Constant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeSmiConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeSmiConstant) {
        UniquePtrI32ValueTypeTreeNodeSmiConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeTaggedIndexConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeTaggedIndexConstant) {
        UniquePtrI32ValueTypeTreeNodeTaggedIndexConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodePerContextData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodePerContextData) {
        UniquePtrI32ValueTypeTreeNodePerContextData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeV8InspectorSessionImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeV8InspectorSessionImpl) {
        UniquePtrI32ValueTypeTreeNodeV8InspectorSessionImpl::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeAllocatorTreeNodeDestructor::destroy_19(this)
    }
}

impl rt::Destroy for UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrIsizeValueTypeTreeNodeIsizeValueTypeTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrI32PairValueTypeTreeNodeF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairValueTypeTreeNodeF64) {
        UniquePtrI32PairValueTypeTreeNodeF64::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrI32PairValueTypeTreeNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairValueTypeTreeNodeI32) {
        UniquePtrI32PairValueTypeTreeNodeI32::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrIsizePairValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizePairValueTypeTreeNode) {
        UniquePtrIsizePairValueTypeTreeNode::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizePairValueTypeTreeNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePairValueTypeTreeNodeU32) {
        UniquePtrUsizePairValueTypeTreeNodeU32::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrPairValueTypeTreeNodeBranchCondition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPairValueTypeTreeNodeBranchCondition) {
        UniquePtrNodePtrPairValueTypeTreeNodeBranchCondition::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrPairValueTypeTreeNodeNodeBranchCondition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPairValueTypeTreeNodeNodeBranchCondition) {
        UniquePtrNodePtrPairValueTypeTreeNodeNodeBranchCondition::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrPairValueTypeTreeNodeNodeWithType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPairValueTypeTreeNodeNodeWithType) {
        UniquePtrNodePtrPairValueTypeTreeNodeNodeWithType::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrPairValueTypeTreeNodeNodeNodeWithType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPairValueTypeTreeNodeNodeNodeWithType) {
        UniquePtrNodePtrPairValueTypeTreeNodeNodeNodeWithType::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrParallelMove {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelMove) { UniquePtrParallelMove::destroy_2(this) }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeUsizePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeUsizePair) {
        UniquePtrStringValueTypeTreeNodeUsizePair::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeCalendar {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeCalendar) {
        UniquePtrStringValueTypeTreeNodeCalendar::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeDateTimePatternGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeDateTimePatternGenerator) {
        UniquePtrStringValueTypeTreeNodeDateTimePatternGenerator::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSimpleDateFormat) {
        UniquePtrStringValueTypeTreeNodeSimpleDateFormat::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeOrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeOrderedStats) {
        UniquePtrStringValueTypeTreeNodeOrderedStats::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodePhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodePhaseStats) {
        UniquePtrStringValueTypeTreeNodePhaseStats::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrSlotKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSlotKind) { UniquePtrSlotKind::destroy_2(this) }
}

impl rt::Destroy for UniquePtrU8ValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8ValueTypeTreeNode) { UniquePtrU8ValueTypeTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeBool) {
        UniquePtrU32ValueTypeTreeNodeBool::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeI32) {
        UniquePtrU32ValueTypeTreeNodeI32::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeString) {
        UniquePtrU32ValueTypeTreeNodeString::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeU32PairVectorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeU32PairVectorU8) {
        UniquePtrU32ValueTypeTreeNodeU32PairVectorU8::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeU32PairVectorCallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeU32PairVectorCallTargetVector) {
        UniquePtrU32ValueTypeTreeNodeU32PairVectorCallTargetVector::destroy_18(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeI8) { UniquePtrU32ValueTypeTreeNodeI8::destroy_18(this) }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeU32) {
        UniquePtrU32ValueTypeTreeNodeU32::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeInliningTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeInliningTree) {
        UniquePtrU32ValueTypeTreeNodeInliningTree::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeNodeObservation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeNodeObservation) {
        UniquePtrU32ValueTypeTreeNodeNodeObservation::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeNodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeNodePtr) {
        UniquePtrU32ValueTypeTreeNodeNodePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeNodePtrPersistentMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeNodePtrPersistentMap) {
        UniquePtrU32ValueTypeTreeNodeNodePtrPersistentMap::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeUint32Constant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeUint32Constant) {
        UniquePtrU32ValueTypeTreeNodeUint32Constant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeMovableLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeMovableLabel) {
        UniquePtrU32ValueTypeTreeNodeMovableLabel::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeNameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeNameMap) {
        UniquePtrU32ValueTypeTreeNodeNameMap::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeCompilationPriority {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeCompilationPriority) {
        UniquePtrU32ValueTypeTreeNodeCompilationPriority::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrU32ValueTypeTreeNodeWireBytesRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32ValueTypeTreeNodeWireBytesRef) {
        UniquePtrU32ValueTypeTreeNodeWireBytesRef::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeI32) {
        UniquePtrUsizeValueTypeTreeNodeI32::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeUsizePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeUsizePair) {
        UniquePtrUsizeValueTypeTreeNodeUsizePair::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeAllocationNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeAllocationNode) {
        UniquePtrUsizeValueTypeTreeNodeAllocationNode::destroy_19(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr) {
        UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr::destroy_19(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeU32) {
        UniquePtrUsizeValueTypeTreeNodeU32::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeUsize) {
        UniquePtrUsizeValueTypeTreeNodeUsize::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeRangeStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeRangeStack) {
        UniquePtrUsizeValueTypeTreeNodeRangeStack::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeCodeEntryMapInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeCodeEntryMapInfo) {
        UniquePtrUsizeValueTypeTreeNodeCodeEntryMapInfo::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeJitAllocation) {
        UniquePtrUsizeValueTypeTreeNodeJitAllocation::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeJitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeJitPage) {
        UniquePtrUsizeValueTypeTreeNodeJitPage::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeWasmCodePointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeWasmCodePointer) {
        UniquePtrUsizeValueTypeTreeNodeWasmCodePointer::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeFloat64Constant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeFloat64Constant) {
        UniquePtrUsizeValueTypeTreeNodeFloat64Constant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeHeapConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeHeapConstant) {
        UniquePtrUsizeValueTypeTreeNodeHeapConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeHoleyFloat64Constant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeHoleyFloat64Constant) {
        UniquePtrUsizeValueTypeTreeNodeHoleyFloat64Constant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrUsizeValueTypeTreeNodeWasmCodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeValueTypeTreeNodeWasmCodePtr) {
        UniquePtrUsizeValueTypeTreeNodeWasmCodePtr::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner) {
        UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrValueTypeTreeNodeWasmCompileControls {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrValueTypeTreeNodeWasmCompileControls) {
        UniquePtrIsolatePtrValueTypeTreeNodeWasmCompileControls::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrU32VectorValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32VectorValueTypeTreeNode) {
        UniquePtrU32VectorValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrIsolatePtrValueTypeTreeNodeHeadAndTail {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolatePtrValueTypeTreeNodeHeadAndTail) {
        UniquePtrIsolatePtrValueTypeTreeNodeHeadAndTail::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrLabelPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLabelPtrValueTypeTreeNode) {
        UniquePtrLabelPtrValueTypeTreeNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrRootIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRootIndex) { UniquePtrRootIndex::destroy_2(this) }
}

impl rt::Destroy for UniquePtrSmiTaggedValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSmiTaggedValueTypeTreeNode) {
        UniquePtrSmiTaggedValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrZonePtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZonePtrValueTypeTreeNode) {
        UniquePtrZonePtrValueTypeTreeNode::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrZoneObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZoneObject) { UniquePtrZoneObject::destroy_2(this) }
}

impl rt::Destroy for UniquePtrMoveKeyMigrateMovesDummy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMoveKeyMigrateMovesDummy) {
        UniquePtrMoveKeyMigrateMovesDummy::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrMoveKeyUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMoveKeyUsize) { UniquePtrMoveKeyUsize::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrValueTypeTreeNode) {
        UniquePtrBasicBlockPtrValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtrVector) {
        UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtrVector::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr) {
        UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectRefHeapConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectRefHeapConstant) {
        UniquePtrHeapObjectRefHeapConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrHeapObjectRefTrustedConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectRefTrustedConstant) {
        UniquePtrHeapObjectRefTrustedConstant::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstructionOperandPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionOperandPtrValueTypeTreeNode) {
        UniquePtrInstructionOperandPtrValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstructionOperandValueTypeTreeNodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionOperandValueTypeTreeNodeI32) {
        UniquePtrInstructionOperandValueTypeTreeNodeI32::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstructionOperandValueTypeTreeNodeAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionOperandValueTypeTreeNodeAssessment) {
        UniquePtrInstructionOperandValueTypeTreeNodeAssessment::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrMapRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMapRef) { UniquePtrMapRef::destroy_2(this) }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeMapRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeMapRef) {
        UniquePtrNodePtrValueTypeTreeNodeMapRef::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeMapRefZoneCompactSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeMapRefZoneCompactSet) {
        UniquePtrNodePtrValueTypeTreeNodeMapRefZoneCompactSet::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeNodePtrZoneVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeNodePtrZoneVector) {
        UniquePtrNodePtrValueTypeTreeNodeNodePtrZoneVector::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo, TreeTreeDeleterFieldInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo, TreeTreeDeleterFieldInfo>) {
        <unique_ptr_2<TreeNodeFieldInfo, TreeTreeDeleterFieldInfo>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeFieldInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeFieldInfo) {
        UniquePtrNodePtrValueTypeTreeNodeFieldInfo::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldInfo_2, TreeTreeDeleterFieldInfo_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldInfo_2, TreeTreeDeleterFieldInfo_2>) {
        <unique_ptr_2<TreeNodeFieldInfo_2, TreeTreeDeleterFieldInfo_2>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeFieldInfo_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeFieldInfo_2) {
        UniquePtrNodePtrValueTypeTreeNodeFieldInfo_2::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeNodePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeNodePtr) {
        UniquePtrNodePtrValueTypeTreeNodeNodePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeNodePtrPersistentMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeNodePtrPersistentMap) {
        UniquePtrNodePtrValueTypeTreeNodeNodePtrPersistentMap::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeFieldOrElementValue, TreeTreeDeleterFieldOrElementValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeFieldOrElementValue, TreeTreeDeleterFieldOrElementValue>) {
        <unique_ptr_2<TreeNodeFieldOrElementValue, TreeTreeDeleterFieldOrElementValue>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrValueTypeTreeNodeFieldOrElementValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrValueTypeTreeNodeFieldOrElementValue) {
        UniquePtrNodePtrValueTypeTreeNodeFieldOrElementValue::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberValueTypeTreeNodeBlockAssessments {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberValueTypeTreeNodeBlockAssessments) {
        UniquePtrRpoNumberValueTypeTreeNodeBlockAssessments::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments) {
        UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy) {
        UniquePtrTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote) {
        UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrTopLevelLiveRangeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTopLevelLiveRangeI32) { UniquePtrTopLevelLiveRangeI32::destroy_2(this) }
}

impl rt::Destroy for UniquePtrTopLevelLiveRangeAllocatedOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTopLevelLiveRangeAllocatedOperand) {
        UniquePtrTopLevelLiveRangeAllocatedOperand::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeNodePtrVariable, TreeTreeDeleterNodePtrVariable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeNodePtrVariable, TreeTreeDeleterNodePtrVariable>) {
        <unique_ptr_2<TreeNodeNodePtrVariable, TreeTreeDeleterNodePtrVariable>>::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrVariableValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVariableValueTypeTreeNode) {
        UniquePtrVariableValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexValueTypeTreeNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexValueTypeTreeNodeUsize) {
        UniquePtrOpIndexValueTypeTreeNodeUsize::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexValueTypeTreeNodeOpIndexMapSmallMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexValueTypeTreeNodeOpIndexMapSmallMap) {
        UniquePtrOpIndexValueTypeTreeNodeOpIndexMapSmallMap::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexValueTypeTreeNodeOpIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexValueTypeTreeNodeOpIndex) {
        UniquePtrOpIndexValueTypeTreeNodeOpIndex::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrInlinedAllocationPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationPtrValueTypeTreeNode) {
        UniquePtrInlinedAllocationPtrValueTypeTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrValueTypeTreeNodeBoundsCheckInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrValueTypeTreeNodeBoundsCheckInfo) {
        UniquePtrValueNodePtrValueTypeTreeNodeBoundsCheckInfo::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrValueTypeTreeNodeNodeUse {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrValueTypeTreeNodeNodeUse) {
        UniquePtrValueNodePtrValueTypeTreeNodeNodeUse::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrValueTypeTreeNodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrValueTypeTreeNodeRange) {
        UniquePtrValueNodePtrValueTypeTreeNodeRange::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrCapture {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCapture) { UniquePtrCapture::destroy_2(this) }
}

impl rt::Destroy for UniquePtrNativeModuleCacheKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleCacheKey) { UniquePtrNativeModuleCacheKey::destroy_15(this) }
}

impl rt::Destroy for UniquePtrString16ValueTypeTreeNodeDisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeTreeNodeDisassemblyCollectorImpl) {
        UniquePtrString16ValueTypeTreeNodeDisassemblyCollectorImpl::destroy_23(this)
    }
}

impl rt::Destroy for UniquePtrString16ValueTypeTreeNodeLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeTreeNodeLocation) {
        UniquePtrString16ValueTypeTreeNodeLocation::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrString16ValueTypeTreeNodeBreakpointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16ValueTypeTreeNodeBreakpointInfo) {
        UniquePtrString16ValueTypeTreeNodeBreakpointInfo::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrVoidPtrValueTypeTreeNodeHeadAndTail {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrValueTypeTreeNodeHeadAndTail) {
        UniquePtrVoidPtrValueTypeTreeNodeHeadAndTail::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrNativeModuleSharedPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleSharedPtrTreeNode) {
        UniquePtrNativeModuleSharedPtrTreeNode::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStringViewTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringViewTreeNode) { UniquePtrStringViewTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrValueNodePtrTupleTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrTupleTreeNode) {
        UniquePtrValueNodePtrTupleTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrU32TreeNodeU32TreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32TreeNodeU32TreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrU32TreeNodeU32TreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrUsizeTreeNodeTreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeTreeNodeTreeDeleter) {
        UniquePtrUsizeTreeNodeTreeDeleter::destroy_usize(this)
    }
}

impl rt::Destroy for UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrAddressRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAddressRegion) { UniquePtrAddressRegion::destroy_12(this) }
}

impl rt::Destroy for UniquePtrElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrElementsKind) { UniquePtrElementsKind::destroy_12(this) }
}

impl rt::Destroy for UniquePtrSourceTextModuleHandleTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleHandleTreeNode) {
        UniquePtrSourceTextModuleHandleTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment) { UniquePtrSegmentedTableSegment::destroy_12(this) }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_2) {
        UniquePtrSegmentedTableSegment_2::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_3) {
        UniquePtrSegmentedTableSegment_3::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrSegmentedTableSegment_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSegmentedTableSegment_4) {
        UniquePtrSegmentedTableSegment_4::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAccessorPair) { UniquePtrAccessorPair::destroy_12(this) }
}

impl rt::Destroy for UniquePtrVariablePtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVariablePtrTreeNode) { UniquePtrVariablePtrTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrCodeAssemblerVariableImplPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerVariableImplPtrTreeNode) {
        UniquePtrCodeAssemblerVariableImplPtrTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor,
    ) {
        UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrJSInliningHeuristicCandidate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJSInliningHeuristicCandidate) {
        UniquePtrJSInliningHeuristicCandidate::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrLiveRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLiveRange) { UniquePtrLiveRange::destroy_2(this) }
}

impl rt::Destroy for UniquePtrNodePtrTreeNodeNodePtrTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrTreeNodeNodePtrTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrNodePtrTreeNodeNodePtrTreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrTreeNodeNodePtrTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrTreeNodeNodePtrTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrNodePtrTreeNodeNodePtrTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeAllocatorTreeNodeDestructor) {
        UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeAllocatorTreeNodeDestructor::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrRpoNumberTreeNodeRpoNumberTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexTreeNodeOpIndexTreeNodeZoneAllocatorTreeNodeDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexTreeNodeOpIndexTreeNodeZoneAllocatorTreeNodeDestructor) {
        UniquePtrOpIndexTreeNodeOpIndexTreeNodeZoneAllocatorTreeNodeDestructor::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrStoreOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreOp) { UniquePtrStoreOp::destroy_2(this) }
}

impl rt::Destroy for UniquePtrBasicBlockPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrTreeNode) { UniquePtrBasicBlockPtrTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrInlinedAllocationPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInlinedAllocationPtrTreeNode) {
        UniquePtrInlinedAllocationPtrTreeNode::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrPropertyKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyKey) { UniquePtrPropertyKey::destroy_2(this) }
}

impl rt::Destroy for UniquePtrValueNodePtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrTreeNode) { UniquePtrValueNodePtrTreeNode::destroy_2(this) }
}

impl rt::Destroy for UniquePtrString16TreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16TreeNode) { UniquePtrString16TreeNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrVoidPtrTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrTreeNode) { UniquePtrVoidPtrTreeNode::destroy_12(this) }
}

impl rt::Destroy for UniquePtrPersistentNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPersistentNode) { UniquePtrPersistentNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrOstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOstream) { UniquePtrOstream::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPendingAssessment) { UniquePtrPendingAssessment::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32PairDestructN {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairDestructN) { UniquePtrI32PairDestructN::destroy_2(this) }
}

impl rt::Destroy for UniquePtrI32PairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairI32) { UniquePtrI32PairI32::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrI32PairPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32PairPtr) { UniquePtrI32PairPtr::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanU8, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanU8, *mut __destruct_n>) {
        <unique_ptr_2<PairU8SpanU8, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU8SpanPairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8SpanPairU8) { UniquePtrU8SpanPairU8::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n>) {
        <unique_ptr_2<PairU8SpanDomainDispatcher, *mut __destruct_n>>::destroy_domain_dispatcher(this)
    }
}

impl rt::Destroy for UniquePtrU8SpanPairDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8SpanPairDomainDispatcher) {
        UniquePtrU8SpanPairDomainDispatcher::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizePairPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePairPtr) { UniquePtrUsizePairPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrStringTaggedPairPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringTaggedPairPtr) { UniquePtrStringTaggedPairPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDefaultForegroundTaskRunnerNestability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultForegroundTaskRunnerNestability) {
        UniquePtrDefaultForegroundTaskRunnerNestability::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrFnPairPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFnPairPtr) { UniquePtrFnPairPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrIdleTaskUniquePtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdleTaskUniquePtrPtr) { UniquePtrIdleTaskUniquePtrPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTaskUniquePtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskUniquePtrPtr) { UniquePtrTaskUniquePtrPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobUniquePtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobUniquePtrPtr) {
        UniquePtrTurbofanCompilationJobUniquePtrPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrDelayedEventBaseUniquePtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedEventBaseUniquePtrPtr) {
        UniquePtrDelayedEventBaseUniquePtrPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrV8ConsoleMessageUniquePtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8ConsoleMessageUniquePtrPtr) {
        UniquePtrV8ConsoleMessageUniquePtrPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32UnorderedMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32UnorderedMap) { UniquePtrI32UnorderedMap::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapObjectTaggedUnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapObjectTaggedUnorderedSet) {
        UniquePtrHeapObjectTaggedUnorderedSet::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32Vector) { UniquePtrI32Vector::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBreakLocationUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBreakLocationUniquePtrVector) {
        UniquePtrBreakLocationUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrCallFrameUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFrameUniquePtrVector) {
        UniquePtrCallFrameUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrDebugSymbolsUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugSymbolsUniquePtrVector) {
        UniquePtrDebugSymbolsUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrLocationUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocationUniquePtrVector) { UniquePtrLocationUniquePtrVector::destroy_6(this) }
}

impl rt::Destroy for UniquePtrLocationRangeUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocationRangeUniquePtrVector) {
        UniquePtrLocationRangeUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrResolvedBreakpointUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrResolvedBreakpointUniquePtrVector) {
        UniquePtrResolvedBreakpointUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrScopeUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopeUniquePtrVector) { UniquePtrScopeUniquePtrVector::destroy_6(this) }
}

impl rt::Destroy for UniquePtrScriptPositionUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptPositionUniquePtrVector) {
        UniquePtrScriptPositionUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrSearchMatchUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSearchMatchUniquePtrVector) {
        UniquePtrSearchMatchUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrSamplingHeapProfileNodeUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfileNodeUniquePtrVector) {
        UniquePtrSamplingHeapProfileNodeUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrSamplingHeapProfileSampleUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfileSampleUniquePtrVector) {
        UniquePtrSamplingHeapProfileSampleUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrCoverageRangeUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCoverageRangeUniquePtrVector) {
        UniquePtrCoverageRangeUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrFunctionCoverageUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionCoverageUniquePtrVector) {
        UniquePtrFunctionCoverageUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrPositionTickInfoUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPositionTickInfoUniquePtrVector) {
        UniquePtrPositionTickInfoUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrProfileNodeUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfileNodeUniquePtrVector) {
        UniquePtrProfileNodeUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrScriptCoverageUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptCoverageUniquePtrVector) {
        UniquePtrScriptCoverageUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrCallArgumentUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallArgumentUniquePtrVector) {
        UniquePtrCallArgumentUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrCallFrameUniquePtrVector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFrameUniquePtrVector_2) {
        UniquePtrCallFrameUniquePtrVector_2::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrEntryPreviewUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEntryPreviewUniquePtrVector) {
        UniquePtrEntryPreviewUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrInternalPropertyDescriptorUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInternalPropertyDescriptorUniquePtrVector) {
        UniquePtrInternalPropertyDescriptorUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrPrivatePropertyDescriptorUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrivatePropertyDescriptorUniquePtrVector) {
        UniquePtrPrivatePropertyDescriptorUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrPropertyDescriptorUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyDescriptorUniquePtrVector) {
        UniquePtrPropertyDescriptorUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrPropertyPreviewUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyPreviewUniquePtrVector) {
        UniquePtrPropertyPreviewUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrRemoteObjectUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRemoteObjectUniquePtrVector) {
        UniquePtrRemoteObjectUniquePtrVector::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrDomainUniquePtrVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainUniquePtrVector) { UniquePtrDomainUniquePtrVector::destroy_6(this) }
}

impl rt::Destroy for UniquePtrU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8Vector) { UniquePtrU8Vector::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrUsizeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeVector) { UniquePtrUsizeVector::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeserializationUnit) { UniquePtrDeserializationUnit::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrString16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrString16Vector) { UniquePtrString16Vector::destroy_6(this) }
}

impl rt::Destroy for UniquePtrDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDuration) { UniquePtrDuration::destroy_7(this) }
}

impl rt::Destroy for UniquePtrInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstant) { UniquePtrInstant::destroy_7(this) }
}

impl rt::Destroy for UniquePtrParsedDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParsedDate) { UniquePtrParsedDate::destroy_7(this) }
}

impl rt::Destroy for UniquePtrParsedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParsedDateTime) { UniquePtrParsedDateTime::destroy_7(this) }
}

impl rt::Destroy for UniquePtrParsedZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParsedZonedDateTime) { UniquePtrParsedZonedDateTime::destroy_7(this) }
}

impl rt::Destroy for UniquePtrPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlainDate) { UniquePtrPlainDate::destroy_7(this) }
}

impl rt::Destroy for UniquePtrPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlainDateTime) { UniquePtrPlainDateTime::destroy_7(this) }
}

impl rt::Destroy for UniquePtrPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlainMonthDay) { UniquePtrPlainMonthDay::destroy_7(this) }
}

impl rt::Destroy for UniquePtrPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlainTime) { UniquePtrPlainTime::destroy_7(this) }
}

impl rt::Destroy for UniquePtrPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlainYearMonth) { UniquePtrPlainYearMonth::destroy_7(this) }
}

impl rt::Destroy for UniquePtrProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProvider) { UniquePtrProvider::destroy_7(this) }
}

impl rt::Destroy for UniquePtrZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZonedDateTime) { UniquePtrZonedDateTime::destroy_7(this) }
}

impl rt::Destroy for unique_ptr<u8, SandboxFreeDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<u8, SandboxFreeDeleter>) {
        unique_ptr::<u8, SandboxFreeDeleter>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizePtrUsizeRecyclingZoneAllocatorAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePtrUsizeRecyclingZoneAllocatorAllocatorDestructor) {
        UniquePtrUsizePtrUsizeRecyclingZoneAllocatorAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrUsizePtrUsizePtrDefaultDelete {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizePtrUsizePtrDefaultDelete) {
        UniquePtrUsizePtrUsizePtrDefaultDelete::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrAllocationProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationProfile) { UniquePtrAllocationProfile::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationProfileNode) { UniquePtrAllocationProfileNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrArrayBufferAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayBufferAllocator) {
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCalleeSavedRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCalleeSavedRegisters) { UniquePtrCalleeSavedRegisters::destroy_3(this) }
}

impl rt::Destroy for UniquePtrConvertableToTraceFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConvertableToTraceFormat) {
        UniquePtrConvertableToTraceFormat::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCppHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppHeap) { UniquePtrCppHeap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCustomSpaceStatisticsReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCustomSpaceStatisticsReceiver) {
        UniquePtrCustomSpaceStatisticsReceiver::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDiscardedSamplesDelegate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDiscardedSamplesDelegate) {
        UniquePtrDiscardedSamplesDelegate::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEmbedderGraphNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEmbedderGraphNode) { UniquePtrEmbedderGraphNode::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExtension) { UniquePtrExtension::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScript) { UniquePtrScript::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdleTask) { UniquePtrIdleTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWasmSourceInfoT {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmSourceInfoT) { UniquePtrWasmSourceInfoT::destroy_3(this) }
}

impl rt::Destroy for UniquePtrJobHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobHandle) { UniquePtrJobHandle::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTask) { UniquePtrJobTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMeasureMemoryDelegate {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMeasureMemoryDelegate) {
        UniquePtrMeasureMemoryDelegate::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPlatform) { UniquePtrPlatform::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyDescriptor) { UniquePtrPropertyDescriptor::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrScopedBlockingCall {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopedBlockingCall) {
        UniquePtrScopedBlockingCall::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrScopedBoostablePriority {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopedBoostablePriority) {
        UniquePtrScopedBoostablePriority::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCachedData) { UniquePtrCachedData::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrExternalSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalSourceStream) {
        UniquePtrExternalSourceStream::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternalSourceStreamBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalSourceStreamBase) {
        UniquePtrExternalSourceStreamBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFlexibleExternalSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFlexibleExternalSourceStream) {
        UniquePtrFlexibleExternalSourceStream::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrScriptStreamingTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptStreamingTask) { UniquePtrScriptStreamingTask::destroy_3(this) }
}

impl rt::Destroy for UniquePtrTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTask) { UniquePtrTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTracingController {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTracingController) { UniquePtrTracingController::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWasmStreamingImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmStreamingImpl) { UniquePtrWasmStreamingImpl::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBoundedPageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBoundedPageAllocator) {
        UniquePtrBoundedPageAllocator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEmulatedVirtualAddressSubspace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEmulatedVirtualAddressSubspace) {
        UniquePtrEmulatedVirtualAddressSubspace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMemoryMappedFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryMappedFile) { UniquePtrMemoryMappedFile::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPageAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageAllocator_2) { UniquePtrPageAllocator_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRegionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegionAllocator) { UniquePtrRegionAllocator::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrVirtualAddressSpacePageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVirtualAddressSpacePageAllocator) {
        UniquePtrVirtualAddressSpacePageAllocator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRecursionLevel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRecursionLevel) { UniquePtrRecursionLevel::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrPropertyIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyIterator) { UniquePtrPropertyIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScopeIterator) { UniquePtrScopeIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStackTraceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackTraceIterator) {
        UniquePtrStackTraceIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAsyncCompilationResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncCompilationResolver) {
        UniquePtrAsyncCompilationResolver::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAsyncGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncGC) { UniquePtrAsyncGC::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBackgroundCollectionInterruptTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackgroundCollectionInterruptTask) {
        UniquePtrBackgroundCollectionInterruptTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCancelableFuncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCancelableFuncTask) {
        UniquePtrCancelableFuncTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCancelableIdleFuncTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCancelableIdleFuncTask) {
        UniquePtrCancelableIdleFuncTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCollectCustomSpaceStatisticsAtLastGCTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCollectCustomSpaceStatisticsAtLastGCTask) {
        UniquePtrCollectCustomSpaceStatisticsAtLastGCTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDebugWasmScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugWasmScopeIterator) {
        UniquePtrDebugWasmScopeIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDefaultAssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultAssemblerBuffer) {
        UniquePtrDefaultAssemblerBuffer::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternalAssemblerBufferImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalAssemblerBufferImpl) {
        UniquePtrExternalAssemblerBufferImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrICU4CPluralRulesBackend {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrICU4CPluralRulesBackend) {
        UniquePtrICU4CPluralRulesBackend::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrInstantiateBytesResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstantiateBytesResultResolver) {
        UniquePtrInstantiateBytesResultResolver::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrJsonTraceValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJsonTraceValue) { UniquePtrJsonTraceValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMoveListenerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMoveListenerImpl) { UniquePtrMoveListenerImpl::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrParallelClearingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelClearingJob) {
        UniquePtrParallelClearingJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrParallelItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelItem) { UniquePtrParallelItem::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob) {
        UniquePtrParallelWeakHandlesProcessorJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob_2) {
        UniquePtrParallelWeakHandlesProcessorJob_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRememberedSetUpdatingItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRememberedSetUpdatingItem) {
        UniquePtrRememberedSetUpdatingItem::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRunInterruptsTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunInterruptsTask) { UniquePtrRunInterruptsTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSourceStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceStream) { UniquePtrSourceStream::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver) {
        UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUnifiedHeapVerificationVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnifiedHeapVerificationVisitor) {
        UniquePtrUnifiedHeapVerificationVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrActivateMemoryReducerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrActivateMemoryReducerTask) {
        UniquePtrActivateMemoryReducerTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAlignedCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAlignedCachedData) { UniquePtrAlignedCachedData::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrSweepingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSweepingState) { UniquePtrSweepingState::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrSweepingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSweepingJob) { UniquePtrSweepingJob::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAssemblerBuffer) { UniquePtrAssemblerBuffer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAsyncWaiterTimeoutTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncWaiterTimeoutTask) {
        UniquePtrAsyncWaiterTimeoutTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBackgroundCompileTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackgroundCompileTask) {
        UniquePtrBackgroundCompileTask::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBackgroundDeserializeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackgroundDeserializeTask) {
        UniquePtrBackgroundDeserializeTask::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBackingStore_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackingStore_2) { UniquePtrBackingStore_2::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBackingStoreBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackingStoreBase) { UniquePtrBackingStoreBase::destroy_3(this) }
}

impl rt::Destroy for UniquePtrBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockProfilerData) {
        UniquePtrBasicBlockProfilerData::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCancelableIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCancelableIdleTask) {
        UniquePtrCancelableIdleTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCancelableTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCancelableTask) { UniquePtrCancelableTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCodeAddressMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAddressMap) { UniquePtrCodeAddressMap::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCodeLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeLargeObjectSpace) {
        UniquePtrCodeLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeSpace) { UniquePtrCodeSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCompilationStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationStatistics) {
        UniquePtrCompilationStatistics::destroy_8::<Malloced>(this)
    }
}

impl rt::Destroy for UniquePtrJobTaskMajor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTaskMajor) { UniquePtrJobTaskMajor::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrJobTaskMinor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTaskMinor) { UniquePtrJobTaskMinor::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMinorMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMinorMarkingState) { UniquePtrMinorMarkingState::destroy_3(this) }
}

impl rt::Destroy for UniquePtrTaskState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskState) { UniquePtrTaskState::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrConcurrentUnifiedHeapMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConcurrentUnifiedHeapMarkingVisitor) {
        UniquePtrConcurrentUnifiedHeapMarkingVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrConservativeTracedHandlesMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConservativeTracedHandlesMarkingVisitor) {
        UniquePtrConservativeTracedHandlesMarkingVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConsumedPreparseData) {
        UniquePtrConsumedPreparseData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCoverage) { UniquePtrCoverage::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrCppHeap_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppHeap_2) { UniquePtrCppHeap_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMetricRecorderAdapter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMetricRecorderAdapter) {
        UniquePtrMetricRecorderAdapter::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCppMarkingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppMarkingState) { UniquePtrCppMarkingState::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrSampleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSampleInfo) { UniquePtrSampleInfo::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCpuProfileMaxSamplesCallbackTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCpuProfileMaxSamplesCallbackTask) {
        UniquePtrCpuProfileMaxSamplesCallbackTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCpuTraceMarkExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCpuTraceMarkExtension) {
        UniquePtrCpuTraceMarkExtension::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDebugPropertyIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugPropertyIterator) {
        UniquePtrDebugPropertyIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDebugScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugScopeIterator) {
        UniquePtrDebugScopeIterator::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDeoptimizationLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptimizationLiteral) { UniquePtrDeoptimizationLiteral::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDisplayNamesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDisplayNamesInternal) {
        UniquePtrDisplayNamesInternal::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEmbedderStackStateScope) {
        UniquePtrEmbedderStackStateScope::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrEvacuator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvacuator) { UniquePtrEvacuator::destroy_8::<Malloced>(this) }
}

impl rt::Destroy for UniquePtrExternalizeStringExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalizeStringExtension) {
        UniquePtrExternalizeStringExtension::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFinalizationRegistryCleanupTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFinalizationRegistryCleanupTask) {
        UniquePtrFinalizationRegistryCleanupTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFreeList {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFreeList) { UniquePtrFreeList::destroy_3(this) }
}

impl rt::Destroy for UniquePtrGCExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGCExtension) { UniquePtrGCExtension::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrGlobalSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGlobalSafepoint) { UniquePtrGlobalSafepoint::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrGlobalSafepointInterruptTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGlobalSafepointInterruptTask) {
        UniquePtrGlobalSafepointInterruptTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSourceTextModuleInStateHandlePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceTextModuleInStateHandlePtr) {
        UniquePtrSourceTextModuleInStateHandlePtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTrustedObject) { UniquePtrTrustedObject::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrAllocationTrackerForDebugging {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationTrackerForDebugging) {
        UniquePtrAllocationTrackerForDebugging::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapEntryPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapEntryPtr) { UniquePtrHeapEntryPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapGraphEdge) { UniquePtrHeapGraphEdge::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrHeapProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapProfiler) { UniquePtrHeapProfiler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrHeapProfilerNativeMoveListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapProfilerNativeMoveListener) {
        UniquePtrHeapProfilerNativeMoveListener::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrHeapSnapshot {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapSnapshot) { UniquePtrHeapSnapshot::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrHeartbeatTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeartbeatTask) { UniquePtrHeartbeatTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCanonicalHandlesMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCanonicalHandlesMap) {
        UniquePtrCanonicalHandlesMap::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIncrementalMarkingJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementalMarkingJobTask) {
        UniquePtrIncrementalMarkingJobTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrJitLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJitLogger) { UniquePtrJitLogger::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLazyCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLazyCompileDispatcher) {
        UniquePtrLazyCompileDispatcher::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrJobTask_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTask_2) { UniquePtrJobTask_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLimitBasedMemoryReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLimitBasedMemoryReducer) {
        UniquePtrLimitBasedMemoryReducer::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTimerTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTimerTask) { UniquePtrTimerTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLogFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLogFile) { UniquePtrLogFile::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMessageBuilder) { UniquePtrMessageBuilder::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrLowLevelLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLowLevelLogger) { UniquePtrLowLevelLogger::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMainMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMainMarkingVisitor) {
        UniquePtrMainMarkingVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMarkingBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMarkingBarrier) { UniquePtrMarkingBarrier::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMarkingWorklists {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMarkingWorklists) { UniquePtrMarkingWorklists::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMarkingWorklistsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMarkingWorklistsLocal) {
        UniquePtrMarkingWorklistsLocal::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMeasureMemoryDelegate_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMeasureMemoryDelegate_2) {
        UniquePtrMeasureMemoryDelegate_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMemoryPool {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryPool) { UniquePtrMemoryPool::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrReleasePooledChunksTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReleasePooledChunksTask) {
        UniquePtrReleasePooledChunksTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMemoryPressureInterruptTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryPressureInterruptTask) {
        UniquePtrMemoryPressureInterruptTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMemoryReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryReducer) { UniquePtrMemoryReducer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTimerTask_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTimerTask_2) { UniquePtrTimerTask_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMemoryReducerBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMemoryReducerBase) { UniquePtrMemoryReducerBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMinorGCJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMinorGCJobTask) { UniquePtrMinorGCJobTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNewLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNewLargeObjectSpace) {
        UniquePtrNewLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectIterator) { UniquePtrObjectIterator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrOldLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOldLargeObjectSpace) {
        UniquePtrOldLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrOldSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOldSpace) { UniquePtrOldSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrOnHeapConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOnHeapConsumedPreparseData) {
        UniquePtrOnHeapConsumedPreparseData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrOptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOptimizingCompileTaskExecutor) {
        UniquePtrOptimizingCompileTaskExecutor::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCompileTask_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompileTask_2) { UniquePtrCompileTask_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPageEvacuationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPageEvacuationJob) { UniquePtrPageEvacuationJob::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPagedNewSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPagedNewSpace) { UniquePtrPagedNewSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBlockState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState) { UniquePtrBlockState::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBlockState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockState_2) { UniquePtrBlockState_2::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrPerfBasicLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPerfBasicLogger) { UniquePtrPerfBasicLogger::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPerfJitLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPerfJitLogger) { UniquePtrPerfJitLogger::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPersistentHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPersistentHandles) { UniquePtrPersistentHandles::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrPluralRulesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPluralRulesInternal) {
        UniquePtrPluralRulesInternal::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPointersUpdatingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPointersUpdatingJob) {
        UniquePtrPointersUpdatingJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfiler) { UniquePtrProfiler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrReadOnlyArtifacts {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReadOnlyArtifacts) { UniquePtrReadOnlyArtifacts::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrReadOnlyHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReadOnlyHeap) { UniquePtrReadOnlyHeap::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrResolveAsyncWaiterPromisesTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrResolveAsyncWaiterPromisesTask) {
        UniquePtrResolveAsyncWaiterPromisesTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCompressedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompressedEntry) { UniquePtrCompressedEntry::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrAllocationNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAllocationNode) { UniquePtrAllocationNode::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrSamplingHeapProfilerSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfilerSample) {
        UniquePtrSamplingHeapProfilerSample::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrScavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScavenger) { UniquePtrScavenger::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrJobTask_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTask_3) { UniquePtrJobTask_3::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrScavengerJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScavengerJobTask) { UniquePtrScavengerJobTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSemiSpaceNewSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSemiSpaceNewSpace) { UniquePtrSemiSpaceNewSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSharedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedLargeObjectSpace) {
        UniquePtrSharedLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSharedReadOnlySpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedReadOnlySpace) {
        UniquePtrSharedReadOnlySpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSharedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedSpace) { UniquePtrSharedSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSharedTrustedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedTrustedLargeObjectSpace) {
        UniquePtrSharedTrustedLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSharedTrustedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSharedTrustedSpace) {
        UniquePtrSharedTrustedSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSourcePositionTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourcePositionTable) {
        UniquePtrSourcePositionTable::destroy_8::<Malloced>(this)
    }
}

impl rt::Destroy for UniquePtrSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSpace) { UniquePtrSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStatisticsExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatisticsExtension) {
        UniquePtrStatisticsExtension::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStickySpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStickySpace) { UniquePtrStickySpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStressConcurrentAllocationTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStressConcurrentAllocationTask) {
        UniquePtrStressConcurrentAllocationTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStringForwardingTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringForwardingTable) {
        UniquePtrStringForwardingTable::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStringForwardingTableBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringForwardingTableBlock) {
        UniquePtrStringForwardingTableBlock::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrBlockVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockVector) { UniquePtrBlockVector::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrStringTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringTable) { UniquePtrStringTable::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrStringTableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringTableData) {
        UniquePtrStringTableData::destroy_8::<StringTableData>(this)
    }
}

impl rt::Destroy for UniquePtrMajorSweeperJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMajorSweeperJob) { UniquePtrMajorSweeperJob::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMinorSweeperJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMinorSweeperJob) { UniquePtrMinorSweeperJob::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSymbolizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSymbolizer) { UniquePtrSymbolizer::destroy_3(this) }
}

impl rt::Destroy for UniquePtrTaskOnContextDispose {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTaskOnContextDispose) {
        UniquePtrTaskOnContextDispose::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTicker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTicker) { UniquePtrTicker::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTriggerFailureExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTriggerFailureExtension) {
        UniquePtrTriggerFailureExtension::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTrustedLargeObjectSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTrustedLargeObjectSpace) {
        UniquePtrTrustedLargeObjectSpace::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTrustedSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTrustedSpace) { UniquePtrTrustedSpace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJobPtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJobPtrPtr) {
        UniquePtrTurbofanCompilationJobPtrPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrTurbofanCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanCompilationJob) {
        UniquePtrTurbofanCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTypedSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypedSlots) { UniquePtrTypedSlots::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUnifiedHeapMarker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnifiedHeapMarker) { UniquePtrUnifiedHeapMarker::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUnoptimizedCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnoptimizedCompilationJob) {
        UniquePtrUnoptimizedCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUnreachableObjectsFilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnreachableObjectsFilter) {
        UniquePtrUnreachableObjectsFilter::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrUtf16CharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUtf16CharacterStream) {
        UniquePtrUtf16CharacterStream::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWeakObjectsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakObjectsLocal) { UniquePtrWeakObjectsLocal::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrYoungGenerationMarkingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrYoungGenerationMarkingVisitor) {
        UniquePtrYoungGenerationMarkingVisitor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrYoungGenerationRememberedSetsMarkingWorklist {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrYoungGenerationRememberedSetsMarkingWorklist) {
        UniquePtrYoungGenerationRememberedSetsMarkingWorklist::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrYoungPendingAllocations {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrYoungPendingAllocations) {
        UniquePtrYoungPendingAllocations::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrZone {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZone) { UniquePtrZone::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrZoneConsumedPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrZoneConsumedPreparseData) {
        UniquePtrZoneConsumedPreparseData::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBaselineBatchCompilerJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBaselineBatchCompilerJob) {
        UniquePtrBaselineBatchCompilerJob::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrBytecodeOffsetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytecodeOffsetIterator) {
        UniquePtrBytecodeOffsetIterator::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrConcurrentBaselineCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConcurrentBaselineCompiler) {
        UniquePtrConcurrentBaselineCompiler::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrJobDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobDispatcher) { UniquePtrJobDispatcher::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBasicBlockPtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicBlockPtrPtr) { UniquePtrBasicBlockPtrPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrLoopStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLoopStackEntry) { UniquePtrLoopStackEntry::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExceptionHandler) { UniquePtrExceptionHandler::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrIteratorsStates {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIteratorsStates) { UniquePtrIteratorsStates::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<CaseInfo, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<CaseInfo, *mut __destruct_n>) {
        <unique_ptr_2<CaseInfo, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrCaseInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCaseInfo) { UniquePtrCaseInfo::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrCodeAssemblerExceptionHandlerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerExceptionHandlerLabel) {
        UniquePtrCodeAssemblerExceptionHandlerLabel::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeAssemblerTurboshaftCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeAssemblerTurboshaftCompilationJob) {
        UniquePtrCodeAssemblerTurboshaftCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCodeGenerator) { UniquePtrCodeGenerator::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDFSStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDFSStackEntry) { UniquePtrDFSStackEntry::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrDeoptimizationExit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeoptimizationExit) { UniquePtrDeoptimizationExit::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrNodeState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState) { UniquePtrNodeState::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrNodeState_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState_2) { UniquePtrNodeState_2::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrJSHeapBroker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJSHeapBroker) { UniquePtrJSHeapBroker::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrNodePtrPtrNodePtrAllocatorAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPtrNodePtrAllocatorAllocatorDestructor) {
        UniquePtrNodePtrPtrNodePtrAllocatorAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNodePtrPtrNodePtrRecyclingZoneAllocatorAllocatorDestructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodePtrPtrNodePtrRecyclingZoneAllocatorAllocatorDestructor) {
        UniquePtrNodePtrPtrNodePtrRecyclingZoneAllocatorAllocatorDestructor::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrPipelineCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPipelineCompilationJob) {
        UniquePtrPipelineCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrNodeState_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNodeState_3) { UniquePtrNodeState_3::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrRpoNumberPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRpoNumberPtr) { UniquePtrRpoNumberPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTurbofanPipelineStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurbofanPipelineStatistics) {
        UniquePtrTurbofanPipelineStatistics::destroy_8::<Malloced>(this)
    }
}

impl rt::Destroy for UniquePtrTurboshaftAssemblerBuiltinCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurboshaftAssemblerBuiltinCompilationJob) {
        UniquePtrTurboshaftAssemblerBuiltinCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmTurboshaftWrapperCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmTurboshaftWrapperCompilationJob) {
        UniquePtrWasmTurboshaftWrapperCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexPtr) { UniquePtrOpIndexPtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_2) { UniquePtrSnapshotData_2::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_3) { UniquePtrSnapshotData_3::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_6) { UniquePtrSnapshotData_6::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_7) { UniquePtrSnapshotData_7::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_8) { UniquePtrSnapshotData_8::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_9) { UniquePtrSnapshotData_9::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_10) { UniquePtrSnapshotData_10::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_11) { UniquePtrSnapshotData_11::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_12) { UniquePtrSnapshotData_12::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_13) { UniquePtrSnapshotData_13::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrSnapshotData_14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSnapshotData_14) { UniquePtrSnapshotData_14::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrBoolSnapshotTableEntryPtrNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBoolSnapshotTableEntryPtrNoKeyData) {
        UniquePtrBoolSnapshotTableEntryPtrNoKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData) {
        UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMapMaskAndOr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMapMaskAndOr) { UniquePtrMapMaskAndOr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryPtrKeyData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryPtrKeyData) {
        UniquePtrOpIndexSnapshotTableEntryPtrKeyData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryPtrVariableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryPtrVariableData) {
        UniquePtrOpIndexSnapshotTableEntryPtrVariableData::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrOpIndexSnapshotTableEntryPtrKeyData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOpIndexSnapshotTableEntryPtrKeyData_2) {
        UniquePtrOpIndexSnapshotTableEntryPtrKeyData_2::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrStoreObservability {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStoreObservability) { UniquePtrStoreObservability::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTypeSnapshotTableEntryPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeSnapshotTableEntryPtr) {
        UniquePtrTypeSnapshotTableEntryPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData_2) {
        UniquePtrValueNodePtrSnapshotTableEntryPtrNoKeyData_2::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueNodePtrSnapshotTableEntryPtrObjectField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueNodePtrSnapshotTableEntryPtrObjectField) {
        UniquePtrValueNodePtrSnapshotTableEntryPtrObjectField::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrValueTypeSnapshotTableEntryPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueTypeSnapshotTableEntryPtr) {
        UniquePtrValueTypeSnapshotTableEntryPtr::destroy::<()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<SwitchOpCase, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<SwitchOpCase, *mut __destruct_n>) {
        <unique_ptr_2<SwitchOpCase, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrSwitchOpCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSwitchOpCase) { UniquePtrSwitchOpCase::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrTurboshaftCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTurboshaftCompilationJob) {
        UniquePtrTurboshaftCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRegisterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegisterInfo) { UniquePtrRegisterInfo::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrInterpreterCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInterpreterCompilationJob) {
        UniquePtrInterpreterCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPrototypeAssignments {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrototypeAssignments) { UniquePtrPrototypeAssignments::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<KnownNodeAspects, KnownNodeAspectsDeleter>) {
        unique_ptr::<KnownNodeAspects, KnownNodeAspectsDeleter>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLoopEffects {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLoopEffects) { UniquePtrLoopEffects::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrMaglevCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMaglevCodeGenerator) { UniquePtrMaglevCodeGenerator::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMaglevCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMaglevCompilationInfo) {
        UniquePtrMaglevCompilationInfo::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrMaglevCompilationJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMaglevCompilationJob) {
        UniquePtrMaglevCompilationJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrJobTask_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJobTask_4) { UniquePtrJobTask_4::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrHandlerTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHandlerTableEntry) { UniquePtrHandlerTableEntry::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrWasmModuleCompiled {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleCompiled) {
        UniquePtrWasmModuleCompiled::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmModuleInstantiated {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleInstantiated) {
        UniquePtrWasmModuleInstantiated::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDelayedEventBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDelayedEventBase) { UniquePtrDelayedEventBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRecorderTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRecorderTask) { UniquePtrRecorderTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBytecodeSequenceNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBytecodeSequenceNode) { UniquePtrBytecodeSequenceNode::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrRegExpMacroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegExpMacroAssembler) {
        UniquePtrRegExpMacroAssembler::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr_2<*mut Tree, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*mut Tree, *mut __destruct_n>) {
        <unique_ptr_2<*mut Tree, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrTreePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTreePtr) { UniquePtrTreePtr::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrBackgroundCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBackgroundCompileJob) {
        UniquePtrBackgroundCompileJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCallMoreFunctionsCanBeSerializedCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallMoreFunctionsCanBeSerializedCallback) {
        UniquePtrCallMoreFunctionsCanBeSerializedCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrClearWeakScriptHandleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClearWeakScriptHandleTask) {
        UniquePtrClearWeakScriptHandleTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationUnitBuilder) {
        UniquePtrCompilationUnitBuilder::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrQueueImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrQueueImpl) { UniquePtrQueueImpl::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDebugSideTableBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugSideTableBuilder) {
        UniquePtrDebugSideTableBuilder::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrTriggerCodeCachingAfterTimeoutTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTriggerCodeCachingAfterTimeoutTask) {
        UniquePtrTriggerCodeCachingAfterTimeoutTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrValidateFunctionsTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValidateFunctionsTask) {
        UniquePtrValidateFunctionsTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmGCForegroundTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmGCForegroundTask) {
        UniquePtrWasmGCForegroundTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWriteOutPGOTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWriteOutPGOTask) { UniquePtrWriteOutPGOTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAssumptionsJournal {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAssumptionsJournal) { UniquePtrAssumptionsJournal::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrAsyncCompileJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncCompileJob) { UniquePtrAsyncCompileJob::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrCompilationStateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationStateCallback) {
        UniquePtrCompilationStateCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCompileTask_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompileTask_3) { UniquePtrCompileTask_3::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAsyncStreamingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncStreamingProcessor) {
        UniquePtrAsyncStreamingProcessor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCompilationEventCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationEventCallback) {
        UniquePtrCompilationEventCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCompilationState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCompilationState) {
        UniquePtrCompilationState::destroy_8::<CompilationState>(this)
    }
}

impl rt::Destroy for UniquePtrDebugInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugInfo) { UniquePtrDebugInfo::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDebugSideTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugSideTable) { UniquePtrDebugSideTable::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDeserializeCodeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeserializeCodeTask) {
        UniquePtrDeserializeCodeTask::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFastApiData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFastApiData) { UniquePtrFastApiData::destroy_3(this) }
}

impl rt::Destroy for UniquePtrInstantiationResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstantiationResultResolver) {
        UniquePtrInstantiationResultResolver::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLiftoffFrameDescriptionForDeopt {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLiftoffFrameDescriptionForDeopt) {
        UniquePtrLiftoffFrameDescriptionForDeopt::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrNamesProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNamesProvider) { UniquePtrNamesProvider::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModule) { UniquePtrNativeModule::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrOffsetsProvider {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOffsetsProvider) { UniquePtrOffsetsProvider::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProfileInformation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfileInformation) { UniquePtrProfileInformation::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrStackMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackMemory) { UniquePtrStackMemory::destroy_8::<Malloced>(this) }
}

impl rt::Destroy for UniquePtrStreamingDecoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStreamingDecoder) { UniquePtrStreamingDecoder::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDecodeFunctionBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeFunctionBody) {
        UniquePtrDecodeFunctionBody::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDecodeFunctionLength {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeFunctionLength) {
        UniquePtrDecodeFunctionLength::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDecodeNumberOfFunctions {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeNumberOfFunctions) {
        UniquePtrDecodeNumberOfFunctions::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDecodeSectionID {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeSectionID) { UniquePtrDecodeSectionID::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDecodeSectionLength {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeSectionLength) {
        UniquePtrDecodeSectionLength::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDecodeSectionPayload {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodeSectionPayload) {
        UniquePtrDecodeSectionPayload::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDecodingState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDecodingState) { UniquePtrDecodingState::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStreamingProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStreamingProcessor) {
        UniquePtrStreamingProcessor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrValidateFunctionsStreamingJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValidateFunctionsStreamingJob) {
        UniquePtrValidateFunctionsStreamingJob::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCode) { UniquePtrWasmCode::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrNoValidationTagLiftoffCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNoValidationTagLiftoffCompiler) {
        UniquePtrNoValidationTagLiftoffCompiler::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrNoValidationTagTurboshaftGraphBuildingInterface {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNoValidationTagTurboshaftGraphBuildingInterface) {
        UniquePtrNoValidationTagTurboshaftGraphBuildingInterface::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrIsolateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsolateInfo) { UniquePtrIsolateInfo::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrLogCodesTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLogCodesTask) { UniquePtrLogCodesTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNativeModuleInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeModuleInfo) { UniquePtrNativeModuleInfo::destroy_2::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<WasmExport, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<WasmExport, *mut __destruct_n>) {
        <unique_ptr_2<WasmExport, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrWasmExport {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmExport) { UniquePtrWasmExport::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrWasmFunctionCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmFunctionCoverageData) {
        UniquePtrWasmFunctionCoverageData::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmModuleSourceMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleSourceMap) { UniquePtrWasmModuleSourceMap::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDefaultJobHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultJobHandle) { UniquePtrDefaultJobHandle::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDefaultJobWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultJobWorker) { UniquePtrDefaultJobWorker::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefaultPlatform) { UniquePtrDefaultPlatform::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWorkerThread) { UniquePtrWorkerThread::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTracingController_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTracingController_2) {
        UniquePtrTracingController_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTracedValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTracedValue) { UniquePtrTracedValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNotification) { UniquePtrNotification::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPreSerialized {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPreSerialized) { UniquePtrPreSerialized::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProtocolError {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProtocolError) { UniquePtrProtocolError::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrResponse {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrResponse) { UniquePtrResponse::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeferredMessage) { UniquePtrDeferredMessage::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomainDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcher) { UniquePtrDomainDispatcher::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWeakPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakPtr) { UniquePtrWeakPtr::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrIncomingDeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncomingDeferredMessage) {
        UniquePtrIncomingDeferredMessage::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrOutgoingDeferredMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOutgoingDeferredMessage) {
        UniquePtrOutgoingDeferredMessage::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrParserHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParserHandler) { UniquePtrParserHandler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSerializable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSerializable) { UniquePtrSerializable::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrState) { UniquePtrState::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrBigIntMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBigIntMirror) { UniquePtrBigIntMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrEmptyStringBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEmptyStringBuffer) { UniquePtrEmptyStringBuffer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAwaitPromiseCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAwaitPromiseCallbackEvaluateCallbackWrapper) {
        UniquePtrAwaitPromiseCallbackEvaluateCallbackWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCallFunctionOnCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFunctionOnCallbackEvaluateCallbackWrapper) {
        UniquePtrCallFunctionOnCallbackEvaluateCallbackWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEvaluateCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackEvaluateCallbackWrapper) {
        UniquePtrEvaluateCallbackEvaluateCallbackWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRunScriptCallbackEvaluateCallbackWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunScriptCallbackEvaluateCallbackWrapper) {
        UniquePtrRunScriptCallbackEvaluateCallbackWrapper::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFunctionMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionMirror) { UniquePtrFunctionMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrHeapSnapshotProgress {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapSnapshotProgress) {
        UniquePtrHeapSnapshotProgress::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrInspectableHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInspectableHeapObject) {
        UniquePtrInspectableHeapObject::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLocationMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocationMirror) { UniquePtrLocationMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNumberMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNumberMirror) { UniquePtrNumberMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrObjectMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectMirror) { UniquePtrObjectMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPrimitiveValueMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrimitiveValueMirror) {
        UniquePtrPrimitiveValueMirror::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStringBuffer16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringBuffer16) { UniquePtrStringBuffer16::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStringBuffer8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringBuffer8) { UniquePtrStringBuffer8::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSymbolMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSymbolMirror) { UniquePtrSymbolMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAsyncStackTrace) { UniquePtrAsyncStackTrace::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrDeepSerializationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeepSerializationResult) {
        UniquePtrDeepSerializationResult::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrDisassemblyCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDisassemblyCollectorImpl) {
        UniquePtrDisassemblyCollectorImpl::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrInspectedContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInspectedContext) { UniquePtrInspectedContext::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrContextCollectedCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrContextCollectedCallbacks) {
        UniquePtrContextCollectedCallbacks::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRemoteCallFrameId {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRemoteCallFrameId) { UniquePtrRemoteCallFrameId::destroy_3(this) }
}

impl rt::Destroy for UniquePtrRemoteObjectId {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRemoteObjectId) { UniquePtrRemoteObjectId::destroy_3(this) }
}

impl rt::Destroy for UniquePtrStringBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringBuffer) { UniquePtrStringBuffer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrV8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8ConsoleMessage) { UniquePtrV8ConsoleMessage::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrV8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8ConsoleMessageStorage) {
        UniquePtrV8ConsoleMessageStorage::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrCachedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCachedScript) { UniquePtrCachedScript::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrV8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8DebuggerScript) { UniquePtrV8DebuggerScript::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrGCTask_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGCTask_2) { UniquePtrGCTask_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrHeapSnapshotTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHeapSnapshotTask) { UniquePtrHeapSnapshotTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrV8Inspector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8Inspector) { UniquePtrV8Inspector::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCancelToken {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCancelToken) { UniquePtrCancelToken::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrTerminateTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTerminateTask) { UniquePtrTerminateTask::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrV8InspectorSession {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8InspectorSession) {
        UniquePtrV8InspectorSession::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrV8InspectorSessionInspectable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8InspectorSessionInspectable) {
        UniquePtrV8InspectorSessionInspectable::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrV8InspectorSessionImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8InspectorSessionImpl) {
        UniquePtrV8InspectorSessionImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrV8Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8Regex) { UniquePtrV8Regex::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrV8StackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8StackTrace) { UniquePtrV8StackTrace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrV8StackTraceImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrV8StackTraceImpl) { UniquePtrV8StackTraceImpl::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrValueMirror {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueMirror) { UniquePtrValueMirror::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWrapOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWrapOptions) { UniquePtrWrapOptions::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrBinaryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBinaryValue) { UniquePtrBinaryValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConsoleMessage) { UniquePtrConsoleMessage::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl) {
        UniquePtrDomainDispatcherImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSearchMatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSearchMatch) { UniquePtrSearchMatch::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBreakLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBreakLocation) { UniquePtrBreakLocation::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCallFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFrame) { UniquePtrCallFrame::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDebugSymbols {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugSymbols) { UniquePtrDebugSymbols::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl_2) {
        UniquePtrDomainDispatcherImpl_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocation) { UniquePtrLocation::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLocationRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocationRange) { UniquePtrLocationRange::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrResolvedBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrResolvedBreakpoint) {
        UniquePtrResolvedBreakpoint::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScope) { UniquePtrScope::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrScriptPosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptPosition) { UniquePtrScriptPosition::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSearchMatch_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSearchMatch_2) { UniquePtrSearchMatch_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWasmDisassemblyChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmDisassemblyChunk) {
        UniquePtrWasmDisassemblyChunk::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDictionaryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDictionaryValue) { UniquePtrDictionaryValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFundamentalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFundamentalValue) { UniquePtrFundamentalValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCollectGarbageCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCollectGarbageCallback) {
        UniquePtrCollectGarbageCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTakeHeapSnapshotCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTakeHeapSnapshotCallback) {
        UniquePtrTakeHeapSnapshotCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCollectGarbageCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCollectGarbageCallbackImpl) {
        UniquePtrCollectGarbageCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl_3) {
        UniquePtrDomainDispatcherImpl_3::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSamplingHeapProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfile) {
        UniquePtrSamplingHeapProfile::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSamplingHeapProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfileNode) {
        UniquePtrSamplingHeapProfileNode::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSamplingHeapProfileSample {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSamplingHeapProfileSample) {
        UniquePtrSamplingHeapProfileSample::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTakeHeapSnapshotCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTakeHeapSnapshotCallbackImpl) {
        UniquePtrTakeHeapSnapshotCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrListValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrListValue) { UniquePtrListValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObject) { UniquePtrObject::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCoverageRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCoverageRange) { UniquePtrCoverageRange::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl_4) {
        UniquePtrDomainDispatcherImpl_4::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFunctionCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionCoverage) { UniquePtrFunctionCoverage::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPositionTickInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPositionTickInfo) { UniquePtrPositionTickInfo::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfile) { UniquePtrProfile::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfileNode) { UniquePtrProfileNode::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrScriptCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrScriptCoverage) { UniquePtrScriptCoverage::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAwaitPromiseCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAwaitPromiseCallbackImpl) {
        UniquePtrAwaitPromiseCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAwaitPromiseCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAwaitPromiseCallback) {
        UniquePtrAwaitPromiseCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCallFunctionOnCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFunctionOnCallback) {
        UniquePtrCallFunctionOnCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEvaluateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallback) { UniquePtrEvaluateCallback::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRunScriptCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunScriptCallback) { UniquePtrRunScriptCallback::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTerminateExecutionCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTerminateExecutionCallback) {
        UniquePtrTerminateExecutionCallback::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCallArgument {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallArgument) { UniquePtrCallArgument::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCallFrame_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFrame_2) { UniquePtrCallFrame_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCallFunctionOnCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallFunctionOnCallbackImpl) {
        UniquePtrCallFunctionOnCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrCustomPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCustomPreview) { UniquePtrCustomPreview::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDeepSerializedValue_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeepSerializedValue_2) {
        UniquePtrDeepSerializedValue_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl_5) {
        UniquePtrDomainDispatcherImpl_5::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrEntryPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEntryPreview) { UniquePtrEntryPreview::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrEvaluateCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEvaluateCallbackImpl) {
        UniquePtrEvaluateCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExceptionDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExceptionDetails) { UniquePtrExceptionDetails::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExecutionContextDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExecutionContextDescription) {
        UniquePtrExecutionContextDescription::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrInternalPropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInternalPropertyDescriptor) {
        UniquePtrInternalPropertyDescriptor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrObjectPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrObjectPreview) { UniquePtrObjectPreview::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrPrivatePropertyDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrivatePropertyDescriptor) {
        UniquePtrPrivatePropertyDescriptor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPropertyDescriptor_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyDescriptor_2) {
        UniquePtrPropertyDescriptor_2::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPropertyPreview {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPropertyPreview) { UniquePtrPropertyPreview::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRemoteObject_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRemoteObject_2) { UniquePtrRemoteObject_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRunScriptCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRunScriptCallbackImpl) {
        UniquePtrRunScriptCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSerializationOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSerializationOptions) {
        UniquePtrSerializationOptions::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStackTrace_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackTrace_2) { UniquePtrStackTrace_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStackTraceId_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStackTraceId_2) { UniquePtrStackTraceId_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTerminateExecutionCallbackImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTerminateExecutionCallbackImpl) {
        UniquePtrTerminateExecutionCallbackImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDomain {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomain) { UniquePtrDomain::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomain_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomain_2) { UniquePtrDomain_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDomainDispatcherImpl_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDomainDispatcherImpl_6) {
        UniquePtrDomainDispatcherImpl_6::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStringValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValue) { UniquePtrStringValue::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValue) { UniquePtrValue::destroy::<(), (), ()>(this) }
}

impl UniquePtrI8Array {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr: std::ptr::null_mut::<i8>(), _of: std::marker::PhantomData }
    }
}

impl UniquePtrArray<PlatformDeleter, usize> {
    #[inline]
    pub unsafe fn with_mutrtcvoid_platform_deleter(p1: *mut rt::c_void, __deleter: PlatformDeleter) -> Self {
        Self { __ptr: std::ptr::null_mut::<usize>(), __deleter }
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr.is_null() }

    #[inline]
    pub unsafe fn reset_with_ptr_usize(this: *mut Self, __ptr: *mut usize) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __ptr;
        if !tmp.is_null() {
            (*this).__deleter.call(tmp);
        }
    }

    #[inline]
    pub unsafe fn reset_usize(this: *mut Self) {
        let tmp = (*this).__ptr;
        (*this).__ptr = std::ptr::null_mut::<usize>();
        if !tmp.is_null() {
            (*this).__deleter.call(tmp);
        }
    }
}

impl UniquePtrOptimizingCompileTaskState {
    #[inline]
    pub unsafe fn assign_move_optimizing_compile_task_state(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_with_ptr_optimizing_compile_task_state(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_optimizing_compile_task_state(this: *mut Self) {
        Self::reset_optimizing_compile_task_state(this);
    }

    #[inline]
    pub unsafe fn reset_with_ptr_optimizing_compile_task_state(
        this: *mut Self,
        __ptr: *mut OptimizingCompileTaskState,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __ptr;
        if !tmp.is_null() {
            DefaultDeleteArray::<[OptimizingCompileTaskState; 0]> { _empty: 0, _of: std::marker::PhantomData }
                .call_optimizing_compile_task_state(tmp);
        }
    }

    #[inline]
    pub unsafe fn reset_optimizing_compile_task_state(this: *mut Self) {
        let tmp = (*this).__ptr;
        (*this).__ptr = std::ptr::null_mut::<OptimizingCompileTaskState>();
        if !tmp.is_null() {
            DefaultDeleteArray::<[OptimizingCompileTaskState; 0]> { _empty: 0, _of: std::marker::PhantomData }
                .call_optimizing_compile_task_state(tmp);
        }
    }
}

impl UniquePtrU8ArrayConst {
    #[inline]
    pub unsafe fn from_u8(__u: *mut UniquePtrU8ArrayU8) -> Self {
        let this = Self { __ptr: UniquePtrU8ArrayU8::release(__u), _of: std::marker::PhantomData };
        _ = DefaultDeleteArray::<[u8; 0]>::new(*UniquePtrU8ArrayU8::get_deleter(__u));
        this
    }
}

impl rt::Destroy for UniquePtrI8PtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8PtrArray) { UniquePtrI8PtrArray::destroy(this) }
}

impl rt::Destroy for UniquePtrU16ArrayU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU16ArrayU16) { UniquePtrU16ArrayU16::destroy(this) }
}

impl rt::Destroy for UniquePtrStrArrayStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStrArrayStr) { UniquePtrStrArrayStr::destroy(this) }
}

impl rt::Destroy for UniquePtrI8ArrayConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI8ArrayConst) { UniquePtrI8ArrayConst::destroy(this) }
}

impl rt::Destroy for UniquePtrStrArrayStr_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStrArrayStr_2) { UniquePtrStrArrayStr_2::destroy(this) }
}

impl rt::Destroy for UniquePtrU8ArrayConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8ArrayConst) { UniquePtrU8ArrayConst::destroy(this) }
}

impl rt::Destroy for UniquePtrI32ArrayI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ArrayI32) { UniquePtrI32ArrayI32::destroy(this) }
}

impl rt::Destroy for UniquePtrBoolAtomicArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBoolAtomicArray) { UniquePtrBoolAtomicArray::destroy(this) }
}

impl rt::Destroy for UniquePtrU32AtomicArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32AtomicArray) { UniquePtrU32AtomicArray::destroy(this) }
}

impl rt::Destroy for UniquePtrWellKnownImport {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWellKnownImport) { UniquePtrWellKnownImport::destroy(this) }
}

impl rt::Destroy for UniquePtrWasmFunctionCoverageDataUniquePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmFunctionCoverageDataUniquePtrArray) {
        UniquePtrWasmFunctionCoverageDataUniquePtrArray::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrU8ArrayU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU8ArrayU8) { UniquePtrU8ArrayU8::destroy(this) }
}

impl rt::Destroy for UniquePtrU32Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrU32Array) { UniquePtrU32Array::destroy(this) }
}

impl rt::Destroy for UniquePtrArray<PlatformDeleter, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray<PlatformDeleter, usize>) {
        UniquePtrArray::<PlatformDeleter, usize>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrLabelPtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLabelPtrArray) { UniquePtrLabelPtrArray::destroy(this) }
}

impl rt::Destroy for UniquePtrOptimizingCompileTaskState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrOptimizingCompileTaskState) {
        UniquePtrOptimizingCompileTaskState::destroy_optimizing_compile_task_state(this)
    }
}

impl rt::Destroy for UniquePtrWasmCodePointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodePointer) { UniquePtrWasmCodePointer::destroy(this) }
}

impl rt::Destroy for UniquePtrCallSiteFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallSiteFeedback) { UniquePtrCallSiteFeedback::destroy_2(this) }
}

impl rt::Destroy for UniquePtrEntryValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEntryValue) { UniquePtrEntryValue::destroy(this) }
}

impl rt::Destroy for UniquePtrValidateFunctionsStreamingJobDataUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValidateFunctionsStreamingJobDataUnit) {
        UniquePtrValidateFunctionsStreamingJobDataUnit::destroy(this)
    }
}

impl rt::Destroy for UniquePtrValueTypeArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValueTypeArray) { UniquePtrValueTypeArray::destroy(this) }
}

impl rt::Destroy for UniquePtrWasmCodePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodePtrArray) { UniquePtrWasmCodePtrArray::destroy(this) }
}

impl rt::Destroy for UniquePtrWasmCodeRangeArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCodeRangeArray) { UniquePtrWasmCodeRangeArray::destroy(this) }
}

impl rt::Destroy for UniquePtrWasmDeoptEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmDeoptEntry) { UniquePtrWasmDeoptEntry::destroy(this) }
}

#[inline]
pub unsafe fn eq(__x: UniquePtrDictionaryValue, __y: UniquePtrDictionaryValue) -> bool { __x.get() == __y.get() }

#[inline]
pub unsafe fn eq_i8(__x: UniquePtrI8Array, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn make_unique_gc_invoker_impl(
    collector: *mut GarbageCollector,
    platform: *mut platform::Platform,
    stack_support: StackSupport,
) -> UniquePtrGCInvokerImpl {
    let p = rt::operator_new(size_of::<GCInvokerImpl>()) as *mut GCInvokerImpl;
    GCInvokerImpl::construct(p, collector, platform, stack_support);
    UniquePtrGCInvokerImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap(
    __args: *mut shared_ptr<platform::Platform>,
    __args_2: *mut HeapOptions,
) -> UniquePtrHeap_2 {
    rt::temp!(t, HeapOptions);
    let p = rt::operator_new(size_of::<crate::src::heap::cppgc_internal::heap::Heap>())
        as *mut crate::src::heap::cppgc_internal::heap::Heap;
    crate::src::heap::cppgc_internal::heap::Heap::construct(p, <shared_ptr<platform::Platform>>::new_move(__args), {
        *t.p() = HeapOptions::new_move(__args_2);
        t.live()
    });
    UniquePtrHeap_2::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap_growing_impl(
    collector: *mut GarbageCollector,
    stats_collector: *mut StatsCollector,
    constraints: HeapResourceConstraints,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
) -> UniquePtrHeapGrowingImpl {
    let p = rt::operator_new(size_of::<HeapGrowingImpl>()) as *mut HeapGrowingImpl;
    HeapGrowingImpl::construct(p, collector, stats_collector, constraints, marking_support, sweeping_support);
    UniquePtrHeapGrowingImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_large_page_space(heap: *mut RawHeap, index: usize) -> UniquePtrLargePageSpace {
    let p = rt::operator_new(size_of::<LargePageSpace>()) as *mut LargePageSpace;
    LargePageSpace::construct(p, heap, index);
    UniquePtrLargePageSpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_task(
    marker: *mut MarkerBase,
    stack_state: EmbedderStackState,
) -> UniquePtrIncrementalMarkingTask {
    let p = rt::operator_new(size_of::<IncrementalMarkingTask>()) as *mut IncrementalMarkingTask;
    IncrementalMarkingTask::construct(p, marker, stack_state);
    UniquePtrIncrementalMarkingTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_normal_page_space(
    heap: *mut RawHeap,
    index: usize,
    is_compactable: bool,
) -> UniquePtrNormalPageSpace {
    let p = rt::operator_new(size_of::<NormalPageSpace>()) as *mut NormalPageSpace;
    NormalPageSpace::construct(p, heap, index, is_compactable);
    UniquePtrNormalPageSpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_page_backend(
    normal_page_allocator: *mut PageAllocator,
    large_page_allocator: *mut PageAllocator,
) -> UniquePtrPageBackend {
    let p = rt::operator_new(size_of::<PageBackend>()) as *mut PageBackend;
    PageBackend::construct(p, normal_page_allocator, large_page_allocator);
    UniquePtrPageBackend::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_streaming_impl_i8(
    __args: *mut Isolate,
    __args_2: *const [i8; 25],
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> UniquePtrWasmStreamingImpl {
    rt::temp!(t, CompileTimeImports);
    UniquePtrWasmStreamingImpl::with_p(rt::new_at(
        rt::operator_new(size_of::<WasmStreamingImpl>()) as *mut WasmStreamingImpl,
        WasmStreamingImpl::new(
            __args,
            __args_2 as *const i8,
            {
                CompileTimeImports::construct_move(t.p(), __args_3);
                t.live()
            },
            <shared_ptr<CompilationResultResolver>>::new_copy(*__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_wasm_streaming_impl_str(
    __args: *mut Isolate,
    __args_2: *const i8,
    __args_3: *mut CompileTimeImports,
    __args_4: *mut shared_ptr<CompilationResultResolver>,
) -> UniquePtrWasmStreamingImpl {
    rt::temp!(t, CompileTimeImports);
    UniquePtrWasmStreamingImpl::with_p(rt::new_at(
        rt::operator_new(size_of::<WasmStreamingImpl>()) as *mut WasmStreamingImpl,
        WasmStreamingImpl::new(
            __args,
            __args_2,
            {
                CompileTimeImports::construct_move(t.p(), __args_3);
                t.live()
            },
            <shared_ptr<CompilationResultResolver>>::new_copy(*__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_bounded_page_allocator(
    page_allocator: *mut PageAllocator,
    start: usize,
    size: usize,
    allocate_page_size: usize,
    page_initialization_mode: PageInitializationMode,
    page_freeing_mode: PageFreeingMode,
) -> UniquePtrBoundedPageAllocator {
    let p = rt::operator_new(size_of::<BoundedPageAllocator>()) as *mut BoundedPageAllocator;
    BoundedPageAllocator::construct(
        p,
        page_allocator,
        start,
        size,
        allocate_page_size,
        page_initialization_mode,
        page_freeing_mode,
    );
    UniquePtrBoundedPageAllocator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_emulated_virtual_address_subspace(
    parent_space: *mut VirtualAddressSpace,
    base: usize,
    mapped_size: usize,
    total_size: usize,
) -> UniquePtrEmulatedVirtualAddressSubspace {
    let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>()) as *mut EmulatedVirtualAddressSubspace;
    EmulatedVirtualAddressSubspace::construct(p, parent_space, base, mapped_size, total_size);
    UniquePtrEmulatedVirtualAddressSubspace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_region_allocator(address: usize, size: usize, page_size: usize) -> UniquePtrRegionAllocator {
    let p = rt::operator_new(size_of::<RegionAllocator>()) as *mut RegionAllocator;
    RegionAllocator::construct(p, address, size, page_size);
    UniquePtrRegionAllocator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_virtual_address_space_page_allocator(
    vas: *mut VirtualAddressSpace,
) -> UniquePtrVirtualAddressSpacePageAllocator {
    let p = rt::operator_new(size_of::<VirtualAddressSpacePageAllocator>()) as *mut VirtualAddressSpacePageAllocator;
    VirtualAddressSpacePageAllocator::construct(p, vas);
    UniquePtrVirtualAddressSpacePageAllocator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_gc(
    __args: *mut v8_isolate::Isolate,
    __args_2: Local<PromiseResolver>,
    __args_3: *mut GCOptions,
) -> UniquePtrAsyncGC {
    rt::temp!(t, GCOptions);
    let p = rt::operator_new(size_of::<AsyncGC>()) as *mut AsyncGC;
    AsyncGC::construct(p, __args, __args_2, {
        GCOptions::construct_copy(t.p(), __args_3);
        t.live()
    });
    UniquePtrAsyncGC::with_p(p)
}

#[inline]
pub unsafe fn make_unique_collect_custom_space_statistics_at_last_gc_task(
    __args: *mut HeapBase,
    __args_2: *mut VectorCustomSpaceIndex,
    __args_3: *mut UniquePtrCustomSpaceStatisticsReceiver,
) -> UniquePtrCollectCustomSpaceStatisticsAtLastGCTask {
    UniquePtrCollectCustomSpaceStatisticsAtLastGCTask::with_p(rt::new_at(
        rt::operator_new(size_of::<CollectCustomSpaceStatisticsAtLastGCTask>())
            as *mut CollectCustomSpaceStatisticsAtLastGCTask,
        CollectCustomSpaceStatisticsAtLastGCTask::new(
            __args,
            &mut rt::scoped(VectorCustomSpaceIndex::new_move(__args_2)).0,
            UniquePtrCustomSpaceStatisticsReceiver::new_move(__args_3),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_external_assembler_buffer_impl(
    __args: *mut u8,
    __args_2: i32,
) -> UniquePtrExternalAssemblerBufferImpl {
    UniquePtrExternalAssemblerBufferImpl::with_p(rt::new_at(
        ExternalAssemblerBufferImpl::operator_new(size_of::<ExternalAssemblerBufferImpl>())
            as *mut ExternalAssemblerBufferImpl,
        ExternalAssemblerBufferImpl::new(__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_icu4_c_plural_rules_backend(
    __args: *mut UniquePtrPluralRules,
    __args_2: *mut LocalizedNumberFormatter,
) -> UniquePtrICU4CPluralRulesBackend {
    rt::temp!(t, LocalizedNumberFormatter);
    let p = rt::operator_new(size_of::<ICU4CPluralRulesBackend>()) as *mut ICU4CPluralRulesBackend;
    ICU4CPluralRulesBackend::construct(p, UniquePtrPluralRules::new_move(__args), {
        construct_move_localized_number_formatter(t.p(), __args_2);
        t.live()
    });
    UniquePtrICU4CPluralRulesBackend::with_p(p)
}

#[inline]
pub unsafe fn make_unique_instantiate_bytes_result_resolver(
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    promise_resolver: Local<PromiseResolver>,
    module: Local<Value>,
) -> UniquePtrInstantiateBytesResultResolver {
    let p = rt::operator_new(size_of::<InstantiateBytesResultResolver>()) as *mut InstantiateBytesResultResolver;
    InstantiateBytesResultResolver::construct(p, isolate, context, promise_resolver, module);
    UniquePtrInstantiateBytesResultResolver::with_p(p)
}

#[inline]
pub unsafe fn make_unique_parallel_clearing_job(collector: *mut MarkCompactCollector) -> UniquePtrParallelClearingJob {
    let p = rt::operator_new(size_of::<ParallelClearingJob>()) as *mut ParallelClearingJob;
    ParallelClearingJob::construct(p, collector);
    UniquePtrParallelClearingJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_parallel_item(
    __args: *const i8,
    __args_2: *mut function_81,
    __args_3: *mut SmallVector<*mut ParallelItem, 4>,
) -> UniquePtrParallelItem {
    rt::temp!(t, function_81);
    rt::temp!(t_2, SmallVector<*mut ParallelItem, 4>);
    let p = rt::operator_new(size_of::<ParallelItem>()) as *mut ParallelItem;
    ParallelItem::construct(
        p,
        __args,
        {
            *t.p() = function_81::new_move(__args_2);
            t.live()
        },
        {
            <SmallVector<*mut ParallelItem, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(t_2.p(), __args_3);
            t_2.live()
        },
    );
    UniquePtrParallelItem::with_p(p)
}

#[inline]
pub unsafe fn make_unique_source_stream(source: DirectHandle<String>, isolate: *mut Isolate) -> UniquePtrSourceStream {
    let p = rt::operator_new(size_of::<SourceStream>()) as *mut SourceStream;
    SourceStream::construct(p, source, isolate);
    UniquePtrSourceStream::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_on_mutator_thread_for_global_handles_observer(
    cpp_heap: *mut cpp_heap::CppHeap,
    isolate: *mut Isolate,
) -> UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver {
    let p = rt::operator_new(size_of::<SweepingOnMutatorThreadForGlobalHandlesObserver>())
        as *mut SweepingOnMutatorThreadForGlobalHandlesObserver;
    SweepingOnMutatorThreadForGlobalHandlesObserver::construct(p, cpp_heap, isolate);
    UniquePtrSweepingOnMutatorThreadForGlobalHandlesObserver::with_p(p)
}

#[inline]
pub unsafe fn make_unique_aligned_cached_data(data: *const u8, length: i32) -> UniquePtrAlignedCachedData {
    let p = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
    AlignedCachedData::construct(p, data, length);
    UniquePtrAlignedCachedData::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sweeping_state(
    heap: *mut Heap,
    young: ArrayBufferList,
    old: ArrayBufferList,
    type_: ArrayBufferSweeperSweepingType,
    treat_all_young_as_promoted: TreatAllYoungAsPromoted,
    trace_id: usize,
) -> UniquePtrSweepingState {
    let p = rt::operator_new(size_of::<ArrayBufferSweeperSweepingState>()) as *mut ArrayBufferSweeperSweepingState;
    ArrayBufferSweeperSweepingState::construct(p, heap, young, old, type_, treat_all_young_as_promoted, trace_id);
    UniquePtrSweepingState::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_waiter_timeout_task(
    cancelable_task_manager: *mut CancelableTaskManager,
    node: *mut FutexWaitListNode,
) -> UniquePtrAsyncWaiterTimeoutTask {
    let p = rt::operator_new(size_of::<AsyncWaiterTimeoutTask>()) as *mut AsyncWaiterTimeoutTask;
    AsyncWaiterTimeoutTask::construct(p, cancelable_task_manager, node);
    UniquePtrAsyncWaiterTimeoutTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: *mut ScriptStreamingData,
    isolate: *mut Isolate,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: *mut CompilationDetails,
    compile_hint_callback: Option<unsafe fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> UniquePtrBackgroundCompileTask {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::construct_with_streamed_data(
        p,
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    UniquePtrBackgroundCompileTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_task_2(
    __args: *mut Isolate,
    __args_2: Handle<SharedFunctionInfo>,
    __args_3: *mut UniquePtrUtf16CharacterStream,
    __args_4: *mut *mut WorkerThreadRuntimeCallStats,
    __args_5: *mut *mut TimedHistogram,
    __args_6: *mut i32,
) -> UniquePtrBackgroundCompileTask {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::construct(
        p,
        __args,
        __args_2,
        UniquePtrUtf16CharacterStream::new_move(__args_3),
        *__args_4,
        *__args_5,
        *__args_6,
    );
    UniquePtrBackgroundCompileTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_basic_block_profiler_data(n_blocks: usize) -> UniquePtrBasicBlockProfilerData {
    let p = rt::operator_new(size_of::<BasicBlockProfilerData>()) as *mut BasicBlockProfilerData;
    BasicBlockProfilerData::construct(p, n_blocks);
    UniquePtrBasicBlockProfilerData::with_p(p)
}

#[inline]
pub unsafe fn make_unique_concurrent_unified_heap_marking_visitor(
    p1: *mut HeapBase,
    p2: *mut Heap,
    p3: *mut ConcurrentMarkingState,
    p4: CollectionType,
) -> UniquePtrConcurrentUnifiedHeapMarkingVisitor {
    let p =
        rt::operator_new(size_of::<ConcurrentUnifiedHeapMarkingVisitor>()) as *mut ConcurrentUnifiedHeapMarkingVisitor;
    ConcurrentUnifiedHeapMarkingVisitor::construct(p, p1, p2, p3, p4);
    UniquePtrConcurrentUnifiedHeapMarkingVisitor::with_p(p)
}

#[inline]
pub unsafe fn make_unique_cpp_heap(
    platform: *mut Platform,
    custom_spaces: *const VectorCustomSpaceBase,
    marking_support: HeapMarkingType,
    sweeping_support: HeapSweepingType,
    stack_start_marker: optional<StackStartMarker>,
    allocation_sampler: *mut AllocationSampler,
) -> UniquePtrCppHeap_2 {
    let p = rt::operator_new(size_of::<cpp_heap::CppHeap>()) as *mut cpp_heap::CppHeap;
    cpp_heap::CppHeap::construct(
        p,
        platform,
        custom_spaces,
        marking_support,
        sweeping_support,
        stack_start_marker,
        allocation_sampler,
    );
    UniquePtrCppHeap_2::with_p(p)
}

#[inline]
pub unsafe fn make_unique_metric_recorder_adapter(cpp_heap: *mut cpp_heap::CppHeap) -> UniquePtrMetricRecorderAdapter {
    let p = rt::operator_new(size_of::<MetricRecorderAdapter>()) as *mut MetricRecorderAdapter;
    MetricRecorderAdapter::construct(p, cpp_heap);
    UniquePtrMetricRecorderAdapter::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_scope_iterator(
    isolate: *mut Isolate,
    frame_inspector: *mut FrameInspector,
) -> UniquePtrDebugScopeIterator {
    let p = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
    DebugScopeIterator::construct(p, isolate, frame_inspector);
    UniquePtrDebugScopeIterator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_embedder_stack_state_scope(
    heap: *mut Heap,
    origin: EmbedderStackStateOrigin,
    stack_state: EmbedderStackState,
) -> UniquePtrEmbedderStackStateScope {
    let p = rt::operator_new(size_of::<EmbedderStackStateScope>()) as *mut EmbedderStackStateScope;
    EmbedderStackStateScope::construct(p, heap, origin, stack_state);
    UniquePtrEmbedderStackStateScope::with_p(p)
}

#[inline]
pub unsafe fn make_unique_free_list(small_blocks_mode: SmallBlocksMode) -> UniquePtrFreeList {
    let p = rt::operator_new(size_of::<FreeList>()) as *mut FreeList;
    FreeList::construct(p, small_blocks_mode);
    UniquePtrFreeList::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_state(
    __args: *mut Isolate,
    __args_2: *mut shared_ptr<TaskRunner>,
    __args_3: *mut weak_ptr<BackingStore>,
    __args_4: *mut Global<Promise>,
    __args_5: *mut Global<Context>,
) -> UniquePtrAsyncState {
    rt::temp!(t, Global<Promise>);
    rt::temp!(t_2, Global<Context>);
    let p = rt::operator_new(size_of::<AsyncState>()) as *mut AsyncState;
    AsyncState::construct(
        p,
        __args,
        <shared_ptr<TaskRunner>>::new_move(__args_2),
        weak_ptr::<BackingStore>::new_move(__args_3),
        {
            Global::<Promise>::construct_move(t.p(), __args_4);
            t.live()
        },
        {
            Global::<Context>::construct_move(t_2.p(), __args_5);
            t_2.live()
        },
    );
    UniquePtrAsyncState::with_p(p)
}

#[inline]
pub unsafe fn make_unique_global_safepoint(group: *mut IsolateGroup) -> UniquePtrGlobalSafepoint {
    let p = rt::operator_new(size_of::<GlobalSafepoint>()) as *mut GlobalSafepoint;
    GlobalSafepoint::construct(p, group);
    UniquePtrGlobalSafepoint::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heartbeat_task(isolate: *mut Isolate, mb: *mut MemoryBalancer) -> UniquePtrHeartbeatTask {
    let p = rt::operator_new(size_of::<HeartbeatTask>()) as *mut HeartbeatTask;
    HeartbeatTask::construct(p, isolate, mb);
    UniquePtrHeartbeatTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incremental_marking_job_task(
    isolate: *mut Isolate,
    job: *mut IncrementalMarkingJob,
    stack_state: EmbedderStackState,
) -> UniquePtrIncrementalMarkingJobTask {
    let p = rt::operator_new(size_of::<IncrementalMarkingJobTask>()) as *mut IncrementalMarkingJobTask;
    IncrementalMarkingJobTask::construct(p, isolate, job, stack_state);
    UniquePtrIncrementalMarkingJobTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: *mut Isolate,
    code_event_handler: Option<unsafe fn(*const JitCodeEvent)>,
) -> UniquePtrJitLogger {
    let p = rt::operator_new(size_of::<JitLogger>()) as *mut JitLogger;
    JitLogger::construct(p, isolate, code_event_handler);
    UniquePtrJitLogger::with_p(p)
}

#[inline]
pub unsafe fn make_unique_lazy_compile_dispatcher(
    isolate: *mut Isolate,
    platform: *mut Platform,
    max_stack_size: usize,
) -> UniquePtrLazyCompileDispatcher {
    let p = rt::operator_new(size_of::<LazyCompileDispatcher>()) as *mut LazyCompileDispatcher;
    LazyCompileDispatcher::construct(p, isolate, platform, max_stack_size);
    UniquePtrLazyCompileDispatcher::with_p(p)
}

#[inline]
pub unsafe fn make_unique_low_level_logger(isolate: *mut Isolate, name: *const i8) -> UniquePtrLowLevelLogger {
    let p = rt::operator_new(size_of::<LowLevelLogger>()) as *mut LowLevelLogger;
    LowLevelLogger::construct(p, isolate, name);
    UniquePtrLowLevelLogger::with_p(p)
}

#[inline]
pub unsafe fn make_unique_main_marking_visitor(
    local_marking_worklists: *mut MarkingWorklistsLocal,
    local_weak_objects: *mut WeakObjectsLocal,
    heap: *mut Heap,
    mark_compact_epoch: u32,
    code_flush_mode: EnumSet<CodeFlushMode>,
    should_keep_ages_unchanged: bool,
    code_flushing_increase: u16,
) -> UniquePtrMainMarkingVisitor {
    let p = rt::operator_new(size_of::<MainMarkingVisitor>()) as *mut MainMarkingVisitor;
    MainMarkingVisitor::construct(
        p,
        local_marking_worklists,
        local_weak_objects,
        heap,
        mark_compact_epoch,
        code_flush_mode,
        should_keep_ages_unchanged,
        code_flushing_increase,
    );
    UniquePtrMainMarkingVisitor::with_p(p)
}

#[inline]
pub unsafe fn make_unique_measure_memory_delegate(
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    promise: Local<PromiseResolver>,
    mode: MeasureMemoryMode,
) -> UniquePtrMeasureMemoryDelegate_2 {
    let p = rt::operator_new(size_of::<memory_measurement::MeasureMemoryDelegate>())
        as *mut memory_measurement::MeasureMemoryDelegate;
    memory_measurement::MeasureMemoryDelegate::construct(p, isolate, context, promise, mode);
    UniquePtrMeasureMemoryDelegate_2::with_p(p)
}

#[inline]
pub unsafe fn make_unique_release_pooled_chunks_task(
    config: MemoryPoolConfig,
    isolate: *mut Isolate,
    pool: *mut MemoryPool,
    release_epoch: usize,
) -> UniquePtrReleasePooledChunksTask {
    let p = rt::operator_new(size_of::<ReleasePooledChunksTask>()) as *mut ReleasePooledChunksTask;
    ReleasePooledChunksTask::construct(p, config, isolate, pool, release_epoch);
    UniquePtrReleasePooledChunksTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_heap_growing(stats_collector: *mut StatsCollector) -> UniquePtrMinorGCHeapGrowing {
    let p = rt::operator_new(size_of::<MinorGCHeapGrowing>()) as *mut MinorGCHeapGrowing;
    MinorGCHeapGrowing::construct(p, stats_collector);
    UniquePtrMinorGCHeapGrowing::with_p(p)
}

#[inline]
pub unsafe fn make_unique_minor_gc_job_task(isolate: *mut Isolate, job: *mut MinorGCJob) -> UniquePtrMinorGCJobTask {
    let p = rt::operator_new(size_of::<MinorGCJobTask>()) as *mut MinorGCJobTask;
    MinorGCJobTask::construct(p, isolate, job);
    UniquePtrMinorGCJobTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_new_large_object_space(heap: *mut Heap, capacity: usize) -> UniquePtrNewLargeObjectSpace {
    let p = Malloced::operator_new(size_of::<NewLargeObjectSpace>()) as *mut NewLargeObjectSpace;
    NewLargeObjectSpace::construct(p, heap, capacity);
    UniquePtrNewLargeObjectSpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_on_heap_consumed_preparse_data(
    isolate: *mut LocalIsolate,
    data: Handle<PreparseData>,
) -> UniquePtrOnHeapConsumedPreparseData {
    let p = rt::operator_new(size_of::<OnHeapConsumedPreparseData>()) as *mut OnHeapConsumedPreparseData;
    OnHeapConsumedPreparseData::construct(p, isolate, data);
    UniquePtrOnHeapConsumedPreparseData::with_p(p)
}

#[inline]
pub unsafe fn make_unique_page_evacuation_job(
    __args: *mut Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut VectorEvacuator,
    __args_4: *mut VectorParallelWorkItem,
) -> UniquePtrPageEvacuationJob {
    rt::temp!(t, VectorParallelWorkItem);
    let p = rt::operator_new(size_of::<PageEvacuationJob>()) as *mut PageEvacuationJob;
    PageEvacuationJob::construct(p, __args, __args_2, __args_3, {
        *t.p() = VectorParallelWorkItem::new_move(__args_4);
        t.live()
    });
    UniquePtrPageEvacuationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_paged_new_space(
    heap: *mut Heap,
    initial_capacity: usize,
    min_capacity: usize,
    max_capacity: usize,
) -> UniquePtrPagedNewSpace {
    let p = Malloced::operator_new(size_of::<PagedNewSpace>()) as *mut PagedNewSpace;
    PagedNewSpace::construct(p, heap, initial_capacity, min_capacity, max_capacity);
    UniquePtrPagedNewSpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_pointers_updating_job(
    __args: *mut Isolate,
    __args_2: *mut MarkCompactCollector,
    __args_3: *mut VectorUpdatingItem,
) -> UniquePtrPointersUpdatingJob {
    rt::temp!(t, VectorUpdatingItem);
    let p = rt::operator_new(size_of::<PointersUpdatingJob>()) as *mut PointersUpdatingJob;
    PointersUpdatingJob::construct(p, __args, __args_2, {
        *t.p() = VectorUpdatingItem::new_move(__args_3);
        t.live()
    });
    UniquePtrPointersUpdatingJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_safepoint_scope(initiator: *mut Isolate, kind: SafepointKind) -> UniquePtrSafepointScope {
    let p = rt::operator_new(size_of::<SafepointScope>()) as *mut SafepointScope;
    SafepointScope::construct(p, initiator, kind);
    UniquePtrSafepointScope::with_p(p)
}

#[inline]
pub unsafe fn make_unique_allocation_node(
    parent: *mut AllocationNode,
    name: *const i8,
    script_id: i32,
    start_position: i32,
    id: u32,
) -> UniquePtrAllocationNode {
    let p = rt::operator_new(size_of::<AllocationNode>()) as *mut AllocationNode;
    AllocationNode::construct(p, parent, name, script_id, start_position, id);
    UniquePtrAllocationNode::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sampling_thread(
    sampler: *mut Sampler,
    interval_microseconds: i32,
) -> UniquePtrSamplingThread {
    let p = rt::operator_new(size_of::<SamplingThread>()) as *mut SamplingThread;
    SamplingThread::construct(p, sampler, interval_microseconds);
    UniquePtrSamplingThread::with_p(p)
}

#[inline]
pub unsafe fn make_unique_scavenger(
    heap: *mut Heap,
    is_logging: bool,
    empty_chunks: *mut Worklist<*mut MutablePage, 64>,
    copied_list: *mut Worklist<ScavengedObjectListEntry, 256>,
    promoted_list: *mut Worklist<ScavengedObjectListEntry, 256>,
    ephemeron_table_list: *mut WorklistEphemeronHashTable128,
    js_weak_refs_list: *mut WorklistJSWeakRef,
    weak_cells_list: *mut WorklistWeakCell,
    should_handle_weak_objects_weakly: bool,
    promote_all_young_objects: bool,
) -> UniquePtrScavenger {
    let p = rt::operator_new(size_of::<Scavenger>()) as *mut Scavenger;
    Scavenger::construct(
        p,
        heap,
        is_logging,
        empty_chunks,
        copied_list,
        promoted_list,
        ephemeron_table_list,
        js_weak_refs_list,
        weak_cells_list,
        should_handle_weak_objects_weakly,
        promote_all_young_objects,
    );
    UniquePtrScavenger::with_p(p)
}

#[inline]
pub unsafe fn make_unique_job_task(
    heap: *mut Heap,
    pinned_objects: *const VectorPinnedObjectEntry,
) -> UniquePtrJobTask_3 {
    let p = rt::operator_new(size_of::<QuarantinedPageSweeperJobTask>()) as *mut QuarantinedPageSweeperJobTask;
    QuarantinedPageSweeperJobTask::construct(p, heap, pinned_objects);
    UniquePtrJobTask_3::with_p(p)
}

#[inline]
pub unsafe fn make_unique_scavenger_job_task(
    __args: *mut Heap,
    __args_2: *mut VectorScavenger,
    __args_3: *mut VectorParallelWorkItem,
    __args_4: *mut Worklist<ScavengedObjectListEntry, 256>,
    __args_5: *mut Worklist<ScavengedObjectListEntry, 256>,
    __args_6: *mut AtomicUsize,
) -> UniquePtrScavengerJobTask {
    rt::temp!(t, VectorParallelWorkItem);
    let p = rt::operator_new(size_of::<ScavengerJobTask>()) as *mut ScavengerJobTask;
    ScavengerJobTask::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = VectorParallelWorkItem::new_move(__args_3);
            t.live()
        },
        __args_4,
        __args_5,
        __args_6,
    );
    UniquePtrScavengerJobTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_semi_space_new_space(
    heap: *mut Heap,
    initial_semispace_capacity: usize,
    min_semispace_capacity_: usize,
    max_semispace_capacity: usize,
) -> UniquePtrSemiSpaceNewSpace {
    let p = Malloced::operator_new(size_of::<SemiSpaceNewSpace>()) as *mut SemiSpaceNewSpace;
    SemiSpaceNewSpace::construct(p, heap, initial_semispace_capacity, min_semispace_capacity_, max_semispace_capacity);
    UniquePtrSemiSpaceNewSpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_shared_read_only_space(
    heap: *mut Heap,
    artifacts: *mut ReadOnlyArtifacts,
) -> UniquePtrSharedReadOnlySpace {
    let p = Malloced::operator_new(size_of::<SharedReadOnlySpace>()) as *mut SharedReadOnlySpace;
    SharedReadOnlySpace::construct_with_artifacts(p, heap, artifacts);
    UniquePtrSharedReadOnlySpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_sticky_space(p1: *mut Heap) -> UniquePtrStickySpace {
    let p = Malloced::operator_new(size_of::<StickySpace>()) as *mut StickySpace;
    StickySpace::construct(p, p1);
    UniquePtrStickySpace::with_p(p)
}

#[inline]
pub unsafe fn make_unique_block_vector(capacity: usize) -> UniquePtrBlockVector {
    let p = rt::operator_new(size_of::<BlockVector>()) as *mut BlockVector;
    BlockVector::construct(p, capacity);
    UniquePtrBlockVector::with_p(p)
}

#[inline]
pub unsafe fn make_unique_symbolizer(instruction_stream_map: *mut InstructionStreamMap) -> UniquePtrSymbolizer {
    let p = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(p, instruction_stream_map);
    UniquePtrSymbolizer::with_p(p)
}

#[inline]
pub unsafe fn make_unique_task_on_context_dispose(
    isolate: *mut Isolate,
    stack_state: EmbedderStackState,
    id: usize,
    gc_count: StrongAlias<GCEpochTag, u32>,
) -> UniquePtrTaskOnContextDispose {
    let p = rt::operator_new(size_of::<TaskOnContextDispose>()) as *mut TaskOnContextDispose;
    TaskOnContextDispose::construct(p, isolate, stack_state, id, gc_count);
    UniquePtrTaskOnContextDispose::with_p(p)
}

#[inline]
pub unsafe fn make_unique_ticker(isolate: *mut Isolate, interval_microseconds: i32) -> UniquePtrTicker {
    let p = rt::operator_new(size_of::<Ticker>()) as *mut Ticker;
    Ticker::construct(p, isolate, interval_microseconds);
    UniquePtrTicker::with_p(p)
}

#[inline]
pub unsafe fn make_unique_unified_heap_marker(
    __args: *mut Heap,
    __args_2: *mut HeapBase,
    __args_3: shared_ptr<IncrementalMarkingSchedule>,
    __args_4: *mut *mut platform::Platform,
    __args_5: *const MarkingConfig,
) -> UniquePtrUnifiedHeapMarker {
    let p = rt::operator_new(size_of::<UnifiedHeapMarker>()) as *mut UnifiedHeapMarker;
    UnifiedHeapMarker::construct(
        p,
        __args,
        __args_2,
        <shared_ptr<IncrementalMarkingSchedule>>::new_copy(__args_3),
        *__args_4,
        *__args_5,
    );
    UniquePtrUnifiedHeapMarker::with_p(p)
}

#[inline]
pub unsafe fn make_unique_weak_objects_local(weak_objects: *mut WeakObjects) -> UniquePtrWeakObjectsLocal {
    let p = rt::operator_new(size_of::<WeakObjectsLocal>()) as *mut WeakObjectsLocal;
    WeakObjectsLocal::construct(p, weak_objects);
    UniquePtrWeakObjectsLocal::with_p(p)
}

#[inline]
pub unsafe fn make_unique_zone_consumed_preparse_data(
    zone: *mut Zone,
    data: *mut ZonePreparseData,
) -> UniquePtrZoneConsumedPreparseData {
    let p = rt::operator_new(size_of::<ZoneConsumedPreparseData>()) as *mut ZoneConsumedPreparseData;
    ZoneConsumedPreparseData::construct(p, zone, data);
    UniquePtrZoneConsumedPreparseData::with_p(p)
}

#[inline]
pub unsafe fn make_unique_baseline_batch_compiler_job(
    isolate: *mut Isolate,
    task_queue: DirectHandle<WeakFixedArray>,
    batch_size: i32,
) -> UniquePtrBaselineBatchCompilerJob {
    let p = rt::operator_new(size_of::<BaselineBatchCompilerJob>()) as *mut BaselineBatchCompilerJob;
    BaselineBatchCompilerJob::construct(p, isolate, task_queue, batch_size);
    UniquePtrBaselineBatchCompilerJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_offset_iterator(
    mapping_table: Handle<TrustedByteArray>,
    bytecodes: Handle<BytecodeArray>,
) -> UniquePtrBytecodeOffsetIterator {
    let p = rt::operator_new(size_of::<BytecodeOffsetIterator>()) as *mut BytecodeOffsetIterator;
    BytecodeOffsetIterator::construct(p, mapping_table, bytecodes);
    UniquePtrBytecodeOffsetIterator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_code_assembler_turboshaft_compilation_job(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut function<*const __policy_storage, *mut CodeAssemblerState>,
    __args_4: *mut function_82,
    __args_5: *mut AssemblerOptions,
    __args_6: *mut function_3<*mut Zone, *mut CallDescriptor>,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *mut rt::c_void,
    __args_10: *mut i32,
) -> UniquePtrCodeAssemblerTurboshaftCompilationJob {
    rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
    rt::temp!(t_2, function_82);
    rt::temp!(t_3, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function::<*const __policy_storage, *mut CodeAssemblerState>::new_copy(__args_3);
            t.live()
        },
        {
            *t_2.p() = function_82::new_copy(__args_4);
            t_2.live()
        },
        __args_5,
        {
            *t_3.p() = function_3::<*mut Zone, *mut CallDescriptor>::new_copy(__args_6);
            t_3.live()
        },
        *__args_7,
        *__args_8,
        std::ptr::null::<ProfileDataFromFile>(),
        *__args_10,
    );
    UniquePtrCodeAssemblerTurboshaftCompilationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_code_generator(
    codegen_zone: *mut Zone,
    frame: *mut Frame,
    linkage: *mut Linkage,
    instructions: *mut InstructionSequence,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    osr_helper: optional<OsrHelper>,
    start_source_position: i32,
    jump_opt: *mut JumpOptimizationInfo,
    options: *const AssemblerOptions,
    builtin: Builtin,
    max_unoptimized_frame_height: usize,
    max_pushed_argument_count: usize,
    debug_name: *const i8,
) -> UniquePtrCodeGenerator {
    let p = rt::operator_new(size_of::<CodeGenerator>()) as *mut CodeGenerator;
    CodeGenerator::construct(
        p,
        codegen_zone,
        frame,
        linkage,
        instructions,
        info,
        isolate,
        osr_helper,
        start_source_position,
        jump_opt,
        options,
        builtin,
        max_unoptimized_frame_height,
        max_pushed_argument_count,
        debug_name,
    );
    UniquePtrCodeGenerator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_pipeline_compilation_job(
    isolate: *mut Isolate,
    shared_info: Handle<SharedFunctionInfo>,
    function: Handle<JSFunction>,
    osr_offset: BytecodeOffset,
    code_kind: CodeKind,
) -> UniquePtrPipelineCompilationJob {
    let p = rt::operator_new(size_of::<PipelineCompilationJob>()) as *mut PipelineCompilationJob;
    PipelineCompilationJob::construct(p, isolate, shared_info, function, osr_offset, code_kind);
    UniquePtrPipelineCompilationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_turbofan_pipeline_statistics(
    __args: *mut OptimizedCompilationInfo,
    __args_2: *mut shared_ptr<CompilationStatistics>,
    __args_3: *mut *mut ZoneStats,
) -> UniquePtrTurbofanPipelineStatistics {
    let p = Malloced::operator_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
    TurbofanPipelineStatistics::construct(
        p,
        __args,
        <shared_ptr<CompilationStatistics>>::new_move(__args_2),
        *__args_3,
    );
    UniquePtrTurbofanPipelineStatistics::with_p(p)
}

#[inline]
pub unsafe fn make_unique_turboshaft_assembler_builtin_compilation_job(
    __args: *mut Isolate,
    __args_2: Builtin,
    __args_3: *mut function_115,
    __args_4: *mut function_82,
    __args_5: *const AssemblerOptions,
    __args_6: *mut NewBytecodeHandlerCompilationJobTSAClosure,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut BytecodeHandlerData,
    __args_10: *mut *const ProfileDataFromFile,
    __args_11: *mut i32,
) -> UniquePtrTurboshaftAssemblerBuiltinCompilationJob {
    rt::temp!(t, function_115);
    rt::temp!(t_3, function_82);
    rt::temp!(t_2, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<TurboshaftAssemblerBuiltinCompilationJob>())
        as *mut TurboshaftAssemblerBuiltinCompilationJob;
    TurboshaftAssemblerBuiltinCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function_115::new_copy(__args_3);
            t.live()
        },
        {
            *t_3.p() = function_82::new_copy(__args_4);
            t_3.live()
        },
        __args_5,
        {
            function_3::<*mut Zone, *mut CallDescriptor>::construct_2::<NewBytecodeHandlerCompilationJobTSAClosure>(
                t_2.p(),
                *__args_6,
            );
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
        *__args_11,
    );
    UniquePtrTurboshaftAssemblerBuiltinCompilationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_turboshaft_wrapper_compilation_job(
    __args: *mut Isolate,
    __args_2: *const CanonicalSig,
    __args_3: WrapperCompilationInfo,
    __args_4: *mut UniquePtrI8Array,
    __args_5: *const AssemblerOptions,
) -> UniquePtrWasmTurboshaftWrapperCompilationJob {
    let p =
        rt::operator_new(size_of::<WasmTurboshaftWrapperCompilationJob>()) as *mut WasmTurboshaftWrapperCompilationJob;
    WasmTurboshaftWrapperCompilationJob::construct(
        p,
        __args,
        __args_2,
        __args_3,
        UniquePtrI8Array::new_move(__args_4),
        __args_5,
    );
    UniquePtrWasmTurboshaftWrapperCompilationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_interpreter_compilation_job(
    parse_info: *mut ParseInfo,
    literal: *mut FunctionLiteral,
    script: Handle<Script>,
    allocator: *mut AccountingAllocator,
    eager_inner_literals: *mut VectorFunctionLiteral,
    local_isolate: *mut LocalIsolate,
) -> UniquePtrInterpreterCompilationJob {
    let p = rt::operator_new(size_of::<InterpreterCompilationJob>()) as *mut InterpreterCompilationJob;
    InterpreterCompilationJob::construct(
        p,
        parse_info,
        literal,
        script,
        allocator,
        eager_inner_literals,
        local_isolate,
    );
    UniquePtrInterpreterCompilationJob::with_p(p)
}

#[inline]
pub unsafe fn make_unique_prototype_assignments(
    __args: *mut Variable,
    __args_2: HoleCheckMode,
    __args_3: *mut ZoneVectorAstRawString,
) -> UniquePtrPrototypeAssignments {
    let p = rt::operator_new(size_of::<PrototypeAssignments>()) as *mut PrototypeAssignments;
    (*p).var = __args;
    (*p).hole_check_mode = __args_2;
    ZoneVectorAstRawString::construct_move(&raw mut (*p).properties, __args_3);
    (*p).duplicates = FlatHashSetAstRawString::new();
    UniquePtrPrototypeAssignments::with_p(p)
}

#[inline]
pub unsafe fn make_unique_maglev_code_generator(
    isolate: *mut LocalIsolate,
    compilation_info: *mut MaglevCompilationInfo,
    graph: *mut maglev_graph::Graph,
) -> UniquePtrMaglevCodeGenerator {
    let p = rt::operator_new(size_of::<MaglevCodeGenerator>()) as *mut MaglevCodeGenerator;
    MaglevCodeGenerator::construct(p, isolate, compilation_info, graph);
    UniquePtrMaglevCodeGenerator::with_p(p)
}

#[inline]
pub unsafe fn make_unique_bytecode_sequence_node(bytecode: optional<Bytecode>) -> UniquePtrBytecodeSequenceNode {
    let p = rt::operator_new(size_of::<BytecodeSequenceNode>()) as *mut BytecodeSequenceNode;
    BytecodeSequenceNode::construct(p, bytecode);
    UniquePtrBytecodeSequenceNode::with_p(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_job(
    __args: weak_ptr<NativeModule>,
    __args_2: *mut CompilationPhase,
    __args_3: *mut *mut IsolateGroup,
) -> UniquePtrBackgroundCompileJob {
    UniquePtrBackgroundCompileJob::with_p(rt::new_at(
        rt::operator_new(size_of::<BackgroundCompileJob>()) as *mut BackgroundCompileJob,
        BackgroundCompileJob::new(weak_ptr::<NativeModule>::new_copy(__args), *__args_2, *__args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_call_more_functions_can_be_serialized_callback(
    __args: shared_ptr<NativeModule>,
    __args_2: *mut function_72,
) -> UniquePtrCallMoreFunctionsCanBeSerializedCallback {
    rt::temp!(t, function_72);
    let p = rt::operator_new(size_of::<CallMoreFunctionsCanBeSerializedCallback>())
        as *mut CallMoreFunctionsCanBeSerializedCallback;
    CallMoreFunctionsCanBeSerializedCallback::construct(p, weak_ptr::<NativeModule>::from_shared_ptr(__args), {
        *t.p() = function_72::new_move(__args_2);
        t.live()
    });
    UniquePtrCallMoreFunctionsCanBeSerializedCallback::with_p(p)
}

#[inline]
pub unsafe fn make_unique_queue_impl(next_steal_task_id: i32) -> UniquePtrQueueImpl {
    let p = rt::operator_new(size_of::<QueueImpl>()) as *mut QueueImpl;
    QueueImpl::construct(p, next_steal_task_id);
    UniquePtrQueueImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_validate_functions_task(
    wire_bytes: ConstVector<u8>,
    module: *const WasmModule,
    enabled_features: WasmEnabledFeatures,
    error_out: *mut WasmError,
    detected_features: *mut atomic<WasmDetectedFeatures, AtomicBaseWasmDetectedFeatures>,
) -> UniquePtrValidateFunctionsTask {
    let p = rt::operator_new(size_of::<ValidateFunctionsTask>()) as *mut ValidateFunctionsTask;
    ValidateFunctionsTask::construct(p, wire_bytes, module, enabled_features, error_out, detected_features);
    UniquePtrValidateFunctionsTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_compile_task(job: *mut AsyncCompileJob, on_foreground: bool) -> UniquePtrCompileTask_3 {
    let p = rt::operator_new(size_of::<AsyncCompileJobCompileTask>()) as *mut AsyncCompileJobCompileTask;
    AsyncCompileJobCompileTask::construct(p, job, on_foreground);
    UniquePtrCompileTask_3::with_p(p)
}

#[inline]
pub unsafe fn make_unique_async_streaming_processor(job: *mut AsyncCompileJob) -> UniquePtrAsyncStreamingProcessor {
    let p = rt::operator_new(size_of::<AsyncStreamingProcessor>()) as *mut AsyncStreamingProcessor;
    AsyncStreamingProcessor::construct(p, job);
    UniquePtrAsyncStreamingProcessor::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_info_impl(native_module: *mut NativeModule) -> UniquePtrDebugInfoImpl {
    let p = rt::operator_new(size_of::<DebugInfoImpl>()) as *mut DebugInfoImpl;
    DebugInfoImpl::construct(p, native_module);
    UniquePtrDebugInfoImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_debug_side_table(
    __args: i32,
    __args_2: *mut VectorDebugSideTableEntry_2,
) -> UniquePtrDebugSideTable {
    UniquePtrDebugSideTable::with_p(rt::new_at(
        rt::operator_new(size_of::<DebugSideTable>()) as *mut DebugSideTable,
        DebugSideTable::new(__args, &mut rt::scoped(VectorDebugSideTableEntry_2::new_move(__args_2)).0),
    ))
}

#[inline]
pub unsafe fn make_unique_deserialize_code_task(
    deserializer: *mut NativeModuleDeserializer,
    reloc_queue: *mut DeserializationQueue,
) -> UniquePtrDeserializeCodeTask {
    let p = rt::operator_new(size_of::<DeserializeCodeTask>()) as *mut DeserializeCodeTask;
    DeserializeCodeTask::construct(p, deserializer, reloc_queue);
    UniquePtrDeserializeCodeTask::with_p(p)
}

#[inline]
pub unsafe fn make_unique_module_decoder_impl(
    enabled_features: WasmEnabledFeatures,
    wire_bytes: ConstVector<u8>,
    detected_features: *mut WasmDetectedFeatures,
    tracer: *mut ITracer,
) -> UniquePtrModuleDecoderImpl {
    let p = rt::operator_new(size_of::<ModuleDecoderImpl>()) as *mut ModuleDecoderImpl;
    ModuleDecoderImpl::construct(p, enabled_features, wire_bytes, detected_features, tracer);
    UniquePtrModuleDecoderImpl::with_p(p)
}

#[inline]
pub unsafe fn make_unique_names_provider(
    module: *const WasmModule,
    wire_bytes: ConstVector<u8>,
) -> UniquePtrNamesProvider {
    let p = rt::operator_new(size_of::<NamesProvider>()) as *mut NamesProvider;
    NamesProvider::construct(p, module, wire_bytes);
    UniquePtrNamesProvider::with_p(p)
}

#[inline]
pub unsafe fn make_unique_profile_information(
    __args: *mut VectorU32Allocator,
    __args_2: *mut VectorU32Allocator,
) -> UniquePtrProfileInformation {
    UniquePtrProfileInformation::with_p(rt::new_at(
        rt::operator_new(size_of::<ProfileInformation>()) as *mut ProfileInformation,
        ProfileInformation::new(
            &mut rt::scoped(VectorU32Allocator::new_move(__args)).0,
            &mut rt::scoped(VectorU32Allocator::new_move(__args_2)).0,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_decode_function_length(
    section_buffer: *mut SectionBuffer,
    buffer_offset: usize,
    num_remaining_functions: usize,
) -> UniquePtrDecodeFunctionLength {
    let p = rt::operator_new(size_of::<DecodeFunctionLength>()) as *mut DecodeFunctionLength;
    DecodeFunctionLength::construct(p, section_buffer, buffer_offset, num_remaining_functions);
    UniquePtrDecodeFunctionLength::with_p(p)
}

#[inline]
pub unsafe fn make_unique_isolate_info(isolate: *mut Isolate, log_code: bool) -> UniquePtrIsolateInfo {
    let p = rt::operator_new(size_of::<IsolateInfo>()) as *mut IsolateInfo;
    IsolateInfo::construct(p, isolate, log_code);
    UniquePtrIsolateInfo::with_p(p)
}

#[inline]
pub unsafe fn make_unique_native_module_info(__args: shared_ptr<NativeModule>) -> UniquePtrNativeModuleInfo {
    UniquePtrNativeModuleInfo::with_p(rt::new_at(
        rt::operator_new(size_of::<NativeModuleInfo>()) as *mut NativeModuleInfo,
        NativeModuleInfo::new(weak_ptr::<NativeModule>::from_shared_ptr(__args)),
    ))
}

#[inline]
pub unsafe fn make_unique_wasm_function_coverage_data(
    code_ranges: ConstVector<WasmCodeRange>,
) -> UniquePtrWasmFunctionCoverageData {
    let p = rt::operator_new(size_of::<WasmFunctionCoverageData>()) as *mut WasmFunctionCoverageData;
    WasmFunctionCoverageData::construct(p, code_ranges);
    UniquePtrWasmFunctionCoverageData::with_p(p)
}

#[inline]
pub unsafe fn make_unique_wasm_module_source_map(
    v8_isolate: *mut v8_isolate::Isolate,
    src_map_str: Local<v8_primitive::String>,
) -> UniquePtrWasmModuleSourceMap {
    let p = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
    WasmModuleSourceMap::construct(p, v8_isolate, src_map_str);
    UniquePtrWasmModuleSourceMap::with_p(p)
}

#[inline]
pub unsafe fn make_unique_default_job_worker(
    __args: shared_ptr<DefaultJobState>,
    __args_2: *mut *mut JobTask,
) -> UniquePtrDefaultJobWorker {
    UniquePtrDefaultJobWorker::with_p(rt::new_at(
        rt::operator_new(size_of::<DefaultJobWorker>()) as *mut DefaultJobWorker,
        DefaultJobWorker::new(weak_ptr::<DefaultJobState>::from_shared_ptr(__args), *__args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_default_platform_i32_ref(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut UniquePtrTracingController,
    __args_4: *mut PriorityMode,
) -> UniquePtrDefaultPlatform {
    let p = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::construct(p, __args, __args_2, UniquePtrTracingController::new_move(__args_3), *__args_4);
    UniquePtrDefaultPlatform::with_p(p)
}

#[inline]
pub unsafe fn make_unique_default_platform_i32(
    __args: i32,
    __args_2: IdleTaskSupport,
    __args_3: *mut UniquePtrTracingController,
) -> UniquePtrDefaultPlatform {
    let p = rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform;
    DefaultPlatform::construct(
        p,
        __args,
        __args_2,
        UniquePtrTracingController::new_move(__args_3),
        PriorityMode::DontApply,
    );
    UniquePtrDefaultPlatform::with_p(p)
}

#[inline]
pub unsafe fn make_unique_worker_thread(
    runner: *mut DefaultWorkerThreadsTaskRunner,
    priority: ThreadPriority,
) -> UniquePtrWorkerThread {
    let p = rt::operator_new(size_of::<DefaultWorkerThreadsTaskRunnerWorkerThread>())
        as *mut DefaultWorkerThreadsTaskRunnerWorkerThread;
    DefaultWorkerThreadsTaskRunnerWorkerThread::construct(p, runner, priority);
    UniquePtrWorkerThread::with_p(p)
}

#[inline]
pub unsafe fn make_unique_weak_ptr(dispatcher: *mut DomainDispatcher) -> UniquePtrWeakPtr {
    let p = rt::operator_new(size_of::<WeakPtr>()) as *mut WeakPtr;
    WeakPtr::construct(p, dispatcher);
    UniquePtrWeakPtr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_incoming_deferred_message(
    __args: *mut *mut rt::c_void,
    __args_2: *mut span<u8, *const u8>,
) -> UniquePtrIncomingDeferredMessage {
    UniquePtrIncomingDeferredMessage::with_p(rt::new_at(
        rt::operator_new(size_of::<IncomingDeferredMessage>()) as *mut IncomingDeferredMessage,
        IncomingDeferredMessage::new(
            shared_ptr::<VectorWasmType, *const VectorWasmType>::from_mutrtcvoid_2(std::ptr::null_mut::<rt::c_void>()),
            *__args_2,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_object_mirror(
    value: Local<v8_object::Object>,
    description: *const String16,
) -> UniquePtrObjectMirror {
    let p = rt::operator_new(size_of::<ObjectMirror>()) as *mut ObjectMirror;
    ObjectMirror::construct(p, value, description);
    UniquePtrObjectMirror::with_p(p)
}

#[inline]
pub unsafe fn make_unique_object_mirror_string16(
    value: Local<v8_object::Object>,
    subtype: *const String16,
    description: *const String16,
) -> UniquePtrObjectMirror {
    let p = rt::operator_new(size_of::<ObjectMirror>()) as *mut ObjectMirror;
    ObjectMirror::construct_with_description(p, value, subtype, description);
    UniquePtrObjectMirror::with_p(p)
}

#[inline]
pub unsafe fn make_unique_primitive_value_mirror(
    __args: *mut v8_isolate::Isolate,
    __args_2: Local<Primitive>,
    __args_3: *const i8,
) -> UniquePtrPrimitiveValueMirror {
    rt::temp!(t, String16);
    let p = rt::operator_new(size_of::<PrimitiveValueMirror>()) as *mut PrimitiveValueMirror;
    PrimitiveValueMirror::construct(p, __args, __args_2, {
        String16::construct_from_str(t.p(), __args_3);
        t.live()
    });
    UniquePtrPrimitiveValueMirror::with_p(p)
}

#[inline]
pub unsafe fn make_unique_context_collected_callbacks(
    data: *mut WeakCallbackData,
) -> UniquePtrContextCollectedCallbacks {
    let p = rt::operator_new(size_of::<ContextCollectedCallbacks>()) as *mut ContextCollectedCallbacks;
    ContextCollectedCallbacks::construct(p, data);
    UniquePtrContextCollectedCallbacks::with_p(p)
}

#[inline]
pub unsafe fn make_unique_v8_debugger_script(
    isolate: *mut v8_isolate::Isolate,
    script: Local<debug_interface::Script>,
    had_compile_error: bool,
    execution_context_id: i32,
    agent: *mut V8DebuggerAgentImpl,
    client: *mut V8InspectorClient,
) -> UniquePtrV8DebuggerScript {
    let p = rt::operator_new(size_of::<V8DebuggerScript>()) as *mut V8DebuggerScript;
    V8DebuggerScript::construct(p, isolate, script, had_compile_error, execution_context_id, agent, client);
    UniquePtrV8DebuggerScript::with_p(p)
}

#[inline]
pub unsafe fn make_unique_heap_snapshot_task(
    __args: *mut V8HeapProfilerAgentImpl,
    __args_2: shared_ptr<AsyncCallbacks>,
    __args_3: *mut HeapSnapshotProtocolOptions,
    __args_4: *mut UniquePtrTakeHeapSnapshotCallback,
) -> UniquePtrHeapSnapshotTask {
    UniquePtrHeapSnapshotTask::with_p(rt::new_at(
        rt::operator_new(size_of::<HeapSnapshotTask>()) as *mut HeapSnapshotTask,
        HeapSnapshotTask::new(
            __args,
            <shared_ptr<AsyncCallbacks>>::new_copy(__args_2),
            *__args_3,
            UniquePtrTakeHeapSnapshotCallback::new_move(__args_4),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_v8_regex(
    p1: *mut V8InspectorImpl,
    p2: *const String16,
    case_sensitive: bool,
    multiline: bool,
) -> UniquePtrV8Regex {
    let p = rt::operator_new(size_of::<V8Regex>()) as *mut V8Regex;
    V8Regex::construct(p, p1, p2, case_sensitive, multiline);
    UniquePtrV8Regex::with_p(p)
}

#[inline]
pub unsafe fn make_unique_usize_bool(__n: usize) -> UniquePtrBoolAtomicArray {
    let p =
        rt::operator_new(rt::array_size::<atomic<bool, AtomicBaseBool>>(__n, 0)) as *mut atomic<bool, AtomicBaseBool>;
    rt::construct_array(p, __n, |e_2| *e_2 = atomic::<bool, AtomicBaseBool>::new_bool());
    UniquePtrBoolAtomicArray::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

#[inline]
pub unsafe fn make_unique_usize_well_known_import(__n: usize) -> UniquePtrWellKnownImport {
    let p = rt::operator_new(rt::array_size::<atomic<WellKnownImport, AtomicBaseWellKnownImport>>(__n, 0))
        as *mut atomic<WellKnownImport, AtomicBaseWellKnownImport>;
    rt::construct_array(p, __n, |e_2| {
        *e_2 = atomic::<WellKnownImport, AtomicBaseWellKnownImport>::new_well_known_import()
    });
    UniquePtrWellKnownImport::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

#[inline]
pub unsafe fn make_unique_usize_wasm_function_coverage_data(
    __n: usize,
) -> UniquePtrWasmFunctionCoverageDataUniquePtrArray {
    let p = rt::start_array::<UniquePtrWasmFunctionCoverageData, _>(
        rt::operator_new(rt::array_size::<UniquePtrWasmFunctionCoverageData>(
            __n,
            rt::array_cookie::<UniquePtrWasmFunctionCoverageData>(),
        )),
        __n,
    );
    rt::construct_array(p, __n, |e_2| *e_2 = UniquePtrWasmFunctionCoverageData::new());
    UniquePtrWasmFunctionCoverageDataUniquePtrArray::with___private_constructor_tag(
        rt::zeroed!(__private_constructor_tag),
        p,
        __n,
    )
}

#[inline]
pub unsafe fn make_unique_usize_optimizing_compile_task_state(__n: usize) -> UniquePtrOptimizingCompileTaskState {
    let p = rt::operator_new_aligned(rt::array_size::<OptimizingCompileTaskState>(__n, 0), 64usize)
        as *mut OptimizingCompileTaskState;
    p.write_bytes(0, __n);
    UniquePtrOptimizingCompileTaskState::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}

pub unsafe fn make_unique_for_overwrite(__n: usize) -> UniquePtrCallSiteFeedback {
    let p = rt::start_array::<CallSiteFeedback, _>(
        rt::operator_new(rt::array_size::<CallSiteFeedback>(__n, rt::array_cookie::<CallSiteFeedback>())),
        __n,
    );
    rt::construct_array(p, __n, |e_2| *e_2 = CallSiteFeedback::new());
    UniquePtrCallSiteFeedback::with___private_constructor_tag(rt::zeroed!(__private_constructor_tag), p, __n)
}
